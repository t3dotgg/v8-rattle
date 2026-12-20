// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/d8/d8.cc, src/d8/d8.h

use crate::imports;
use crate::builtin::__va_list_tag;
use crate::copies::lib::istream::{basic_istream, getline_with_dlm};
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::commands::selftest_selection;
use crate::imports::{
    __errno_location, construct_with_language, cout, ferror, fflush, fseek, ftell, fwrite, getcwd, mmap, mremap,
    munmap, open64, rewind, set_default, sigemptyset, stderr, stdin, stdout, strcmp, strerror, strncmp, write,
};
use crate::include::{v8_initialization, v8_locker};
use crate::include::cppgc::allocation::{CanContainMixins, make_garbage_collected_4};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, MessageLoopBehavior, PriorityMode};
use crate::include::libplatform::v8_tracing::{TraceBuffer, TraceConfig, TraceWriter, TracingController};
use crate::include::v8_array_buffer::{
    ArrayBuffer, ArrayBufferAllocator, ArrayBufferAllocatorVtable, ArrayBufferBase, ArrayBufferView, BackingStore,
    BackingStoreInitializationMode, SharedArrayBuffer,
};
use crate::include::v8_callbacks::{ModuleImportPhase, WasmAsyncSuccess};
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_data::{Data, FixedArray};
use crate::include::v8_debug::StackTrace;
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_external::{EXTERNAL_POINTER_TYPE_TAG_DEFAULT, External};
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_inspector::{
    ClientTrustLevel, SessionPauseState, StringBuffer, StringBufferVtable, StringView, V8ContextInfo, V8Inspector,
    V8InspectorChannel, V8InspectorClient, V8InspectorSession, V8StackTrace,
};
use crate::include::v8_internal::{MB, ManagedTypeId, ValueHelper};
use crate::include::v8_isolate::{
    AllowJavascriptExecutionScope, ContextDependants, CreateParams, Isolate, IsolateScope, MessageErrorLevel,
    ResourceConstraints,
};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, Local, LocalVector, MaybeLocal, SealHandleScope};
use crate::include::v8_maybe::{Maybe, just_move, nothing_bool};
use crate::include::v8_message::{Message, ScriptOrigin, ScriptOriginOptions};
use crate::include::v8_microtask::MicrotasksPolicy;
use crate::include::v8_microtask_queue::{MicrotaskQueue, MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::{NONE, Object, READ_ONLY, SideEffectType};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::{
    Allocator, PageAllocator, PagePermissions, Platform, PlatformVtable, Task, TaskRunner, TaskVtable,
    TracingControllerVtable, VirtualAddressSpace, VirtualAddressSpaceVtable,
};
use crate::include::v8_primitive::{
    Boolean, ExternalOneByteStringResource, Integer, Name, NewStringType, Number, Primitive, PrimitiveArray, String,
    Symbol, Utf8Value, WriteFlags, null, true_, undefined,
};
use crate::include::v8_profiler::{
    CpuProfile, CpuProfileSource, CpuProfiler, CpuProfilingLoggingMode, CpuProfilingMode, CpuProfilingNamingMode,
    CpuProfilingOptions,
};
use crate::include::v8_promise::{Promise, PromiseRejectEvent, PromiseRejectMessage, PromiseResolver, PromiseState};
use crate::include::v8_sandbox::SandboxHardwareSupport;
use crate::include::v8_script::{
    BufferPolicy, CachedData, ConsumeCodeCacheTask, ExternalSourceStream, Module, ModuleRequest, NoCacheReason, Script,
    ScriptCompiler, ScriptCompilerCompileOptions, ScriptCompilerSource, ScriptStreamingTask, ScriptType,
    StreamedSource, StreamedSourceEncoding, UnboundScript,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_statistics::{MeasureMemoryDelegate, MeasureMemoryExecution, MeasureMemoryMode};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_typed_array::Uint8Array;
use crate::include::v8_unwinder::StateTag;
use crate::include::v8_value::Value;
use crate::include::v8_value_serializer::{
    SharedImmutableArrayBufferMode, SharedValueConveyor, ValueDeserializer, ValueDeserializerDelegate, ValueSerializer,
    ValueSerializerDelegate,
};
use crate::include::v8_wasm::{CompiledWasmModule, WasmMemoryMapDescriptor, WasmModuleObject};
use crate::lib::algorithm::{__unwrap_iter_impl, copy, find_ptr___wrap_iter_4, find_ptr___wrap_iter_6, replace, sort};
use crate::lib::array::to_array;
use crate::lib::atomic::{
    AtomicBaseBool, AtomicBaseI32, AtomicBaseTrue, AtomicBaseUsize, AtomicI32, AtomicU8, AtomicUsize,
    CxxAtomicImplBool, MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, __cxx_atomic_base_impl, atomic,
};
use crate::lib::bit_reference::__bit_reference;
use crate::lib::ctype::isspace;
use crate::lib::fstream::{basic_ifstream, basic_ofstream};
use crate::lib::functional::{equal_to, function_2};
use crate::lib::hash_table::{__hash_const_iterator, ne_hash_const_iterator};
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::ios::{basic_ios, ios_base, left, right};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::{MapU32U32, __map_const_iterator, __map_iterator, eq_tree_const_iterator, ne};
use crate::lib::memory::{
    UniquePtrArrayBufferAllocator, UniquePtrBytecodeOffsetIterator, UniquePtrCachedData,
    UniquePtrDeepSerializationResult, UniquePtrDiscardedSamplesDelegate, UniquePtrExternalSourceStream,
    UniquePtrMemoryMappedFile, UniquePtrPlatform, UniquePtrRandomNumberGenerator, UniquePtrScriptStreamingTask,
    UniquePtrStringBuffer, UniquePtrTask, UniquePtrTracingController, UniquePtrTracingController_2,
    UniquePtrU16ArrayU16, UniquePtrU8ArrayU8, UniquePtrV8Inspector, UniquePtrV8InspectorSession, allocator,
    default_delete, enable_shared_from_this, make_shared, make_unique, make_unique_2, make_unique_with_args_ref,
    make_unique_with_n, shared_ptr, unique_ptr,
};
use crate::lib::optional::{
    NULLOPT, OptionalI8UniqueArray, OptionalMoveBaseScriptOrigin, OptionalStorageBaseStringView,
    OptionalStringBasicString, OptionalStringView, optional, optional_2,
};
use crate::lib::ostream::{basic_ostream, print_str, print_string, print_string_view};
use crate::lib::source_location::source_location;
use crate::lib::span::{SpanStringLocalConst, span};
use crate::lib::sstream::{basic_ostringstream, basic_stringstream};
use crate::lib::stdlib::atoi;
use crate::lib::string::{
    CharTraitsI8, add_move, add_move_str, add_str, add_str_move, add_str_string, basic_string, eq_str,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::utypes::U_ZERO_ERROR;
use crate::lib::tree::{TreeIteratorU32U32, TreeNodeU32U32, __tree_node};
use crate::lib::tuple::{IGNORE_STATIC, __ignore_type, get_0_3, get_t_1, get_t_2_2};
use crate::lib::unordered_map::{
    UnorderedMapF64, UnorderedMapStringBasicStringString, UnorderedMapVoidPtrVoid, __hash_map_iterator, eq,
};
use crate::lib::unordered_set::UnorderedSetUsize;
use crate::lib::utility::{PairModuleLocalVector, make_pair_3, make_pair_move_2, make_pair_string};
use crate::lib::vector::{
    VectorArrayBuffer, VectorBackingStore, VectorCompiledWasmModule, VectorI32Allocator, VectorStrAllocator,
    VectorStringAllocator, VectorU32Allocator, VectorWasmFunction,
};
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::stdio2::{fgets, fread};
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::opaque::{KeepFlagTag, ReportStatisticsModeTag};
use crate::src::api::api::Utils;
use crate::src::base::address_region;
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::hashing::Hasher;
use crate::src::base::lazy_instance::LazyInstanceImplMutex;
use crate::src::base::logging::{
    check, check_2, check_3, check_4, check_eq_3, check_eq_4, check_lt, check_not_null, check_null,
    cmp_eq_impl_ptr_ptr, fatal, unreachable, v8_fatal,
};
use crate::src::base::macros::{Use, round_up_usize, use_, use_2};
use crate::src::base::memcopy::mem_copy;
use crate::src::base::numerics::safe_conversions::checked_cast_i32_usize;
use crate::src::base::once::call_once;
use crate::src::base::platform::memory::{free, realloc};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{
    FileMode, MemoryMappedFile, MemoryMappedFileVtable, OS, Thread, ThreadOptions, ThreadPriority, ThreadVtable,
};
use crate::src::base::platform::platform_posix::PosixMemoryMappedFile;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::{TimeConstants, TimeDelta, TimeTicks, add_time_ticks};
use crate::src::base::platform::wrappers::{fclose, fopen};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::sys_info::SysInfo;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_with_size};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{ConstVector, Vector, vector_of_array_ref};
use crate::src::baseline::bytecode_offset_iterator::BytecodeOffsetIterator;
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::common::globals::{
    AllocationType, GarbageCollectionReason, MAX_INT, NativesFlag, REPLMode, construct_language_mode,
};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::{Call_2, OptimizingCompileDispatcher};
use crate::src::copies::base::logging::cmp_eq_impl_isize_i32;
use crate::src::copies::lib::memory::make_unique_bytecode_offset_iterator;
use crate::src::copies::lib::ostream::endl;
use crate::src::copies::lib::sstream::basic_istringstream;
use crate::src::copies::lib::string::add_string;
use crate::src::copies::lib::vector::VectorBoolAllocator;
use crate::src::d8::d8_console::D8Console;
use crate::src::d8::d8_platforms::PROCESS_GLOBAL_PREDICTABLE_PLATFORM_WORKER_TASK_QUEUE;
use crate::src::debug::debug_interface;
use crate::src::debug::debug_interface::{
    Coverage, CoverageBlockData, CoverageFunctionData, CoverageScriptData, DEBUG_DELEGATE_VTABLE, DebugDelegate,
    set_console_delegate, set_debug_delegate,
};
use crate::src::debug::interface_types::{ConsoleDelegate, CoverageMode, Location};
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::{isolate, microtask_queue};
use crate::src::execution::execution::{Execution, MessageHandling};
use crate::src::execution::isolate::{SaveAndSwitchContext, StackLimitCheck};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::v8threads::ThreadManager;
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::{ExitBehavior, FlagList, FlagValue, HelpOptions, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{EmbedderStackStateOrigin, EmbedderStackStateScope, Heap};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::{ParkedMutexGuard, ParkedScope, ParkingSemaphore};
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::libplatform::default_platform::{
    new_default_platform, new_single_threaded_default_platform, notify_isolate_shutdown, pump_message_loop,
    run_idle_tasks,
};
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::log_file::LogFile;
use crate::src::logging::tracing_flags::TracingFlags;
use crate::src::maglev::maglev_concurrent_dispatcher::MaglevConcurrentDispatcher;
use crate::src::objects::{contexts, fixed_array, objects, script, string};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array_base::MAX_FIXED_ARRAY_CAPACITY;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::{
    HeapObject, is_js_bound_function_heap_object, is_js_function_or_bound_function_or_wrapped_function_heap_object,
    is_js_global_proxy_heap_object, is_js_wrapped_function_heap_object,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_function::{
    JSBoundFunction, JSFunction, JSFunctionOrBoundFunctionOrWrappedFunction, JSWrappedFunction,
};
use crate::src::objects::js_objects::{JSGlobalProxy, JSReceiver};
use crate::src::objects::lookup_cache::DescriptorLookupCache;
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::{is_heap_object, is_smi_object};
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::union::UnionJSFunctionJSBoundFunction;
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parsing::parse_program;
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::src::profiler::profile_generator::ProfileNode;
use crate::src::runtime::runtime::G_NUM_ISOLATES_FOR_TESTING;
use crate::src::sandbox::hardware_support::hardware_sandboxing_disabled_or_supports_signal_delivery_in_sandbox;
use crate::src::sandbox::sandbox::Sandbox;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::snapshot::snapshot::Snapshot;
use crate::src::strings::owning_external_string_resource::OwningExternalStringResourceImplI8;
use crate::src::tasks::cancelable_task::{CancelableTask, CancelableTaskManager};
use crate::src::tracing::trace_event;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS, NO_ID,
    TraceEventHelper, TraceID,
};
use crate::src::utils::allocation::{allocate_page_size, str_dup};
use crate::src::utils::utils::{print_f, read_file_io_file};
use crate::src::wasm::wasm_objects;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_js::WasmJs;
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_serialization::{WasmSerializer, deserialize_native_module};
use crate::third_party::libc__::src::src::string::to_string;
#[cfg(feature = "shell")]
use crate::imports::{
    adjust_slot_span_ring, construct_15, destroy_48, enable_thread_cache_if_supported, init, init_configurable_pool,
    init_with_partition_options, set_largest_cached_size,
};
#[cfg(feature = "shell")]
use crate::lib::atomic::AtomicBaseWorkerState;
#[cfg(feature = "shell")]
use crate::lib::hash_table::{HashConstIteratorDynamicImportData, HashIteratorString_13, HashNodeWorker};
#[cfg(feature = "shell")]
use crate::lib::map::{MapCachedData, MapContextGlobalPair, MapFunction, MapModuleStringPair, MapObject};
#[cfg(feature = "shell")]
use crate::lib::memory::{
    UniquePtrCheckMessageFromWorkerTask, UniquePtrCleanUpWorkerTask, UniquePtrCompileSourceStream,
    UniquePtrD8WasmAsyncResolvePromiseTask, UniquePtrFileSourceStream, UniquePtrOnMessageFromWorkerTask,
    UniquePtrSerializationData, UniquePtrSetTimeoutTask, UniquePtrV8InspectorChannel,
};
#[cfg(feature = "shell")]
use crate::lib::optional::{
    OptionalMoveBaseContextScope, OptionalMoveBaseSharedValueConveyor, OptionalMoveBaseUtf8Value,
    OptionalStorageBaseUtf8Value,
};
#[cfg(feature = "shell")]
use crate::lib::set::SetWorker;
#[cfg(feature = "shell")]
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_alloc::PartitionAllocator;
#[cfg(feature = "shell")]
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_alloc_constants::MAX_EMPTY_SLOT_SPAN_RING_SIZE;
#[cfg(feature = "shell")]
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_root::{PartitionOptions, PartitionRoot};
#[cfg(feature = "shell")]
use crate::lib::third_party::partition_alloc::src::partition_alloc::shim::allocator_shim_default_dispatch_to_partition_alloc::{DEFAULT_PARTITION_INDEX,
configure_partitions_for_testing};
#[cfg(feature = "shell")]
use crate::lib::third_party::partition_alloc::src::partition_alloc::thread_isolation::pkey::INVALID_PKEY_STATIC;
#[cfg(feature = "shell")]
use crate::lib::tree::{
    TreeConstIteratorWorkerSharedPtrValueType, TreeIteratorCachedData, TreeIteratorModuleStringPairValueType,
    TreeIteratorObject, TreeNodeCachedData, TreeNodeFunction, TreeNodeWorker,
};
#[cfg(feature = "shell")]
use crate::lib::tuple::TupleMessage;
#[cfg(feature = "shell")]
use crate::lib::unordered_map::UnorderedMapCounter;
#[cfg(feature = "shell")]
use crate::lib::unordered_set::{UnorderedSetDynamicImportData, UnorderedSetWorker};
#[cfg(feature = "shell")]
use crate::lib::utility::{
    PairContextGlobalFunction, PairContextLocal, PairFunction, PairModuleGlobalConst,
    PairModuleGlobalHashValueTypeHashNodePtrHashIteratorHashMapIterator, PairStringBasicStringConstCounterPtr,
    PairStringBasicStringModuleType, PairStringBasicStringScriptType, PairStringGlobal, PairStringPairConstModule,
    PairStringPairConstObject, PairStringPairValueTypeTreeIteratorMapIteratorModule, PairWorkerSharedPtrConst,
};
#[cfg(feature = "shell")]
use crate::lib::vector::{
    VectorBundlePart, VectorExecutionItem, VectorPromise, VectorRealm, VectorSerializationData,
    VectorSharedArrayBuffer, VectorStringGlobalPairAllocator, VectorStringPairAllocatorCounter,
    VectorStringPairValueTypeTreeIteratorMapIteratorAllocator, VectorWasmModuleObjectGlobalAllocator,
};
#[cfg(feature = "shell")]
use crate::opaque::{ValueTypeContext, ValueTypeModuleStringPair, ValueTypeObject};
#[cfg(feature = "shell")]
use crate::src::d8::async_hooks_wrapper::AsyncHooks;
#[cfg(feature = "shell")]
use crate::src::d8::copies::lib::memory;
#[cfg(feature = "shell")]
use crate::src::d8::copies::lib::iterator::ostream_iterator;
#[cfg(feature = "shell")]
use crate::src::d8::copies::lib::memory::{
    make_unique_dummy_source_stream, make_unique_file_source_stream, make_unique_random_number_generator,
    make_unique_with_args_on_message_from_worker_task,
};
#[cfg(feature = "shell")]
use crate::src::d8::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_3_VALUE, SOURCE_LOCATION_IMPL_4_VALUE, SOURCE_LOCATION_IMPL_5_VALUE,
    SOURCE_LOCATION_IMPL_6_VALUE, SOURCE_LOCATION_IMPL_7_VALUE, SOURCE_LOCATION_IMPL_8_VALUE,
    SOURCE_LOCATION_IMPL_VALUE,
};
#[cfg(feature = "shell")]
use crate::src::d8::copies::lib::unordered_map::UnorderedMapStringBasicStringModule;
#[cfg(feature = "shell")]
use crate::src::d8::copies::src::base::hashing::hash_combine;
#[cfg(feature = "shell")]
use crate::src::d8::copies::src::base::logging::{cmp_eq_impl, cmp_ne_impl};
#[cfg(feature = "shell")]
use crate::src::d8::copies::src::tracing::trace_event::add_trace_event_with_timestamp;
#[cfg(feature = "shell")]
use crate::src::d8::d8_js::STRINGIFY_SOURCE;
#[cfg(feature = "shell")]
use crate::src::d8::d8_platforms::{make_delayed_tasks_platform, make_predictable_platform};
use rt::offset_of;

// For V8_ENABLE_HARDWARE_WATCHPOINT_SUPPORT.

#[inline]
pub unsafe fn throw_error<const N: usize, const N_2: i32>(
    isolate: *mut Isolate,
    message: *const [i8; N],
) -> Local<Value> {
    if Isolate::is_execution_terminating(isolate) {
        return Local::from_local_primitive(undefined(isolate));
    }
    Isolate::throw_error::<N, N_2>(isolate, message)
}

#[inline]
pub unsafe fn truncate_for_error(message: basic_string_view<i8, CharTraitsI8>) -> basic_string_view<i8, CharTraitsI8> {
    let max_error_message_length: usize = 1024;
    message.substr_i8(0, max_error_message_length)
}

#[inline]
pub unsafe fn truncate_for_error_str(message: *const i8) -> basic_string_view<i8, CharTraitsI8> {
    let max_error_message_length: usize = 1024;
    let end = CharTraitsI8::find_2(message, max_error_message_length, 0);
    let length: usize = if !end.is_null() { rt::ptr_diff(end, message) as usize } else { max_error_message_length };
    basic_string_view::with_s(message, length)
}

#[inline]
pub unsafe fn throw_error_string_view(
    isolate: *mut Isolate,
    mut message: basic_string_view<i8, CharTraitsI8>,
) -> Local<Value> {
    if Isolate::is_execution_terminating(isolate) {
        return Local::from_local_primitive(undefined(isolate));
    }
    message = truncate_for_error(message);
    let exception = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
        isolate,
        message.data(),
        NewStringType::Normal,
        message.length() as i32,
    ));
    Isolate::throw_error_string(isolate, exception)
}

#[inline]
pub unsafe fn throw_error_string(isolate: *mut Isolate, message: Local<String>) -> Local<Value> {
    if Isolate::is_execution_terminating(isolate) {
        return Local::from_local_primitive(undefined(isolate));
    }
    Isolate::throw_error_string(isolate, message)
}

#[inline]
pub unsafe fn throw_exception(isolate: *mut Isolate, exception: Local<Value>) -> Local<Value> {
    if Isolate::is_execution_terminating(isolate) {
        return Local::from_local_primitive(undefined(isolate));
    }
    Isolate::throw_exception(isolate, exception)
}

/// Converts a v8::Value to a UTF-8 string safely.
/// Unlike v8::String::Utf8Value, this does not swallow user exceptions or
/// terminate silently on string conversion failure.
#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafeUtf8Value {
    pub str_: Local<String>,
    pub utf8: optional_2<Utf8Value, OptionalMoveBaseUtf8Value>,
}

#[cfg(feature = "shell")]
impl SafeUtf8Value {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<Utf8Value, OptionalMoveBaseUtf8Value>::destroy(&raw mut (*this).utf8);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, value: Local<Value>) {
        Self::construct_with_context(this, isolate, Isolate::get_current_context(isolate), value);
    }

    #[inline]
    pub unsafe fn construct_with_context(
        this: *mut Self,
        mut isolate: *mut Isolate,
        context: Local<Context>,
        value: Local<Value>,
    ) {
        (*this).str_ = Local::<String>::new();
        (*this).utf8 = optional_2::<Utf8Value, OptionalMoveBaseUtf8Value>::new();
        if value.base.base.is_empty() {
            return;
        }
        if MaybeLocal::<String>::to_local(
            &Value::to_string(Local::<Value>::arrow(&raw const value), context),
            &raw mut (*this).str_,
        ) {
            optional_2::<Utf8Value, OptionalMoveBaseUtf8Value>::emplace_0_2::<
                *mut Isolate,
                Local<String>,
                *mut *mut Isolate,
                *mut Local<String>,
            >(&raw mut (*this).utf8, &raw mut isolate, &raw mut (*this).str_);
        }
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self) -> bool {
        OptionalStorageBaseUtf8Value::has_value_2(&raw const (*this).utf8.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { Self::is_valid(this) }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> *mut i8 {
        if Self::is_valid(this) {
            Utf8Value::deref(optional_2::<Utf8Value, OptionalMoveBaseUtf8Value>::deref_mut(&raw mut (*this).utf8))
        } else {
            std::ptr::null_mut::<i8>()
        }
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize {
        if Self::is_valid(this) {
            Utf8Value::length(optional_2::<Utf8Value, OptionalMoveBaseUtf8Value>::arrow(&raw const (*this).utf8))
        } else {
            0
        }
    }

    #[inline]
    pub unsafe fn string(this: *const Self) -> Local<String> { (*this).str_ }
}

#[cfg(feature = "shell")]
impl rt::Destroy for SafeUtf8Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut SafeUtf8Value) { SafeUtf8Value::destroy(this) }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ModuleType {
    JavaScript,
    JSON,
    WebAssembly,
    Text,
    Bytes,
    Invalid,
}

/// A single counter in a counter collection.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Counter {
    pub count: AtomicI32,
    pub sample_total: AtomicI32,
    pub is_histogram: bool,
    pub name: [i8; Counter::MAX_NAME_SIZE as usize],
}

impl Counter {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            count: AtomicI32::new(),
            sample_total: AtomicI32::new(),
            is_histogram: false,
            name: [0; Self::MAX_NAME_SIZE as usize],
        }
    }

    pub const MAX_NAME_SIZE: i32 = 64;

    /// TODO(12482): Return pointer to an atomic.
    #[inline]
    pub unsafe fn ptr(this: *mut Self) -> *mut i32 {
        const { assert!(size_of::<i32>() == size_of::<AtomicI32>()) };
        &raw mut (*this).count as *mut i32
    }

    #[inline]
    pub unsafe fn count(this: *const Self) -> i32 {
        AtomicBaseI32::load(&raw const (*this).count.base.base, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn sample_total(this: *const Self) -> i32 {
        AtomicBaseI32::load(&raw const (*this).sample_total.base.base, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn is_histogram(this: *const Self) -> bool { (*this).is_histogram }
}

/// A set of counters and associated information.  An instance of this
/// class is stored directly in the memory-mapped counters file if
/// the --map-counters options is used
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CounterCollection {
    pub magic_number: u32,
    pub max_counters: u32,
    pub max_name_size: u32,
    pub counters_in_use: u32,
    pub counters: [Counter; CounterCollection::MAX_COUNTERS as usize],
}

impl CounterCollection {
    pub const MAX_COUNTERS: u32 = 512;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceGroup {
    pub next_semaphore: ParkingSemaphore,
    pub done_semaphore: ParkingSemaphore,
    pub thread: *mut Thread,
    pub terminate: atomic<bool, AtomicBaseBool>,
    pub argv: *mut *const i8,
    pub begin_offset: i32,
    pub end_offset: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceGroupIsolateThread {
    pub base: Thread,
    pub group: *mut SourceGroup,
}

impl SourceGroupIsolateThread {
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn run(this: *mut Self) { SourceGroup::execute_in_thread((*this).group); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceGroupIsolateThreadVtable {
    pub destroy: unsafe fn(*mut SourceGroupIsolateThread),
    pub delete: unsafe fn(*mut SourceGroupIsolateThread),
    pub run: unsafe fn(*mut SourceGroupIsolateThread),
    pub notify_started_and_dispatch: unsafe fn(*mut SourceGroupIsolateThread),
    pub dispatch: unsafe fn(*mut SourceGroupIsolateThread),
}

impl SourceGroup {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ParkingSemaphore::construct(&raw mut (*this).next_semaphore, 0);
        ParkingSemaphore::construct(&raw mut (*this).done_semaphore, 0);
        (*this).thread = std::ptr::null_mut::<Thread>();
        (*this).terminate = atomic::<bool, AtomicBaseBool>::from_d(false);
        (*this).argv = std::ptr::null_mut::<*const i8>();
        (*this).begin_offset = 0;
        (*this).end_offset = 0;
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self, argv: *mut *mut i8, offset: i32) {
        (*this).argv = argv as *mut *const i8;
        (*this).begin_offset = offset;
    }

    #[inline]
    pub unsafe fn end(this: *mut Self, offset: i32) { (*this).end_offset = offset; }
}

impl SourceGroupIsolateThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }
}

#[cfg(feature = "shell")]
pub static SOURCE_GROUP_ISOLATE_THREAD_VTABLE: rt::Const<(rt::VTable<SourceGroupIsolateThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SourceGroupIsolateThreadVtable {
            destroy: SourceGroupIsolateThread::destroy,
            delete: |p0| unsafe {
                SourceGroupIsolateThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: SourceGroupIsolateThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

impl rt::Destroy for SourceGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourceGroup) { SourceGroup::destroy(this) }
}

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializationData {
    pub data: unique_ptr<u8, DataDeleter>,
    pub size: usize,
    pub backing_stores: VectorBackingStore,
    pub sab_backing_stores: VectorBackingStore,
    pub shared_immutable_backing_stores: VectorBackingStore,
    pub compiled_wasm_modules: VectorCompiledWasmModule,
    pub shared_value_conveyor: optional_2<SharedValueConveyor, OptionalMoveBaseSharedValueConveyor>,
}

#[cfg(feature = "shell")]
impl SerializationData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<SharedValueConveyor, OptionalMoveBaseSharedValueConveyor>::destroy(
            &raw mut (*this).shared_value_conveyor,
        );
        VectorCompiledWasmModule::destroy_2(&raw mut (*this).compiled_wasm_modules);
        VectorBackingStore::destroy_2(&raw mut (*this).shared_immutable_backing_stores);
        VectorBackingStore::destroy_2(&raw mut (*this).sab_backing_stores);
        VectorBackingStore::destroy_2(&raw mut (*this).backing_stores);
        unique_ptr::<u8, DataDeleter>::destroy::<(), (), ()>(&raw mut (*this).data);
    }
}

#[cfg(feature = "shell")]
impl Destroy<(), (), (), 0, 0, 0> for SerializationData {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SerializationData::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataDeleter {
    pub _empty: u8,
}

impl DataDeleter {
    #[inline]
    pub unsafe fn call(self, p: *mut u8) { free(p as *mut rt::c_void); }
}

#[cfg(feature = "shell")]
impl SerializationData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            data: unique_ptr::<u8, DataDeleter>::new(),
            size: 0,
            backing_stores: VectorBackingStore::new(),
            sab_backing_stores: VectorBackingStore::new(),
            shared_immutable_backing_stores: VectorBackingStore::new(),
            compiled_wasm_modules: VectorCompiledWasmModule::new(),
            shared_value_conveyor: optional_2::<SharedValueConveyor, OptionalMoveBaseSharedValueConveyor>::new(),
        }
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u8 { (*this).data.get() }

    #[inline]
    pub unsafe fn size(this: *mut Self) -> usize { (*this).size }

    #[inline]
    pub unsafe fn backing_stores(this: *mut Self) -> *const VectorBackingStore { &raw const (*this).backing_stores }

    #[inline]
    pub unsafe fn sab_backing_stores(this: *mut Self) -> *const VectorBackingStore {
        &raw const (*this).sab_backing_stores
    }

    #[inline]
    pub unsafe fn compiled_wasm_modules(this: *mut Self) -> *const VectorCompiledWasmModule {
        &raw const (*this).compiled_wasm_modules
    }

    #[inline]
    pub unsafe fn shared_immutable_backing_stores(this: *mut Self) -> *const VectorBackingStore {
        &raw const (*this).shared_immutable_backing_stores
    }

    #[inline]
    pub unsafe fn shared_value_conveyor(
        this: *mut Self,
    ) -> *const optional_2<SharedValueConveyor, OptionalMoveBaseSharedValueConveyor> {
        &raw const (*this).shared_value_conveyor
    }
}

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializationDataQueue {
    pub mutex: Mutex,
    pub data: VectorSerializationData,
}

#[cfg(feature = "shell")]
impl SerializationDataQueue {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutex::construct(&raw mut (*this).mutex);
        (*this).data = VectorSerializationData::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorSerializationData::destroy_12(&raw mut (*this).data);
        Mutex::destroy(&raw mut (*this).mutex);
    }
}

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worker {
    pub base: enable_shared_from_this<Worker>,
    pub out_semaphore: ParkingSemaphore,
    pub out_queue: SerializationDataQueue,
    pub thread: *mut Thread,
    pub script: *mut i8,
    pub state: atomic<WorkerState, AtomicBaseWorkerState>,
    pub is_joined: bool,
    /// For signalling that the worker has started.
    pub started_semaphore: ParkingSemaphore,
    /// For posting tasks to the worker
    pub task_runner: shared_ptr<TaskRunner>,
    pub task_manager: *mut CancelableTaskManager,
    /// Protects reading / writing task_runner. (The TaskRunner itself doesn't
    /// need locking, but accessing the Worker's data member does.)
    pub worker_mutex: Mutex,
    /// The isolate should only be accessed by the worker itself, or when holding
    /// the worker_mutex and after checking the worker state.
    pub isolate: *mut Isolate,
    pub parent_isolate: *mut Isolate,
    pub parent_task_runner: shared_ptr<TaskRunner>,
    /// Only accessed by the worker thread.
    pub context: Global<Context>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WorkerState {
    Ready,
    PrepareRunning,
    Running,
    Terminating,
    Terminated,
}

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerThread {
    pub base: SandboxableThread,
    pub worker: shared_ptr<Worker>,
}

#[cfg(feature = "shell")]
impl WorkerThread {
    #[inline]
    pub unsafe fn construct(this: *mut Self, mut worker: shared_ptr<Worker>, priority: ThreadPriority) {
        let _worker = rt::guard(&raw mut worker);
        SandboxableThread::construct(
            this as *mut SandboxableThread,
            &ThreadOptions::with_name_and_priority(c"WorkerThread".as_ptr(), priority, 0),
        );
        (*this).base.base.vptr = &raw const WORKER_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).worker = <shared_ptr<Worker>>::new_move(&raw mut worker);
    }
}

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerThreadVtable {
    pub destroy: unsafe fn(*mut WorkerThread),
    pub delete: unsafe fn(*mut WorkerThread),
    pub run: unsafe fn(*mut WorkerThread),
    pub notify_started_and_dispatch: unsafe fn(*mut WorkerThread),
    pub dispatch: unsafe fn(*mut WorkerThread),
}

#[cfg(feature = "shell")]
impl Worker {
    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::D8Worker;
}

#[cfg(feature = "shell")]
impl WorkerThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const WORKER_THREAD_VTABLE.0.0.slots as *const rt::Table;
        <shared_ptr<Worker>>::destroy(&raw mut (*this).worker);
        SandboxableThread::destroy(this as *mut SandboxableThread);
    }
}

#[cfg(feature = "shell")]
pub static WORKER_THREAD_VTABLE: rt::Const<(rt::VTable<WorkerThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkerThreadVtable {
        destroy: WorkerThread::destroy,
        delete: |p0| unsafe {
            WorkerThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: WorkerThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Realm {
    pub context: Global<Context>,
}

impl Realm {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        Global::<Context>::construct_move(&raw mut (*this).context, &raw mut (*p1).context);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Global::<Context>::destroy(&raw mut (*this).context); }
}

impl ConstructCopy<*mut Realm, 0, (), (), (), (), (), (), (), (), (), (), 0> for Realm {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { Realm::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for Realm {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Realm::destroy(this) }
}

impl Realm {
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, ctx: *const Global<Context>) -> Self {
        Self {
            context: Global::<Context>::with_isolate_persistent_base(isolate, ctx as *const PersistentBase<Context>),
        }
    }

    #[inline]
    pub unsafe fn new_local(isolate: *mut Isolate, ctx: Local<Context>) -> Self {
        Self { context: Global::<Context>::with_isolate(isolate, ctx) }
    }
}

#[cfg(feature = "shell")]
impl address_region::New<*mut Isolate, *const Global<Context>> for Realm {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate, ctx: *const Global<Context>) -> Self { Realm::new(isolate, ctx) }
}

impl address_region::New<*mut Isolate, Local<Context>> for Realm {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate, ctx: Local<Context>) -> Self { Realm::new_local(isolate, ctx) }
}

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerIsolateData {
    pub isolate: *mut Isolate,
    pub realm_current: i32,
    pub realm_switch: i32,
    pub realms: VectorRealm,
    pub realm_shared: Global<Value>,
    pub ignore_unhandled_promises: bool,
    pub unhandled_promises: VectorPromise,
    pub realm_stack: VectorI32Allocator,
    pub async_hooks_wrapper: *mut AsyncHooks,
    pub import_data: UnorderedSetDynamicImportData,
    pub test_api_object_ctor: Global<FunctionTemplate>,
    pub dom_node_ctor: Global<FunctionTemplate>,
    /// See Shell::get_or_create_leaf_interface_type_template.
    pub leaf_interface_type_template: Global<FunctionTemplate>,
    /// The template of the global object of all contexts that d8 creates in this
    /// isolate, see Shell::get_or_create_global_template.
    pub global_template: Global<ObjectTemplate>,
    /// Track workers and their callbacks separately, so that we know both which
    /// workers are still registered, and which of them have callbacks. We can't
    /// rely on Shell::running_workers or worker.IsTerminated(), because these are
    /// set concurrently and may race with callback subscription.
    pub registered_workers: SetWorker,
    pub worker_message_callbacks: MapContextGlobalPair,
    pub performance_mark_map: UnorderedMapF64,
}

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RealmScope {
    pub data: *mut PerIsolateData,
}

#[cfg(feature = "shell")]
impl rt::Destroy for RealmScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut RealmScope) { RealmScope::destroy(this) }
}

/// Contrary to RealmScope (which creates a new Realm), ExplicitRealmScope
/// allows for entering an existing Realm, as specified by its index.
#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitRealmScope {
    pub data: *mut PerIsolateData,
    pub realm: Local<Context>,
    pub index: i32,
    pub previous_index: i32,
}

#[cfg(feature = "shell")]
impl rt::Destroy for ExplicitRealmScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExplicitRealmScope) { ExplicitRealmScope::destroy(this) }
}

#[cfg(feature = "shell")]
impl PerIsolateData {
    #[inline]
    pub unsafe fn get(isolate: *mut Isolate) -> *mut Self { Isolate::get_data(isolate, 0) as *mut Self }

    #[inline]
    pub unsafe fn get_async_hooks(this: *mut Self) -> *mut AsyncHooks { (*this).async_hooks_wrapper }

    pub const MAIN_REALM_INDEX: i32 = 0;
}

#[cfg(feature = "shell")]
impl rt::Destroy for PerIsolateData {
    #[inline(always)]
    unsafe fn destroy(this: *mut PerIsolateData) { PerIsolateData::destroy(this) }
}

#[inline]
pub unsafe fn report_flag_error(format: *const i8, name: *const i8) {
    if *EXIT_ON_FLAG_CONTRADICTIONS.p() {
        OS::print_error(format, rt::va!(name));
        OS::print_error(c"\n".as_ptr(), rt::va!());
        OS::exit_process(-1)
    } else {
        fatal!(format, name)
    }
}

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellOptions {
    pub can_block: ShellOptionsDisallowReassignment<bool, true>,
    pub d8_path: ShellOptionsDisallowReassignment<*const i8, false>,
    pub cwd: ShellOptionsDisallowReassignmentString,
    pub post_filtering_cwd_index: i32,
    pub fuzzilli_coverage_statistics: ShellOptionsDisallowReassignment<bool, true>,
    pub fuzzilli_enable_builtins_coverage: ShellOptionsDisallowReassignment<bool, true>,
    pub send_idle_notification: ShellOptionsDisallowReassignment<bool, true>,
    pub invoke_weak_callbacks: ShellOptionsDisallowReassignment<bool, true>,
    pub omit_quit: ShellOptionsDisallowReassignment<bool, true>,
    pub wait_for_background_tasks: ShellOptionsDisallowReassignment<bool, true>,
    pub simulate_errors: ShellOptionsDisallowReassignment<bool, true>,
    pub stress_runs: ShellOptionsDisallowReassignment<i32, false>,
    pub interactive_shell: ShellOptionsDisallowReassignment<bool, true>,
    pub test_shell: bool,
    pub expected_to_throw: ShellOptionsDisallowReassignment<bool, true>,
    pub no_fail: ShellOptionsDisallowReassignment<bool, true>,
    pub dump_counters: ShellOptionsDisallowReassignment<bool, true>,
    pub dump_counters_nvp: ShellOptionsDisallowReassignment<bool, true>,
    pub dump_system_memory_stats: ShellOptionsDisallowReassignment<bool, true>,
    pub ignore_unhandled_promises: ShellOptionsDisallowReassignment<bool, true>,
    /// This flag enables a bare-bones InspectorClient implementation in the shell.
    /// It is only a harness for basic tests in `test/debugger`, and not shipped
    /// in production. `test/inspector` uses the `inspector-test` binary instead.
    pub enable_inspector: ShellOptionsDisallowReassignment<bool, true>,
    pub num_isolates: i32,
    pub compile_options: ShellOptionsDisallowReassignment<ScriptCompilerCompileOptions, true>,
    pub code_cache_options: ShellOptionsDisallowReassignment<CodeCacheOptions, true>,
    pub streaming_compile: ShellOptionsDisallowReassignment<bool, true>,
    pub isolate_sources: ShellOptionsDisallowReassignment<*mut SourceGroup, false>,
    pub icu_data_file: ShellOptionsDisallowReassignment<*const i8, false>,
    pub icu_locale: ShellOptionsDisallowReassignment<*const i8, false>,
    pub snapshot_blob: ShellOptionsDisallowReassignment<*const i8, false>,
    pub trace_enabled: ShellOptionsDisallowReassignment<bool, true>,
    pub trace_path: ShellOptionsDisallowReassignment<*const i8, false>,
    pub trace_config: ShellOptionsDisallowReassignment<*const i8, false>,
    pub lcov_file: ShellOptionsDisallowReassignment<*const i8, false>,
    /// Allow linux perf to be started and stopped by performance.mark and
    /// performance.measure, respectively.
    pub scope_linux_perf_to_mark_measure: ShellOptionsDisallowReassignment<bool, true>,
    pub perf_ctl_fd: ShellOptionsDisallowReassignment<i32, false>,
    pub perf_ack_fd: ShellOptionsDisallowReassignment<i32, false>,
    pub disable_in_process_stack_traces: ShellOptionsDisallowReassignment<bool, true>,
    pub read_from_tcp_port: ShellOptionsDisallowReassignment<i32, false>,
    pub enable_os_system: ShellOptionsDisallowReassignment<bool, true>,
    pub apply_priority: ShellOptionsDisallowReassignment<bool, true>,
    pub thread_pool_size: ShellOptionsDisallowReassignment<i32, false>,
    pub stress_delay_tasks: ShellOptionsDisallowReassignment<bool, true>,
    pub arguments: VectorStrAllocator,
    pub include_arguments: ShellOptionsDisallowReassignment<bool, true>,
    pub cpu_profiler: ShellOptionsDisallowReassignment<bool, true>,
    pub cpu_profiler_print: ShellOptionsDisallowReassignment<bool, true>,
    pub fuzzy_module_file_extensions: ShellOptionsDisallowReassignment<bool, true>,
    pub enable_system_instrumentation: ShellOptionsDisallowReassignment<bool, true>,
    pub enable_etw_stack_walking: ShellOptionsDisallowReassignment<bool, true>,
    /// Applies to JSON deserialization.
    pub stress_deserialize: ShellOptionsDisallowReassignment<bool, true>,
    pub compile_only: ShellOptionsDisallowReassignment<bool, true>,
    pub repeat_compile: ShellOptionsDisallowReassignment<i32, false>,
    pub wasm_trap_handler: ShellOptionsDisallowReassignment<bool, true>,
    pub expose_fast_api: ShellOptionsDisallowReassignment<bool, true>,
    pub max_serializer_memory: ShellOptionsDisallowReassignment<usize, false>,
    pub bundle: ShellOptionsDisallowReassignment<bool, true>,
    pub bundle_reprl: ShellOptionsDisallowReassignment<bool, true>,
}

#[cfg(feature = "shell")]
impl ShellOptions {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).can_block = ShellOptionsDisallowReassignment::<bool, true>::new(c"can_block".as_ptr(), true);
        (*this).d8_path =
            ShellOptionsDisallowReassignment::<*const i8, false>::new(c"d8-path".as_ptr(), rt::EMPTY.as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            ShellOptionsDisallowReassignmentString::construct(&raw mut (*this).cwd, c"C".as_ptr(), {
                <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        (*this).post_filtering_cwd_index = -1;
        (*this).fuzzilli_coverage_statistics =
            ShellOptionsDisallowReassignment::<bool, true>::new(c"fuzzilli-coverage-statistics".as_ptr(), false);
        (*this).fuzzilli_enable_builtins_coverage =
            ShellOptionsDisallowReassignment::<bool, true>::new(c"fuzzilli-enable-builtins-coverage".as_ptr(), false);
        (*this).send_idle_notification =
            ShellOptionsDisallowReassignment::<bool, true>::new(c"send-idle-notification".as_ptr(), false);
        (*this).invoke_weak_callbacks =
            ShellOptionsDisallowReassignment::<bool, true>::new(c"invoke-weak-callbacks".as_ptr(), false);
        (*this).omit_quit = ShellOptionsDisallowReassignment::<bool, true>::new(c"omit-quit".as_ptr(), false);
        (*this).wait_for_background_tasks =
            ShellOptionsDisallowReassignment::<bool, true>::new(c"wait-for-background-tasks".as_ptr(), true);
        (*this).simulate_errors =
            ShellOptionsDisallowReassignment::<bool, true>::new(c"simulate-errors".as_ptr(), false);
        (*this).stress_runs = ShellOptionsDisallowReassignment::<i32, false>::new(c"stress-runs".as_ptr(), 1);
        (*this).interactive_shell = ShellOptionsDisallowReassignment::<bool, true>::new(c"shell".as_ptr(), false);
        (*this).test_shell = false;
        (*this).expected_to_throw = ShellOptionsDisallowReassignment::<bool, true>::new(c"throws".as_ptr(), false);
        (*this).no_fail = ShellOptionsDisallowReassignment::<bool, true>::new(c"no-fail".as_ptr(), false);
        (*this).dump_counters = ShellOptionsDisallowReassignment::<bool, true>::new(c"dump-counters".as_ptr(), false);
        (*this).dump_counters_nvp =
            ShellOptionsDisallowReassignment::<bool, true>::new(c"dump-counters-nvp".as_ptr(), false);
        (*this).dump_system_memory_stats =
            ShellOptionsDisallowReassignment::<bool, true>::new(c"dump-system-memory-stats".as_ptr(), false);
        (*this).ignore_unhandled_promises =
            ShellOptionsDisallowReassignment::<bool, true>::new(c"ignore-unhandled-promises".as_ptr(), false);
        (*this).enable_inspector =
            ShellOptionsDisallowReassignment::<bool, true>::new(c"enable-inspector".as_ptr(), false);
        (*this).num_isolates = 1;
        (*this).compile_options = ShellOptionsDisallowReassignment::<ScriptCompilerCompileOptions, true>::new(
            c"cache".as_ptr(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
        );
        (*this).code_cache_options = ShellOptionsDisallowReassignment::<CodeCacheOptions, true>::new(
            c"cache".as_ptr(),
            CodeCacheOptions::NoProduceCache,
        );
        (*this).streaming_compile =
            ShellOptionsDisallowReassignment::<bool, true>::new(c"streaming-compile".as_ptr(), false);
        (*this).isolate_sources = ShellOptionsDisallowReassignment::<*mut SourceGroup, false>::new(
            c"isolate-sources".as_ptr(),
            std::ptr::null_mut::<SourceGroup>(),
        );
        (*this).icu_data_file = ShellOptionsDisallowReassignment::<*const i8, false>::new(
            c"icu-data-file".as_ptr(),
            std::ptr::null::<i8>(),
        );
        (*this).icu_locale =
            ShellOptionsDisallowReassignment::<*const i8, false>::new(c"icu-locale".as_ptr(), std::ptr::null::<i8>());
        (*this).snapshot_blob = ShellOptionsDisallowReassignment::<*const i8, false>::new(
            c"snapshot_blob".as_ptr(),
            std::ptr::null::<i8>(),
        );
        (*this).trace_enabled = ShellOptionsDisallowReassignment::<bool, true>::new(c"trace-enabled".as_ptr(), false);
        (*this).trace_path =
            ShellOptionsDisallowReassignment::<*const i8, false>::new(c"trace-path".as_ptr(), std::ptr::null::<i8>());
        (*this).trace_config =
            ShellOptionsDisallowReassignment::<*const i8, false>::new(c"trace-config".as_ptr(), std::ptr::null::<i8>());
        (*this).lcov_file =
            ShellOptionsDisallowReassignment::<*const i8, false>::new(c"lcov".as_ptr(), std::ptr::null::<i8>());
        (*this).scope_linux_perf_to_mark_measure =
            ShellOptionsDisallowReassignment::<bool, true>::new(c"scope-linux-perf-to-mark-measure".as_ptr(), false);
        (*this).perf_ctl_fd = ShellOptionsDisallowReassignment::<i32, false>::new(c"perf-ctl-fd".as_ptr(), -1);
        (*this).perf_ack_fd = ShellOptionsDisallowReassignment::<i32, false>::new(c"perf-ack-fd".as_ptr(), -1);
        (*this).disable_in_process_stack_traces =
            ShellOptionsDisallowReassignment::<bool, true>::new(c"disable-in-process-stack-traces".as_ptr(), false);
        (*this).read_from_tcp_port =
            ShellOptionsDisallowReassignment::<i32, false>::new(c"read-from-tcp-port".as_ptr(), -1);
        (*this).enable_os_system =
            ShellOptionsDisallowReassignment::<bool, true>::new(c"enable-os-system".as_ptr(), false);
        (*this).apply_priority = ShellOptionsDisallowReassignment::<bool, true>::new(c"apply-priority".as_ptr(), true);
        (*this).thread_pool_size = ShellOptionsDisallowReassignment::<i32, false>::new(c"thread-pool-size".as_ptr(), 0);
        (*this).stress_delay_tasks =
            ShellOptionsDisallowReassignment::<bool, true>::new(c"stress-delay-tasks".as_ptr(), false);
        (*this).arguments = VectorStrAllocator::new();
        (*this).include_arguments = ShellOptionsDisallowReassignment::<bool, true>::new(c"arguments".as_ptr(), true);
        (*this).cpu_profiler = ShellOptionsDisallowReassignment::<bool, true>::new(c"cpu-profiler".as_ptr(), false);
        (*this).cpu_profiler_print =
            ShellOptionsDisallowReassignment::<bool, true>::new(c"cpu-profiler-print".as_ptr(), false);
        (*this).fuzzy_module_file_extensions =
            ShellOptionsDisallowReassignment::<bool, true>::new(c"fuzzy-module-file-extensions".as_ptr(), true);
        (*this).enable_system_instrumentation =
            ShellOptionsDisallowReassignment::<bool, true>::new(c"enable-system-instrumentation".as_ptr(), false);
        (*this).enable_etw_stack_walking =
            ShellOptionsDisallowReassignment::<bool, true>::new(c"enable-etw-stack-walking".as_ptr(), false);
        (*this).stress_deserialize =
            ShellOptionsDisallowReassignment::<bool, true>::new(c"stress-deserialize".as_ptr(), false);
        (*this).compile_only = ShellOptionsDisallowReassignment::<bool, true>::new(c"compile-only".as_ptr(), false);
        (*this).repeat_compile = ShellOptionsDisallowReassignment::<i32, false>::new(c"repeat-compile".as_ptr(), 1);
        (*this).wasm_trap_handler =
            ShellOptionsDisallowReassignment::<bool, true>::new(c"wasm-trap-handler".as_ptr(), true);
        (*this).expose_fast_api =
            ShellOptionsDisallowReassignment::<bool, true>::new(c"expose-fast-api".as_ptr(), false);
        (*this).max_serializer_memory =
            ShellOptionsDisallowReassignment::<usize, false>::new(c"max-serializer-memory".as_ptr(), (1 * MB) as usize);
        (*this).bundle = ShellOptionsDisallowReassignment::<bool, true>::new(c"bundle".as_ptr(), false);
        (*this).bundle_reprl = ShellOptionsDisallowReassignment::<bool, true>::new(c"bundle-reprl".as_ptr(), false);
    }
}

#[cfg(feature = "shell")]
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CodeCacheOptions {
    NoProduceCache,
    ProduceCache,
    ProduceCacheAfterExecute,
}

/// In analogy to Flag::check_flag_change() in src/flags/flag.cc, only allow
/// repeated flags for identical boolean values. We allow exceptions for flags
/// with enum-like arguments since their conflicts can also be specified
/// completely.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellOptionsDisallowReassignment<T, const ALLOW_IDENTICAL_ASSIGNMENT: bool> {
    pub name: *const i8,
    pub value: T,
    pub default_value: T,
    pub specified: bool,
}

impl<T: Copy, const ALLOW_IDENTICAL_ASSIGNMENT: bool> ShellOptionsDisallowReassignment<T, ALLOW_IDENTICAL_ASSIGNMENT> {
    #[inline]
    pub unsafe fn new(name: *const i8, value: T) -> Self {
        Self { name, value, default_value: value, specified: false }
    }

    #[inline]
    pub unsafe fn overwrite(this: *mut Self, value: T) { (*this).value = value; }

    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        (*this).value = (*this).default_value;
        (*this).specified = false;
    }
}

impl<T: Copy> ShellOptionsDisallowReassignment<T, false> {
    #[inline]
    pub unsafe fn get(this: *const Self) -> T { (*this).value }

    #[inline]
    pub unsafe fn assign(this: *mut Self, value: T) -> *mut Self {
        if *CHECK_D8_FLAG_CONTRADICTIONS.p() {
            if (*this).specified {
                report_flag_error(c"Repeated specification of d8 flag --%s".as_ptr(), (*this).name);
            }
        }
        (*this).value = value;
        (*this).specified = true;
        this
    }

    #[inline]
    pub unsafe fn was_specified(this: *const Self) -> bool { (*this).specified }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { (*this).name }
}

#[cfg(feature = "shell")]
impl ShellOptions {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        let p = ShellOptionsDisallowReassignment::<*mut SourceGroup, false>::to_source_group_ptr(
            &raw const (*this).isolate_sources,
        );
        if !p.is_null() {
            rt::destroy_array(p, rt::array_count(p));
            rt::operator_delete(rt::array_room(p));
        }
        VectorStrAllocator::destroy(&raw mut (*this).arguments);
        ShellOptionsDisallowReassignmentString::destroy(&raw mut (*this).cwd);
    }
}

#[cfg(feature = "shell")]
impl rt::Destroy for ShellOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShellOptions) { ShellOptions::destroy(this) }
}

pub type ShellOptionsDisallowReassignmentString = ShellOptionsDisallowReassignment<basic_string<i8>, false>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell {
    pub _empty: u8,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReportExceptions {
    ReportExceptions = 1,
    NoReportExceptions = 0,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShellCodeType {
    FileName,
    String,
    Function,
    Invalid,
    None,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellSource {
    pub type_: ShellSourceType,
    pub string: Local<String>,
    pub filename: *const i8,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShellSourceType {
    String,
    File,
}

impl ShellSource {
    #[inline]
    pub unsafe fn from_string(string: Local<String>) -> Self {
        Self::new(ShellSourceType::String, string, std::ptr::null::<i8>())
    }

    #[inline]
    pub unsafe fn from_file(filename: *const i8) -> Self {
        Self::new(ShellSourceType::File, Local::<String>::new(), filename)
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> ShellSourceType { (*this).type_ }

    #[inline]
    pub unsafe fn string(this: *const Self) -> Local<String> { (*this).string }

    #[inline]
    pub unsafe fn filename(this: *const Self) -> *const i8 { (*this).filename }

    #[inline]
    pub unsafe fn new(type_: ShellSourceType, string: Local<String>, filename: *const i8) -> Self {
        Self { type_, string, filename }
    }
}

impl Shell {
    #[cfg(feature = "shell")]
    pub unsafe fn do_host_import_module_dynamically_plain(p0: usize) {
        Self::do_host_import_module_dynamically(rt::same_bytes(p0))
    }

    #[inline]
    pub unsafe fn set_script_executed() {
        AtomicBaseBool::store(SCRIPT_EXECUTED.p() as *mut AtomicBaseBool, true, MEMORY_ORDER_SEQ_CST);
    }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn use_interactive_shell() -> bool {
        ((*SHELL_OPTIONS.p()).interactive_shell.to_bool()
            || !AtomicBaseBool::load(SCRIPT_EXECUTED.p() as *const AtomicBaseBool, MEMORY_ORDER_SEQ_CST))
            && !(*SHELL_OPTIONS.p()).test_shell
    }

    #[inline]
    pub unsafe fn update_script_size(size: i32) {
        if size > 0 {
            AtomicBaseBool::store(VALID_FUZZ_SCRIPT.p() as *mut AtomicBaseBool, true, MEMORY_ORDER_SEQ_CST);
        }
    }

    #[inline]
    pub unsafe fn is_valid_fuzz_script() -> bool {
        AtomicBaseBool::load(VALID_FUZZ_SCRIPT.p() as *const AtomicBaseBool, MEMORY_ORDER_SEQ_CST)
    }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn deserialization_run_count() -> i32 {
        if (*SHELL_OPTIONS.p()).stress_deserialize.to_bool() { 1000 } else { 1 }
    }

    pub unsafe fn json_module_evaluation_steps_plain(p0: usize, p1: usize) -> MaybeLocal<Promise> {
        Self::json_module_evaluation_steps(rt::same_bytes(p0), rt::same_bytes(p1))
    }

    pub unsafe fn text_module_evaluation_steps_plain(p0: usize, p1: usize) -> MaybeLocal<Promise> {
        Self::text_module_evaluation_steps(rt::same_bytes(p0), rt::same_bytes(p1))
    }

    pub unsafe fn bytes_module_evaluation_steps_plain(p0: usize, p1: usize) -> MaybeLocal<Promise> {
        Self::bytes_module_evaluation_steps(rt::same_bytes(p0), rt::same_bytes(p1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzerMonitor {
    pub _empty: u8,
}

// gn check complains when not using the v8_fuzzilli or v8_redline arg since the
// public dep. is added conditionally

/// Set on worker threads to the current Worker instance.
#[cfg(feature = "shell")]
rt::thread_local! { pub static CURRENT_WORKER: *mut Worker; }

pub const INSPECTOR_CLIENT_TAG: u16 = 1;

/// Modules declared by all bundles executed in the current run. Worker threads
/// read this map when importing modules, so accesses need to hold
/// bundle_module_files_mutex.
pub static BUNDLE_MODULE_FILES_MUTEX: rt::Global<LazyInstanceImplMutex> = rt::Global::zeroed();

#[cfg(feature = "shell")]
pub static BUNDLE_MODULE_FILES: rt::Global<UnorderedMapStringBasicStringString> = rt::Global::zeroed();

#[cfg(feature = "shell")]
pub unsafe fn start_bundle_module_files() {
    *BUNDLE_MODULE_FILES.p() = UnorderedMapStringBasicStringString::new();
    rt::at_exit!(BUNDLE_MODULE_FILES.p());
}

/// Used for naming anonymous bundle entrypoints. Only accessed on the main
/// thread.
pub static BUNDLE_ANON_MODULE_COUNTER: rt::Global<i32> = rt::Global::new(0);

pub static FUZZILLI_REPRL: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn get_default_isolate_create_params(ret: *mut CreateParams) {
    CreateParams::construct(ret);
    let _create_params = rt::guard(ret);
    ResourceConstraints::configure_defaults(
        &raw mut (*ret).constraints,
        SysInfo::amount_of_physical_memory() as usize,
        SysInfo::amount_of_virtual_memory() as usize,
    );
    (*ret).array_buffer_allocator = *ARRAY_BUFFER_ALLOCATOR.p();
    core::mem::forget(_create_params);
}

/// ArrayBuffer allocator that never allocates over 10MB.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockArrayBufferAllocator {
    pub base: ArrayBufferAllocator,
    pub allocator: *mut ArrayBufferAllocator,
}

impl MockArrayBufferAllocator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBufferAllocator::destroy(this as *mut ArrayBufferAllocator); }

    #[inline]
    pub unsafe fn new(allocator: *mut ArrayBufferAllocator) -> Self {
        let mut this = Self { base: ArrayBufferAllocator::new(), allocator };
        this.base.vptr = &raw const MOCK_ARRAY_BUFFER_ALLOCATOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut rt::c_void {
        ((**((*this).allocator as *const *const ArrayBufferAllocatorVtable)).allocate)(
            (*this).allocator,
            Self::adjust(this, length),
        )
    }

    #[inline]
    pub unsafe fn allocate_uninitialized(this: *mut Self, length: usize) -> *mut rt::c_void {
        ((**((*this).allocator as *const *const ArrayBufferAllocatorVtable)).allocate_uninitialized)(
            (*this).allocator,
            Self::adjust(this, length),
        )
    }

    #[inline]
    pub unsafe fn free(this: *mut Self, data: *mut rt::c_void, length: usize) {
        ((**((*this).allocator as *const *const ArrayBufferAllocatorVtable)).free)(
            (*this).allocator,
            data,
            Self::adjust(this, length),
        );
    }

    #[inline]
    pub unsafe fn get_page_allocator(this: *mut Self) -> *mut PageAllocator {
        ((**((*this).allocator as *const *const ArrayBufferAllocatorVtable)).get_page_allocator)((*this).allocator)
    }

    #[inline]
    pub unsafe fn adjust(this: *mut Self, length: usize) -> usize {
        let allocation_limit = (10 * MB) as usize;
        if length > allocation_limit { allocate_page_size() } else { length }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockArrayBufferAllocatorVtable {
    pub destroy: unsafe fn(*mut MockArrayBufferAllocator),
    pub delete: unsafe fn(*mut MockArrayBufferAllocator),
    pub allocate: unsafe fn(*mut MockArrayBufferAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized: unsafe fn(*mut MockArrayBufferAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe fn(*mut MockArrayBufferAllocator, *mut rt::c_void, usize),
    pub max_allocation_size: unsafe fn(*const MockArrayBufferAllocator) -> usize,
    pub get_page_allocator: unsafe fn(*mut MockArrayBufferAllocator) -> *mut PageAllocator,
}

pub static MOCK_ARRAY_BUFFER_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<MockArrayBufferAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockArrayBufferAllocatorVtable {
            destroy: MockArrayBufferAllocator::destroy,
            delete: |p0| unsafe {
                MockArrayBufferAllocator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            allocate: MockArrayBufferAllocator::allocate,
            allocate_uninitialized: MockArrayBufferAllocator::allocate_uninitialized,
            free: MockArrayBufferAllocator::free,
            max_allocation_size: |p0| unsafe {
                ArrayBufferAllocator::max_allocation_size(p0 as *const ArrayBufferAllocator)
            },
            get_page_allocator: MockArrayBufferAllocator::get_page_allocator,
        },
    },));

/// ArrayBuffer allocator that can be equipped with a limit to simulate system
/// OOM.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockArrayBufferAllocatorWithLimit {
    pub base: MockArrayBufferAllocator,
    pub limit: usize,
    pub space_left: AtomicUsize,
}

impl MockArrayBufferAllocatorWithLimit {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MockArrayBufferAllocator::destroy(this as *mut MockArrayBufferAllocator); }

    #[inline]
    pub unsafe fn new(allocator: *mut ArrayBufferAllocator, allocation_limit: usize) -> Self {
        let mut this = Self {
            base: MockArrayBufferAllocator::new(allocator),
            limit: allocation_limit,
            space_left: AtomicUsize::from_d(allocation_limit),
        };
        this.base.base.vptr = &raw const MOCK_ARRAY_BUFFER_ALLOCATOR_WITH_LIMIT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut rt::c_void {
        if length > AtomicBaseUsize::to_usize(&raw const (*this).space_left.base.base) {
            return std::ptr::null_mut::<rt::c_void>();
        }
        AtomicBaseTrue::<usize>::sub_assign(&raw mut (*this).space_left.base, length);
        MockArrayBufferAllocator::allocate(this as *mut MockArrayBufferAllocator, length)
    }

    #[inline]
    pub unsafe fn allocate_uninitialized(this: *mut Self, length: usize) -> *mut rt::c_void {
        if length > AtomicBaseUsize::to_usize(&raw const (*this).space_left.base.base) {
            return std::ptr::null_mut::<rt::c_void>();
        }
        AtomicBaseTrue::<usize>::sub_assign(&raw mut (*this).space_left.base, length);
        MockArrayBufferAllocator::allocate_uninitialized(this as *mut MockArrayBufferAllocator, length)
    }

    #[inline]
    pub unsafe fn free(this: *mut Self, data: *mut rt::c_void, length: usize) {
        AtomicBaseTrue::<usize>::add_assign(&raw mut (*this).space_left.base, length);
        MockArrayBufferAllocator::free(this as *mut MockArrayBufferAllocator, data, length);
    }

    #[inline]
    pub unsafe fn max_allocation_size(this: *const Self) -> usize { (*this).limit }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockArrayBufferAllocatorWithLimitVtable {
    pub destroy: unsafe fn(*mut MockArrayBufferAllocatorWithLimit),
    pub delete: unsafe fn(*mut MockArrayBufferAllocatorWithLimit),
    pub allocate: unsafe fn(*mut MockArrayBufferAllocatorWithLimit, usize) -> *mut rt::c_void,
    pub allocate_uninitialized: unsafe fn(*mut MockArrayBufferAllocatorWithLimit, usize) -> *mut rt::c_void,
    pub free: unsafe fn(*mut MockArrayBufferAllocatorWithLimit, *mut rt::c_void, usize),
    pub max_allocation_size: unsafe fn(*const MockArrayBufferAllocatorWithLimit) -> usize,
    pub get_page_allocator: unsafe fn(*mut MockArrayBufferAllocatorWithLimit) -> *mut PageAllocator,
}

pub static MOCK_ARRAY_BUFFER_ALLOCATOR_WITH_LIMIT_VTABLE: rt::Const<(
    rt::VTable<MockArrayBufferAllocatorWithLimitVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MockArrayBufferAllocatorWithLimitVtable {
        destroy: MockArrayBufferAllocatorWithLimit::destroy,
        delete: |p0| unsafe {
            MockArrayBufferAllocatorWithLimit::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        allocate: MockArrayBufferAllocatorWithLimit::allocate,
        allocate_uninitialized: MockArrayBufferAllocatorWithLimit::allocate_uninitialized,
        free: MockArrayBufferAllocatorWithLimit::free,
        max_allocation_size: MockArrayBufferAllocatorWithLimit::max_allocation_size,
        get_page_allocator: |p0| unsafe {
            MockArrayBufferAllocator::get_page_allocator(p0 as *mut MockArrayBufferAllocator)
        },
    },
},));

/// This is a mock allocator variant that provides a huge virtual allocation
/// backed by a small real allocation that is repeatedly mapped. If you create an
/// array on memory allocated by this allocator, you will observe that elements
/// will alias each other as if their indices were modulo-divided by the real
/// allocation length.
/// The purpose is to allow stability-testing of huge (typed) arrays without
/// actually consuming huge amounts of physical memory.
/// This is currently only available on Linux because it relies on {mremap}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiMappedAllocator {
    pub base: ArrayBufferAllocator,
    pub allocator: *mut ArrayBufferAllocator,
    pub regions: UnorderedMapVoidPtrVoid,
    pub regions_mutex: Mutex,
}

impl MultiMappedAllocator {
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MULTI_MAPPED_ALLOCATOR_VTABLE.0.0.slots as *const rt::Table;
        Mutex::destroy(&raw mut (*this).regions_mutex);
        UnorderedMapVoidPtrVoid::destroy(&raw mut (*this).regions);
        ArrayBufferAllocator::destroy(this as *mut ArrayBufferAllocator);
    }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn construct(this: *mut Self, allocator: *mut ArrayBufferAllocator) {
        *(this as *mut ArrayBufferAllocator) = ArrayBufferAllocator::new();
        (*this).base.vptr = &raw const MULTI_MAPPED_ALLOCATOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).allocator = allocator;
        (*this).regions = UnorderedMapVoidPtrVoid::new();
        Mutex::construct(&raw mut (*this).regions_mutex);
    }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut rt::c_void {
        if length < Self::CHUNK_SIZE {
            return ((**((*this).allocator as *const *const ArrayBufferAllocatorVtable)).allocate)(
                (*this).allocator,
                length,
            );
        }
        // We use mmap, which initializes pages to zero anyway.
        Self::allocate_uninitialized(this, length)
    }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn allocate_uninitialized(this: *mut Self, length: usize) -> *mut rt::c_void {
        if length < Self::CHUNK_SIZE {
            return ((**((*this).allocator as *const *const ArrayBufferAllocatorVtable)).allocate_uninitialized)(
                (*this).allocator,
                length,
            );
        }
        let rounded_length = round_up_usize(length, Self::CHUNK_SIZE as isize);
        let prot: i32 = 1 | 2;
        // We have to specify MAP_SHARED to make {mremap} below do what we want.
        let flags: i32 = 1 | 0x20;
        let real_alloc = mmap(std::ptr::null_mut::<rt::c_void>(), Self::CHUNK_SIZE, prot, flags, -1, 0);
        if real_alloc as usize as isize == -1 {
            // If we ran into some limit (physical or virtual memory, or number
            // of mappings, etc), return {nullptr}, which callers can handle.
            if *__errno_location() == 12 {
                return std::ptr::null_mut::<rt::c_void>();
            }
            // Other errors may be bugs which we want to learn about.
            fatal!(
                c"mmap (real) failed with error %d: %s".as_ptr(),
                *__errno_location(),
                strerror(*__errno_location())
            );
        }
        // The backing memory must be allocated inside the sandbox as it will be
        // used for array buffer contents.
        // Here we go into somewhat less-well-defined territory by using the
        // sandbox's virtual address space to essentially just reserve a number of
        // OS pages inside the sandbox, but then using mremap to replace these
        // pages directly afterwards. In practice, this works fine however.
        let vas = Sandbox::address_space(Sandbox::current());
        let in_sandbox_page_reservation: usize = ((**(vas as *const *const VirtualAddressSpaceVtable)).allocate_pages)(
            vas,
            VirtualAddressSpace::NO_HINT,
            rounded_length,
            VirtualAddressSpace::allocation_granularity(vas),
            PagePermissions::NoAccess as i32,
        );
        let virtual_alloc: *mut rt::c_void = if in_sandbox_page_reservation != 0 {
            in_sandbox_page_reservation as *mut rt::c_void
        } else {
            usize::MAX as *mut rt::c_void
        };
        if virtual_alloc as usize as isize == -1 {
            if *__errno_location() == 12 {
                // Undo earlier, successful mappings.
                munmap(real_alloc, Self::CHUNK_SIZE);
                return std::ptr::null_mut::<rt::c_void>();
            }
            fatal!(
                c"mmap (virtual) failed with error %d: %s".as_ptr(),
                *__errno_location(),
                strerror(*__errno_location())
            );
        }
        let virtual_base = virtual_alloc as usize;
        let virtual_end = virtual_base.wrapping_add(rounded_length);
        let mut to_map = virtual_base;
        while to_map < virtual_end {
            // Specifying 0 as the "old size" causes the existing map entry to not
            // get deleted, which is important so that we can remap it again in the
            // next iteration of this loop.
            let result = mremap(real_alloc, 0, Self::CHUNK_SIZE, 1 | 2, to_map as *mut rt::c_void);
            if result as usize as isize == -1 {
                if *__errno_location() == 12 {
                    // Undo earlier, successful mappings.
                    munmap(real_alloc, Self::CHUNK_SIZE);
                    ((**(vas as *const *const VirtualAddressSpaceVtable)).free_pages)(
                        vas,
                        in_sandbox_page_reservation,
                        rounded_length,
                    );
                    return std::ptr::null_mut::<rt::c_void>();
                }
                fatal!(c"mremap failed with error %d: %s".as_ptr(), *__errno_location(), strerror(*__errno_location()));
            }
            to_map = to_map.wrapping_add(Self::CHUNK_SIZE);
        }
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).regions_mutex));
        *UnorderedMapVoidPtrVoid::index_ptr_3(&raw mut (*this).regions, &raw const virtual_alloc) = real_alloc;
        virtual_alloc
    }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn free(this: *mut Self, data: *mut rt::c_void, length: usize) {
        if length < Self::CHUNK_SIZE {
            ((**((*this).allocator as *const *const ArrayBufferAllocatorVtable)).free)((*this).allocator, data, length);
            return;
        }
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).regions_mutex));
        let real_alloc = *UnorderedMapVoidPtrVoid::index_ptr_3(&raw mut (*this).regions, &raw const data);
        munmap(real_alloc, Self::CHUNK_SIZE);
        let rounded_length = round_up_usize(length, Self::CHUNK_SIZE as isize);
        let vas = Sandbox::address_space(Sandbox::current());
        ((**(vas as *const *const VirtualAddressSpaceVtable)).free_pages)(vas, data as usize, rounded_length);
        UnorderedMapVoidPtrVoid::erase_k(&raw mut (*this).regions, &raw const data);
    }

    #[inline]
    pub unsafe fn get_page_allocator(this: *mut Self) -> *mut PageAllocator {
        ((**((*this).allocator as *const *const ArrayBufferAllocatorVtable)).get_page_allocator)((*this).allocator)
    }

    /// Aiming for a "Huge Page" (2M on Linux x64) to go easy on the TLB.
    pub const CHUNK_SIZE: usize = 2 * 1024 * 1024;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiMappedAllocatorVtable {
    pub destroy: unsafe fn(*mut MultiMappedAllocator),
    pub delete: unsafe fn(*mut MultiMappedAllocator),
    pub allocate: unsafe fn(*mut MultiMappedAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized: unsafe fn(*mut MultiMappedAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe fn(*mut MultiMappedAllocator, *mut rt::c_void, usize),
    pub max_allocation_size: unsafe fn(*const MultiMappedAllocator) -> usize,
    pub get_page_allocator: unsafe fn(*mut MultiMappedAllocator) -> *mut PageAllocator,
}

#[cfg(feature = "shell")]
impl rt::Destroy for MultiMappedAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiMappedAllocator) { MultiMappedAllocator::destroy(this) }
}

#[cfg(feature = "shell")]
pub static MULTI_MAPPED_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<MultiMappedAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MultiMappedAllocatorVtable {
            destroy: MultiMappedAllocator::destroy,
            delete: |p0| unsafe {
                MultiMappedAllocator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            allocate: MultiMappedAllocator::allocate,
            allocate_uninitialized: MultiMappedAllocator::allocate_uninitialized,
            free: MultiMappedAllocator::free,
            max_allocation_size: |p0| unsafe {
                ArrayBufferAllocator::max_allocation_size(p0 as *const ArrayBufferAllocator)
            },
            get_page_allocator: MultiMappedAllocator::get_page_allocator,
        },
    },));

pub static G_DEFAULT_PLATFORM: rt::Global<*mut Platform> = rt::Global::zeroed();

pub static G_PLATFORM: rt::Global<UniquePtrPlatform> = rt::Global::zeroed();

pub unsafe fn start_g_platform() {
    rt::at_exit!(G_PLATFORM.p());
}

pub unsafe fn try_get_value(
    isolate: *mut Isolate,
    context: Local<Context>,
    object: Local<Object>,
    property: *const i8,
) -> MaybeLocal<Value> {
    let mut v8_str = String::new_from_utf8(isolate, property, NewStringType::Normal, -1);
    if v8_str.is_empty() {
        return MaybeLocal::new();
    }
    Object::get(
        Local::<Object>::arrow(&raw const object),
        context,
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&raw mut v8_str)),
    )
}

#[cfg(feature = "shell")]
pub unsafe fn get_worker_from_internal_field(isolate: *mut Isolate, object: Local<Object>) -> CppGCManagedPtr<Worker> {
    if Object::internal_field_count(Local::<Object>::arrow(&raw const object)) != 1 {
        throw_error::<21, 21>(isolate, rt::literal(b"this is not a Worker\0"));
        return CppGCManagedPtr::new();
    }
    let handle = Utils::open_direct_handle_data(Local::<Data>::deref(&Object::get_internal_field(
        Local::<Object>::arrow(&raw const object),
        0,
    )));
    if is_smi_object(handle.deref_object()) {
        throw_error::<53, 53>(isolate, rt::literal(b"Worker is defunct because main thread is terminating\0"));
        return CppGCManagedPtr::new();
    }
    let managed = cast::<
        DirectHandle<objects::Object>,
        DirectHandle<CppGCManaged<Worker>>,
        CppGCManaged<Worker>,
        objects::Object,
    >(handle);
    CppGCManaged::<Worker>::ptr::<{ TypeIdForManaged::<Worker>::VALUE as u32 }>(managed.arrow().arrow().arrow())
}

pub unsafe fn get_thread_options(name: *const i8) -> ThreadOptions {
    // On some systems (OSX 10.6) the stack size default is 0.5Mb or less
    // which is not enough to parse the big literal expressions used in tests.
    // The stack size should be at least StackGuard::kLimitSize + some
    // OS-specific padding for thread startup code.  2Mbytes seems to be enough.
    ThreadOptions::with_name(name, 2 * MB)
}

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PAInSandboxAllocator {
    pub base: Allocator,
    pub partition: PartitionAllocator,
}

#[cfg(feature = "shell")]
impl PAInSandboxAllocator {
    #[inline]
    pub unsafe fn construct(this: *mut Self, sandbox: *mut Sandbox) {
        *(this as *mut Allocator) = Allocator::new();
        (*this).base.vptr = &raw const PA_IN_SANDBOX_ALLOCATOR_VTABLE.0.0.slots as *const rt::Table;
        construct_15(&raw mut (*this).partition);
        let max_pool_size: usize = 17179869184;
        let min_pool_size: usize = 1073741824;
        let mut pool_size = max_pool_size;
        // Try to reserve the maximum size of the pool at first, then keep halving
        // the size on failure until it succeeds.
        let mut pool_base: usize = 0;
        while pool_base == 0 && pool_size >= min_pool_size {
            let object = Sandbox::address_space(sandbox);
            pool_base = ((**(object as *const *const VirtualAddressSpaceVtable)).allocate_pages)(
                object,
                VirtualAddressSpace::NO_HINT,
                pool_size,
                pool_size,
                PagePermissions::NoAccess as i32,
            );
            if pool_base == 0 {
                pool_size /= 2;
            }
        }
        // The V8 sandbox is guaranteed to be large enough to host the pool.
        check_4!(pool_base, c"pool_base");
        // Call PartitionAddressSpace::Init() first just to make sure metadata
        // region start is initialized and the configurable pool allocations do have
        // out-of-line metadata.
        init();
        init_configurable_pool(
            pool_base,
            pool_size,
            optional::<i32>::value_or_mut_i32(
                &mut {
                    let object = Sandbox::address_space(sandbox);
                    ((**(object as *const *const VirtualAddressSpaceVtable)).active_memory_protection_key)(object)
                },
                INVALID_PKEY_STATIC.p(),
            ),
        );
        rt::local!(opts = PartitionOptions::construct());
        (*opts).backup_ref_ptr = PartitionOptions::DISABLED;
        (*opts).use_configurable_pool = PartitionOptions::ALLOWED;
        (*opts).allow_giga_allocations = PartitionOptions::ALLOWED;
        {
            rt::local!(t = PartitionOptions::construct_copy(opts));
            init_with_partition_options(&raw mut (*this).partition, t);
        }
        // Also adjust the limits for dirty bytes and slot span ring size in the
        // ArrayBuffer partition root assuming we are running foregrounded.
        let foreground_max_empty_slot_spans_dirty_bytes_shift: i32 = 2;
        adjust_slot_span_ring(
            PartitionAllocator::root(&raw mut (*this).partition),
            MAX_EMPTY_SLOT_SPAN_RING_SIZE as i16,
            foreground_max_empty_slot_spans_dirty_bytes_shift,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        destroy_48(&raw mut (*this).partition);
        Allocator::destroy(this as *mut Allocator);
    }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, size: usize) -> *mut rt::c_void { Self::allocate_internal_3(this, size) }

    #[inline]
    pub unsafe fn allocate_uninitialized(this: *mut Self, size: usize) -> *mut rt::c_void {
        Self::allocate_internal_return_null(this, size)
    }

    #[inline]
    pub unsafe fn allocate_uninitialized_or_crash(this: *mut Self, size: usize) -> *mut rt::c_void {
        let result = Self::allocate_uninitialized(this, size);
        if result.is_null() {
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<isolate::Isolate>(),
                c"PAInSandboxAllocator::AllocateUninitializedOrCrash()".as_ptr(),
                NO_OOM_DETAILS.p(),
            );
        }
        result
    }

    #[inline]
    pub unsafe fn free(this: *mut Self, ptr: *mut rt::c_void) {
        PartitionRoot::free(PartitionAllocator::root(&raw mut (*this).partition), ptr);
    }
}

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PAInSandboxAllocatorVtable {
    pub destroy: unsafe fn(*mut PAInSandboxAllocator),
    pub delete: unsafe fn(*mut PAInSandboxAllocator),
    pub allocate: unsafe fn(*mut PAInSandboxAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized: unsafe fn(*mut PAInSandboxAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized_or_crash: unsafe fn(*mut PAInSandboxAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe fn(*mut PAInSandboxAllocator, *mut rt::c_void),
}

#[cfg(feature = "shell")]
pub static PA_IN_SANDBOX_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<PAInSandboxAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PAInSandboxAllocatorVtable {
            destroy: PAInSandboxAllocator::destroy,
            delete: |p0| unsafe {
                PAInSandboxAllocator::destroy(p0);
                rt::operator_delete_aligned(p0 as *mut rt::c_void);
            },
            allocate: PAInSandboxAllocator::allocate,
            allocate_uninitialized: PAInSandboxAllocator::allocate_uninitialized,
            allocate_uninitialized_or_crash: PAInSandboxAllocator::allocate_uninitialized_or_crash,
            free: PAInSandboxAllocator::free,
        },
    },));

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self, sandbox: *mut Sandbox);
}

#[cfg(feature = "shell")]
impl Construct for PAInSandboxAllocator {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, sandbox: *mut Sandbox) { PAInSandboxAllocator::construct(this, sandbox) }
}

#[cfg(feature = "shell")]
impl Destroy<(), (), (), 0, 0, 0> for PAInSandboxAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { PAInSandboxAllocator::destroy(this) }
}

pub static INCLUDED_CATEGORIES_PARAM: rt::Const<[i8; 20]> = rt::Const::new(rt::chars(b"included_categories"));

pub static TRACE_CONFIG_PARAM: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"trace_config"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceConfigParser {
    pub _empty: u8,
}

impl TraceConfigParser {
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn fill_trace_config(isolate: *mut Isolate, trace_config: *mut TraceConfig, json_str: Vector<i8>) {
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(try_catch = TryCatch::construct(isolate));
        Self::fill_trace_config_impl(isolate, context, trace_config, json_str);
        if TryCatch::has_caught(try_catch) {
            rt::printf(c"Failed to parse trace config.\n\n".as_ptr(), rt::va!());
            Shell::report_exception(isolate, try_catch);
            OS::exit_process(1);
        }
    }

    #[inline]
    pub unsafe fn fill_trace_config_impl(
        isolate: *mut Isolate,
        context: Local<Context>,
        trace_config: *mut TraceConfig,
        json_str: Vector<i8>,
    ) {
        if json_str.size() > String::MAX_LENGTH as usize {
            Isolate::throw_error::<25, 25>(isolate, rt::literal(b"Trace config is too big.\0"));
            return;
        }
        let length = checked_cast_i32_usize(json_str.size());
        let source = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            json_str.data(),
            NewStringType::Normal,
            length,
        ));
        let mut result = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &JSON::parse(
                context,
                source,
                optional_2::<ScriptOrigin, OptionalMoveBaseScriptOrigin>::from_nullopt_t(NULLOPT),
            ),
            &raw mut result,
        ) {
            return;
        }
        check!(Value::is_object(Local::<Value>::arrow(&raw const result)), c"result->IsObject()");
        let mut trace_config_object = result.as_();
        // Try reading 'trace_config' property from a full chrome trace config.
        // https://chromium.googlesource.com/chromium/src/+/master/docs/memory-infra/memory_infra_startup_tracing.md#the-advanced-way
        let mut maybe_trace_config_object = Local::<Value>::new();
        if MaybeLocal::<Value>::to_local(
            &try_get_value(isolate, context, trace_config_object, TRACE_CONFIG_PARAM.p() as *const i8),
            &raw mut maybe_trace_config_object,
        ) && Value::is_object(Local::<Value>::arrow(&raw const maybe_trace_config_object))
        {
            trace_config_object = maybe_trace_config_object.as_();
        }
        Self::update_included_categories_list(isolate, context, trace_config_object, trace_config);
    }

    #[inline]
    pub unsafe fn update_included_categories_list(
        isolate: *mut Isolate,
        context: Local<Context>,
        object: Local<Object>,
        trace_config: *mut TraceConfig,
    ) -> i32 {
        let mut value = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &try_get_value(isolate, context, object, INCLUDED_CATEGORIES_PARAM.p() as *const i8),
            &raw mut value,
        ) {
            return 0;
        }
        if Value::is_array(Local::<Value>::arrow(&raw const value)) {
            let v8_array = value.as_array();
            let mut i: i32 = 0;
            let length = Array::length(Local::<Array>::arrow(&raw const v8_array)) as i32;
            while i < length {
                {
                    let mut v = Local::<Value>::new();
                    if !MaybeLocal::<Value>::to_local(
                        &Object::get_u32(Local::<Array>::arrow(&raw const v8_array) as *mut Object, context, i as u32),
                        &raw mut v,
                    ) {
                        return 0;
                    }
                    let mut str_val = Local::<String>::new();
                    if !MaybeLocal::<String>::to_local(
                        &Value::to_string(Local::<Value>::arrow(&raw const v), context),
                        &raw mut str_val,
                    ) {
                        return 0;
                    }
                    rt::object!(str_ = Utf8Value::construct(isolate, Local::<Value>::from_local(str_val)));
                    TraceConfig::add_included_category(trace_config, Utf8Value::deref(str_));
                }
                i += 1;
            }
            return Array::length(Local::<Array>::arrow(&raw const v8_array)) as i32;
        }
        0
    }
}

#[cfg(feature = "shell")]
pub unsafe fn create_trace_config_from_json(isolate: *mut Isolate, json_str: Vector<i8>) -> *mut TraceConfig {
    let trace_config = rt::new_at(rt::operator_new(size_of::<TraceConfig>()) as *mut TraceConfig, TraceConfig::new());
    TraceConfigParser::fill_trace_config(isolate, trace_config, json_str);
    trace_config
}

/// static variables:
#[cfg(feature = "shell")]
pub static COUNTER_MAP: rt::Global<*mut UnorderedMapCounter> = rt::Global::zeroed();

pub static COUNTER_MUTEX: rt::Global<Mutex> = rt::Global::zeroed();

pub unsafe fn start_counter_mutex() {
    Mutex::construct(COUNTER_MUTEX.p());
    rt::at_exit!(COUNTER_MUTEX.p());
}

pub static COUNTERS_FILE: rt::Global<*mut MemoryMappedFile> = rt::Global::new(std::ptr::null_mut::<MemoryMappedFile>());

pub static LOCAL_COUNTERS: rt::Global<CounterCollection> = rt::Global::zeroed();

pub unsafe fn start_local_counters() { CounterCollection::construct(LOCAL_COUNTERS.p()); }

pub static SHELL_COUNTERS: rt::Global<*mut CounterCollection> = rt::Global::new(LOCAL_COUNTERS.p());

#[cfg(feature = "shell")]
pub static CONTEXT_MUTEX: rt::Global<LazyInstanceImplMutex> = rt::Global::zeroed();

#[cfg(feature = "shell")]
pub unsafe fn start_context_mutex() { *CONTEXT_MUTEX.p() = LazyInstanceImplMutex::new(); }

pub static INITIAL_TICKS: rt::Late<TimeTicks> = rt::Late::zeroed();

pub unsafe fn start_initial_ticks() { *INITIAL_TICKS.start() = TimeTicks::now(); }

pub static STRINGIFY_FUNCTION: rt::Global<Global<Function>> = rt::Global::zeroed();

pub unsafe fn start_stringify_function() {
    rt::at_exit!(STRINGIFY_FUNCTION.p());
}

pub static PROFILER_END_CALLBACK_LOCK: rt::Global<Mutex> = rt::Global::zeroed();

pub unsafe fn start_profiler_end_callback_lock() {
    Mutex::construct(PROFILER_END_CALLBACK_LOCK.p());
    rt::at_exit!(PROFILER_END_CALLBACK_LOCK.p());
}

#[cfg(feature = "shell")]
pub static PROFILER_END_CALLBACK: rt::Global<MapFunction> = rt::Global::zeroed();

#[cfg(feature = "shell")]
pub unsafe fn start_profiler_end_callback() {
    MapFunction::construct(PROFILER_END_CALLBACK.p());
    rt::at_exit!(PROFILER_END_CALLBACK.p());
}

#[cfg(feature = "shell")]
pub static WORKERS_MUTEX: rt::Global<LazyInstanceImplMutex> = rt::Global::zeroed();

#[cfg(feature = "shell")]
pub unsafe fn start_workers_mutex() { *WORKERS_MUTEX.p() = LazyInstanceImplMutex::new(); }

pub static ALLOW_NEW_WORKERS: rt::Global<bool> = rt::Global::new(true);

#[cfg(feature = "shell")]
pub static RUNNING_WORKERS: rt::Global<UnorderedSetWorker> = rt::Global::zeroed();

#[cfg(feature = "shell")]
pub unsafe fn start_running_workers() {
    *RUNNING_WORKERS.p() = UnorderedSetWorker::new();
    rt::at_exit!(RUNNING_WORKERS.p());
}

pub static SCRIPT_EXECUTED: rt::Global<atomic<bool, AtomicBaseBool>> = rt::Global::zeroed();

pub static VALID_FUZZ_SCRIPT: rt::Global<atomic<bool, AtomicBaseBool>> = rt::Global::zeroed();

#[cfg(feature = "shell")]
pub static CACHED_CODE_MUTEX: rt::Global<LazyInstanceImplMutex> = rt::Global::zeroed();

#[cfg(feature = "shell")]
pub unsafe fn start_cached_code_mutex() { *CACHED_CODE_MUTEX.p() = LazyInstanceImplMutex::new(); }

#[cfg(feature = "shell")]
pub static CACHED_CODE_MAP: rt::Global<MapCachedData> = rt::Global::zeroed();

#[cfg(feature = "shell")]
pub unsafe fn start_cached_code_map() {
    MapCachedData::construct(CACHED_CODE_MAP.p());
    rt::at_exit!(CACHED_CODE_MAP.p());
}

pub static UNHANDLED_PROMISE_REJECTIONS: rt::Global<AtomicI32> = rt::Global::zeroed();

pub static FUZZILLI_REPRL_FAILED: rt::Global<bool> = rt::Global::new(false);

#[cfg(feature = "shell")]
pub static WASM_SERIALIZED_BYTES_MUTEX: rt::Global<LazyInstanceImplMutex> = rt::Global::zeroed();

#[cfg(feature = "shell")]
pub unsafe fn start_wasm_serialized_bytes_mutex() { *WASM_SERIALIZED_BYTES_MUTEX.p() = LazyInstanceImplMutex::new(); }

pub static WASM_SERIALIZED_BYTES_HASHES: rt::Global<UnorderedSetUsize> = rt::Global::zeroed();

pub unsafe fn start_wasm_serialized_bytes_hashes() {
    *WASM_SERIALIZED_BYTES_HASHES.p() = UnorderedSetUsize::new();
    rt::at_exit!(WASM_SERIALIZED_BYTES_HASHES.p());
}

pub static EVALUATION_CONTEXT: rt::Global<Global<Context>> = rt::Global::zeroed();

pub unsafe fn start_evaluation_context() {
    rt::at_exit!(EVALUATION_CONTEXT.p());
}

pub static ARRAY_BUFFER_ALLOCATOR: rt::Global<*mut ArrayBufferAllocator> = rt::Global::zeroed();

pub static CHECK_D8_FLAG_CONTRADICTIONS: rt::Global<bool> = rt::Global::new(true);

pub static EXIT_ON_FLAG_CONTRADICTIONS: rt::Global<bool> = rt::Global::new(false);

#[cfg(feature = "shell")]
pub static SHELL_OPTIONS: rt::Global<ShellOptions> = rt::Global::zeroed();

#[cfg(feature = "shell")]
pub unsafe fn start_shell_options() {
    ShellOptions::construct(SHELL_OPTIONS.p());
    rt::at_exit!(SHELL_OPTIONS.p());
}

pub static QUIT_ONCE: rt::Global<AtomicU8> = rt::Global::zeroed();

impl Shell {
    #[cfg(feature = "shell")]
    pub unsafe fn lookup_code_cache(
        isolate: *mut Isolate,
        source: Local<Value>,
        mut type_: ScriptType,
    ) -> *mut CachedData {
        rt::object!(
            lock_guard = ParkedMutexGuard::construct(
                isolate::Isolate::main_thread_local_isolate(isolate as *mut isolate::Isolate),
                LazyInstanceImplMutex::pointer::<8>(CACHED_CODE_MUTEX.p())
            )
        );
        check!(Value::is_string(Local::<Value>::arrow(&raw const source)), c"source->IsString()");
        rt::object!(source_str = Utf8Value::construct(isolate, source));
        rt::object!(
            key = PairStringBasicStringScriptType::construct_with_u1_script_type(
                Utf8Value::deref(source_str),
                &raw mut type_
            )
        );
        let entry = MapCachedData::find(CACHED_CODE_MAP.p(), key);
        if ne::<PairStringBasicStringScriptType, UniquePtrCachedData, TreeNodeCachedData>(
            entry,
            MapCachedData::end(CACHED_CODE_MAP.p()),
        ) && (*__map_iterator::<TreeIteratorCachedData>::arrow(&raw const entry)).second.to_bool()
        {
            let length = (*(*__map_iterator::<TreeIteratorCachedData>::arrow(&raw const entry)).second.arrow()).length;
            let cache = rt::operator_new(rt::array_size::<u8>(length as usize, 0)) as *mut u8;
            rt::memcpy(
                cache as *mut rt::c_void,
                (*(*__map_iterator::<TreeIteratorCachedData>::arrow(&raw const entry)).second.arrow()).data
                    as *const rt::c_void,
                length as usize,
            );
            let cached_data = rt::operator_new(size_of::<CachedData>()) as *mut CachedData;
            CachedData::construct(cached_data, cache, length, BufferPolicy::BufferOwned);
            return cached_data;
        }
        std::ptr::null_mut::<CachedData>()
    }

    #[cfg(feature = "shell")]
    pub unsafe fn store_in_code_cache(
        isolate: *mut Isolate,
        source: Local<Value>,
        cache_data: *const CachedData,
        mut type_: ScriptType,
    ) {
        rt::object!(
            lock_guard = ParkedMutexGuard::construct(
                isolate::Isolate::main_thread_local_isolate(isolate as *mut isolate::Isolate),
                LazyInstanceImplMutex::pointer::<8>(CACHED_CODE_MUTEX.p())
            )
        );
        check!(Value::is_string(Local::<Value>::arrow(&raw const source)), c"source->IsString()");
        if cache_data.is_null() {
            return;
        }
        rt::object!(source_str = Utf8Value::construct(isolate, source));
        let length = (*cache_data).length;
        let cache = rt::operator_new(rt::array_size::<u8>(length as usize, 0)) as *mut u8;
        rt::memcpy(cache as *mut rt::c_void, (*cache_data).data as *const rt::c_void, length as usize);
        rt::object!(
            key = PairStringBasicStringScriptType::construct_with_u1_script_type(
                Utf8Value::deref(source_str),
                &raw mut type_
            )
        );
        {
            rt::temp!(t, UniquePtrCachedData);
            let p = rt::operator_new(size_of::<CachedData>()) as *mut CachedData;
            CachedData::construct(p, cache, length, BufferPolicy::BufferOwned);
            *t.p() = UniquePtrCachedData::with_p(p);
            let a = t.live();
            UniquePtrCachedData::assign_move_unique_ptr_move(MapCachedData::index(CACHED_CODE_MAP.p(), key), a);
        }
    }
}

#[cfg(feature = "shell")]
pub unsafe fn create_string_from_external_data(
    isolate: *mut Isolate,
    mut source: basic_string_view<i8, CharTraitsI8>,
) -> MaybeLocal<String> {
    if source.starts_with_2(*UTF8_BOM.p()) {
        basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut source, 3);
    }
    let size = source.size() as i32;
    if (*V8_FLAGS.p()).use_external_strings.to_bool() && string::String::is_ascii(source.data(), size as u32) {
        let resource = rt::new_at(
            rt::operator_new(size_of::<OwningExternalStringResourceImplI8>())
                as *mut OwningExternalStringResourceImplI8,
            OwningExternalStringResourceImplI8::new(source),
        ) as *mut ExternalOneByteStringResource;
        return String::new_external_one_byte(isolate, resource);
    }
    String::new_from_utf8(isolate, source.data(), NewStringType::Normal, size)
}

pub static UTF8_BOM: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"\xef\xbb\xbf".as_ptr(),
        __size: 3,
        _of: std::marker::PhantomData,
    });

/// Dummy external source stream which returns the whole source in one go.
/// TODO(leszeks): Also test chunking the data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileSourceStream {
    pub base: ExternalSourceStream,
}

impl CompileSourceStream {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ExternalSourceStream::new() };
        this.base.base.vptr = &raw const COMPILE_SOURCE_STREAM_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExternalSourceStream::destroy(this as *mut ExternalSourceStream); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileSourceStreamVtable {
    pub destroy: unsafe fn(*mut CompileSourceStream),
    pub delete: unsafe fn(*mut CompileSourceStream),
    pub get_more_data: unsafe fn(*mut CompileSourceStream, *mut *const u8) -> usize,
    pub get_source_string: unsafe fn(*mut CompileSourceStream, *mut Isolate) -> MaybeLocal<String>,
}

pub static COMPILE_SOURCE_STREAM_VTABLE: rt::Const<(rt::VTable<CompileSourceStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompileSourceStreamVtable {
            destroy: CompileSourceStream::destroy,
            delete: |p0| unsafe {
                CompileSourceStream::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_more_data: |p0, p1| rt::pure_virtual(),
            get_source_string: |p0, p1| rt::pure_virtual(),
        },
    },));

/// Dummy external source stream which returns the whole source in one go.
/// TODO(leszeks): Also test chunking the data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummySourceStream {
    pub base: CompileSourceStream,
    pub source: Local<String>,
    pub source_length: u32,
    pub source_buffer: UniquePtrU16ArrayU16,
    pub done: bool,
}

impl DummySourceStream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const DUMMY_SOURCE_STREAM_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrU16ArrayU16::destroy(&raw mut (*this).source_buffer);
        CompileSourceStream::destroy(this as *mut CompileSourceStream);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, source: Local<String>) {
        *(this as *mut CompileSourceStream) = CompileSourceStream::new();
        *(this as *mut *const rt::Table) = &raw const DUMMY_SOURCE_STREAM_VTABLE.0.0.slots as *const rt::Table;
        (*this).source = source;
        (*this).source_buffer = UniquePtrU16ArrayU16::new();
        (*this).done = false;
        (*this).source_length = String::length(Local::<String>::arrow(&raw const source)) as u32;
        UniquePtrU16ArrayU16::assign_move(
            &raw mut (*this).source_buffer,
            &mut rt::scoped(make_unique_with_n::<u16>((*this).source_length as usize)).0,
        );
        String::write(
            Local::<String>::arrow(&raw const source),
            isolate,
            0,
            (*this).source_length,
            (*this).source_buffer.get(),
            WriteFlags::NONE as i32,
        );
    }

    #[inline]
    pub unsafe fn get_more_data(this: *mut Self, src: *mut *const u8) -> usize {
        if (*this).done {
            return 0;
        }
        *src = UniquePtrU16ArrayU16::release(&raw mut (*this).source_buffer) as *const u8;
        (*this).done = true;
        (*this).source_length.wrapping_mul(2) as usize
    }

    #[inline]
    pub unsafe fn get_source_string(this: *mut Self, isolate: *mut Isolate) -> MaybeLocal<String> {
        MaybeLocal::<String>::from_local((*this).source)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummySourceStreamVtable {
    pub destroy: unsafe fn(*mut DummySourceStream),
    pub delete: unsafe fn(*mut DummySourceStream),
    pub get_more_data: unsafe fn(*mut DummySourceStream, *mut *const u8) -> usize,
    pub get_source_string: unsafe fn(*mut DummySourceStream, *mut Isolate) -> MaybeLocal<String>,
}

pub static DUMMY_SOURCE_STREAM_VTABLE: rt::Const<(rt::VTable<DummySourceStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DummySourceStreamVtable {
            destroy: DummySourceStream::destroy,
            delete: |p0| unsafe {
                DummySourceStream::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_more_data: DummySourceStream::get_more_data,
            get_source_string: DummySourceStream::get_source_string,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileSourceStream {
    pub base: CompileSourceStream,
    pub file: *mut IOFILE,
    pub data: basic_string<i8>,
}

impl FileSourceStream {
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, filename: *const i8) {
        *(this as *mut CompileSourceStream) = CompileSourceStream::new();
        *(this as *mut *const rt::Table) = &raw const FILE_SOURCE_STREAM_VTABLE.0.0.slots as *const rt::Table;
        (*this).file = std::ptr::null_mut::<IOFILE>();
        <basic_string<i8>>::construct(&raw mut (*this).data);
        (*this).file = fopen(filename, c"rb".as_ptr());
        if (*this).file.is_null() {
            rt::object!(oss = basic_ostringstream::construct());
            print_string_view(
                print_str(oss as *mut basic_ostream, c"Error loading file for streaming: ".as_ptr()),
                truncate_for_error_str(filename),
            );
            throw_error_string_view(isolate, basic_ostringstream::view(oss));
        }
    }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const FILE_SOURCE_STREAM_VTABLE.0.0.slots as *const rt::Table;
        if !(*this).file.is_null() {
            fclose((*this).file);
        }
        <basic_string<i8>>::destroy(&raw mut (*this).data);
        CompileSourceStream::destroy(this as *mut CompileSourceStream);
    }

    #[inline]
    pub unsafe fn get_more_data(this: *mut Self, src: *mut *const u8) -> usize {
        if (*this).file.is_null() {
            return 0;
        }
        rt::scoped!(UniquePtrU8ArrayU8, buffer = make_unique_with_n::<u8>(Self::CHUNK_SIZE));
        let bytes_read = fread(buffer.get() as *mut rt::c_void, 1, Self::CHUNK_SIZE, (*this).file);
        if bytes_read == 0 {
            return 0;
        }
        if <basic_string<i8>>::size(&raw const (*this).data).wrapping_add(bytes_read) > String::MAX_LENGTH as usize {
            fatal!(c"Input file too large (> %d bytes)".as_ptr(), String::MAX_LENGTH);
        }
        <basic_string<i8>>::append_with_n(&raw mut (*this).data, buffer.get() as *const i8, bytes_read);
        *src = UniquePtrU8ArrayU8::release(&raw mut buffer);
        bytes_read
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self) -> bool { !(*this).file.is_null() }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn get_source_string(this: *mut Self, isolate: *mut Isolate) -> MaybeLocal<String> {
        create_string_from_external_data(isolate, <basic_string<i8>>::to_string_view(&raw const (*this).data))
    }

    pub const CHUNK_SIZE: usize = 4096;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileSourceStreamVtable {
    pub destroy: unsafe fn(*mut FileSourceStream),
    pub delete: unsafe fn(*mut FileSourceStream),
    pub get_more_data: unsafe fn(*mut FileSourceStream, *mut *const u8) -> usize,
    pub get_source_string: unsafe fn(*mut FileSourceStream, *mut Isolate) -> MaybeLocal<String>,
}

#[cfg(feature = "shell")]
pub static FILE_SOURCE_STREAM_VTABLE: rt::Const<(rt::VTable<FileSourceStreamVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FileSourceStreamVtable {
        destroy: FileSourceStream::destroy,
        delete: |p0| unsafe {
            FileSourceStream::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_more_data: FileSourceStream::get_more_data,
        get_source_string: FileSourceStream::get_source_string,
    },
},));

/// Run a ScriptStreamingTask in a separate thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamerThread {
    pub base: Thread,
    pub task: *mut ScriptStreamingTask,
}

impl StreamerThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn start_thread_for_task_and_join(task: *mut ScriptStreamingTask) {
        rt::object!(thread = Self::construct(task));
        check!(Thread::start(thread as *mut Thread), c"thread.Start()");
        Thread::join(thread as *mut Thread);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, task: *mut ScriptStreamingTask) {
        Thread::construct(this as *mut Thread, &ThreadOptions::new());
        (*this).base.vptr = &raw const STREAMER_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).task = task;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) { ScriptStreamingTask::run((*this).task); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamerThreadVtable {
    pub destroy: unsafe fn(*mut StreamerThread),
    pub delete: unsafe fn(*mut StreamerThread),
    pub run: unsafe fn(*mut StreamerThread),
    pub notify_started_and_dispatch: unsafe fn(*mut StreamerThread),
    pub dispatch: unsafe fn(*mut StreamerThread),
}

impl rt::Destroy for StreamerThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut StreamerThread) { StreamerThread::destroy(this) }
}

pub static STREAMER_THREAD_VTABLE: rt::Const<(rt::VTable<StreamerThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamerThreadVtable {
        destroy: StreamerThread::destroy,
        delete: |p0| unsafe {
            StreamerThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: StreamerThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

pub trait CompileStreamed<T>: Sized {
    unsafe fn compile_streamed(
        context: Local<Context>,
        v8_source: *mut StreamedSource,
        full_source_string: Local<String>,
        origin: *const ScriptOrigin,
    ) -> MaybeLocal<T>;
}

pub unsafe fn compile_streamed(
    context: Local<Context>,
    v8_source: *mut StreamedSource,
    full_source_string: Local<String>,
    origin: *const ScriptOrigin,
) -> MaybeLocal<Script> {
    ScriptCompiler::compile_streamed_source(context, v8_source, full_source_string, origin)
}

impl CompileStreamed<Script> for Local<Context> {
    #[inline(always)]
    unsafe fn compile_streamed(
        context: Self,
        v8_source: *mut StreamedSource,
        full_source_string: Local<String>,
        origin: *const ScriptOrigin,
    ) -> MaybeLocal<Script> {
        compile_streamed(context, v8_source, full_source_string, origin)
    }
}

pub unsafe fn compile_streamed_module(
    context: Local<Context>,
    v8_source: *mut StreamedSource,
    full_source_string: Local<String>,
    origin: *const ScriptOrigin,
) -> MaybeLocal<Module> {
    ScriptCompiler::compile_module_context(context, v8_source, full_source_string, origin)
}

impl CompileStreamed<Module> for Local<Context> {
    #[inline(always)]
    unsafe fn compile_streamed(
        context: Self,
        v8_source: *mut StreamedSource,
        full_source_string: Local<String>,
        origin: *const ScriptOrigin,
    ) -> MaybeLocal<Module> {
        compile_streamed_module(context, v8_source, full_source_string, origin)
    }
}

pub trait Compile<T>: Sized {
    unsafe fn compile(
        context: Local<Context>,
        source: *mut ScriptCompilerSource,
        options: ScriptCompilerCompileOptions,
    ) -> MaybeLocal<T>;
}

pub unsafe fn compile(
    context: Local<Context>,
    source: *mut ScriptCompilerSource,
    options: ScriptCompilerCompileOptions,
) -> MaybeLocal<Script> {
    ScriptCompiler::compile(context, source, options, NoCacheReason::NoCacheNoReason)
}

impl Compile<Script> for Local<Context> {
    #[inline(always)]
    unsafe fn compile(
        context: Self,
        source: *mut ScriptCompilerSource,
        options: ScriptCompilerCompileOptions,
    ) -> MaybeLocal<Script> {
        compile(context, source, options)
    }
}

pub unsafe fn compile_module(
    context: Local<Context>,
    source: *mut ScriptCompilerSource,
    options: ScriptCompilerCompileOptions,
) -> MaybeLocal<Module> {
    ScriptCompiler::compile_module(Isolate::get_current(), source, options, NoCacheReason::NoCacheNoReason)
}

impl Compile<Module> for Local<Context> {
    #[inline(always)]
    unsafe fn compile(
        context: Self,
        source: *mut ScriptCompilerSource,
        options: ScriptCompilerCompileOptions,
    ) -> MaybeLocal<Module> {
        compile_module(context, source, options)
    }
}

impl ShellSource {
    #[cfg(feature = "shell")]
    pub unsafe fn convert_to_string(this: *const Self, isolate: *mut Isolate) -> MaybeLocal<String> {
        if matches!((*this).type_, ShellSourceType::String) {
            return MaybeLocal::from_local((*this).string);
        }
        let result = Shell::read_file_isolate(isolate, (*this).filename, true);
        if result.is_empty() {
            let i_isolate = isolate as *mut isolate::Isolate;
            if isolate::Isolate::has_pending_message(i_isolate) {
                isolate::Isolate::report_pending_messages(i_isolate, true);
            }
        }
        result
    }
}

impl Shell {
    #[cfg(feature = "shell")]
    pub unsafe fn compile_source<T: Copy, const N: i32>(
        isolate: *mut Isolate,
        context: Local<Context>,
        source: *const ShellSource,
        origin: *const ScriptOrigin,
    ) -> MaybeLocal<T>
    where
        Local<Context>: CompileStreamed<T> + Compile<T>,
    {
        if (*SHELL_OPTIONS.p()).streaming_compile.to_bool() {
            rt::scoped!(UniquePtrCompileSourceStream, source_stream = UniquePtrCompileSourceStream::new());
            let mut encoding = StreamedSourceEncoding::ONE_BYTE;
            if matches!(ShellSource::type_(source), ShellSourceType::String) {
                UniquePtrCompileSourceStream::assign::<DummySourceStream, default_delete<DummySourceStream>>(
                    &raw mut source_stream,
                    &mut rt::scoped(make_unique_dummy_source_stream(isolate, ShellSource::string(source))).0,
                );
                encoding = StreamedSourceEncoding::TWO_BYTE;
            } else {
                rt::scoped!(
                    UniquePtrFileSourceStream,
                    file_stream = make_unique_file_source_stream(isolate, ShellSource::filename(source))
                );
                if !FileSourceStream::is_valid(file_stream.arrow()) {
                    let i_isolate = isolate as *mut isolate::Isolate;
                    if isolate::Isolate::has_pending_message(i_isolate) {
                        isolate::Isolate::report_pending_messages(i_isolate, true);
                    }
                    return MaybeLocal::new();
                }
                UniquePtrCompileSourceStream::assign::<FileSourceStream, default_delete<FileSourceStream>>(
                    &raw mut source_stream,
                    &raw mut file_stream,
                );
                encoding = StreamedSourceEncoding::UTF8;
            }
            rt::object!(
                streamed_source = StreamedSource::construct_external_source_stream(
                    UniquePtrExternalSourceStream::from_unique_ptr::<UniquePtrCompileSourceStream, CompileSourceStream>(
                        &raw mut source_stream
                    ),
                    encoding
                )
            );
            rt::scoped!(
                UniquePtrScriptStreamingTask,
                streaming_task = UniquePtrScriptStreamingTask::with_p(ScriptCompiler::start_streaming(
                    isolate,
                    streamed_source,
                    ScriptType::script_type(N),
                    ScriptCompiler::NO_COMPILE_OPTIONS,
                    None,
                    std::ptr::null_mut::<rt::c_void>()
                ))
            );
            if streaming_task.to_bool() {
                StreamerThread::start_thread_for_task_and_join(streaming_task.get());
                let stream = (*StreamedSource::impl_(streamed_source)).source_stream.get() as *mut CompileSourceStream;
                let mut source_string = Local::<String>::new();
                if !MaybeLocal::<String>::to_local(
                    &((**(stream as *const *const CompileSourceStreamVtable)).get_source_string)(stream, isolate),
                    &raw mut source_string,
                ) {
                    return MaybeLocal::new();
                }
                Self::update_script_size(String::length(Local::<String>::arrow(&raw const source_string)));
                return <Local<Context> as CompileStreamed<T>>::compile_streamed(
                    context,
                    streamed_source,
                    source_string,
                    origin,
                );
            }
        }
        let mut source_string = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(&ShellSource::convert_to_string(source, isolate), &raw mut source_string) {
            return MaybeLocal::new();
        }
        Self::update_script_size(String::length(Local::<String>::arrow(&raw const source_string)));
        let mut cached_code: *mut CachedData = std::ptr::null_mut::<CachedData>();
        if (ShellOptionsDisallowReassignment::<ScriptCompilerCompileOptions, true>::to_compile_options(
            &raw const (*SHELL_OPTIONS.p()).compile_options,
        ) & ScriptCompiler::CONSUME_CODE_CACHE) as i32
            != 0
        {
            cached_code =
                Self::lookup_code_cache(isolate, Local::<Value>::from_local(source_string), ScriptType::script_type(N));
        }
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                source_string,
                origin,
                cached_code,
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let result = <Local<Context> as Compile<T>>::compile(
            context,
            &raw mut script_source,
            if !cached_code.is_null() {
                ScriptCompiler::CONSUME_CODE_CACHE
            } else {
                ScriptCompiler::NO_COMPILE_OPTIONS
            },
        );
        if !cached_code.is_null() {
            check!(!(*cached_code).rejected, c"!cached_code->rejected");
        }
        result
    }
}

/// For testing.
pub const HOST_DEFINED_OPTIONS_LENGTH: i32 = 2;

pub const HOST_DEFINED_OPTIONS_MAGIC_CONSTANT: u32 = 0xF1F2F3F0;

pub static DATA_URL_PREFIX: rt::Const<[i8; 22]> = rt::Const::new(rt::chars(b"data:text/javascript,"));

pub unsafe fn to_stl_string(ret: *mut basic_string<i8>, isolate: *mut Isolate, v8_str: Local<String>) {
    rt::object!(utf8 = Utf8Value::construct(isolate, Local::<Value>::from_local(v8_str)));
    // Should not be able to fail since the input is a String.
    check_2!(Utf8Value::deref(utf8), c"*utf8");
    <basic_string<i8>>::construct_with_s(ret, Utf8Value::deref(utf8), rt::zeroed!(allocator<i8>));
}

/// Per-context Module data, allowing sharing of module maps
/// across top-level module loads.
#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleEmbedderData {
    pub isolate: *mut Isolate,
    /// Map from (normalized module specifier, module type) pair to Module.
    pub module_map: MapModuleStringPair,
    /// Map from (normalized module specifier, module type) pair to ModuleSource.
    pub module_source_map: MapObject,
    /// Map from Module to its URL as defined in the ScriptOrigin
    pub module_to_specifier_map: UnorderedMapStringBasicStringModule,
    /// Origin location used for resolving modules when referrer is null.
    pub origin: basic_string<i8>,
    /// List of compiled JavaScript modules awaiting code cache production.
    pub modules_pending_code_cache: VectorStringGlobalPairAllocator,
    /// Modules inserted during the current fetch_module_tree call, for rollback on
    /// failure.
    pub inserted_modules: VectorStringPairValueTypeTreeIteratorMapIteratorAllocator,
}

#[cfg(feature = "shell")]
impl ModuleEmbedderData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorStringPairValueTypeTreeIteratorMapIteratorAllocator::destroy(&raw mut (*this).inserted_modules);
        VectorStringGlobalPairAllocator::destroy_5(&raw mut (*this).modules_pending_code_cache);
        <basic_string<i8>>::destroy(&raw mut (*this).origin);
        UnorderedMapStringBasicStringModule::destroy(&raw mut (*this).module_to_specifier_map);
        MapObject::destroy_8(&raw mut (*this).module_source_map);
        MapModuleStringPair::destroy_8(&raw mut (*this).module_map);
    }
}

#[cfg(feature = "shell")]
impl Destroy<(), (), (), 0, 0, 0> for ModuleEmbedderData {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ModuleEmbedderData::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGlobalHash {
    pub isolate: *mut Isolate,
}

impl ModuleGlobalHash {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { isolate } }

    #[inline]
    pub unsafe fn call(self, module: *const Global<Module>) -> usize {
        Module::get_identity_hash(Local::<Module>::arrow(&PersistentBase::<Module>::get(
            module as *const PersistentBase<Module>,
            self.isolate,
        ))) as usize
    }
}

#[cfg(feature = "shell")]
impl ModuleEmbedderData {
    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::D8ModuleEmbedderData;

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        MapModuleStringPair::construct(&raw mut (*this).module_map);
        MapObject::construct(&raw mut (*this).module_source_map);
        UnorderedMapStringBasicStringModule::construct(
            &raw mut (*this).module_to_specifier_map,
            10,
            ModuleGlobalHash::new(isolate),
            rt::zeroed!(equal_to<Global<Module>>),
        );
        <basic_string<i8>>::construct(&raw mut (*this).origin);
        (*this).modules_pending_code_cache = VectorStringGlobalPairAllocator::new();
        (*this).inserted_modules = VectorStringPairValueTypeTreeIteratorMapIteratorAllocator::new();
    }

    #[inline]
    pub unsafe fn get_module_specifier(ret: *mut basic_string<i8>, this: *mut Self, module: Local<Module>) {
        rt::scoped!(Global<Module>, global_module = Global::<Module>::with_isolate((*this).isolate, module));
        let specifier_it = UnorderedMapStringBasicStringModule::find(
            &raw mut (*this).module_to_specifier_map,
            &raw const global_module,
        );
        check!(
            !eq::<Global<Module>, basic_string<i8>>(
                specifier_it,
                UnorderedMapStringBasicStringModule::end(&raw mut (*this).module_to_specifier_map)
            ),
            c"specifier_it != module_to_specifier_map.end()"
        );
        <basic_string<i8>>::construct_copy(ret, &raw const (*specifier_it.arrow()).second);
    }

    #[inline]
    pub unsafe fn get_module(
        this: *mut Self,
        module_specifier_and_type: *mut PairStringBasicStringModuleType,
    ) -> Local<Module> {
        let module_it = MapModuleStringPair::find(&raw mut (*this).module_map, module_specifier_and_type);
        check!(
            ne::<
                PairStringBasicStringModuleType,
                Global<Module>,
                __tree_node<ValueTypeModuleStringPair, PairStringPairConstModule>,
            >(module_it, MapModuleStringPair::end(&raw mut (*this).module_map)),
            c"module_it != module_map.end()"
        );
        PersistentBase::<Module>::get(
            &raw mut (*__map_iterator::<TreeIteratorModuleStringPairValueType>::arrow(&raw const module_it)).second
                as *const PersistentBase<Module>,
            (*this).isolate,
        )
    }

    #[inline]
    pub unsafe fn get_module_source(
        this: *mut Self,
        module_specifier_and_type: *mut PairStringBasicStringModuleType,
    ) -> Local<Object> {
        let module_source_it = MapObject::find(&raw mut (*this).module_source_map, module_specifier_and_type);
        check!(
            ne::<
                PairStringBasicStringModuleType,
                Global<Object>,
                __tree_node<ValueTypeObject, PairStringPairConstObject>,
            >(module_source_it, MapObject::end(&raw mut (*this).module_source_map)),
            c"module_source_it != module_source_map.end()"
        );
        PersistentBase::<Object>::get(
            &raw mut (*__map_iterator::<TreeIteratorObject>::arrow(&raw const module_source_it)).second
                as *const PersistentBase<Object>,
            (*this).isolate,
        )
    }

    #[inline]
    pub unsafe fn module_type_from_import_specifier_and_attributes(
        specifier: *const basic_string<i8>,
        import_attributes: Local<FixedArray>,
        has_positions: bool,
    ) -> ModuleType {
        let isolate = Isolate::get_current();
        let v8_assertion_entry_size: i32 = if has_positions { 3 } else { 2 };
        let mut i: i32 = 0;
        while i < FixedArray::length(Local::<FixedArray>::arrow(&raw const import_attributes)) {
            {
                let v8_assertion_key =
                    FixedArray::get(Local::<FixedArray>::arrow(&raw const import_attributes), i).as_string();
                rt::object!(basic_string<i8>, assertion_key = to_stl_string(isolate, v8_assertion_key));
                if eq_str(assertion_key, c"type".as_ptr()) {
                    let v8_assertion_value =
                        FixedArray::get(Local::<FixedArray>::arrow(&raw const import_attributes), i + 1).as_string();
                    rt::object!(basic_string<i8>, assertion_value = to_stl_string(isolate, v8_assertion_value));
                    if eq_str(assertion_value, c"json".as_ptr()) {
                        return ModuleType::JSON;
                    } else if eq_str(assertion_value, c"text".as_ptr()) && (*V8_FLAGS.p()).js_import_text.to_bool() {
                        return ModuleType::Text;
                    } else if eq_str(assertion_value, c"bytes".as_ptr()) && (*V8_FLAGS.p()).js_import_bytes.to_bool() {
                        return ModuleType::Bytes;
                    } else {
                        // JSON, text, bytes, and WebAssembly are currently the only
                        // supported non-JS types
                        return ModuleType::Invalid;
                    }
                }
            }
            i = i.wrapping_add(v8_assertion_entry_size);
        }
        // If no type is asserted, check for the extension. Otherwise default to JS.
        if <basic_string<i8>>::ends_with_str(specifier, c".wasm".as_ptr()) {
            return ModuleType::WebAssembly;
        }
        ModuleType::JavaScript
    }
}

#[cfg(feature = "shell")]
impl v8_locker::Construct<Isolate> for ModuleEmbedderData {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, isolate: *mut Isolate) { ModuleEmbedderData::construct(this, isolate) }
}

pub type Enum = u32;
pub const MODULE_EMBEDDER_DATA_INDEX: Enum = 0;
pub const INSPECTOR_CLIENT_INDEX: Enum = 1;

#[cfg(feature = "shell")]
pub unsafe fn initialize_module_embedder_data(context: Local<Context>) -> CppGCManagedPtr<ModuleEmbedderData> {
    let i_isolate = isolate::Isolate::Current();
    let module_embedder_data_estimate = (4i32 * 1024) as usize; // module map.
    let module_data_managed =
        DirectHandle::<CppGCManaged<ModuleEmbedderData>>::from_handle(CppGCManaged::<ModuleEmbedderData>::create(
            i_isolate,
            module_embedder_data_estimate,
            make_shared::<*mut Isolate, ModuleEmbedderData, *mut Isolate>(i_isolate as *mut Isolate),
            AllocationType::Young,
        ));
    let module_data = Local::<Data>::from_local_value(Utils::to_local_object(
        DirectHandle::<objects::Object>::from_direct_handle_module_embedder_data(module_data_managed),
    ));
    Context::set_embedder_data_v3(
        Local::<Context>::arrow(&raw const context),
        MODULE_EMBEDDER_DATA_INDEX as i32,
        module_data,
    );
    CppGCManaged::<ModuleEmbedderData>::ptr::<{ TypeIdForManaged::<ModuleEmbedderData>::VALUE as u32 }>(
        module_data_managed.arrow().arrow().arrow(),
    )
}

#[cfg(feature = "shell")]
pub unsafe fn get_module_data_from_context(context: Local<Context>) -> CppGCManagedPtr<ModuleEmbedderData> {
    let module_data =
        Context::get_embedder_data_v2(Local::<Context>::arrow(&raw const context), MODULE_EMBEDDER_DATA_INDEX as i32);
    let module_data_managed = cast::<
        DirectHandle<objects::Object>,
        DirectHandle<CppGCManaged<ModuleEmbedderData>>,
        CppGCManaged<ModuleEmbedderData>,
        objects::Object,
    >(Utils::open_direct_handle::<Data, objects::Object>(module_data));
    CppGCManaged::<ModuleEmbedderData>::ptr::<{ TypeIdForManaged::<ModuleEmbedderData>::VALUE as u32 }>(
        module_data_managed.arrow().arrow().arrow(),
    )
}

#[cfg(feature = "shell")]
pub unsafe fn create_script_origin(
    isolate: *mut Isolate,
    resource_name: Local<String>,
    type_: ScriptType,
) -> ScriptOrigin {
    let options = PrimitiveArray::make(isolate, HOST_DEFINED_OPTIONS_LENGTH);
    PrimitiveArray::set(
        Local::<PrimitiveArray>::arrow(&raw const options),
        isolate,
        0,
        Local::<Primitive>::from_local_integer(Integer::make(isolate, HOST_DEFINED_OPTIONS_MAGIC_CONSTANT as i32)),
    );
    PrimitiveArray::set(
        Local::<PrimitiveArray>::arrow(&raw const options),
        isolate,
        1,
        Local::<Primitive>::from_local(resource_name),
    );
    {
        rt::local!(
            v = ScriptOrigin::construct(
                Local::<Value>::from_local(resource_name),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                matches!(type_, ScriptType::Module),
                Local::<Data>::from_local_primitive_array(options)
            )
        );
        *v
    }
}

pub unsafe fn is_valid_host_defined_options(
    context: Local<Context>,
    options: Local<Data>,
    resource_name: Local<Value>,
) -> bool {
    if !Data::is_fixed_array(Local::<Data>::arrow(&raw const options)) {
        return false;
    }
    let array = options.as_fixed_array();
    if FixedArray::length(Local::<FixedArray>::arrow(&raw const array)) != HOST_DEFINED_OPTIONS_LENGTH {
        return false;
    }
    let mut magic: u32 = 0;
    if !Maybe::<u32>::to(
        &Value::uint32_value(
            Local::<Value>::arrow(&FixedArray::get(Local::<FixedArray>::arrow(&raw const array), 0).as_value()),
            context,
        ),
        &raw mut magic,
    ) {
        return false;
    }
    if magic != HOST_DEFINED_OPTIONS_MAGIC_CONSTANT {
        return false;
    }
    Value::strict_equals(
        Local::<String>::arrow(&FixedArray::get(Local::<FixedArray>::arrow(&raw const array), 1).as_string())
            as *const Value,
        resource_name,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D8WasmAsyncResolvePromiseTask {
    pub base: Task,
    pub isolate: *mut Isolate,
    pub context: Global<Context>,
    pub resolver: Global<PromiseResolver>,
    pub result: Global<Value>,
    pub success: WasmAsyncSuccess,
}

impl D8WasmAsyncResolvePromiseTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const D8_WASM_ASYNC_RESOLVE_PROMISE_TASK_VTABLE.0.0.slots as *const rt::Table;
        Global::<Value>::destroy(&raw mut (*this).result);
        Global::<PromiseResolver>::destroy(&raw mut (*this).resolver);
        Global::<Context>::destroy(&raw mut (*this).context);
        Task::destroy(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        context: Local<Context>,
        resolver: Local<PromiseResolver>,
        result: Local<Value>,
        success: WasmAsyncSuccess,
    ) -> Self {
        let mut this = Self {
            base: Task::new(),
            isolate,
            context: Global::<Context>::with_isolate(isolate, context),
            resolver: Global::<PromiseResolver>::with_isolate(isolate, resolver),
            result: Global::<Value>::with_isolate(isolate, result),
            success,
        };
        this.base.vptr = &raw const D8_WASM_ASYNC_RESOLVE_PROMISE_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let context = PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate);
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        let resolver = PersistentBase::<PromiseResolver>::get(&raw const (*this).resolver.base, (*this).isolate);
        let result = PersistentBase::<Value>::get(&raw const (*this).result.base, (*this).isolate);
        let ret_: Maybe<bool> = if matches!((*this).success, WasmAsyncSuccess::Success) {
            PromiseResolver::resolve(Local::<PromiseResolver>::arrow(&raw const resolver), context, result)
        } else {
            PromiseResolver::reject(Local::<PromiseResolver>::arrow(&raw const resolver), context, result)
        };
        // It's guaranteed that no exceptions will be thrown by these
        // operations, but execution might be terminating.
        check!(
            if ret_.is_just() {
                Maybe::<bool>::from_just(&raw const ret_)
            } else {
                Isolate::is_execution_terminating((*this).isolate)
            },
            c"ret.IsJust() ? ret.FromJust() : isolate_->IsExecutionTerminating()"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D8WasmAsyncResolvePromiseTaskVtable {
    pub destroy: unsafe fn(*mut D8WasmAsyncResolvePromiseTask),
    pub delete: unsafe fn(*mut D8WasmAsyncResolvePromiseTask),
    pub run: unsafe fn(*mut D8WasmAsyncResolvePromiseTask),
}

pub static D8_WASM_ASYNC_RESOLVE_PROMISE_TASK_VTABLE: rt::Const<(rt::VTable<D8WasmAsyncResolvePromiseTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: D8WasmAsyncResolvePromiseTaskVtable {
            destroy: D8WasmAsyncResolvePromiseTask::destroy,
            delete: |p0| unsafe {
                D8WasmAsyncResolvePromiseTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: D8WasmAsyncResolvePromiseTask::run,
        },
    },));

#[cfg(feature = "shell")]
pub unsafe fn d8_wasm_async_resolve_promise_callback(
    isolate: *mut Isolate,
    context: Local<Context>,
    resolver: Local<PromiseResolver>,
    result: Local<Value>,
    success: WasmAsyncSuccess,
) {
    // We have to resolve the promise in a separate task which is not a cancelable
    // task, to avoid a deadlock when {quit()} is called in the then-handler of
    // the result promise.
    TaskRunner::post_task(
        rt::scoped(Platform::get_foreground_task_runner((*G_PLATFORM.p()).arrow(), isolate)).0.arrow(),
        UniquePtrTask::from_unique_ptr::<UniquePtrD8WasmAsyncResolvePromiseTask, D8WasmAsyncResolvePromiseTask>(
            &mut rt::scoped(make_unique::<D8WasmAsyncResolvePromiseTask>(D8WasmAsyncResolvePromiseTask::new(
                isolate, context, resolver, result, success,
            )))
            .0,
        ),
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_6_VALUE.p() }),
    );
}

#[cfg(feature = "shell")]
pub unsafe fn d8_wasm_async_resolve_promise_callback_plain(p0: *mut Isolate, p1: usize, p2: usize, p3: usize, p4: i32) {
    d8_wasm_async_resolve_promise_callback(
        p0,
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        WasmAsyncSuccess::wasm_async_success(p4),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RethrowIfNotReportingScope {
    pub try_catch: *mut TryCatch,
    pub report_exceptions: ReportExceptions,
}

impl RethrowIfNotReportingScope {
    #[inline]
    pub unsafe fn new(try_catch: *mut TryCatch, report_exceptions: ReportExceptions) -> Self {
        Self { try_catch, report_exceptions }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if matches!((*this).report_exceptions, ReportExceptions::NoReportExceptions)
            && TryCatch::has_caught((*this).try_catch)
            && !TryCatch::has_terminated((*this).try_catch)
        {
            TryCatch::re_throw((*this).try_catch);
        }
    }
}

impl rt::Destroy for RethrowIfNotReportingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut RethrowIfNotReportingScope) { RethrowIfNotReportingScope::destroy(this) }
}

impl Shell {
    /// Boolean return values (for any method below) typically denote "success".
    /// We return `false` on uncaught exceptions, except for termination
    /// exceptions. For `execute_source`, `ReportExceptions` reports and clears
    /// caught exceptions, whereas `NoReportExceptions` rethrows them.
    /// Executes a source within the current v8 context.
    #[cfg(feature = "shell")]
    pub unsafe fn execute_source(
        isolate: *mut Isolate,
        source: *const ShellSource,
        name: Local<String>,
        report_exceptions: ReportExceptions,
        out_result: *mut Global<Value>,
    ) -> bool {
        let i_isolate = isolate as *mut isolate::Isolate;
        if isolate::Isolate::is_execution_terminating(i_isolate) {
            return true;
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(try_catch = TryCatch::construct(isolate));
        TryCatch::set_verbose(try_catch, matches!(report_exceptions, ReportExceptions::ReportExceptions));
        let _rethrow_scope = rt::scoped(RethrowIfNotReportingScope::new(try_catch, report_exceptions));
        let mut source_str = Local::<String>::new();
        if (*V8_FLAGS.p()).parse_only.to_bool()
            || matches!(
                ShellOptionsDisallowReassignment::<CodeCacheOptions, true>::to_code_cache_options(
                    &raw const (*SHELL_OPTIONS.p()).code_cache_options
                ),
                CodeCacheOptions::ProduceCache
            )
            || matches!(
                ShellOptionsDisallowReassignment::<CodeCacheOptions, true>::to_code_cache_options(
                    &raw const (*SHELL_OPTIONS.p()).code_cache_options
                ),
                CodeCacheOptions::ProduceCacheAfterExecute
            )
        {
            if !MaybeLocal::<String>::to_local(&ShellSource::convert_to_string(source, isolate), &raw mut source_str) {
                return false;
            }
        }
        if (*V8_FLAGS.p()).parse_only.to_bool() {
            let _state = rt::scoped(VMState::<{ StateTag::PARSER as u16 }>::new(i_isolate));
            let str_ = Utils::open_direct_handle_string(Local::<String>::deref(&raw const source_str));
            // Set up ParseInfo.
            rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
            rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(i_isolate));
            let mut flags = UnoptimizedCompileFlags::for_toplevel_compile(
                i_isolate,
                true,
                construct_language_mode((*V8_FLAGS.p()).use_strict.to_bool()),
                REPLMode::No,
                ScriptType::Classic,
                (*V8_FLAGS.p()).lazy.to_bool(),
            );
            if (ShellOptionsDisallowReassignment::<ScriptCompilerCompileOptions, true>::to_compile_options(
                &raw const (*SHELL_OPTIONS.p()).compile_options,
            ) & ScriptCompiler::EAGER_COMPILE) as i32
                != 0
            {
                UnoptimizedCompileFlags::set_is_eager(&raw mut flags, true);
            }
            rt::object!(parse_info = ParseInfo::construct(i_isolate, flags, &raw mut compile_state, reusable_state));
            let mut script = ParseInfo::create_script::<isolate::Isolate, Factory>(
                parse_info,
                i_isolate,
                str_,
                MaybeDirectHandle::<fixed_array::FixedArray>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                ScriptOriginOptions::with_is_shared_cross_origin(false, false, false, false),
                NativesFlag::NOT_NATIVES_CODE,
            );
            if !parse_program(
                parse_info,
                DirectHandle::<script::Script>::from_handle(script),
                i_isolate,
                StrongAlias::<ReportStatisticsModeTag, bool>::from_move(true),
            ) {
                PendingCompilationErrorHandler::prepare_errors::<isolate::Isolate, Factory>(
                    ParseInfo::pending_error_handler(parse_info),
                    i_isolate,
                    ParseInfo::ast_value_factory(parse_info),
                );
                PendingCompilationErrorHandler::report_errors(
                    ParseInfo::pending_error_handler(parse_info),
                    i_isolate,
                    script,
                );
                rt::fprintf(*stderr.p(), c"Failed parsing\n".as_ptr(), rt::va!());
                return false;
            }
            return true;
        }
        // Explicitly check for stack overflows. This method can be called
        // recursively, and since we consume quite some stack space for the C++
        // frames, the stack check in the called frame might be too late.
        if StackLimitCheck::new(i_isolate).has_overflowed() {
            isolate::Isolate::stack_overflow(i_isolate);
            if matches!(report_exceptions, ReportExceptions::ReportExceptions) {
                isolate::Isolate::report_pending_messages(i_isolate, true);
            }
            return false;
        }
        let data = PerIsolateData::get(isolate);
        let realm = Local::<Context>::make_persistent_base(
            isolate,
            &raw const (*VectorRealm::index(&raw mut (*data).realms, (*data).realm_current as usize)).context.base,
        );
        rt::object!(context_scope = ContextScope::construct(realm));
        let context = Isolate::get_current_context(isolate);
        let origin = create_script_origin(isolate, name, ScriptType::Classic);
        let mut i: i32 = 1;
        while i < ShellOptionsDisallowReassignment::<i32, false>::to_i32(&raw const (*SHELL_OPTIONS.p()).repeat_compile)
        {
            {
                let _handle_scope_for_compiling = rt::scoped(HandleScope::new(isolate));
                if Self::compile_source::<Script, { ScriptType::Classic as i32 }>(
                    isolate,
                    context,
                    source,
                    &raw const origin,
                )
                .is_empty()
                {
                    return false;
                }
            }
            i += 1;
        }
        let mut script = Local::<Script>::new();
        if !MaybeLocal::<Script>::to_local(
            &Self::compile_source::<Script, { ScriptType::Classic as i32 }>(
                isolate,
                context,
                source,
                &raw const origin,
            ),
            &raw mut script,
        ) {
            return false;
        }
        rt::scoped!(CppGCManagedPtr<ModuleEmbedderData>, module_data = get_module_data_from_context(realm));
        {
            rt::temp!(t, basic_string<i8>);
            to_stl_string(t.p(), isolate, name);
            let a = t.live();
            <basic_string<i8>>::assign_move(
                &raw mut (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data)).origin,
                a,
            );
        }
        if matches!(
            ShellOptionsDisallowReassignment::<CodeCacheOptions, true>::to_code_cache_options(
                &raw const (*SHELL_OPTIONS.p()).code_cache_options
            ),
            CodeCacheOptions::ProduceCache
        ) {
            // Serialize and store it in memory for the next execution.
            let cached_data = ScriptCompiler::create_code_cache(Script::get_unbound_script(Local::<Script>::arrow(
                &raw const script,
            )));
            Self::store_in_code_cache(
                isolate,
                Local::<Value>::from_local(source_str),
                cached_data,
                ScriptType::Classic,
            );
            if !cached_data.is_null() {
                CachedData::destroy(cached_data);
                rt::operator_delete(cached_data as *mut rt::c_void);
            }
        }
        if (*SHELL_OPTIONS.p()).compile_only.to_bool() {
            return true;
        }
        if (ShellOptionsDisallowReassignment::<ScriptCompilerCompileOptions, true>::to_compile_options(
            &raw const (*SHELL_OPTIONS.p()).compile_options,
        ) & ScriptCompiler::CONSUME_CODE_CACHE) as i32
            != 0
        {
            let i_script = DirectHandle::<script::Script>::with_object(
                cast::<TaggedHeapObject, Tagged<script::Script>, script::Script, HeapObject>(
                    SharedFunctionInfo::script(
                        JSFunction::shared(
                            Utils::open_direct_handle_script(Local::<Script>::deref(&raw const script))
                                .arrow()
                                .arrow()
                                .arrow(),
                        )
                        .arrow(),
                    ),
                ),
                i_isolate,
            );
            // TODO(cbruni, chromium:1244145): remove once context-allocated.
            script::Script::set_host_defined_options(
                i_script.arrow().arrow().arrow(),
                cast::<TaggedObject, Tagged<fixed_array::FixedArray>, fixed_array::FixedArray, objects::Object>(
                    Utils::open_direct_handle_data(Local::<Data>::deref(&ScriptOrigin::get_host_defined_options(
                        &raw const origin,
                    )))
                    .deref_object(),
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        let maybe_result = Script::run(Local::<Script>::arrow(&raw const script), realm);
        if matches!(
            ShellOptionsDisallowReassignment::<CodeCacheOptions, true>::to_code_cache_options(
                &raw const (*SHELL_OPTIONS.p()).code_cache_options
            ),
            CodeCacheOptions::ProduceCacheAfterExecute
        ) && !Isolate::is_execution_terminating(isolate)
        {
            // Serialize and store it in memory for the next execution.
            let cached_data = ScriptCompiler::create_code_cache(Script::get_unbound_script(Local::<Script>::arrow(
                &raw const script,
            )));
            Self::store_in_code_cache(
                isolate,
                Local::<Value>::from_local(source_str),
                cached_data,
                ScriptType::Classic,
            );
            if !cached_data.is_null() {
                CachedData::destroy(cached_data);
                rt::operator_delete(cached_data as *mut rt::c_void);
            }
        }
        (*data).realm_current = (*data).realm_switch;
        let mut result = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(&raw const maybe_result, &raw mut result) {
            if TryCatch::has_terminated(try_catch) {
                // Re-request terminate execution as it's been cleared, so
                // Shell::finish_executing doesn't waste time draining all enqueued tasks
                // and microtasks.
                Isolate::terminate_execution(isolate);
                return true;
            }
            return false;
        } else if !out_result.is_null() {
            PersistentBase::<Value>::reset_with_isolate(
                out_result as *mut PersistentBase<Value>,
                isolate,
                &raw const result,
            );
        }
        // It's possible that a FinalizationRegistry cleanup task threw an error.
        !TryCatch::has_caught(try_catch)
    }
}

pub unsafe fn is_absolute_path(path: *const basic_string<i8>) -> bool {
    *<basic_string<i8>>::index(path, 0) as u8 == b'/'
}

pub unsafe fn get_working_directory(ret: *mut basic_string<i8>) {
    rt::local!(curdir, [i8; 4096]);
    check_not_null!(getcwd(curdir as *mut i8, 4096), c"(getcwd(curdir, 4096)) != nullptr");
    <basic_string<i8>>::construct_with_s(ret, curdir as *const i8, rt::zeroed!(allocator<i8>));
}

/// Returns the directory part of path, without the trailing '/'.
pub unsafe fn dir_name(ret: *mut basic_string<i8>, path: *const basic_string<i8>) {
    if !is_absolute_path(path) {
        get_working_directory(ret);
        return;
    }
    let last_slash = <basic_string<i8>>::find_last_of_i8(path, b'/' as i8, usize::MAX);
    <basic_string<i8>>::substr(ret, path, 0, last_slash);
}

/// Resolves path to an absolute path if necessary, and does some
/// normalization (eliding references to the current directory
/// and replacing backslashes with slashes).
#[cfg(feature = "shell")]
pub unsafe fn normalize_path(
    ret: *mut basic_string<i8>,
    path: *const basic_string<i8>,
    dir_name: *const basic_string<i8>,
) {
    rt::object!(basic_string<i8>, absolute_path = <basic_string<i8>>::construct());
    if is_absolute_path(path) {
        <basic_string<i8>>::assign_str_str_2(absolute_path, path);
    } else {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move(
                t_2.p(),
                {
                    add_string(t.p(), dir_name, b'/' as i8);
                    t.live()
                },
                path,
            );
            <basic_string<i8>>::assign_move(absolute_path, t_2.live());
        }
    }
    replace(<basic_string<i8>>::begin(absolute_path), <basic_string<i8>>::end(absolute_path), &92, &(b'/' as i8));
    rt::scoped!(VectorStringAllocator, segments = VectorStringAllocator::new());
    rt::object!(segment_stream = basic_istringstream::construct(absolute_path, ios_base::IN));
    rt::object!(basic_string<i8>, segment = <basic_string<i8>>::construct());
    while basic_ios::to_bool(rt::virtual_base_const::<basic_istream, basic_ios>(
        getline_with_dlm(segment_stream as *mut basic_istream, segment, b'/' as i8),
        -3,
    )) {
        if eq_str(segment, c"..".as_ptr()) {
            if !VectorStringAllocator::empty(&raw const segments) {
                VectorStringAllocator::pop_back_2(&raw mut segments);
            }
        } else if !eq_str(segment, rt::EMPTY.as_ptr()) && !eq_str(segment, c".".as_ptr()) {
            VectorStringAllocator::push_back_string_basic_string_2(&raw mut segments, segment);
        }
    }
    // Join path segments.
    rt::object!(os = basic_ostringstream::construct());
    print_str(os as *mut basic_ostream, c"/".as_ptr());
    if VectorStringAllocator::size(&raw const segments) > 1 {
        copy::<__wrap_iter<*mut basic_string<i8>>, ostream_iterator, ()>(
            VectorStringAllocator::begin(&raw mut segments),
            VectorStringAllocator::end(&raw mut segments).sub(1),
            ostream_iterator::new(os as *mut basic_ostream, c"/".as_ptr()),
        );
        print_string(os as *mut basic_ostream, VectorStringAllocator::rbegin(&raw mut segments).deref_4());
    } else if VectorStringAllocator::size(&raw const segments) == 1 {
        print_string(os as *mut basic_ostream, VectorStringAllocator::index(&raw mut segments, 0));
    }
    basic_ostringstream::str(ret, os);
}

/// Resolves specifier to an absolute path if necessary, and does some
/// normalization (eliding references to the current directory
/// and replacing backslashes with slashes).
///
/// If specifier is a data URL or a regular URL, it is returned unchanged.
#[cfg(feature = "shell")]
pub unsafe fn normalize_module_specifier(
    ret: *mut basic_string<i8>,
    specifier: *const basic_string<i8>,
    dir_name: *const basic_string<i8>,
) {
    if <basic_string<i8>>::starts_with_str(specifier, DATA_URL_PREFIX.p() as *const i8)
        || <basic_string<i8>>::starts_with_str(specifier, c"http://".as_ptr())
        || <basic_string<i8>>::starts_with_str(specifier, c"https://".as_ptr())
    {
        <basic_string<i8>>::construct_copy(ret, specifier);
        return;
    }
    normalize_path(ret, specifier, dir_name);
}

#[cfg(feature = "shell")]
pub unsafe fn remove_extension(ret: *mut basic_string<i8>, file_path: *const basic_string<i8>) {
    let last_slash = <basic_string<i8>>::find_last_of(file_path, c"/\\".as_ptr(), usize::MAX);
    let last_dot = <basic_string<i8>>::find_last_of_i8(file_path, b'.' as i8, usize::MAX);
    // Check that the dot is part of the file name.
    if last_dot != usize::MAX && (last_slash == usize::MAX || last_dot > last_slash) {
        <basic_string<i8>>::substr(ret, file_path, 0, last_dot);
        return;
    }
    // No extension to remove
    <basic_string<i8>>::construct_copy(ret, file_path);
}

#[cfg(feature = "shell")]
pub unsafe fn resolve_module_callback(
    context: Local<Context>,
    specifier: Local<String>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    let isolate = Isolate::get_current();
    rt::scoped!(CppGCManagedPtr<ModuleEmbedderData>, module_data = get_module_data_from_context(context));
    let mut referrer_specifier = rt::room!(basic_string<i8>);
    ModuleEmbedderData::get_module_specifier(
        &raw mut referrer_specifier,
        CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data),
        referrer,
    );
    let _referrer_specifier = rt::guard(&raw mut referrer_specifier);
    rt::object!(basic_string<i8>, stl_specifier = to_stl_string(isolate, specifier));
    rt::local!(absolute_path, basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        dir_name(t.p(), &raw const referrer_specifier);
        normalize_module_specifier(absolute_path, stl_specifier, t.live());
    }
    let _absolute_path = rt::guard(absolute_path);
    let mut module_type =
        ModuleEmbedderData::module_type_from_import_specifier_and_attributes(stl_specifier, import_attributes, true);
    {
        rt::temp!(t, PairStringBasicStringModuleType);
        MaybeLocal::<Module>::from_local(ModuleEmbedderData::get_module(
            CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data),
            {
                make_pair_string::<ModuleType>(t.p(), absolute_path, &raw mut module_type);
                t.live()
            },
        ))
    }
}

#[cfg(feature = "shell")]
pub unsafe fn resolve_module_callback_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal<Module> {
    resolve_module_callback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

#[cfg(feature = "shell")]
pub unsafe fn resolve_module_source_callback(
    context: Local<Context>,
    specifier: Local<String>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Object> {
    let isolate = Isolate::get_current();
    rt::scoped!(CppGCManagedPtr<ModuleEmbedderData>, module_data = get_module_data_from_context(context));
    let mut referrer_specifier = rt::room!(basic_string<i8>);
    ModuleEmbedderData::get_module_specifier(
        &raw mut referrer_specifier,
        CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data),
        referrer,
    );
    let _referrer_specifier = rt::guard(&raw mut referrer_specifier);
    rt::object!(basic_string<i8>, stl_specifier = to_stl_string(isolate, specifier));
    rt::local!(absolute_path, basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        dir_name(t.p(), &raw const referrer_specifier);
        normalize_module_specifier(absolute_path, stl_specifier, t.live());
    }
    let _absolute_path = rt::guard(absolute_path);
    let mut module_type =
        ModuleEmbedderData::module_type_from_import_specifier_and_attributes(stl_specifier, import_attributes, true);
    {
        rt::temp!(t, PairStringBasicStringModuleType);
        MaybeLocal::<Object>::from_local(ModuleEmbedderData::get_module_source(
            CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data),
            {
                make_pair_string::<ModuleType>(t.p(), absolute_path, &raw mut module_type);
                t.live()
            },
        ))
    }
}

#[cfg(feature = "shell")]
pub unsafe fn resolve_module_source_callback_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal<Object> {
    resolve_module_source_callback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

impl Shell {
    #[cfg(feature = "shell")]
    pub unsafe fn fetch_module_source(
        referrer: Local<Module>,
        context: Local<Context>,
        module_specifier: *const basic_string<i8>,
        mut module_type: ModuleType,
    ) -> MaybeLocal<Object> {
        let isolate = Isolate::get_current();
        rt::scoped!(CppGCManagedPtr<ModuleEmbedderData>, module_data = get_module_data_from_context(context));
        // Loading modules is only allowed for local absolute paths.
        if !is_absolute_path(module_specifier) {
            rt::object!(msg = basic_ostringstream::construct());
            print_str(
                print_string_view(
                    print_str(msg as *mut basic_ostream, c"d8: Reading module from ".as_ptr()),
                    truncate_for_error(<basic_string<i8>>::to_string_view(module_specifier)),
                ),
                c" is not supported.".as_ptr(),
            );
            if !referrer.base.base.is_empty() {
                let mut referrer_specifier = rt::room!(basic_string<i8>);
                ModuleEmbedderData::get_module_specifier(
                    &raw mut referrer_specifier,
                    CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data),
                    referrer,
                );
                let _referrer_specifier = rt::guard(&raw mut referrer_specifier);
                print_string(
                    print_str(msg as *mut basic_ostream, c"\n    imported by ".as_ptr()),
                    &raw const referrer_specifier,
                );
            }
            throw_error_string_view(isolate, basic_ostringstream::view(msg));
            return MaybeLocal::new();
        }
        rt::scoped!(
            UniquePtrMemoryMappedFile,
            file = Self::read_file_data(isolate, <basic_string<i8>>::c_str(module_specifier), true)
        );
        if !file.to_bool() {
            rt::object!(msg = basic_ostringstream::construct());
            print_string_view(
                print_str(msg as *mut basic_ostream, c"d8: Error reading module from ".as_ptr()),
                truncate_for_error(<basic_string<i8>>::to_string_view(module_specifier)),
            );
            if !referrer.base.base.is_empty() {
                let mut referrer_specifier = rt::room!(basic_string<i8>);
                ModuleEmbedderData::get_module_specifier(
                    &raw mut referrer_specifier,
                    CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data),
                    referrer,
                );
                let _referrer_specifier = rt::guard(&raw mut referrer_specifier);
                {
                    rt::temp!(t, basic_string<i8>);
                    add_str(t.p(), c"\n    imported by ".as_ptr(), &raw const referrer_specifier);
                    print_string(msg as *mut basic_ostream, t.live());
                }
            }
            throw_error_string_view(isolate, basic_ostringstream::view(msg));
            return MaybeLocal::new();
        }
        let mut module_source = Local::<Object>::new();
        match module_type {
            ModuleType::WebAssembly => {
                let object = file.arrow() as *const MemoryMappedFile;
                if !MaybeLocal::<WasmModuleObject>::to_local_2::<Object>(
                    &WasmModuleObject::compile(
                        isolate,
                        span::<u8, *const u8>::with_first_ptr_2(
                            PosixMemoryMappedFile::memory(object as *const PosixMemoryMappedFile) as *mut u8,
                            {
                                let object_2 = file.arrow() as *const MemoryMappedFile;
                                PosixMemoryMappedFile::size(object_2 as *const PosixMemoryMappedFile)
                            },
                        ),
                    ),
                    &raw mut module_source,
                ) {
                    return MaybeLocal::new();
                }
            }
            _ => {
                // https://tc39.es/proposal-source-phase-imports/#table-abstract-methods-of-module-records
                // For Module Records that do not have a source representation,
                // get_module_source() must always return a throw completion whose [[Value]]
                // is a reference_error.
                throw_exception(
                    isolate,
                    Exception::syntax_error(
                        String::new_from_utf8_literal_with_type::<43, 43>(
                            isolate,
                            rt::literal(b"Module source can not be imported for type\0"),
                            NewStringType::Normal,
                        ),
                        Local::<Value>::new(),
                    ),
                );
                return MaybeLocal::new();
            }
        }
        rt::check!(!{
            rt::temp!(t, PairStringBasicStringModuleType);
            rt::temp!(t_2, Global<Object>);
            rt::temp!(t_3, PairStringPairConstObject);
            !MapObject::insert(&raw mut (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data)).module_source_map, {
                make_pair_move_2::<PairStringBasicStringModuleType, Global<Object>, *mut Global<Object>>(t_3.p(), {
                    make_pair_3::<basic_string<i8>, ModuleType, *const basic_string<i8>>(t.p(), module_specifier, &raw mut module_type);
                    t.live()
                }, {
                    *t_2.p() = Global::<Object>::with_isolate(isolate, module_source);
                    t_2.live()
                });
                t_3.live()
            }).second
        }, v8_fatal, c"module_data->module_source_map .insert(std::make_pair(std::make_pair(module_specifier, module_type), Global<Object>(isolate, module_source))) .second");
        MaybeLocal::from_local(module_source)
    }

    /// file_name must be either an absolute path to the filesystem or a data URL.
    #[cfg(feature = "shell")]
    pub unsafe fn fetch_module_tree(
        referrer: Local<Module>,
        context: Local<Context>,
        module_specifier: *const basic_string<i8>,
        mut module_type: ModuleType,
    ) -> MaybeLocal<Module> {
        let isolate = Isolate::get_current();
        if matches!(module_type, ModuleType::WebAssembly) {
            throw_error::<67, 67>(
                isolate,
                rt::literal(b"d8: WebAssembly modules are only supported in source phase imports\0"),
            );
            return MaybeLocal::new();
        }
        rt::scoped!(CppGCManagedPtr<ModuleEmbedderData>, module_data = get_module_data_from_context(context));
        let mut source_text = MaybeLocal::<String>::new();
        rt::scoped!(UniquePtrMemoryMappedFile, raw_file = UniquePtrMemoryMappedFile::new());
        let mut found_in_bundle = false;
        if (*SHELL_OPTIONS.p()).bundle.to_bool() {
            rt::object!(
                lock_guard = ParkedMutexGuard::construct(
                    isolate::Isolate::main_thread_local_isolate(isolate as *mut isolate::Isolate),
                    LazyInstanceImplMutex::pointer::<8>(BUNDLE_MODULE_FILES_MUTEX.p())
                )
            );
            let it = UnorderedMapStringBasicStringString::find(BUNDLE_MODULE_FILES.p(), module_specifier);
            if !eq::<basic_string<i8>, basic_string<i8>>(
                it,
                UnorderedMapStringBasicStringString::end(BUNDLE_MODULE_FILES.p()),
            ) {
                source_text = String::new_from_utf8(
                    isolate,
                    <basic_string<i8>>::c_str(&raw const (*it.arrow()).second),
                    NewStringType::Normal,
                    -1,
                );
                found_in_bundle = true;
            }
        }
        if !found_in_bundle {
            if <basic_string<i8>>::starts_with_str(module_specifier, DATA_URL_PREFIX.p() as *const i8) {
                if <basic_string<i8>>::length(module_specifier) <= String::MAX_LENGTH as usize {
                    source_text = String::new_from_utf8(
                        isolate,
                        <basic_string<i8>>::c_str(module_specifier).add(21),
                        NewStringType::Normal,
                        -1,
                    );
                }
            } else if is_absolute_path(module_specifier) {
                if matches!(module_type, ModuleType::Bytes) {
                    UniquePtrMemoryMappedFile::assign_move::<(), ()>(
                        &raw mut raw_file,
                        &mut rt::scoped(Self::read_file_data(
                            isolate,
                            <basic_string<i8>>::c_str(module_specifier),
                            false,
                        ))
                        .0,
                    );
                } else {
                    source_text = Self::read_file_isolate(isolate, <basic_string<i8>>::c_str(module_specifier), false);
                    if source_text.is_empty() && (*SHELL_OPTIONS.p()).fuzzy_module_file_extensions.to_bool() {
                        let mut fallback_file_name = rt::room!(basic_string<i8>);
                        add_str_string(&raw mut fallback_file_name, module_specifier, c".js".as_ptr());
                        let _fallback_file_name = rt::guard(&raw mut fallback_file_name);
                        source_text = Self::read_file_isolate(
                            isolate,
                            <basic_string<i8>>::c_str(&raw const fallback_file_name),
                            false,
                        );
                        if source_text.is_empty() {
                            {
                                rt::temp!(t, basic_string<i8>);
                                add_str_string(t.p(), module_specifier, c".mjs".as_ptr());
                                <basic_string<i8>>::assign_move(&raw mut fallback_file_name, t.live());
                            }
                            source_text = Self::read_file_isolate(
                                isolate,
                                <basic_string<i8>>::c_str(&raw const fallback_file_name),
                                true,
                            );
                        }
                    }
                }
            } else {
                // Loading modules is only allowed for local absolute paths.
                rt::object!(msg = basic_ostringstream::construct());
                print_str(
                    print_string_view(
                        print_str(msg as *mut basic_ostream, c"d8: Reading module from ".as_ptr()),
                        truncate_for_error(<basic_string<i8>>::to_string_view(module_specifier)),
                    ),
                    c" is not supported.".as_ptr(),
                );
                if !referrer.base.base.is_empty() {
                    let mut referrer_specifier = rt::room!(basic_string<i8>);
                    ModuleEmbedderData::get_module_specifier(
                        &raw mut referrer_specifier,
                        CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data),
                        referrer,
                    );
                    let _referrer_specifier = rt::guard(&raw mut referrer_specifier);
                    print_string(
                        print_str(msg as *mut basic_ostream, c"\n    imported by ".as_ptr()),
                        &raw const referrer_specifier,
                    );
                }
                throw_error_string_view(isolate, basic_ostringstream::view(msg));
                return MaybeLocal::new();
            }
        }
        let mut resource_name = Local::<String>::new();
        if (matches!(module_type, ModuleType::Bytes) && !raw_file.to_bool())
            || (!matches!(module_type, ModuleType::Bytes) && source_text.is_empty())
            || !MaybeLocal::<String>::to_local(
                &String::new_from_utf8(isolate, <basic_string<i8>>::c_str(module_specifier), NewStringType::Normal, -1),
                &raw mut resource_name,
            )
        {
            rt::object!(msg = basic_ostringstream::construct());
            print_string_view(
                print_str(msg as *mut basic_ostream, c"d8: Error reading module from ".as_ptr()),
                truncate_for_error(<basic_string<i8>>::to_string_view(module_specifier)),
            );
            if !referrer.base.base.is_empty() {
                let mut referrer_specifier = rt::room!(basic_string<i8>);
                ModuleEmbedderData::get_module_specifier(
                    &raw mut referrer_specifier,
                    CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data),
                    referrer,
                );
                let _referrer_specifier = rt::guard(&raw mut referrer_specifier);
                {
                    rt::temp!(t, basic_string<i8>);
                    add_str(t.p(), c"\n    imported by ".as_ptr(), &raw const referrer_specifier);
                    print_string(msg as *mut basic_ostream, t.live());
                }
            }
            throw_error_string_view(isolate, basic_ostringstream::view(msg));
            return MaybeLocal::new();
        }
        let origin = create_script_origin(isolate, resource_name, ScriptType::Module);
        let mut module = Local::<Module>::new();
        if matches!(module_type, ModuleType::JavaScript) {
            let _source = rt::scoped(ScriptCompilerSource::with_origin(
                MaybeLocal::<String>::to_local_checked(&raw mut source_text),
                &raw const origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>(),
            ));
            if !MaybeLocal::<Module>::to_local(
                &Self::compile_source::<Module, { ScriptType::Module as i32 }>(
                    isolate,
                    context,
                    &ShellSource::from_string(MaybeLocal::<String>::to_local_checked(&raw mut source_text)),
                    &raw const origin,
                ),
                &raw mut module,
            ) {
                return MaybeLocal::new();
            }
            if matches!(
                ShellOptionsDisallowReassignment::<CodeCacheOptions, true>::to_code_cache_options(
                    &raw const (*SHELL_OPTIONS.p()).code_cache_options
                ),
                CodeCacheOptions::ProduceCache
            ) {
                let cached_data = ScriptCompiler::create_code_cache_unbound_module_script(
                    Module::get_unbound_module_script(Local::<Module>::arrow(&raw const module)),
                );
                Self::store_in_code_cache(
                    isolate,
                    Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&raw mut source_text)),
                    cached_data,
                    ScriptType::Module,
                );
                if !cached_data.is_null() {
                    CachedData::destroy(cached_data);
                    rt::operator_delete(cached_data as *mut rt::c_void);
                }
            } else if matches!(
                ShellOptionsDisallowReassignment::<CodeCacheOptions, true>::to_code_cache_options(
                    &raw const (*SHELL_OPTIONS.p()).code_cache_options
                ),
                CodeCacheOptions::ProduceCacheAfterExecute
            ) {
                VectorStringGlobalPairAllocator::emplace_back_move_8(
                    &raw mut (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data))
                        .modules_pending_code_cache,
                    &mut rt::scoped(Global::<String>::with_isolate(
                        isolate,
                        MaybeLocal::<String>::to_local_checked(&raw mut source_text),
                    ))
                    .0,
                    &mut rt::scoped(Global::<Module>::with_isolate(isolate, module)).0,
                );
            }
        } else if matches!(module_type, ModuleType::JSON) {
            let mut parsed_json = Local::<Value>::new();
            if !MaybeLocal::<Value>::to_local(
                &JSON::parse(
                    context,
                    MaybeLocal::<String>::to_local_checked(&raw mut source_text),
                    optional_2::<ScriptOrigin, OptionalMoveBaseScriptOrigin>::from_nullopt_t(NULLOPT),
                ),
                &raw mut parsed_json,
            ) {
                return MaybeLocal::new();
            }
            let mut export_names =
                to_array::<*mut [Local<String>; 1], Local<String>>(&mut [MaybeLocal::<String>::to_local_checked(
                    &mut String::new_from_utf8(isolate, c"default".as_ptr(), NewStringType::Normal, -1),
                )]);
            module = Module::create_synthetic_module(
                isolate,
                resource_name,
                &SpanStringLocalConst::from_array_2::<1>(&raw mut export_names),
                Some(Self::json_module_evaluation_steps_plain),
                Local::<Data>::from_local_value(parsed_json),
            );
        } else if matches!(module_type, ModuleType::Text) {
            let mut export_names =
                to_array::<*mut [Local<String>; 1], Local<String>>(&mut [MaybeLocal::<String>::to_local_checked(
                    &mut String::new_from_utf8(isolate, c"default".as_ptr(), NewStringType::Normal, -1),
                )]);
            module = Module::create_synthetic_module(
                isolate,
                resource_name,
                &SpanStringLocalConst::from_array_2::<1>(&raw mut export_names),
                Some(Self::text_module_evaluation_steps_plain),
                Local::<Data>::from_local(MaybeLocal::<String>::to_local_checked(&raw mut source_text)),
            );
        } else if matches!(module_type, ModuleType::Bytes) {
            rt::check!(raw_file.to_bool(), v8_fatal, c"raw_file");
            let object = raw_file.arrow() as *const MemoryMappedFile;
            let buffer = ArrayBuffer::make_usize(
                isolate,
                PosixMemoryMappedFile::size(object as *const PosixMemoryMappedFile),
                BackingStoreInitializationMode::ZeroInitialized,
            );
            let object_2 = raw_file.arrow() as *const MemoryMappedFile;
            if PosixMemoryMappedFile::size(object_2 as *const PosixMemoryMappedFile) > 0 {
                rt::memcpy(
                    BackingStore::data(
                        rt::scoped(ArrayBufferBase::get_backing_store(
                            Local::<ArrayBuffer>::arrow(&raw const buffer) as *mut ArrayBufferBase
                        ))
                        .0
                        .arrow(),
                    ),
                    {
                        let object_3 = raw_file.arrow() as *const MemoryMappedFile;
                        PosixMemoryMappedFile::memory(object_3 as *const PosixMemoryMappedFile)
                    },
                    {
                        let object_3 = raw_file.arrow() as *const MemoryMappedFile;
                        PosixMemoryMappedFile::size(object_3 as *const PosixMemoryMappedFile)
                    },
                );
            }
            let i_buffer = Utils::open_direct_handle_array_buffer(Local::<ArrayBuffer>::deref(&raw const buffer));
            JSArrayBuffer::make_immutable(i_buffer.arrow().arrow().arrow(), isolate as *mut isolate::Isolate);
            let uint8_array = Uint8Array::make(Local::<ArrayBufferBase>::from_local_array_buffer(buffer), 0, {
                let object_3 = raw_file.arrow() as *const MemoryMappedFile;
                PosixMemoryMappedFile::size(object_3 as *const PosixMemoryMappedFile)
            });
            let mut export_names =
                to_array::<*mut [Local<String>; 1], Local<String>>(&mut [MaybeLocal::<String>::to_local_checked(
                    &mut String::new_from_utf8(isolate, c"default".as_ptr(), NewStringType::Normal, -1),
                )]);
            module = Module::create_synthetic_module(
                isolate,
                resource_name,
                &SpanStringLocalConst::from_array_2::<1>(&raw mut export_names),
                Some(Self::bytes_module_evaluation_steps_plain),
                Local::<Data>::from_local_uint8_array(uint8_array),
            );
        } else {
            unreachable!();
        }
        let module_map_inserted: PairStringPairValueTypeTreeIteratorMapIteratorModule = {
            rt::temp!(t, PairStringBasicStringModuleType);
            rt::temp!(t_2, Global<Module>);
            rt::temp!(t_3, PairStringPairConstModule);
            MapModuleStringPair::insert(
                &raw mut (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data)).module_map,
                {
                    make_pair_move_2::<PairStringBasicStringModuleType, Global<Module>, *mut Global<Module>>(
                        t_3.p(),
                        {
                            make_pair_3::<basic_string<i8>, ModuleType, *const basic_string<i8>>(
                                t.p(),
                                module_specifier,
                                &raw mut module_type,
                            );
                            t.live()
                        },
                        {
                            *t_2.p() = Global::<Module>::with_isolate(isolate, module);
                            t_2.live()
                        },
                    );
                    t_3.live()
                },
            )
        };
        check!(module_map_inserted.second, c"module_map_inserted.second");
        VectorStringPairValueTypeTreeIteratorMapIteratorAllocator::push_back(
            &raw mut (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data)).inserted_modules,
            module_map_inserted.first,
        );
        let module_to_specifier_map_inserted: PairModuleGlobalHashValueTypeHashNodePtrHashIteratorHashMapIterator = {
            rt::temp!(t, Global<Module>);
            rt::temp!(t_2, PairModuleGlobalConst);
            UnorderedMapStringBasicStringModule::insert(
                &raw mut (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data)).module_to_specifier_map,
                {
                    make_pair_move_2::<Global<Module>, basic_string<i8>, *const basic_string<i8>>(
                        t_2.p(),
                        {
                            *t.p() = Global::<Module>::with_isolate(isolate, module);
                            t.live()
                        },
                        module_specifier,
                    );
                    t_2.live()
                },
            )
        };
        check!(module_to_specifier_map_inserted.second, c"module_to_specifier_map_inserted.second");
        rt::object!(basic_string<i8>, dir_name = self::dir_name(module_specifier));
        let mut result = MaybeLocal::<Module>::from_local(module);
        let module_requests = Module::get_module_requests(Local::<Module>::arrow(&raw const module));
        let mut i: i32 = 0;
        let length = FixedArray::length(Local::<FixedArray>::arrow(&raw const module_requests));
        'outer: while i < length {
            'next: {
                let module_request =
                    FixedArray::get(Local::<FixedArray>::arrow(&raw const module_requests), i).as_module_request();
                rt::object!(
                    basic_string<i8>,
                    specifier = to_stl_string(
                        isolate,
                        ModuleRequest::get_specifier(Local::<ModuleRequest>::arrow(&raw const module_request))
                    )
                );
                rt::object!(basic_string<i8>, normalized_specifier = normalize_module_specifier(specifier, dir_name));
                let import_attributes =
                    ModuleRequest::get_import_attributes(Local::<ModuleRequest>::arrow(&raw const module_request));
                let mut request_module_type = ModuleEmbedderData::module_type_from_import_specifier_and_attributes(
                    normalized_specifier,
                    import_attributes,
                    true,
                );
                if matches!(request_module_type, ModuleType::Invalid) {
                    throw_error::<33, 33>(isolate, rt::literal(b"Invalid module type was asserted\0"));
                    result = MaybeLocal::<Module>::new();
                    break 'outer;
                }
                if matches!(
                    ModuleRequest::get_phase(Local::<ModuleRequest>::arrow(&raw const module_request)),
                    ModuleImportPhase::Source
                ) {
                    if {
                        rt::temp!(t, PairStringBasicStringModuleType);
                        MapObject::count(
                            &raw const (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data))
                                .module_source_map,
                            {
                                make_pair_string::<ModuleType>(
                                    t.p(),
                                    normalized_specifier,
                                    &raw mut request_module_type,
                                );
                                t.live()
                            },
                        ) != 0
                    } {
                        break 'next;
                    }
                    if Self::fetch_module_source(module, context, normalized_specifier, request_module_type).is_empty()
                    {
                        result = MaybeLocal::<Module>::new();
                        break 'outer;
                    }
                } else {
                    if {
                        rt::temp!(t, PairStringBasicStringModuleType);
                        MapModuleStringPair::count(
                            &raw const (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data)).module_map,
                            {
                                make_pair_string::<ModuleType>(
                                    t.p(),
                                    normalized_specifier,
                                    &raw mut request_module_type,
                                );
                                t.live()
                            },
                        ) != 0
                    } {
                        break 'next;
                    }
                    if Self::fetch_module_tree(module, context, normalized_specifier, request_module_type).is_empty() {
                        result = MaybeLocal::<Module>::new();
                        break 'outer;
                    }
                }
            }
            i += 1;
        }
        if referrer.base.base.is_empty() {
            if result.is_empty() {
                let range =
                    &raw mut (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data)).inserted_modules;
                for it in rt::values(
                    VectorStringPairValueTypeTreeIteratorMapIteratorAllocator::begin(range).__i,
                    VectorStringPairValueTypeTreeIteratorMapIteratorAllocator::end(range).__i,
                ) {
                    UnorderedMapStringBasicStringModule::erase(
                        &raw mut (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data))
                            .module_to_specifier_map,
                        &raw const (*__map_iterator::<TreeIteratorModuleStringPairValueType>::arrow(&raw const it))
                            .second,
                    );
                    MapModuleStringPair::erase_tree_iterator_string(
                        &raw mut (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data)).module_map,
                        it,
                    );
                }
            }
            VectorStringPairValueTypeTreeIteratorMapIteratorAllocator::clear(
                &raw mut (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data)).inserted_modules,
            );
        }
        result
    }

    pub unsafe fn json_module_evaluation_steps(context: Local<Context>, module: Local<Module>) -> MaybeLocal<Promise> {
        let isolate = Isolate::get_current();
        let json_value =
            Module::get_synthetic_module_host_defined_options(Local::<Module>::arrow(&raw const module)).as_value();
        rt::object!(try_catch = TryCatch::construct(isolate));
        let result = Module::set_synthetic_module_export(
            Local::<Module>::arrow(&raw const module),
            isolate,
            String::new_from_utf8_literal_with_type::<8, 8>(
                isolate,
                rt::literal(b"default\0"),
                NewStringType::Internalized,
            ),
            json_value,
        );
        // Setting the default export should never fail.
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(
            !result.is_nothing() && Maybe::<bool>::from_just(&raw const result),
            c"!result.IsNothing() && result.FromJust()"
        );
        let resolver = MaybeLocal::<PromiseResolver>::to_local_checked(&mut PromiseResolver::make(context));
        Maybe::<bool>::to_checked(&PromiseResolver::resolve(
            Local::<PromiseResolver>::arrow(&raw const resolver),
            context,
            Local::<Value>::from_local_primitive(undefined(isolate)),
        ));
        MaybeLocal::from_local(PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(&raw const resolver)))
    }

    pub unsafe fn text_module_evaluation_steps(context: Local<Context>, module: Local<Module>) -> MaybeLocal<Promise> {
        let isolate = Isolate::get_current();
        let text_value =
            Module::get_synthetic_module_host_defined_options(Local::<Module>::arrow(&raw const module)).as_value();
        rt::object!(try_catch = TryCatch::construct(isolate));
        let result = Module::set_synthetic_module_export(
            Local::<Module>::arrow(&raw const module),
            isolate,
            String::new_from_utf8_literal_with_type::<8, 8>(
                isolate,
                rt::literal(b"default\0"),
                NewStringType::Internalized,
            ),
            text_value,
        );
        // Setting the default export should never fail.
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(
            !result.is_nothing() && Maybe::<bool>::from_just(&raw const result),
            c"!result.IsNothing() && result.FromJust()"
        );
        let resolver = MaybeLocal::<PromiseResolver>::to_local_checked(&mut PromiseResolver::make(context));
        Maybe::<bool>::to_checked(&PromiseResolver::resolve(
            Local::<PromiseResolver>::arrow(&raw const resolver),
            context,
            Local::<Value>::from_local_primitive(undefined(isolate)),
        ));
        MaybeLocal::from_local(PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(&raw const resolver)))
    }

    pub unsafe fn bytes_module_evaluation_steps(context: Local<Context>, module: Local<Module>) -> MaybeLocal<Promise> {
        let isolate = Isolate::get_current();
        let bytes_value =
            Module::get_synthetic_module_host_defined_options(Local::<Module>::arrow(&raw const module)).as_value();
        rt::object!(try_catch = TryCatch::construct(isolate));
        let result = Module::set_synthetic_module_export(
            Local::<Module>::arrow(&raw const module),
            isolate,
            String::new_from_utf8_literal_with_type::<8, 8>(
                isolate,
                rt::literal(b"default\0"),
                NewStringType::Internalized,
            ),
            bytes_value,
        );
        // Setting the default export should never fail.
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(
            !result.is_nothing() && Maybe::<bool>::from_just(&raw const result),
            c"!result.IsNothing() && result.FromJust()"
        );
        let resolver = MaybeLocal::<PromiseResolver>::to_local_checked(&mut PromiseResolver::make(context));
        Maybe::<bool>::to_checked(&PromiseResolver::resolve(
            Local::<PromiseResolver>::arrow(&raw const resolver),
            context,
            Local::<Value>::from_local_primitive(undefined(isolate)),
        ));
        MaybeLocal::from_local(PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(&raw const resolver)))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DynamicImportData {
    pub isolate: *mut Isolate,
    /// The initiating context. It can be the Realm created by d8, or the context
    /// created by ShadowRealm built-in.
    pub context: Global<Context>,
    pub referrer: Global<Value>,
    pub specifier: Global<String>,
    pub phase: ModuleImportPhase,
    pub import_attributes: Global<FixedArray>,
    pub resolver: Global<PromiseResolver>,
}

impl DynamicImportData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Global::<PromiseResolver>::destroy(&raw mut (*this).resolver);
        Global::<FixedArray>::destroy(&raw mut (*this).import_attributes);
        Global::<String>::destroy(&raw mut (*this).specifier);
        Global::<Value>::destroy(&raw mut (*this).referrer);
        Global::<Context>::destroy(&raw mut (*this).context);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate_: *mut Isolate,
        context_: Local<Context>,
        referrer_: Local<Value>,
        specifier_: Local<String>,
        phase_: ModuleImportPhase,
        import_attributes_: Local<FixedArray>,
        resolver_: Local<PromiseResolver>,
    ) {
        (*this).isolate = isolate_;
        (*this).context = Global::<Context>::new();
        (*this).referrer = Global::<Value>::new();
        (*this).specifier = Global::<String>::new();
        (*this).phase = phase_;
        (*this).import_attributes = Global::<FixedArray>::new();
        (*this).resolver = Global::<PromiseResolver>::new();
        PersistentBase::<Context>::reset_with_isolate(
            &raw mut (*this).context.base,
            (*this).isolate,
            &raw const context_,
        );
        PersistentBase::<Value>::reset_with_isolate(
            &raw mut (*this).referrer.base,
            (*this).isolate,
            &raw const referrer_,
        );
        PersistentBase::<String>::reset_with_isolate(
            &raw mut (*this).specifier.base,
            (*this).isolate,
            &raw const specifier_,
        );
        PersistentBase::<FixedArray>::reset_with_isolate(
            &raw mut (*this).import_attributes.base,
            (*this).isolate,
            &raw const import_attributes_,
        );
        PersistentBase::<PromiseResolver>::reset_with_isolate(
            &raw mut (*this).resolver.base,
            (*this).isolate,
            &raw const resolver_,
        );
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ModuleResolutionDataIndex {
    Resolver = 0,
    NamespaceOrSource = 1,
}

impl Shell {
    #[cfg(feature = "shell")]
    pub unsafe fn module_resolution_success_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let module_resolution_data = FunctionCallbackInfo::<Value>::data_v2(info).as_value().as_array();
        let context = Isolate::get_current_context(isolate);
        let resolver = MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
            Local::<Array>::arrow(&raw const module_resolution_data) as *mut Object,
            context,
            ModuleResolutionDataIndex::Resolver as u32,
        ))
        .as_promise_resolver();
        let namespace_or_source = MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
            Local::<Array>::arrow(&raw const module_resolution_data) as *mut Object,
            context,
            ModuleResolutionDataIndex::NamespaceOrSource as u32,
        ));
        let data = PerIsolateData::get(isolate);
        let realm = PersistentBase::<Context>::get(
            &raw const (*VectorRealm::index(&raw mut (*data).realms, (*data).realm_current as usize)).context.base,
            isolate,
        );
        rt::object!(context_scope = ContextScope::construct(realm));
        Maybe::<bool>::to_checked(&PromiseResolver::resolve(
            Local::<PromiseResolver>::arrow(&raw const resolver),
            realm,
            namespace_or_source,
        ));
    }

    #[cfg(feature = "shell")]
    pub unsafe fn module_resolution_failure_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let module_resolution_data = FunctionCallbackInfo::<Value>::data_v2(info).as_value().as_array();
        let context = Isolate::get_current_context(isolate);
        let resolver = MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
            Local::<Array>::arrow(&raw const module_resolution_data) as *mut Object,
            context,
            ModuleResolutionDataIndex::Resolver as u32,
        ))
        .as_promise_resolver();
        let data = PerIsolateData::get(isolate);
        let realm = PersistentBase::<Context>::get(
            &raw const (*VectorRealm::index(&raw mut (*data).realms, (*data).realm_current as usize)).context.base,
            isolate,
        );
        rt::object!(context_scope = ContextScope::construct(realm));
        Maybe::<bool>::to_checked(&PromiseResolver::reject(
            Local::<PromiseResolver>::arrow(&raw const resolver),
            realm,
            FunctionCallbackInfo::<Value>::index(info, 0),
        ));
    }

    #[cfg(feature = "shell")]
    pub unsafe fn host_import_module_dynamically(
        context: Local<Context>,
        host_defined_options: Local<Data>,
        resource_name: Local<Value>,
        specifier: Local<String>,
        import_attributes: Local<FixedArray>,
    ) -> MaybeLocal<Promise> {
        Self::host_import_module_with_phase_dynamically(
            context,
            host_defined_options,
            resource_name,
            specifier,
            ModuleImportPhase::Evaluation,
            import_attributes,
        )
    }

    #[cfg(feature = "shell")]
    pub unsafe fn host_import_module_dynamically_plain(
        p0: usize,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> MaybeLocal<Promise> {
        Self::host_import_module_dynamically(
            rt::same_bytes(p0),
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    #[cfg(feature = "shell")]
    pub unsafe fn host_import_module_with_phase_dynamically(
        context: Local<Context>,
        host_defined_options: Local<Data>,
        resource_name: Local<Value>,
        specifier: Local<String>,
        phase: ModuleImportPhase,
        import_attributes: Local<FixedArray>,
    ) -> MaybeLocal<Promise> {
        let isolate = Isolate::get_current();
        let maybe_resolver = PromiseResolver::make(context);
        let mut resolver = Local::<PromiseResolver>::new();
        if !MaybeLocal::<PromiseResolver>::to_local(&raw const maybe_resolver, &raw mut resolver) {
            return MaybeLocal::new();
        }
        if !Value::is_null(Local::<Value>::arrow(&raw const resource_name))
            && !is_valid_host_defined_options(context, host_defined_options, resource_name)
        {
            Maybe::<bool>::to_checked(&PromiseResolver::reject(
                Local::<PromiseResolver>::arrow(&raw const resolver),
                context,
                Exception::type_error(
                    String::new_from_utf8_literal_with_type::<29, 29>(
                        isolate,
                        rt::literal(b"Invalid host defined options\0"),
                        NewStringType::Normal,
                    ),
                    Local::<Value>::new(),
                ),
            ));
            return MaybeLocal::from_local(PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(
                &raw const resolver,
            )));
        }
        let microtask_queue = Context::get_microtask_queue(Local::<Context>::arrow(&raw const context));
        if microtask_queue.is_null() {
            // The context is detached, so we reject the import.
            Maybe::<bool>::to_checked(&PromiseResolver::reject(
                Local::<PromiseResolver>::arrow(&raw const resolver),
                context,
                Exception::error(
                    String::new_from_utf8_literal_with_type::<46, 46>(
                        isolate,
                        rt::literal(b"Cannot import module from an inactive context\0"),
                        NewStringType::Normal,
                    ),
                    Local::<Value>::new(),
                ),
            ));
            return MaybeLocal::from_local(PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(
                &raw const resolver,
            )));
        }
        let data = rt::operator_new(size_of::<DynamicImportData>()) as *mut DynamicImportData;
        DynamicImportData::construct(
            data,
            isolate,
            context,
            resource_name,
            specifier,
            phase,
            import_attributes,
            resolver,
        );
        PerIsolateData::add_dynamic_import_data(PerIsolateData::get(isolate), data);
        microtask_queue::MicrotaskQueue::enqueue_microtask_isolate_fn_data(
            microtask_queue as *mut microtask_queue::MicrotaskQueue,
            isolate,
            Some(Self::do_host_import_module_dynamically_plain),
            Local::<Data>::from_local_external(External::make(
                isolate,
                data as *mut rt::c_void,
                EXTERNAL_POINTER_TYPE_TAG_DEFAULT,
            )),
        );
        MaybeLocal::from_local(PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(&raw const resolver)))
    }

    #[cfg(feature = "shell")]
    pub unsafe fn host_import_module_with_phase_dynamically_plain(
        p0: usize,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: i32,
        p5: usize,
    ) -> MaybeLocal<Promise> {
        Self::host_import_module_with_phase_dynamically(
            rt::same_bytes(p0),
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            ModuleImportPhase::module_import_phase(p4),
            rt::same_bytes(p5),
        )
    }

    #[cfg(feature = "shell")]
    pub unsafe fn host_initialize_import_meta_object(
        context: Local<Context>,
        module: Local<Module>,
        meta: Local<Object>,
    ) {
        let isolate = Isolate::get_current();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(CppGCManagedPtr<ModuleEmbedderData>, module_data = get_module_data_from_context(context));
        let mut specifier = rt::room!(basic_string<i8>);
        ModuleEmbedderData::get_module_specifier(
            &raw mut specifier,
            CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data),
            module,
        );
        let _specifier = rt::guard(&raw mut specifier);
        let url_key = String::new_from_utf8_literal_with_type::<4, 4>(
            isolate,
            rt::literal(b"url\0"),
            NewStringType::Internalized,
        );
        let url = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            <basic_string<i8>>::c_str(&raw const specifier),
            NewStringType::Normal,
            -1,
        ));
        Maybe::<bool>::to_checked(&Object::create_data_property(
            Local::<Object>::arrow(&raw const meta),
            context,
            Local::<Name>::from_local(url_key),
            Local::<Value>::from_local(url),
        ));
    }

    #[cfg(feature = "shell")]
    pub unsafe fn host_initialize_import_meta_object_plain(p0: usize, p1: usize, p2: usize) {
        Self::host_initialize_import_meta_object(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
    }

    #[cfg(feature = "shell")]
    pub unsafe fn host_create_shadow_realm_context(initiator_context: Local<Context>) -> MaybeLocal<Context> {
        let isolate = Isolate::get_current();
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        if context.base.base.is_empty() {
            throw_error::<37, 37>(isolate, rt::literal(b"Failed to create ShadowRealm context\0"));
            return MaybeLocal::new();
        }
        rt::scoped!(CppGCManagedPtr<ModuleEmbedderData>, shadow_realm_data = initialize_module_embedder_data(context));
        rt::scoped!(
            CppGCManagedPtr<ModuleEmbedderData>,
            initiator_data = get_module_data_from_context(initiator_context)
        );
        // ShadowRealms are synchronously accessible and are always in the same origin
        // as the initiator context.
        Context::set_security_token(
            Local::<Context>::arrow(&raw const context),
            Context::get_security_token(Local::<Context>::arrow(&raw const initiator_context)),
        );
        <basic_string<i8>>::assign_str_str_2(
            &raw mut (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut shadow_realm_data)).origin,
            &raw const (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut initiator_data)).origin,
        );
        MaybeLocal::from_local(context)
    }

    #[cfg(feature = "shell")]
    pub unsafe fn host_create_shadow_realm_context_plain(p0: usize) -> MaybeLocal<Context> {
        Self::host_create_shadow_realm_context(rt::same_bytes(p0))
    }
}

#[cfg(feature = "shell")]
pub unsafe fn reject_promise_if_execution_is_not_terminating(
    isolate: *mut Isolate,
    realm: Local<Context>,
    resolver: Local<PromiseResolver>,
    try_catch: *const TryCatch,
) {
    check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    if Isolate::is_execution_terminating(isolate) {
        Shell::report_exception(isolate, try_catch);
        // Re-request terminate execution as it's been cleared, so
        // Shell::finish_executing doesn't waste time draining all enqueued tasks
        // and microtasks.
        Isolate::terminate_execution(isolate);
    } else {
        Maybe::<bool>::to_checked(&PromiseResolver::reject(
            Local::<PromiseResolver>::arrow(&raw const resolver),
            realm,
            TryCatch::exception(try_catch),
        ));
    }
}

#[cfg(feature = "shell")]
pub unsafe fn chain_dynamic_import_promise(
    isolate: *mut Isolate,
    realm: Local<Context>,
    resolver: Local<PromiseResolver>,
    result_promise: Local<Promise>,
    namespace_or_source: Local<Value>,
) -> Maybe<bool> {
    let module_resolution_data = Array::make(isolate, 0);
    if Object::set_prototype(
        Local::<Array>::arrow(&raw const module_resolution_data) as *mut Object,
        realm,
        Local::<Value>::from_local_primitive(null(isolate)),
    )
    .is_nothing()
    {
        return nothing_bool();
    }
    if Object::set_u32(
        Local::<Array>::arrow(&raw const module_resolution_data) as *mut Object,
        realm,
        ModuleResolutionDataIndex::Resolver as u32,
        Local::<Value>::from_local_promise_resolver(resolver),
    )
    .is_nothing()
    {
        return nothing_bool();
    }
    if Object::set_u32(
        Local::<Array>::arrow(&raw const module_resolution_data) as *mut Object,
        realm,
        ModuleResolutionDataIndex::NamespaceOrSource as u32,
        namespace_or_source,
    )
    .is_nothing()
    {
        return nothing_bool();
    }
    let mut callback_success = Local::<Function>::new();
    if !MaybeLocal::<Function>::to_local(
        &Function::make(
            realm,
            Some(Shell::module_resolution_success_callback),
            Local::<Data>::from_local_array(module_resolution_data),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        ),
        &raw mut callback_success,
    ) {
        return nothing_bool();
    }
    let mut callback_failure = Local::<Function>::new();
    if !MaybeLocal::<Function>::to_local(
        &Function::make(
            realm,
            Some(Shell::module_resolution_failure_callback),
            Local::<Data>::from_local_array(module_resolution_data),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        ),
        &raw mut callback_failure,
    ) {
        return nothing_bool();
    }
    if Promise::then_with_on_rejected(
        Local::<Promise>::arrow(&raw const result_promise),
        realm,
        callback_success,
        callback_failure,
    )
    .is_empty()
    {
        return nothing_bool();
    }
    just_move::<bool>(true)
}

impl Shell {
    /// Data is of type DynamicImportData* wrapped in v8::External.
    #[cfg(feature = "shell")]
    pub unsafe fn do_host_import_module_dynamically(data: Local<Data>) {
        let current_isolate = isolate::Isolate::Current() as *mut Isolate;
        let raw_data =
            External::value(Local::<External>::arrow(&data.as_external()), EXTERNAL_POINTER_TYPE_TAG_DEFAULT);
        let import_data = PerIsolateData::lookup_import_data(PerIsolateData::get(current_isolate), raw_data);
        let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>(current_isolate, (*import_data).isolate);
        rt::check!(_cmp, v8_fatal, c"current_isolate == import_data->isolate");
        let isolate = (*import_data).isolate;
        rt::scoped!(Global<Context>, global_realm = Global::<Context>::new());
        rt::scoped!(Global<PromiseResolver>, global_resolver = Global::<PromiseResolver>::new());
        rt::scoped!(Global<Promise>, global_result_promise = Global::<Promise>::new());
        rt::scoped!(Global<Value>, global_namespace_or_source = Global::<Value>::new());
        rt::object!(try_catch = TryCatch::construct(isolate));
        TryCatch::set_verbose(try_catch, true);
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let realm = PersistentBase::<Context>::get(&raw const (*import_data).context.base, isolate);
            let referrer = PersistentBase::<Value>::get(&raw const (*import_data).referrer.base, isolate);
            let v8_specifier = PersistentBase::<String>::get(&raw const (*import_data).specifier.base, isolate);
            let phase = (*import_data).phase;
            let import_attributes =
                PersistentBase::<FixedArray>::get(&raw const (*import_data).import_attributes.base, isolate);
            let resolver = PersistentBase::<PromiseResolver>::get(&raw const (*import_data).resolver.base, isolate);
            PersistentBase::<Context>::reset_with_isolate(&raw mut global_realm.base, isolate, &raw const realm);
            PersistentBase::<PromiseResolver>::reset_with_isolate(
                &raw mut global_resolver.base,
                isolate,
                &raw const resolver,
            );
            PerIsolateData::delete_dynamic_import_data(PerIsolateData::get(isolate), import_data);
            rt::object!(context_scope = ContextScope::construct(realm));
            rt::object!(basic_string<i8>, specifier = to_stl_string(isolate, v8_specifier));
            let mut module_type = ModuleEmbedderData::module_type_from_import_specifier_and_attributes(
                specifier,
                import_attributes,
                false,
            );
            if matches!(module_type, ModuleType::Invalid) {
                throw_error::<33, 33>(isolate, rt::literal(b"Invalid module type was asserted\0"));
                reject_promise_if_execution_is_not_terminating(isolate, realm, resolver, try_catch);
                return;
            }
            rt::scoped!(CppGCManagedPtr<ModuleEmbedderData>, module_data = get_module_data_from_context(realm));
            let mut source_url = rt::room!(basic_string<i8>);
            if Value::is_null(Local::<Value>::arrow(&raw const referrer)) {
                <basic_string<i8>>::construct_copy(
                    &raw mut source_url,
                    &raw const (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data)).origin,
                );
            } else {
                to_stl_string(&raw mut source_url, isolate, referrer.as_string());
            }
            let _source_url = rt::guard(&raw mut source_url);
            rt::local!(dir_name, basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                normalize_module_specifier(t_2.p(), &raw const source_url, {
                    get_working_directory(t.p());
                    t.live()
                });
                self::dir_name(dir_name, t_2.live());
            }
            let _dir_name = rt::guard(dir_name);
            rt::object!(basic_string<i8>, absolute_path = normalize_module_specifier(specifier, dir_name));
            match phase {
                ModuleImportPhase::Source => 'switch: {
                    let mut module_source = Local::<Object>::new();
                    let module_it: __map_iterator<TreeIteratorObject> = {
                        rt::temp!(t, PairStringBasicStringModuleType);
                        MapObject::find(
                            &raw mut (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data))
                                .module_source_map,
                            {
                                make_pair_string::<ModuleType>(t.p(), absolute_path, &raw mut module_type);
                                t.live()
                            },
                        )
                    };
                    if ne::<
                        PairStringBasicStringModuleType,
                        Global<Object>,
                        __tree_node<ValueTypeObject, PairStringPairConstObject>,
                    >(
                        module_it,
                        MapObject::end(
                            &raw mut (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data))
                                .module_source_map,
                        ),
                    ) {
                        module_source = PersistentBase::<Object>::get(
                            &raw mut (*__map_iterator::<TreeIteratorObject>::arrow(&raw const module_it)).second
                                as *const PersistentBase<Object>,
                            isolate,
                        );
                    } else if !MaybeLocal::<Object>::to_local(
                        &Self::fetch_module_source(Local::<Module>::new(), realm, absolute_path, module_type),
                        &raw mut module_source,
                    ) {
                        break 'switch;
                    }
                    let module_resolver =
                        MaybeLocal::<PromiseResolver>::to_local_checked(&mut PromiseResolver::make(realm));
                    Maybe::<bool>::to_checked(&PromiseResolver::resolve(
                        Local::<PromiseResolver>::arrow(&raw const module_resolver),
                        realm,
                        Local::<Value>::from_local_object(module_source),
                    ));
                    PersistentBase::<Value>::reset_with_isolate_2::<Object>(
                        &raw mut global_namespace_or_source.base,
                        isolate,
                        &raw const module_source,
                    );
                    PersistentBase::<Promise>::reset_with_isolate(
                        &raw mut global_result_promise.base,
                        isolate,
                        &PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(&raw const module_resolver)),
                    );
                }
                ModuleImportPhase::Defer | ModuleImportPhase::Evaluation => 'switch: {
                    let mut root_module = Local::<Module>::new();
                    let module_it: __map_iterator<TreeIteratorModuleStringPairValueType> = {
                        rt::temp!(t, PairStringBasicStringModuleType);
                        MapModuleStringPair::find(
                            &raw mut (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data)).module_map,
                            {
                                make_pair_string::<ModuleType>(t.p(), absolute_path, &raw mut module_type);
                                t.live()
                            },
                        )
                    };
                    if ne::<
                        PairStringBasicStringModuleType,
                        Global<Module>,
                        __tree_node<ValueTypeModuleStringPair, PairStringPairConstModule>,
                    >(
                        module_it,
                        MapModuleStringPair::end(
                            &raw mut (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data)).module_map,
                        ),
                    ) {
                        root_module = PersistentBase::<Module>::get(
                            &raw mut (*__map_iterator::<TreeIteratorModuleStringPairValueType>::arrow(
                                &raw const module_it,
                            ))
                            .second as *const PersistentBase<Module>,
                            isolate,
                        );
                    } else if !MaybeLocal::<Module>::to_local(
                        &Self::fetch_module_tree(Local::<Module>::new(), realm, absolute_path, module_type),
                        &raw mut root_module,
                    ) {
                        break 'switch;
                    }
                    if Module::instantiate_module_2(
                        Local::<Module>::arrow(&raw const root_module),
                        realm,
                        Some(resolve_module_callback_plain),
                        Some(resolve_module_source_callback_plain),
                    )
                    .from_maybe(&false)
                    {
                        if matches!(phase, ModuleImportPhase::Evaluation) {
                            let mut maybe_result = MaybeLocal::<Value>::from_maybe_local::<Promise>(Module::evaluate(
                                Local::<Module>::arrow(&raw const root_module),
                                realm,
                            ));
                            if maybe_result.is_empty() {
                                break 'switch;
                            }
                            PersistentBase::<Promise>::reset_with_isolate(
                                &raw mut global_result_promise.base,
                                isolate,
                                &MaybeLocal::<Value>::to_local_checked(&raw mut maybe_result).as_promise(),
                            );
                            PersistentBase::<Value>::reset_with_isolate(
                                &raw mut global_namespace_or_source.base,
                                isolate,
                                &Module::get_module_namespace(Local::<Module>::arrow(&raw const root_module), phase),
                            );
                        } else {
                            let mut maybe_result =
                                MaybeLocal::<Value>::from_maybe_local::<Promise>(Module::evaluate_for_import_defer(
                                    Local::<Module>::arrow(&raw const root_module),
                                    realm,
                                ));
                            if maybe_result.is_empty() {
                                break 'switch;
                            }
                            PersistentBase::<Promise>::reset_with_isolate(
                                &raw mut global_result_promise.base,
                                isolate,
                                &MaybeLocal::<Value>::to_local_checked(&raw mut maybe_result).as_promise(),
                            );
                            PersistentBase::<Value>::reset_with_isolate(
                                &raw mut global_namespace_or_source.base,
                                isolate,
                                &Module::get_module_namespace(Local::<Module>::arrow(&raw const root_module), phase),
                            );
                        }
                    }
                }
            }
        }
        if global_result_promise.base.base.is_empty() {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let realm = PersistentBase::<Context>::get(&raw const global_realm.base, isolate);
            let resolver = PersistentBase::<PromiseResolver>::get(&raw const global_resolver.base, isolate);
            reject_promise_if_execution_is_not_terminating(isolate, realm, resolver, try_catch);
            return;
        }
        {
            // This method is invoked from a microtask, where in general we may have
            // a non-trivial stack. Emptying the message queue below may trigger the
            // execution of a stackless GC. We need to override the embedder stack
            // state, to force scanning the stack, if this happens.
            let heap = isolate::Isolate::heap(isolate as *mut isolate::Isolate);
            rt::object!(
                scope = EmbedderStackStateScope::construct(
                    heap,
                    EmbedderStackStateOrigin::ExplicitInvocation,
                    EmbedderStackState::MayContainHeapPointers
                )
            );
            Self::empty_message_queues(isolate);
        }
        // Setup callbacks, and then chain them to the result promise.
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let realm = PersistentBase::<Context>::get(&raw const global_realm.base, isolate);
        let resolver = PersistentBase::<PromiseResolver>::get(&raw const global_resolver.base, isolate);
        let result_promise = PersistentBase::<Promise>::get(&raw const global_result_promise.base, isolate);
        let namespace_or_source = PersistentBase::<Value>::get(&raw const global_namespace_or_source.base, isolate);
        rt::object!(context_scope = ContextScope::construct(realm));
        // Chaining the promise generally does not throw, but execution may be
        // terminating (e.g. when within a worker being terminated). Check the return
        // value to display a helpful message.
        if chain_dynamic_import_promise(isolate, realm, resolver, result_promise, namespace_or_source).is_nothing() {
            reject_promise_if_execution_is_not_terminating(isolate, realm, resolver, try_catch);
        }
    }

    #[cfg(feature = "shell")]
    pub unsafe fn produce_module_code_cache_after_execute(isolate: *mut Isolate) {
        if !matches!(
            ShellOptionsDisallowReassignment::<CodeCacheOptions, true>::to_code_cache_options(
                &raw const (*SHELL_OPTIONS.p()).code_cache_options
            ),
            CodeCacheOptions::ProduceCacheAfterExecute
        ) || Isolate::is_execution_terminating(isolate)
        {
            return;
        }
        let data = PerIsolateData::get(isolate);
        let realm = PersistentBase::<Context>::get(
            &raw const (*VectorRealm::index(&raw mut (*data).realms, (*data).realm_current as usize)).context.base,
            isolate,
        );
        rt::object!(context_scope = ContextScope::construct(realm));
        rt::scoped!(CppGCManagedPtr<ModuleEmbedderData>, module_data = get_module_data_from_context(realm));
        let range =
            &raw mut (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data)).modules_pending_code_cache;
        let mut begin = VectorStringGlobalPairAllocator::begin(range);
        let end = VectorStringGlobalPairAllocator::end(range);
        while !eq_wrap_iter::<PairStringGlobal>(begin, end) {
            let parts = begin.deref() as *const PairStringGlobal;
            let source_str = &raw const (*parts).first;
            let mod_ = &raw const (*parts).second;
            let m = PersistentBase::<Module>::get(mod_ as *const PersistentBase<Module>, isolate);
            let cached_data =
                ScriptCompiler::create_code_cache_unbound_module_script(Module::get_unbound_module_script(Local::<
                    Module,
                >::arrow(
                    &raw const m,
                )));
            Self::store_in_code_cache(
                isolate,
                Local::<Value>::from_local(PersistentBase::<String>::get(
                    source_str as *const PersistentBase<String>,
                    isolate,
                )),
                cached_data,
                ScriptType::Module,
            );
            if !cached_data.is_null() {
                CachedData::destroy(cached_data);
                rt::operator_delete(cached_data as *mut rt::c_void);
            }
            __wrap_iter::<*mut PairStringGlobal>::inc_2(&raw mut begin);
        }
        VectorStringGlobalPairAllocator::clear_4(
            &raw mut (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data)).modules_pending_code_cache,
        );
    }

    #[cfg(feature = "shell")]
    pub unsafe fn execute_module(isolate: *mut Isolate, file_name: *const i8) -> bool {
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(Global<Module>, global_root_module = Global::<Module>::new());
        rt::scoped!(Global<Promise>, global_result_promise = Global::<Promise>::new());
        // Use a non-verbose TryCatch and report exceptions manually using
        // Shell::report_exception, because some errors (such as file errors) are
        // thrown without entering JS and thus do not trigger
        // isolate->report_pending_messages().
        rt::object!(try_catch = TryCatch::construct(isolate));
        {
            let data = PerIsolateData::get(isolate);
            let realm = PersistentBase::<Context>::get(
                &raw const (*VectorRealm::index(&raw mut (*data).realms, (*data).realm_current as usize)).context.base,
                isolate,
            );
            rt::object!(context_scope = ContextScope::construct(realm));
            rt::local!(absolute_path, basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), file_name, rt::zeroed!(allocator<i8>));
                normalize_module_specifier(absolute_path, t.live(), {
                    get_working_directory(t_2.p());
                    t_2.live()
                });
            }
            let _absolute_path = rt::guard(absolute_path);
            rt::scoped!(CppGCManagedPtr<ModuleEmbedderData>, module_data = get_module_data_from_context(realm));
            let mut root_module = Local::<Module>::new();
            let module_it: __map_iterator<TreeIteratorModuleStringPairValueType> = {
                let mut t = rt::room!(ModuleType);
                rt::temp!(t_2, PairStringBasicStringModuleType);
                MapModuleStringPair::find(
                    &raw mut (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data)).module_map,
                    {
                        make_pair_string::<ModuleType>(t_2.p(), absolute_path, {
                            t = ModuleType::JavaScript;
                            &raw mut t
                        });
                        t_2.live()
                    },
                )
            };
            if ne::<
                PairStringBasicStringModuleType,
                Global<Module>,
                __tree_node<ValueTypeModuleStringPair, PairStringPairConstModule>,
            >(
                module_it,
                MapModuleStringPair::end(
                    &raw mut (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data)).module_map,
                ),
            ) {
                root_module = PersistentBase::<Module>::get(
                    &raw mut (*__map_iterator::<TreeIteratorModuleStringPairValueType>::arrow(&raw const module_it))
                        .second as *const PersistentBase<Module>,
                    isolate,
                );
            } else if !MaybeLocal::<Module>::to_local(
                &Self::fetch_module_tree(Local::<Module>::new(), realm, absolute_path, ModuleType::JavaScript),
                &raw mut root_module,
            ) {
                check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
                Self::report_exception(isolate, try_catch);
                return false;
            }
            PersistentBase::<Module>::reset_with_isolate(
                &raw mut global_root_module.base,
                isolate,
                &raw const root_module,
            );
            <basic_string<i8>>::assign_str_str_2(
                &raw mut (*CppGCManagedPtr::<ModuleEmbedderData>::arrow(&raw mut module_data)).origin,
                absolute_path,
            );
            if (*SHELL_OPTIONS.p()).compile_only.to_bool() {
                return true;
            }
            if Module::instantiate_module_2(
                Local::<Module>::arrow(&raw const root_module),
                realm,
                Some(resolve_module_callback_plain),
                Some(resolve_module_source_callback_plain),
            )
            .from_maybe(&false)
            {
                let mut result = Local::<Value>::new();
                if MaybeLocal::<Promise>::to_local_2::<Value>(
                    &Module::evaluate(Local::<Module>::arrow(&raw const root_module), realm),
                    &raw mut result,
                ) {
                    PersistentBase::<Promise>::reset_with_isolate(
                        &raw mut global_result_promise.base,
                        isolate,
                        &result.as_promise(),
                    );
                } else {
                    check!(TryCatch::has_terminated(try_catch), c"try_catch.HasTerminated()");
                    // Re-request terminate execution as it's been cleared, so
                    // Shell::finish_executing doesn't waste time draining all enqueued tasks
                    // and microtasks.
                    Isolate::terminate_execution(isolate);
                    return true;
                }
            }
        }
        if !global_result_promise.base.base.is_empty() {
            Self::empty_message_queues(isolate);
        } else {
            Self::report_exception(isolate, try_catch);
            return false;
        }
        // Loop until module execution finishes
        while !TryCatch::has_terminated(try_catch)
            && (Isolate::has_pending_background_tasks(isolate)
                || (matches!(
                    Promise::state(ValueHelper::handle_as_value_global(&raw const global_result_promise)),
                    PromiseState::Pending
                ) && microtask_queue::MicrotaskQueue::size(isolate::Isolate::default_microtask_queue(
                    isolate as *const isolate::Isolate,
                )) > 0))
        {
            Self::complete_message_loop(isolate);
        }
        if TryCatch::has_terminated(try_catch) {
            // Re-request terminate execution as it's been cleared, so
            // Shell::finish_executing doesn't waste time draining all enqueued tasks
            // and microtasks.
            Isolate::terminate_execution(isolate);
            return true;
        }
        {
            let result_promise = PersistentBase::<Promise>::get(&raw const global_result_promise.base, isolate);
            let mut root_module = PersistentBase::<Module>::get(&raw const global_root_module.base, isolate);
            if matches!(Promise::state(Local::<Promise>::arrow(&raw const result_promise)), PromiseState::Rejected) {
                // If the exception has been caught by the promise pipeline, we rethrow
                // here in order to report_exception.
                // TODO(cbruni): Clean this up after we create a new API for the case
                // where TLA is enabled.
                if !TryCatch::has_caught(try_catch) {
                    throw_exception(isolate, Promise::result(Local::<Promise>::arrow(&raw const result_promise)));
                }
                Self::report_exception(isolate, try_catch);
                return false;
            }
            rt::object!(
                PairModuleLocalVector,
                parts = Module::get_stalled_top_level_await_messages(
                    Local::<Module>::arrow(&raw const root_module),
                    isolate
                )
            );
            let stalled_messages = &raw mut (*parts).second;
            if LocalVector::<Message>::size(stalled_messages) > 0 {
                let message = *LocalVector::<Message>::index(stalled_messages, 0);
                Self::report_exception_message(
                    isolate,
                    message,
                    Exception::error(Message::get(Local::<Message>::arrow(&raw const message)), Local::<Value>::new()),
                );
                return false;
            }
        }
        Self::produce_module_code_cache_after_execute(isolate);
        true
    }

    /// Treat every line as a JSON value and parse it.
    #[cfg(feature = "shell")]
    pub unsafe fn load_json(isolate: *mut Isolate, file_name: *const i8) -> bool {
        if basic_string_view::<i8, CharTraitsI8>::from_s(file_name).starts_with_str_2(c"data:".as_ptr()) {
            rt::printf(c"d8: --json does not support data URLs\n".as_ptr(), rt::va!());
            OS::exit_process(1);
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let isolate_data = PerIsolateData::get(isolate);
        let realm = PersistentBase::<Context>::get(
            &raw const (*VectorRealm::index(&raw mut (*isolate_data).realms, (*isolate_data).realm_current as usize))
                .context
                .base,
            isolate,
        );
        rt::object!(context_scope = ContextScope::construct(realm));
        rt::object!(try_catch = TryCatch::construct(isolate));
        rt::local!(absolute_path, basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), file_name, rt::zeroed!(allocator<i8>));
            normalize_path(absolute_path, t.live(), {
                get_working_directory(t_2.p());
                t_2.live()
            });
        }
        let _absolute_path = rt::guard(absolute_path);
        rt::object!(OptionalI8UniqueArray, data = Self::read_chars(<basic_string<i8>>::c_str(absolute_path)));
        if !OptionalI8UniqueArray::to_bool(data) {
            rt::printf(c"Error reading '%s'\n".as_ptr(), rt::va!(file_name));
            OS::exit_process(1);
        }
        // TODO(C++23): Replace with std::ispanstream once Clang supports it.
        rt::local!(stream, basic_stringstream);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s_and_n(
                t.p(),
                <UniqueArray<i8>>::data(OptionalI8UniqueArray::arrow_mut_2(data)),
                <UniqueArray<i8>>::size(OptionalI8UniqueArray::arrow_mut_2(data)),
                rt::zeroed!(allocator<i8>),
            );
            basic_stringstream::construct_with_s_move(stream, t.live(), ios_base::OUT | ios_base::IN);
        }
        let _stream = rt::guard(stream);
        rt::object!(basic_string<i8>, line = <basic_string<i8>>::construct());
        while basic_ios::to_bool(rt::virtual_base_const::<basic_istream, basic_ios>(
            getline_with_dlm(stream as *mut basic_istream, line, b'\n' as i8),
            -3,
        )) {
            let mut r: i32 = 0;
            while r < Self::deserialization_run_count() {
                let source = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                    isolate,
                    <basic_string<i8>>::c_str(line),
                    NewStringType::Normal,
                    -1,
                ));
                let maybe_value = JSON::parse(
                    realm,
                    source,
                    optional_2::<ScriptOrigin, OptionalMoveBaseScriptOrigin>::from_nullopt_t(NULLOPT),
                );
                let mut value = Local::<Value>::new();
                if !MaybeLocal::<Value>::to_local(&raw const maybe_value, &raw mut value) {
                    Self::report_exception(isolate, try_catch);
                    return false;
                }
                r += 1;
            }
        }
        true
    }
}

#[cfg(feature = "shell")]
impl PerIsolateData {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).realms = VectorRealm::new();
        (*this).realm_shared = Global::<Value>::new();
        (*this).unhandled_promises = VectorPromise::new();
        (*this).realm_stack = VectorI32Allocator::new();
        (*this).import_data = UnorderedSetDynamicImportData::new();
        (*this).test_api_object_ctor = Global::<FunctionTemplate>::new();
        (*this).dom_node_ctor = Global::<FunctionTemplate>::new();
        (*this).leaf_interface_type_template = Global::<FunctionTemplate>::new();
        (*this).global_template = Global::<ObjectTemplate>::new();
        SetWorker::construct(&raw mut (*this).registered_workers);
        MapContextGlobalPair::construct(&raw mut (*this).worker_message_callbacks);
        (*this).performance_mark_map = UnorderedMapF64::new();
        Isolate::set_data(isolate, 0, this as *mut rt::c_void);
        if (*V8_FLAGS.p()).expose_async_hooks.to_bool() {
            let p = rt::operator_new(size_of::<AsyncHooks>()) as *mut AsyncHooks;
            AsyncHooks::construct(p, isolate);
            (*this).async_hooks_wrapper = p;
        }
        (*this).ignore_unhandled_promises = false;
    }

    pub unsafe fn destroy(this: *mut Self) {
        Isolate::set_data((*this).isolate, 0, std::ptr::null_mut::<rt::c_void>()); // Not really needed, just to be sure...
        if (*V8_FLAGS.p()).expose_async_hooks.to_bool() {
            if !(*this).async_hooks_wrapper.is_null() {
                AsyncHooks::destroy((*this).async_hooks_wrapper);
                rt::operator_delete((*this).async_hooks_wrapper as *mut rt::c_void);
            }
        }
        let mut begin = UnorderedSetDynamicImportData::begin(&raw mut (*this).import_data);
        let end = UnorderedSetDynamicImportData::end(&raw mut (*this).import_data);
        while ne_hash_const_iterator::<*mut DynamicImportData, *mut DynamicImportData>(begin, end) {
            let data = *begin.deref();
            if !data.is_null() {
                DynamicImportData::destroy(data);
                rt::operator_delete(data as *mut rt::c_void);
            }
            HashConstIteratorDynamicImportData::inc(&raw mut begin);
        }
        UnorderedMapF64::destroy_6(&raw mut (*this).performance_mark_map);
        MapContextGlobalPair::destroy_context(&raw mut (*this).worker_message_callbacks);
        SetWorker::destroy_3(&raw mut (*this).registered_workers);
        Global::<ObjectTemplate>::destroy(&raw mut (*this).global_template);
        Global::<FunctionTemplate>::destroy(&raw mut (*this).leaf_interface_type_template);
        Global::<FunctionTemplate>::destroy(&raw mut (*this).dom_node_ctor);
        Global::<FunctionTemplate>::destroy(&raw mut (*this).test_api_object_ctor);
        UnorderedSetDynamicImportData::destroy(&raw mut (*this).import_data);
        VectorI32Allocator::destroy(&raw mut (*this).realm_stack);
        VectorPromise::destroy_2(&raw mut (*this).unhandled_promises);
        Global::<Value>::destroy(&raw mut (*this).realm_shared);
        VectorRealm::destroy_2(&raw mut (*this).realms);
    }

    pub unsafe fn remove_unhandled_promise(this: *mut Self, promise: Local<Promise>) {
        if (*this).ignore_unhandled_promises {
            return;
        }
        // Remove handled promises from the list
        let mut it = VectorPromise::begin(&raw mut (*this).unhandled_promises);
        while !eq_wrap_iter::<TupleMessage>(it, VectorPromise::end(&raw mut (*this).unhandled_promises)) {
            let unhandled_promise = PersistentBase::<Promise>::get(
                get_0_3::<Global<Promise>, Global<Message>, Global<Value>>(it.deref())
                    as *const PersistentBase<Promise>,
                (*this).isolate,
            );
            if Local::<Promise>::eq::<Promise>(&raw const unhandled_promise, &raw const promise) {
                VectorPromise::erase(
                    &raw mut (*this).unhandled_promises,
                    __wrap_iter::<*const TupleMessage>::from_ptr(__wrap_iter::<*mut TupleMessage>::post_dec(
                        &raw mut it,
                        0,
                    )),
                );
            }
            __wrap_iter::<*mut TupleMessage>::inc_2(&raw mut it);
        }
    }

    pub unsafe fn add_unhandled_promise(
        this: *mut Self,
        promise: Local<Promise>,
        message: Local<Message>,
        exception: Local<Value>,
    ) {
        if (*this).ignore_unhandled_promises {
            return;
        }
        VectorPromise::emplace_back_22::<
            *mut Global<Promise>,
            *mut Global<Message>,
            *mut Global<Value>,
            Global<Promise>,
            Global<Message>,
            Global<Value>,
        >(
            &raw mut (*this).unhandled_promises,
            &mut rt::scoped(Global::<Promise>::with_isolate((*this).isolate, promise)).0,
            &mut rt::scoped(Global::<Message>::with_isolate((*this).isolate, message)).0,
            &mut rt::scoped(Global::<Value>::with_isolate((*this).isolate, exception)).0,
        );
    }

    pub unsafe fn handle_unhandled_promise_rejections(this: *mut Self) -> i32 {
        // Avoid recursive calls to handle_unhandled_promise_rejections.
        if (*this).ignore_unhandled_promises {
            return 0;
        }
        if Isolate::is_execution_terminating((*this).isolate) {
            return 0;
        }
        (*this).ignore_unhandled_promises = true;
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        // Ignore promises that get added during error reporting.
        let mut i: usize = 0;
        while i < VectorPromise::size(&raw const (*this).unhandled_promises) {
            let tuple = VectorPromise::index(&raw mut (*this).unhandled_promises, i) as *const TupleMessage;
            let message = PersistentBase::<Message>::get(
                get_t_1::<Global<Promise>, Global<Message>, Global<Value>>(tuple) as *const PersistentBase<Message>,
                (*this).isolate,
            );
            let value = PersistentBase::<Value>::get(
                get_t_2_2::<Global<Promise>, Global<Message>, Global<Value>>(tuple) as *const PersistentBase<Value>,
                (*this).isolate,
            );
            Shell::report_exception_message((*this).isolate, message, value);
            i += 1;
        }
        VectorPromise::clear_2(&raw mut (*this).unhandled_promises);
        (*this).ignore_unhandled_promises = false;
        i as i32
    }

    /// Keep track of DynamicImportData so we can prevent leaks and unauthorized
    /// uses.
    pub unsafe fn add_dynamic_import_data(this: *mut Self, data: *mut DynamicImportData) {
        let _cmp = cmp_eq_impl(
            UnorderedSetDynamicImportData::end(&raw mut (*this).import_data),
            UnorderedSetDynamicImportData::find(&raw mut (*this).import_data, &raw const data),
        );
        rt::check!(_cmp, v8_fatal, c"import_data_.end() == import_data_.find(data)");
        UnorderedSetDynamicImportData::insert_x(&raw mut (*this).import_data, &raw const data);
    }

    pub unsafe fn delete_dynamic_import_data(this: *mut Self, data: *mut DynamicImportData) {
        let _cmp = cmp_ne_impl(
            UnorderedSetDynamicImportData::end(&raw mut (*this).import_data),
            UnorderedSetDynamicImportData::find(&raw mut (*this).import_data, &raw const data),
        );
        rt::check!(_cmp, v8_fatal, c"import_data_.end() != import_data_.find(data)");
        UnorderedSetDynamicImportData::erase_k(&raw mut (*this).import_data, &raw const data);
        if !data.is_null() {
            DynamicImportData::destroy(data);
            rt::operator_delete(data as *mut rt::c_void);
        }
    }

    pub unsafe fn lookup_import_data(this: *mut Self, data: *mut rt::c_void) -> *mut DynamicImportData {
        let result = data as *mut DynamicImportData;
        let _cmp = cmp_ne_impl(
            UnorderedSetDynamicImportData::end(&raw mut (*this).import_data),
            UnorderedSetDynamicImportData::find(&raw mut (*this).import_data, &raw const result),
        );
        rt::check!(_cmp, v8_fatal, c"import_data_.end() != import_data_.find(result)");
        result
    }

    pub unsafe fn get_test_api_object_ctor(this: *const Self) -> Local<FunctionTemplate> {
        PersistentBase::<FunctionTemplate>::get(&raw const (*this).test_api_object_ctor.base, (*this).isolate)
    }

    pub unsafe fn set_test_api_object_ctor(this: *mut Self, ctor: Local<FunctionTemplate>) {
        PersistentBase::<FunctionTemplate>::reset_with_isolate(
            &raw mut (*this).test_api_object_ctor.base,
            (*this).isolate,
            &raw const ctor,
        );
    }

    pub unsafe fn get_dom_node_ctor(this: *const Self) -> Local<FunctionTemplate> {
        PersistentBase::<FunctionTemplate>::get(&raw const (*this).dom_node_ctor.base, (*this).isolate)
    }

    pub unsafe fn set_dom_node_ctor(this: *mut Self, ctor: Local<FunctionTemplate>) {
        PersistentBase::<FunctionTemplate>::reset_with_isolate(
            &raw mut (*this).dom_node_ctor.base,
            (*this).isolate,
            &raw const ctor,
        );
    }

    pub unsafe fn has_running_subscribed_workers(this: *mut Self) -> bool {
        // Only consider subscribed workers, so that code that spawns a worker and
        // never subscribes to message events will quit.
        !MapContextGlobalPair::empty(&raw const (*this).worker_message_callbacks)
    }

    pub unsafe fn register_worker(this: *mut Self, mut worker: shared_ptr<Worker>) {
        let _worker = rt::guard(&raw mut worker);
        SetWorker::insert_move(&raw mut (*this).registered_workers, &raw mut worker);
    }

    pub unsafe fn subscribe_worker_on_message(
        this: *mut Self,
        worker: *const shared_ptr<Worker>,
        context: Local<Context>,
        callback: Local<Function>,
    ) {
        if !SetWorker::contains::<TreeNodeWorker, (), ()>(&raw const (*this).registered_workers, worker) {
            // The worker has already terminated, so it won't be posting any more
            // messages. Don't try to subscribe to its events.
            rt::fprintf(*stderr.p(), c"Trying to subscribe to message events from a terminated worker -- consider registering the event handler before the event loop runs.\n".as_ptr(), rt::va!());
            return;
        }
        {
            rt::temp!(t, Global<Context>);
            rt::temp!(t_2, Global<Function>);
            rt::temp!(t_3, PairContextGlobalFunction);
            make_pair_move_2::<Global<Context>, Global<Function>, *mut Global<Function>>(
                t_3.p(),
                {
                    *t.p() = Global::<Context>::with_isolate((*this).isolate, context);
                    t.live()
                },
                {
                    *t_2.p() = Global::<Function>::with_isolate((*this).isolate, callback);
                    t_2.live()
                },
            );
            MapContextGlobalPair::emplace_worker(&raw mut (*this).worker_message_callbacks, worker, t_3.live());
        }
    }

    pub unsafe fn get_worker_on_message(this: *const Self, worker: *const shared_ptr<Worker>) -> PairContextLocal {
        let it = MapContextGlobalPair::find_const(&raw const (*this).worker_message_callbacks, worker);
        if eq_tree_const_iterator::<
            shared_ptr<Worker>,
            PairContextGlobalFunction,
            __tree_node<ValueTypeContext, PairWorkerSharedPtrConst>,
        >(it, MapContextGlobalPair::end_const(&raw const (*this).worker_message_callbacks))
        {
            return PairContextLocal::new();
        }
        PairContextLocal::with_u1(
            PersistentBase::<Context>::get(
                &raw const (*__map_const_iterator::<TreeConstIteratorWorkerSharedPtrValueType>::arrow(&raw const it))
                    .second
                    .first as *const PersistentBase<Context>,
                (*this).isolate,
            ),
            PersistentBase::<Function>::get(
                &raw const (*__map_const_iterator::<TreeConstIteratorWorkerSharedPtrValueType>::arrow(&raw const it))
                    .second
                    .second as *const PersistentBase<Function>,
                (*this).isolate,
            ),
        )
    }

    pub unsafe fn unregister_worker(this: *mut Self, worker: *const shared_ptr<Worker>) {
        SetWorker::erase_k_worker(&raw mut (*this).registered_workers, worker);
        MapContextGlobalPair::erase_k_worker(&raw mut (*this).worker_message_callbacks, worker);
    }
}

#[cfg(feature = "shell")]
impl RealmScope {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, context: *const Global<Context>) {
        (*this).data = PerIsolateData::get(isolate);
        // Verify that we start with a clean microtask queue.
        let _cmp = cmp_eq_impl_isize_i32(
            0,
            microtask_queue::MicrotaskQueue::size(isolate::Isolate::default_microtask_queue(
                isolate as *const isolate::Isolate,
            )),
        );
        rt::check!(_cmp, v8_fatal, c"0 == reinterpret_cast<i::Isolate*>(isolate) ->default_microtask_queue() ->size()");
        (*(*this).data).realm_current = 0;
        (*(*this).data).realm_switch = 0;
        VectorRealm::clear_2(&raw mut (*(*this).data).realms);
        VectorRealm::emplace_back_24::<*mut Isolate, *const Global<Context>, *mut *mut Isolate, *const Global<Context>>(
            &raw mut (*(*this).data).realms,
            &raw mut (*(*this).data).isolate,
            context,
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        // Discard all pending microtasks to prevent them from leaking outside this
        // realm scope.
        microtask_queue::MicrotaskQueue::clear_microtasks(isolate::Isolate::default_microtask_queue(
            (*(*this).data).isolate as *const isolate::Isolate,
        ));
        // Drop realms to avoid keeping them alive.
        VectorRealm::clear_2(&raw mut (*(*this).data).realms);
    }
}

#[cfg(feature = "shell")]
impl ExplicitRealmScope {
    pub unsafe fn construct(this: *mut Self, data: *mut PerIsolateData, index: i32) {
        (*this).data = data;
        (*this).realm = Local::<Context>::new();
        (*this).index = index;
        (*this).realm = Local::<Context>::make_persistent_base(
            (*data).isolate,
            &raw const (*VectorRealm::index(&raw mut (*data).realms, (*this).index as usize)).context.base,
        );
        Context::enter(Local::<Context>::arrow(&raw const (*this).realm));
        (*this).previous_index = (*data).realm_current;
        VectorI32Allocator::push_back(&raw mut (*data).realm_stack, (*this).previous_index);
        (*data).realm_switch = (*this).index;
        (*data).realm_current = (*data).realm_switch;
    }

    pub unsafe fn destroy(this: *mut Self) {
        VectorI32Allocator::pop_back(&raw mut (*(*this).data).realm_stack);
        Context::exit(Local::<Context>::arrow(&raw const (*this).realm));
        let p = &raw mut (*(*this).data).realm_switch;
        *p = (*this).previous_index;
        (*(*this).data).realm_current = *p;
    }

    pub unsafe fn context(this: *const Self) -> Local<Context> { (*this).realm }
}

#[cfg(feature = "shell")]
impl PerIsolateData {
    pub unsafe fn realm_find(this: *mut Self, context: Local<Context>) -> i32 {
        for i in 0..VectorRealm::size(&raw const (*this).realms) {
            if PersistentBase::<Context>::eq_local(
                &raw const (*VectorRealm::index(&raw mut (*this).realms, i)).context.base,
                &raw const context,
            ) {
                return i as i32;
            }
        }
        -1
    }

    pub unsafe fn realm_index_or_throw(
        this: *mut Self,
        info: *const FunctionCallbackInfo<Value>,
        arg_offset: i32,
    ) -> i32 {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        if FunctionCallbackInfo::<Value>::length(info) < arg_offset
            || !Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, arg_offset)))
        {
            throw_error::<17, 17>(isolate, rt::literal(b"Invalid argument\0"));
            return -1;
        }
        let index = Value::int32_value(
            Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, arg_offset)),
            Isolate::get_current_context(isolate),
        )
        .from_maybe(&-1);
        if index < 0
            || index as usize >= VectorRealm::size(&raw const (*this).realms)
            || (*VectorRealm::index(&raw mut (*this).realms, index as usize)).context.base.base.is_empty()
        {
            throw_error::<20, 20>(isolate, rt::literal(b"Invalid realm index\0"));
            return -1;
        }
        index
    }
}

impl Shell {
    /// get_timestamp() returns a time stamp as double, measured in milliseconds.
    /// When v8_flags.predictable mode is enabled it returns result of
    /// v8::Platform::monotonically_increasing_time().
    pub unsafe fn get_timestamp() -> f64 {
        if (*V8_FLAGS.p()).predictable.to_bool() {
            let object = (*G_PLATFORM.p()).arrow();
            ((**(object as *const *const PlatformVtable)).monotonically_increasing_time)(object)
        } else {
            let delta = TimeTicks::now().base.sub(*INITIAL_TICKS.p());
            TimeDelta::in_milliseconds_f(&raw const delta)
        }
    }

    pub unsafe fn get_tracing_timestamp_from_performance_timestamp(performance_timestamp: f64) -> usize {
        // Don't use this in --predictable mode, predictable timestamps don't
        // work well with tracing.
        let delta = TimeDelta::from_milliseconds_d(performance_timestamp);
        // See TracingController::current_timestamp_microseconds().
        let internal_value = add_time_ticks(delta, *INITIAL_TICKS.p()).base.to_internal_value();
        internal_value as usize
    }
}

#[cfg(feature = "shell")]
pub unsafe fn send_perf_control_command(command: *const i8) -> bool {
    if ShellOptionsDisallowReassignment::<i32, false>::to_i32(&raw const (*SHELL_OPTIONS.p()).perf_ctl_fd) != -1
        && ShellOptionsDisallowReassignment::<i32, false>::to_i32(&raw const (*SHELL_OPTIONS.p()).perf_ack_fd) != -1
    {
        let command_len: usize = rt::strlen(command);
        let mut ret_ = write(
            ShellOptionsDisallowReassignment::<i32, false>::to_i32(&raw const (*SHELL_OPTIONS.p()).perf_ctl_fd),
            command as *const rt::c_void,
            command_len,
        );
        if ret_ == -1 {
            rt::fprintf(*stderr.p(), c"perf_ctl write error: %s\n".as_ptr(), rt::va!(strerror(*__errno_location())));
            return false;
        }
        if ret_ != command_len as isize {
            rt::fprintf(*stderr.p(), c"perf_ctl write failed to write all bytes\n".as_ptr(), rt::va!());
            return false;
        }
        let mut ack: [i8; 6] = [0; 6];
        ret_ = read(
            ShellOptionsDisallowReassignment::<i32, false>::to_i32(&raw const (*SHELL_OPTIONS.p()).perf_ack_fd),
            &raw mut ack as *mut rt::c_void,
            5,
        );
        ack[5] = 0;
        if ret_ == -1 {
            rt::fprintf(*stderr.p(), c"perf_ack read error: %s\n".as_ptr(), rt::va!(strerror(*__errno_location())));
            return false;
        }
        if ret_ != 5 {
            rt::fprintf(*stderr.p(), c"perf_ack read failed to read all bytes\n".as_ptr(), rt::va!());
            return false;
        }
        if strcmp(&raw mut ack as *const i8, c"ack\n".as_ptr()) != 0 {
            rt::fprintf(*stderr.p(), c"perf_ack received invalid ack: %s\n".as_ptr(), rt::va!(&raw mut ack as *mut i8));
            return false;
        }
    }
    true
}

impl Shell {
    /// performance.now() returns get_timestamp().
    pub unsafe fn performance_now(info: *const FunctionCallbackInfo<Value>) {
        ReturnValue::<Value>::set_f64(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Self::get_timestamp(),
        );
    }

    /// performance.mark() records and returns a PerformanceEntry with the current
    /// timestamp.
    #[cfg(feature = "shell")]
    pub unsafe fn performance_mark(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let data = PerIsolateData::get(isolate);
        let context = Isolate::get_current_context(isolate);
        if FunctionCallbackInfo::<Value>::length(info) < 1
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            throw_error::<24, 24>(isolate, rt::literal(b"Invalid 'name' argument\0"));
            return;
        }
        let name = FunctionCallbackInfo::<Value>::index(info, 0).as_string();
        let timestamp = Self::get_timestamp();
        {
            rt::object!(utf8_name = Utf8Value::construct(isolate, Local::<Value>::from_local(name)));
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), Utf8Value::deref(utf8_name), rt::zeroed!(allocator<i8>));
                *UnorderedMapF64::index_move(&raw mut (*data).performance_mark_map, t.live()) = timestamp;
            }
        }
        let performance_entry = Object::make(isolate);
        Object::define_own_property(
            Local::<Object>::arrow(&raw const performance_entry),
            context,
            Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<10, 10>(
                isolate,
                rt::literal(b"entryType\0"),
                NewStringType::Normal,
            )),
            Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<5, 5>(
                isolate,
                rt::literal(b"mark\0"),
                NewStringType::Normal,
            )),
            READ_ONLY,
        )
        .check();
        Object::define_own_property(
            Local::<Object>::arrow(&raw const performance_entry),
            context,
            Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<5, 5>(
                isolate,
                rt::literal(b"name\0"),
                NewStringType::Normal,
            )),
            Local::<Value>::from_local(name),
            READ_ONLY,
        )
        .check();
        Object::define_own_property(
            Local::<Object>::arrow(&raw const performance_entry),
            context,
            Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<10, 10>(
                isolate,
                rt::literal(b"startTime\0"),
                NewStringType::Normal,
            )),
            Local::<Value>::from_local_number(Number::make_f64(isolate, timestamp)),
            READ_ONLY,
        )
        .check();
        Object::define_own_property(
            Local::<Object>::arrow(&raw const performance_entry),
            context,
            Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<9, 9>(
                isolate,
                rt::literal(b"duration\0"),
                NewStringType::Normal,
            )),
            Local::<Value>::from_local_integer(Integer::make(isolate, 0)),
            READ_ONLY,
        )
        .check();
        ReturnValue::<Value>::set_local::<Object>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            performance_entry,
        );
        if (*SHELL_OPTIONS.p()).scope_linux_perf_to_mark_measure.to_bool() {
            if !send_perf_control_command(c"enable".as_ptr()) {
                ShellOptionsDisallowReassignment::<i32, false>::overwrite(
                    &raw mut (*SHELL_OPTIONS.p()).perf_ctl_fd,
                    -1,
                );
                ShellOptionsDisallowReassignment::<i32, false>::overwrite(
                    &raw mut (*SHELL_OPTIONS.p()).perf_ack_fd,
                    -1,
                );
            }
        }
    }

    #[cfg(feature = "shell")]
    pub unsafe fn lookup_performance_mark(isolate: *mut Isolate, name: Local<String>, result: *mut f64) -> bool {
        rt::object!(utf8_name = Utf8Value::construct(isolate, Local::<Value>::from_local(name)));
        let data = PerIsolateData::get(isolate);
        if {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), Utf8Value::deref(utf8_name), rt::zeroed!(allocator<i8>));
            !eq::<basic_string<i8>, f64>(
                UnorderedMapF64::find(&raw mut (*data).performance_mark_map, t.live()),
                UnorderedMapF64::end(&raw mut (*data).performance_mark_map),
            )
        } {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), Utf8Value::deref(utf8_name), rt::zeroed!(allocator<i8>));
                *result = *UnorderedMapF64::index_move(&raw mut (*data).performance_mark_map, t.live());
            }
            return true;
        }
        rt::object!(msg = basic_ostringstream::construct());
        print_str(msg as *mut basic_ostream, c"Invalid performance.mark \"".as_ptr());
        print_str(
            print_string_view(msg as *mut basic_ostream, truncate_for_error_str(Utf8Value::deref(utf8_name))),
            c"\" does not exist".as_ptr(),
        );
        {
            rt::temp!(t, basic_string<i8>);
            basic_ostringstream::str(t.p(), msg);
            throw_error_string_view(isolate, <basic_string<i8>>::to_string_view(t.live()));
        }
        false
    }

    /// performance.measure() records and returns a PerformanceEntry with a duration
    /// since a given mark, or since zero.
    #[cfg(feature = "shell")]
    pub unsafe fn performance_measure(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let context = Isolate::get_current_context(isolate);
        if FunctionCallbackInfo::<Value>::length(info) < 1
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            throw_error::<24, 24>(isolate, rt::literal(b"Invalid 'name' argument\0"));
            return;
        }
        let name = FunctionCallbackInfo::<Value>::index(info, 0).as_string();
        let mut start_timestamp: f64 = 0.0;
        let mut end_timestamp = Self::get_timestamp();
        if (*SHELL_OPTIONS.p()).scope_linux_perf_to_mark_measure.to_bool() {
            if !send_perf_control_command(c"disable".as_ptr()) {
                ShellOptionsDisallowReassignment::<i32, false>::overwrite(
                    &raw mut (*SHELL_OPTIONS.p()).perf_ctl_fd,
                    -1,
                );
                ShellOptionsDisallowReassignment::<i32, false>::overwrite(
                    &raw mut (*SHELL_OPTIONS.p()).perf_ack_fd,
                    -1,
                );
            }
        }
        let start_mark = FunctionCallbackInfo::<Value>::index(info, 1).as__2();
        if Value::is_string(Local::<Value>::arrow(&raw const start_mark)) {
            if !Self::lookup_performance_mark(isolate, start_mark.as_string(), &raw mut start_timestamp) {
                return;
            }
            if FunctionCallbackInfo::<Value>::length(info) == 3 {
                let end_mark = FunctionCallbackInfo::<Value>::index(info, 2).as__2();
                if !Value::is_string(Local::<Value>::arrow(&raw const end_mark)) {
                    throw_error::<27, 27>(isolate, rt::literal(b"Expect string as end mark.\0"));
                    return;
                } else if !Self::lookup_performance_mark(isolate, end_mark.as_string(), &raw mut end_timestamp) {
                    return;
                }
            }
        } else if Value::is_undefined(Local::<Value>::arrow(&raw const start_mark)) {
            // Just use the default start_timestamp = 0;
        } else if !Value::is_object(Local::<Value>::arrow(&raw const start_mark)) {
            throw_error::<44, 44>(isolate, rt::literal(b"Invalid 'startMark' argument: Not an Object\0"));
            return;
        } else if FunctionCallbackInfo::<Value>::length(info) > 2 {
            throw_error::<19, 19>(isolate, rt::literal(b"Too many arguments\0"));
            return;
        } else {
            // Legacy d8 behavior, not spec-compliant, because we expect a
            // PerformanceMark-like object here, not the measureOptions argument
            // as per the spec.
            let mut start_time_field = Local::<Value>::new();
            if !MaybeLocal::<Value>::to_local(
                &Object::get(
                    Local::<Object>::arrow(&start_mark.as_()),
                    context,
                    Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<10, 10>(
                        isolate,
                        rt::literal(b"startTime\0"),
                        NewStringType::Normal,
                    )),
                ),
                &raw mut start_time_field,
            ) {
                return;
            }
            if !Value::is_number(Local::<Value>::arrow(&raw const start_time_field)) {
                throw_error::<59, 59>(
                    isolate,
                    rt::literal(b"Invalid 'startMark' argument: No numeric 'startTime' field\0"),
                );
                return;
            }
            start_timestamp = Number::value(Local::<Number>::arrow(&start_time_field.as_number()));
        }
        if (*SHELL_OPTIONS.p()).trace_enabled.to_bool() {
            let hash = hash_combine(
                Name::get_identity_hash(Local::<String>::arrow(&raw const name) as *mut Name),
                &raw const start_timestamp,
                &raw const end_timestamp,
            );
            rt::object!(utf8 = Utf8Value::construct(isolate, Local::<Value>::from_local(name)));
            let mut trace_event_unique_category_group_enabled =
                acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC2848.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled.is_null() {
                let object = TraceEventHelper::get_tracing_controller();
                trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                    .get_category_group_enabled)(
                    object, c"v8".as_ptr()
                );
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC2848.p(),
                    trace_event_unique_category_group_enabled as usize as isize,
                );
            }
            if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
                & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                    | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                != 0
            {
                let mut trace_event_flags: u32 = (1 << 0) | (1 << 1);
                let trace_event_trace_id = TraceID::new(hash, &raw mut trace_event_flags);
                add_trace_event_with_timestamp(
                    b'b' as i8,
                    trace_event_unique_category_group_enabled,
                    Utf8Value::deref(utf8),
                    trace_event_trace_id.scope(),
                    trace_event_trace_id.raw_id(),
                    NO_ID,
                    trace_event_flags,
                    Self::get_tracing_timestamp_from_performance_timestamp(start_timestamp) as isize,
                    c"startTime".as_ptr(),
                    start_timestamp,
                );
            }
            let mut trace_event_unique_category_group_enabled_2 =
                acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC2851.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled_2.is_null() {
                let object = TraceEventHelper::get_tracing_controller();
                trace_event_unique_category_group_enabled_2 = ((**(object as *const *const TracingControllerVtable))
                    .get_category_group_enabled)(
                    object, c"v8".as_ptr()
                );
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC2851.p(),
                    trace_event_unique_category_group_enabled_2 as usize as isize,
                );
            }
            if (relaxed_load_i8(trace_event_unique_category_group_enabled_2 as *const i8) as i32
                & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                    | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                != 0
            {
                let mut trace_event_flags: u32 = (1 << 0) | (1 << 1);
                let trace_event_trace_id = TraceID::new(hash, &raw mut trace_event_flags);
                trace_event::add_trace_event_with_timestamp(
                    b'e' as i8,
                    trace_event_unique_category_group_enabled_2,
                    Utf8Value::deref(utf8),
                    trace_event_trace_id.scope(),
                    trace_event_trace_id.raw_id(),
                    NO_ID,
                    trace_event_flags,
                    Self::get_tracing_timestamp_from_performance_timestamp(end_timestamp) as isize,
                );
            }
        }
        let performance_entry = Object::make(isolate);
        Object::define_own_property(
            Local::<Object>::arrow(&raw const performance_entry),
            context,
            Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<10, 10>(
                isolate,
                rt::literal(b"entryType\0"),
                NewStringType::Normal,
            )),
            Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<8, 8>(
                isolate,
                rt::literal(b"measure\0"),
                NewStringType::Normal,
            )),
            READ_ONLY,
        )
        .check();
        Object::define_own_property(
            Local::<Object>::arrow(&raw const performance_entry),
            context,
            Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<5, 5>(
                isolate,
                rt::literal(b"name\0"),
                NewStringType::Normal,
            )),
            Local::<Value>::from_local(name),
            READ_ONLY,
        )
        .check();
        Object::define_own_property(
            Local::<Object>::arrow(&raw const performance_entry),
            context,
            Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<10, 10>(
                isolate,
                rt::literal(b"startTime\0"),
                NewStringType::Normal,
            )),
            Local::<Value>::from_local_number(Number::make_f64(isolate, start_timestamp)),
            READ_ONLY,
        )
        .check();
        Object::define_own_property(
            Local::<Object>::arrow(&raw const performance_entry),
            context,
            Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<9, 9>(
                isolate,
                rt::literal(b"duration\0"),
                NewStringType::Normal,
            )),
            Local::<Value>::from_local_number(Number::make_f64(isolate, end_timestamp - start_timestamp)),
            READ_ONLY,
        )
        .check();
        ReturnValue::<Value>::set_local::<Object>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            performance_entry,
        );
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC2848: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC2851: rt::Global<isize> = rt::Global::new(0);

impl Shell {
    /// performance.measureMemory() implements JavaScript Memory API proposal.
    /// See https://github.com/ulan/javascript-agent-memory/blob/master/explainer.md.
    pub unsafe fn performance_measure_memory(info: *const FunctionCallbackInfo<Value>) {
        let mut mode = MeasureMemoryMode::Summary;
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let context = Isolate::get_current_context(isolate);
        if FunctionCallbackInfo::<Value>::length(info) >= 1
            && Value::is_object(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            let object = FunctionCallbackInfo::<Value>::index(info, 0).as_();
            let value = try_get_value(isolate, context, object, c"detailed".as_ptr()).from_maybe(Local::<Value>::new());
            if value.base.base.is_empty() {
                // Exception was thrown and scheduled, so return from the callback.
                return;
            }
            if Value::is_boolean(Local::<Value>::arrow(&raw const value))
                && Value::boolean_value(Local::<Value>::arrow(&raw const value), isolate)
            {
                mode = MeasureMemoryMode::Detailed;
            }
        }
        let promise_resolver = MaybeLocal::<PromiseResolver>::to_local_checked(&mut PromiseResolver::make(context));
        Isolate::measure_memory(
            isolate,
            MeasureMemoryDelegate::default(isolate, context, promise_resolver, mode),
            MeasureMemoryExecution::Eager,
        );
        ReturnValue::<Value>::set_local::<Promise>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(&raw const promise_resolver)),
        );
    }

    /// Stub for differential fuzzing.
    pub unsafe fn performance_stub(info: *const FunctionCallbackInfo<Value>) {
        ReturnValue::<Value>::set_local::<Primitive>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            undefined(FunctionCallbackInfo::<Value>::get_isolate(info)),
        );
    }

    /// Realm.current() returns the index of the currently active realm.
    #[cfg(feature = "shell")]
    pub unsafe fn realm_current(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let data = PerIsolateData::get(isolate);
        let index = PerIsolateData::realm_find(data, Isolate::get_entered_or_microtask_context(isolate));
        if index == -1 {
            return;
        }
        ReturnValue::<Value>::set_i32(&mut FunctionCallbackInfo::<Value>::get_return_value(info), index);
    }

    /// Realm.owner(o) returns the index of the realm that created o.
    #[cfg(feature = "shell")]
    pub unsafe fn realm_owner(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let data = PerIsolateData::get(isolate);
        if FunctionCallbackInfo::<Value>::length(info) < 1
            || !Value::is_object(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            throw_error::<17, 17>(isolate, rt::literal(b"Invalid argument\0"));
            return;
        }
        let object = MaybeLocal::<Object>::to_local_checked(&mut Value::to_object(
            Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
            Isolate::get_current_context(isolate),
        ));
        let i_object = Utils::open_direct_handle_object(Local::<Object>::deref(&raw const object));
        if is_js_global_proxy_heap_object(i_object.deref().base)
            && JSGlobalProxy::is_detached(
                cast::<DirectHandle<JSReceiver>, DirectHandle<JSGlobalProxy>, JSGlobalProxy, JSReceiver>(i_object)
                    .arrow()
                    .arrow()
                    .arrow(),
            )
        {
            return;
        }
        let mut creation_context = Local::<Context>::new();
        if !MaybeLocal::<Context>::to_local(
            &Object::get_creation_context_with_isolate(Local::<Object>::arrow(&raw const object), isolate),
            &raw mut creation_context,
        ) {
            throw_error::<37, 37>(isolate, rt::literal(b"object doesn't have creation context\0"));
            return;
        }
        let index = PerIsolateData::realm_find(data, creation_context);
        if index == -1 {
            return;
        }
        ReturnValue::<Value>::set_i32(&mut FunctionCallbackInfo::<Value>::get_return_value(info), index);
    }

    #[cfg(feature = "shell")]
    pub unsafe fn validate_realm_index(isolate: *mut Isolate, data: *mut PerIsolateData, index: i32) -> bool {
        if index >= 0
            && (index as usize) < VectorRealm::size(&raw const (*data).realms)
            && !(*VectorRealm::index(&raw mut (*data).realms, index as usize)).context.base.base.is_empty()
        {
            return true;
        }
        throw_error::<20, 20>(isolate, rt::literal(b"Invalid realm index\0"));
        false
    }

    #[cfg(feature = "shell")]
    pub unsafe fn validate_restricted_realm_index(
        isolate: *mut Isolate,
        data: *mut PerIsolateData,
        index: i32,
    ) -> bool {
        if index == PerIsolateData::MAIN_REALM_INDEX
            || index == (*data).realm_current
            || index == (*data).realm_switch
            || !eq_wrap_iter::<i32>(
                find_ptr___wrap_iter_6::<i32>(
                    VectorI32Allocator::begin(&raw mut (*data).realm_stack),
                    VectorI32Allocator::end(&raw mut (*data).realm_stack),
                    index,
                ),
                VectorI32Allocator::end(&raw mut (*data).realm_stack),
            )
        {
            // We cannot dispose or navigate away from the main realm, the current
            // realm, the realm we are currently switching to, or any realm on the
            // stack.
            throw_error::<20, 20>(isolate, rt::literal(b"Invalid realm index\0"));
            return false;
        }
        Self::validate_realm_index(isolate, data, index)
    }

    /// Realm.global(i) returns the global object of realm i.
    /// (Note that properties of global objects cannot be read/written cross-realm.)
    #[cfg(feature = "shell")]
    pub unsafe fn realm_global(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let data = PerIsolateData::get(isolate);
        let index = PerIsolateData::realm_index_or_throw(data, info, 0);
        if index == -1 {
            return;
        }
        let global = Context::global(Local::<Context>::arrow(&Local::<Context>::make_persistent_base(
            isolate,
            &raw const (*VectorRealm::index(&raw mut (*data).realms, index as usize)).context.base,
        )));
        // Sanity check that v8::Context::Global() returned global proxy.
        check!(
            is_js_global_proxy_heap_object(
                Utils::open_direct_handle_object(Local::<Object>::deref(&raw const global)).deref().base
            ),
            c"IsJSGlobalProxy(*Utils::OpenDirectHandle(*global))"
        );
        ReturnValue::<Value>::set_local::<Object>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), global);
    }

    #[cfg(feature = "shell")]
    pub unsafe fn create_realm(
        info: *const FunctionCallbackInfo<Value>,
        mut index: i32,
        global_object: MaybeLocal<Value>,
        create_own_microtask_queue: bool,
    ) -> MaybeLocal<Context> {
        let global_handle_label: *const i8 = c"d8::realm".as_ptr();
        let mut isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        if Isolate::is_execution_terminating(isolate) {
            return MaybeLocal::new();
        }
        rt::object!(try_catch = TryCatch::construct(isolate));
        let data = PerIsolateData::get(isolate);
        let global_template = Self::get_or_create_global_template(isolate);
        let mut microtask_queue: *mut MicrotaskQueue = std::ptr::null_mut::<MicrotaskQueue>();
        if create_own_microtask_queue {
            microtask_queue = MicrotaskQueue::make(isolate, MicrotasksPolicy::Auto);
        }
        let mut context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global_template),
            global_object,
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            microtask_queue,
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        if context.base.base.is_empty() {
            return MaybeLocal::new();
        }
        &mut rt::scoped(initialize_module_embedder_data(context)).0 as *mut CppGCManagedPtr<ModuleEmbedderData>;
        if index < 0 {
            index = VectorRealm::size(&raw const (*data).realms) as i32;
            VectorRealm::emplace_back_23::<*mut Isolate, Local<Context>, *mut Isolate, *mut Local<Context>>(
                &raw mut (*data).realms,
                &raw mut isolate,
                &raw mut context,
            );
        } else {
            PersistentBase::<Context>::reset_with_isolate(
                &raw mut (*VectorRealm::index(&raw mut (*data).realms, index as usize)).context.base,
                isolate,
                &raw const context,
            );
        }
        PersistentBase::<Context>::annotate_strong_retainer(
            &raw mut (*VectorRealm::index(&raw mut (*data).realms, index as usize)).context.base,
            global_handle_label,
        );
        ReturnValue::<Value>::set_i32(&mut FunctionCallbackInfo::<Value>::get_return_value(info), index);
        MaybeLocal::from_local(context)
    }

    #[cfg(feature = "shell")]
    pub unsafe fn dispose_realm(info: *const FunctionCallbackInfo<Value>, index: i32) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let data = PerIsolateData::get(isolate);
        let context = PersistentBase::<Context>::get(
            &raw const (*VectorRealm::index(&raw mut (*data).realms, index as usize)).context.base,
            isolate,
        );
        PersistentBase::<Context>::reset(
            &raw mut (*VectorRealm::index(&raw mut (*data).realms, index as usize)).context.base,
        );
        Context::detach_global(Local::<Context>::arrow(&raw const context));
        // context_disposed_notification expects the disposed context to be entered.
        rt::object!(scope = ContextScope::construct(context));
        Isolate::context_disposed_notification_context_dependants(isolate, ContextDependants::SomeDependants);
    }

    /// Realm.create() creates a new realm with a distinct security token
    /// and returns its index.
    #[cfg(feature = "shell")]
    pub unsafe fn realm_create(info: *const FunctionCallbackInfo<Value>) {
        // Explicitly check for stack overflows. This method can call into JS
        // code via extensions, and will consume significant stack space before that,
        // so that stack check might come too late.
        let i_isolate = FunctionCallbackInfo::<Value>::get_isolate(info) as *mut isolate::Isolate;
        if StackLimitCheck::new(i_isolate).has_overflowed() {
            isolate::Isolate::stack_overflow(i_isolate);
            return;
        }
        let mut create_own_microtask_queue = false;
        if FunctionCallbackInfo::<Value>::length(info) > 0
            && Value::is_object(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            let realm_options = FunctionCallbackInfo::<Value>::index(info, 0).as_();
            let context = Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info));
            let mut value = Local::<Value>::new();
            rt::object!(try_catch = TryCatch::construct(FunctionCallbackInfo::<Value>::get_isolate(info)));
            TryCatch::set_verbose(try_catch, true);
            if MaybeLocal::<Value>::to_local(
                &Object::get(
                    Local::<Object>::arrow(&raw const realm_options),
                    context,
                    Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<27, 27>(
                        FunctionCallbackInfo::<Value>::get_isolate(info),
                        rt::literal(b"create_own_microtask_queue\0"),
                        NewStringType::Normal,
                    )),
                ),
                &raw mut value,
            ) {
                create_own_microtask_queue = Value::boolean_value(
                    Local::<Value>::arrow(&raw const value),
                    FunctionCallbackInfo::<Value>::get_isolate(info),
                );
            }
        }
        Self::create_realm(info, -1, MaybeLocal::<Value>::new(), create_own_microtask_queue);
    }

    /// Realm.createAllowCrossRealmAccess() creates a new realm with the same
    /// security token as the current realm.
    #[cfg(feature = "shell")]
    pub unsafe fn realm_create_allow_cross_realm_access(info: *const FunctionCallbackInfo<Value>) {
        // Explicitly check for stack overflows. This method can call into JS
        // code via extensions, and will consume significant stack space before that,
        // so that stack check might come too late.
        let i_isolate = FunctionCallbackInfo::<Value>::get_isolate(info) as *mut isolate::Isolate;
        if StackLimitCheck::new(i_isolate).has_overflowed() {
            isolate::Isolate::stack_overflow(i_isolate);
            return;
        }
        let mut context = Local::<Context>::new();
        if MaybeLocal::<Context>::to_local(
            &Self::create_realm(info, -1, MaybeLocal::<Value>::new(), false),
            &raw mut context,
        ) {
            Context::set_security_token(
                Local::<Context>::arrow(&raw const context),
                Context::get_security_token(Local::<Context>::arrow(&Isolate::get_entered_or_microtask_context(
                    FunctionCallbackInfo::<Value>::get_isolate(info),
                ))),
            );
        }
    }

    /// Realm.navigate(i) creates a new realm with a distinct security token
    /// in place of realm i. The old context is disposed.
    #[cfg(feature = "shell")]
    pub unsafe fn realm_navigate(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let data = PerIsolateData::get(isolate);
        let index = PerIsolateData::realm_index_or_throw(data, info, 0);
        if index == -1 {
            return;
        }
        // We cannot navigate away from the main realm, the current realm, or the
        // realm we are currently switching to.
        if !Self::validate_restricted_realm_index(isolate, data, index) {
            return;
        }
        let context = Local::<Context>::make_persistent_base(
            isolate,
            &raw const (*VectorRealm::index(&raw mut (*data).realms, index as usize)).context.base,
        );
        let global = Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&raw const context)));
        check!(!global.base.base.is_empty(), c"!global.IsEmpty()");
        Self::dispose_realm(info, index);
        Self::create_realm(info, index, MaybeLocal::<Value>::from_local(global), false);
    }

    /// Realm.navigateSameOrigin(i) creates a new realm with the same security token
    /// in place of realm i. The old realm's context is left around in detached
    /// state.
    #[cfg(feature = "shell")]
    pub unsafe fn realm_navigate_same_origin(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let data = PerIsolateData::get(isolate);
        let index = PerIsolateData::realm_index_or_throw(data, info, 0);
        if index == -1 {
            return;
        }
        // We cannot navigate away from the main realm, the current realm, or the
        // realm we are currently switching to.
        if !Self::validate_restricted_realm_index(isolate, data, index) {
            return;
        }
        let context = Local::<Context>::make_persistent_base(
            isolate,
            &raw const (*VectorRealm::index(&raw mut (*data).realms, index as usize)).context.base,
        );
        let global = Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&raw const context)));
        Context::detach_global(Local::<Context>::arrow(&raw const context));
        check!(!global.base.base.is_empty(), c"!global.IsEmpty()");
        let old_security_token = Context::get_security_token(Local::<Context>::arrow(&raw const context));
        let mut new_context = Local::<Context>::new();
        if MaybeLocal::<Context>::to_local(
            &Self::create_realm(info, index, MaybeLocal::<Value>::from_local(global), false),
            &raw mut new_context,
        ) {
            Context::set_security_token(Local::<Context>::arrow(&raw const new_context), old_security_token);
        }
    }

    /// Realm.detachGlobal(i) detaches the global objects of realm i from realm i.
    #[cfg(feature = "shell")]
    pub unsafe fn realm_detach_global(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let data = PerIsolateData::get(isolate);
        let index = PerIsolateData::realm_index_or_throw(data, info, 0);
        if index == -1 {
            return;
        }
        // We cannot detach the global object of the main realm, the current realm, or
        // the realm we are currently switching to.
        if !Self::validate_restricted_realm_index(isolate, data, index) {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        let realm = Local::<Context>::make_persistent_base(
            isolate,
            &raw const (*VectorRealm::index(&raw mut (*data).realms, index as usize)).context.base,
        );
        Context::detach_global(Local::<Context>::arrow(&raw const realm));
    }

    /// Realm.dispose(i) disposes the reference to the realm i.
    #[cfg(feature = "shell")]
    pub unsafe fn realm_dispose(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let data = PerIsolateData::get(isolate);
        let index = PerIsolateData::realm_index_or_throw(data, info, 0);
        if index == -1 {
            return;
        }
        // We cannot dispose the main realm, the current realm, or the realm we are
        // currently switching to.
        if !Self::validate_restricted_realm_index(isolate, data, index) {
            return;
        }
        Self::dispose_realm(info, index);
    }

    /// Realm.switch(i) switches to the realm i for consecutive interactive inputs.
    #[cfg(feature = "shell")]
    pub unsafe fn realm_switch(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let data = PerIsolateData::get(isolate);
        let index = PerIsolateData::realm_index_or_throw(data, info, 0);
        if index == -1 {
            return;
        }
        (*data).realm_switch = index;
    }

    /// Realm.eval(i, s) evaluates s in realm i and returns the result.
    #[cfg(feature = "shell")]
    pub unsafe fn realm_eval(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let data = PerIsolateData::get(isolate);
        let index = PerIsolateData::realm_index_or_throw(data, info, 0);
        if index == -1 {
            return;
        }
        if FunctionCallbackInfo::<Value>::length(info) < 2 {
            throw_error::<17, 17>(isolate, rt::literal(b"Invalid argument\0"));
            return;
        }
        let mut source = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(&Self::read_source(info, 1, ShellCodeType::String), &raw mut source) {
            if isolate::Isolate::has_exception(isolate as *mut isolate::Isolate) {
                return;
            }
            if !Self::validate_realm_index(isolate, data, index) {
                return;
            }
            throw_error::<17, 17>(isolate, rt::literal(b"Invalid argument\0"));
            return;
        }
        let origin = create_script_origin(
            isolate,
            String::new_from_utf8_literal_with_type::<5, 5>(isolate, rt::literal(b"(d8)\0"), NewStringType::Normal),
            ScriptType::Classic,
        );
        if Isolate::is_execution_terminating(isolate) {
            return;
        }
        if !Self::validate_realm_index(isolate, data, index) {
            return;
        }
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                source,
                &raw const origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let mut script = Local::<UnboundScript>::new();
        if !MaybeLocal::<UnboundScript>::to_local(
            &ScriptCompiler::compile_unbound_script(
                isolate,
                &raw mut script_source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ),
            &raw mut script,
        ) {
            return;
        }
        let mut result = Local::<Value>::new();
        {
            rt::object!(realm_scope = ExplicitRealmScope::construct(data, index));
            if !MaybeLocal::<Value>::to_local(
                &Script::run(
                    Local::<Script>::arrow(&UnboundScript::bind_to_current_context(Local::<UnboundScript>::arrow(
                        &raw const script,
                    ))),
                    ExplicitRealmScope::context(realm_scope),
                ),
                &raw mut result,
            ) {
                return;
            }
        }
        ReturnValue::<Value>::set_local::<Value>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), result);
    }

    #[cfg(feature = "shell")]
    pub unsafe fn realm_shared_get_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::realm_shared_get(rt::same_bytes(p0), p1)
    }

    /// Realm.shared is an accessor for a single shared value across realms.
    #[cfg(feature = "shell")]
    pub unsafe fn realm_shared_get(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
        let data = PerIsolateData::get(isolate);
        if (*data).realm_shared.base.base.is_empty() {
            return;
        }
        ReturnValue::<Value>::set(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            &raw const (*data).realm_shared,
        );
    }

    #[cfg(feature = "shell")]
    pub unsafe fn realm_shared_set_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::realm_shared_set(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[cfg(feature = "shell")]
    pub unsafe fn realm_shared_set(
        property: Local<Name>,
        value: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) {
        let isolate = PropertyCallbackInfo::<Boolean>::get_isolate(info);
        let data = PerIsolateData::get(isolate);
        PersistentBase::<Value>::reset_with_isolate(&raw mut (*data).realm_shared.base, isolate, &raw const value);
    }

    #[cfg(feature = "shell")]
    pub unsafe fn log_get_and_stop(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let i_isolate = isolate as *mut isolate::Isolate;
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(basic_string<i8>, file_name = V8FileLogger::file_name(isolate::Isolate::v8_file_logger(i_isolate)));
        if {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_copy(t.p(), file_name);
            !LogFile::is_logging_to_temporary_file(t.live())
        } {
            throw_error::<50, 50>(isolate, rt::literal(b"Only capturing from temporary files is supported.\0"));
            return;
        }
        if !V8FileLogger::is_logging(isolate::Isolate::v8_file_logger(i_isolate)) {
            throw_error::<21, 21>(isolate, rt::literal(b"Logging not enabled.\0"));
            return;
        }
        rt::object!(basic_string<i8>, raw_log = <basic_string<i8>>::construct());
        let log_file = V8FileLogger::tear_down_and_get_log_file(isolate::Isolate::v8_file_logger(i_isolate));
        if log_file.is_null() {
            throw_error::<25, 25>(isolate, rt::literal(b"Log file does not exist.\0"));
            return;
        }
        let mut exists = false;
        {
            rt::temp!(t, basic_string<i8>);
            read_file_io_file(t.p(), log_file, &raw mut exists, true);
            <basic_string<i8>>::assign_move(raw_log, t.live());
        }
        fclose(log_file);
        if !exists {
            throw_error::<25, 25>(isolate, rt::literal(b"Unable to read log file.\0"));
            return;
        }
        let result = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            <basic_string<i8>>::c_str(raw_log),
            NewStringType::Normal,
            <basic_string<i8>>::size(raw_log) as i32,
        ));
        ReturnValue::<Value>::set_local::<String>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), result);
    }

    #[cfg(feature = "shell")]
    pub unsafe fn test_verify_source_positions(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        // Check if the argument is a valid function.
        if FunctionCallbackInfo::<Value>::length(info) != 1 {
            throw_error::<38, 38>(isolate, rt::literal(b"Expected function as single argument.\0"));
            return;
        }
        let arg_handle = Utils::open_handle_data(
            Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 0)) as *const Data
        );
        if !is_heap_object(arg_handle.deref_object())
            || !is_js_function_or_bound_function_or_wrapped_function_heap_object(
                cast::<Handle<objects::Object>, Handle<HeapObject>, HeapObject, objects::Object>(arg_handle)
                    .deref_heap_object(),
            )
        {
            throw_error::<38, 38>(isolate, rt::literal(b"Expected function as single argument.\0"));
            return;
        }
        let i_isolate = isolate as *mut isolate::Isolate;
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut callable = cast::<
            Handle<objects::Object>,
            Handle<JSFunctionOrBoundFunctionOrWrappedFunction>,
            JSFunctionOrBoundFunctionOrWrappedFunction,
            objects::Object,
        >(arg_handle);
        while is_js_bound_function_heap_object(callable.deref().base)
            || is_js_wrapped_function_heap_object(callable.deref().base)
        {
            let target: TaggedUnion<UnionJSFunctionJSBoundFunction> =
                if is_js_bound_function_heap_object(callable.deref().base) {
                    JSBoundFunction::bound_target_function(
                        cast::<
                            Handle<JSFunctionOrBoundFunctionOrWrappedFunction>,
                            Handle<JSBoundFunction>,
                            JSBoundFunction,
                            JSFunctionOrBoundFunctionOrWrappedFunction,
                        >(callable)
                        .arrow()
                        .arrow(),
                    )
                } else {
                    JSWrappedFunction::wrapped_target_function(
                        cast::<
                            Handle<JSFunctionOrBoundFunctionOrWrappedFunction>,
                            Handle<JSWrappedFunction>,
                            JSWrappedFunction,
                            JSFunctionOrBoundFunctionOrWrappedFunction,
                        >(callable)
                        .arrow()
                        .arrow(),
                    )
                };
            if !is_js_function_or_bound_function_or_wrapped_function_heap_object(target.base) {
                throw_error::<29, 29>(isolate, rt::literal(b"Expected function as target.\0"));
                return;
            }
            callable = handle::<
                Tagged<JSFunctionOrBoundFunctionOrWrappedFunction>,
                JSFunctionOrBoundFunctionOrWrappedFunction,
            >(
                cast::<
                    TaggedUnion<UnionJSFunctionJSBoundFunction>,
                    Tagged<JSFunctionOrBoundFunctionOrWrappedFunction>,
                    JSFunctionOrBoundFunctionOrWrappedFunction,
                    UnionJSFunctionJSBoundFunction,
                >(target),
                i_isolate,
            );
        }
        let function = DirectHandle::<JSFunction>::from_handle(cast::<
            Handle<JSFunctionOrBoundFunctionOrWrappedFunction>,
            Handle<JSFunction>,
            JSFunction,
            JSFunctionOrBoundFunctionOrWrappedFunction,
        >(callable));
        if !SharedFunctionInfo::has_bytecode_array(JSFunction::shared(function.arrow().arrow().arrow()).arrow()) {
            throw_error::<40, 40>(isolate, rt::literal(b"Function has no BytecodeArray attached.\0"));
            return;
        }
        let bytecodes = handle::<Tagged<BytecodeArray>, BytecodeArray>(
            SharedFunctionInfo::get_bytecode_array_isolate(
                JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
                i_isolate,
            ),
            i_isolate,
        );
        rt::object!(bytecode_iterator = BytecodeArrayIterator::construct(bytecodes, 0));
        let has_baseline =
            SharedFunctionInfo::has_baseline_code(JSFunction::shared(function.arrow().arrow().arrow()).arrow());
        let mut bytecode_offsets = Handle::<TrustedByteArray>::new();
        rt::scoped!(UniquePtrBytecodeOffsetIterator, offset_iterator = UniquePtrBytecodeOffsetIterator::new());
        if has_baseline {
            bytecode_offsets = handle::<Tagged<TrustedByteArray>, TrustedByteArray>(
                Code::bytecode_offset_table(
                    SharedFunctionInfo::get_code(
                        JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
                        i_isolate,
                    )
                    .arrow(),
                ),
                i_isolate,
            );
            UniquePtrBytecodeOffsetIterator::assign_move_unique_ptr_move(
                &raw mut offset_iterator,
                &mut rt::scoped(make_unique_bytecode_offset_iterator(bytecode_offsets, bytecodes)).0,
            );
            // A freshly initiated BytecodeOffsetIterator points to the prologue.
            BytecodeOffsetIterator::advance(offset_iterator.arrow());
        }
        while !BytecodeArrayIterator::done(bytecode_iterator) {
            if has_baseline {
                if BytecodeOffsetIterator::current_bytecode_offset(offset_iterator.arrow())
                    != BytecodeArrayIterator::current_offset(bytecode_iterator)
                {
                    throw_error::<35, 35>(isolate, rt::literal(b"Baseline bytecode offset mismatch.\0"));
                    return;
                }
                // Check that we map every address to this bytecode correctly.
                // The start address is exclusive and the end address inclusive.
                let mut pc = BytecodeOffsetIterator::current_pc_start_offset(offset_iterator.arrow()).wrapping_add(1);
                while pc <= BytecodeOffsetIterator::current_pc_end_offset(offset_iterator.arrow()) {
                    {
                        rt::object!(pc_lookup = BytecodeOffsetIterator::construct(bytecode_offsets, bytecodes));
                        BytecodeOffsetIterator::advance_to_pc_offset(pc_lookup, pc);
                        if BytecodeOffsetIterator::current_bytecode_offset(pc_lookup)
                            != BytecodeArrayIterator::current_offset(bytecode_iterator)
                        {
                            throw_error::<49, 49>(
                                isolate,
                                rt::literal(b"Baseline bytecode offset mismatch for PC lookup.\0"),
                            );
                            return;
                        }
                    }
                    pc = pc.wrapping_add(1);
                }
            }
            BytecodeArrayIterator::advance(bytecode_iterator);
            if has_baseline && !BytecodeArrayIterator::done(bytecode_iterator) {
                if BytecodeOffsetIterator::done(offset_iterator.arrow()) {
                    throw_error::<48, 48>(isolate, rt::literal(b"Missing bytecode(s) in baseline offset mapping.\0"));
                    return;
                }
                BytecodeOffsetIterator::advance(offset_iterator.arrow());
            }
        }
        if has_baseline && !BytecodeOffsetIterator::done(offset_iterator.arrow()) {
            throw_error::<43, 43>(isolate, rt::literal(b"Excess offsets in baseline offset mapping.\0"));
        }
    }

    pub unsafe fn install_conditional_features(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        Isolate::install_conditional_features(isolate, Isolate::get_current_context(isolate));
    }

    /// async_hooks.createHook() registers functions to be called for different
    /// lifetime events of each async operation.
    #[cfg(feature = "shell")]
    pub unsafe fn async_hooks_create_hook(info: *const FunctionCallbackInfo<Value>) {
        let wrap = AsyncHooks::create_hook(
            PerIsolateData::get_async_hooks(PerIsolateData::get(FunctionCallbackInfo::<Value>::get_isolate(info))),
            info,
        );
        ReturnValue::<Value>::set_local::<Object>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), wrap);
    }

    /// async_hooks.executionAsyncId() returns the asyncId of the current execution
    /// context.
    #[cfg(feature = "shell")]
    pub unsafe fn async_hooks_execution_async_id(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        ReturnValue::<Value>::set_local::<Number>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Number::make_f64(
                isolate,
                AsyncHooks::get_execution_async_id(PerIsolateData::get_async_hooks(PerIsolateData::get(isolate))),
            ),
        );
    }

    #[cfg(feature = "shell")]
    pub unsafe fn async_hooks_trigger_async_id(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        ReturnValue::<Value>::set_local::<Number>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Number::make_f64(
                isolate,
                AsyncHooks::get_trigger_async_id(PerIsolateData::get_async_hooks(PerIsolateData::get(isolate))),
            ),
        );
    }
}

pub static DUMMY_DELEGATE: rt::Global<DebugDelegate> =
    rt::Global::new(DebugDelegate { vptr: &raw const DEBUG_DELEGATE_VTABLE.0.0.slots as *const rt::Table });

impl Shell {
    pub unsafe fn enable_debugger(info: *const FunctionCallbackInfo<Value>) {
        set_debug_delegate(FunctionCallbackInfo::<Value>::get_isolate(info), DUMMY_DELEGATE.p());
    }

    pub unsafe fn disable_debugger(info: *const FunctionCallbackInfo<Value>) {
        set_debug_delegate(FunctionCallbackInfo::<Value>::get_isolate(info), std::ptr::null_mut::<DebugDelegate>());
    }

    #[cfg(feature = "shell")]
    pub unsafe fn set_promise_hooks(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        if (*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool() {
            // Setting promise hooks dynamically has unexpected timing side-effects
            // with certain promise optimizations. We might not get all callbacks for
            // previously scheduled Promises or optimized code-paths that skip Promise
            // creation.
            throw_error::<71, 71>(
                isolate,
                rt::literal(b"d8.promise.setHooks is disabled with --correctness-fuzzer-suppressions\0"),
            );
            return;
        }
        throw_error::<97, 97>(
            isolate,
            rt::literal(
                b"d8.promise.setHooks is disabled due to missing build flag v8_enabale_javascript_in_promise_hooks\0",
            ),
        );
    }

    pub unsafe fn serializer_serialize(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Isolate::get_current_context(isolate);
        rt::object!(serializer = ValueSerializer::construct(isolate, SharedImmutableArrayBufferMode::Disabled));
        ValueSerializer::write_header(serializer);
        let mut i: i32 = 0;
        while i < FunctionCallbackInfo::<Value>::length(info) {
            let mut ok = false;
            if !Maybe::<bool>::to(
                &ValueSerializer::write_value(serializer, context, FunctionCallbackInfo::<Value>::index(info, i)),
                &raw mut ok,
            ) {
                return;
            }
            i += 1;
        }
        let pair = ValueSerializer::release(serializer);
        let buffer = ArrayBuffer::make_usize(isolate, pair.second, BackingStoreInitializationMode::ZeroInitialized);
        rt::memcpy(
            BackingStore::data(
                rt::scoped(ArrayBufferBase::get_backing_store(
                    Local::<ArrayBuffer>::arrow(&raw const buffer) as *mut ArrayBufferBase
                ))
                .0
                .arrow(),
            ),
            pair.first as *const rt::c_void,
            pair.second,
        );
        rt::free(pair.first as *mut rt::c_void);
        ReturnValue::<Value>::set_local::<ArrayBuffer>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            buffer,
        );
    }

    #[cfg(feature = "shell")]
    pub unsafe fn serializer_deserialize(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Isolate::get_current_context(isolate);
        if !Value::is_array_buffer(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))) {
            throw_error::<41, 41>(isolate, rt::literal(b"Can only deserialize from an ArrayBuffer\0"));
            return;
        }
        rt::scoped!(
            shared_ptr<BackingStore>,
            backing_store = ArrayBufferBase::get_backing_store(Local::<ArrayBuffer>::arrow(
                &FunctionCallbackInfo::<Value>::index(info, 0).as_array_buffer()
            ) as *mut ArrayBufferBase)
        );
        rt::object!(
            deserializer = ValueDeserializer::construct(
                isolate,
                BackingStore::data(backing_store.arrow()) as *const u8,
                BackingStore::byte_length(backing_store.arrow())
            )
        );
        let mut ok = false;
        if !Maybe::<bool>::to(&ValueDeserializer::read_header(deserializer, context), &raw mut ok) {
            return;
        }
        let mut result = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(&ValueDeserializer::read_value(deserializer, context), &raw mut result) {
            return;
        }
        ReturnValue::<Value>::set_local::<Value>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), result);
    }

    #[cfg(feature = "shell")]
    pub unsafe fn wasm_serialize_module(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if !Value::is_wasm_module_object(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))) {
            throw_error::<42, 42>(isolate, rt::literal(b"First argument must be a WasmModuleObject\0"));
            return;
        }
        let module_obj =
            DirectHandle::<wasm_objects::WasmModuleObject>::from_handle(cast::<
                Handle<objects::Object>,
                Handle<wasm_objects::WasmModuleObject>,
                wasm_objects::WasmModuleObject,
                objects::Object,
            >(Utils::open_handle_data(
                Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 0)) as *const Data,
            )));
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = wasm_objects::WasmModuleObject::native_module(module_obj.arrow().arrow().arrow())
        );
        rt::object!(
            wasm_serializer = WasmSerializer::construct(CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module))
        );
        // The content of the serialized byte buffer is nondeterministic (depends
        // e.g. on timing, but also on the platform and on enabled features).
        // Thus, return an empty array for correctness fuzzing.
        let byte_length: usize = if (*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool() {
            0
        } else {
            WasmSerializer::get_serialized_native_module_size(wasm_serializer)
        };
        let array_buffer =
            ArrayBuffer::make_usize(isolate, byte_length, BackingStoreInitializationMode::ZeroInitialized);
        let byte_buffer = Vector::<u8>::with_data(
            BackingStore::data(
                rt::scoped(ArrayBufferBase::get_backing_store(
                    Local::<ArrayBuffer>::arrow(&raw const array_buffer) as *mut ArrayBufferBase
                ))
                .0
                .arrow(),
            ) as *mut u8,
            byte_length,
        );
        if !(*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool()
            && !WasmSerializer::serialize_native_module(wasm_serializer, byte_buffer)
        {
            check_3!((*V8_FLAGS.p()).fuzzing, c"i::v8_flags.fuzzing");
            return;
        }
        // Remember a hash of the serialized bytes. This will be used to check that
        // only serialized bytes are accepted when deserializing.
        {
            let hash = (*Hasher::add_range_u8_vector_2(
                Hasher::add_range_u8_vector(
                    Hasher::add::<usize>(
                        &mut Hasher::new(),
                        NativeModule::wire_bytes(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module)).size(),
                    ),
                    NativeModule::wire_bytes(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module)),
                ),
                byte_buffer,
            ))
            .hash();
            let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(LazyInstanceImplMutex::pointer::<8>(
                WASM_SERIALIZED_BYTES_MUTEX.p(),
            )));
            UnorderedSetUsize::insert_x(WASM_SERIALIZED_BYTES_HASHES.p(), &raw const hash);
        }
        ReturnValue::<Value>::set_local::<ArrayBuffer>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            array_buffer,
        );
    }

    #[cfg(feature = "shell")]
    pub unsafe fn wasm_deserialize_module(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        if AtomicBaseBool::exchange(PRINT_WARNING.p() as *mut AtomicBaseBool, false, MEMORY_ORDER_RELAXED) {
            print_f(
                c"NOTE: d8.wasm.deserializeModule() is not safe against manipulated input. It's not VRP eligible.\n"
                    .as_ptr(),
                rt::va!(),
            );
        }
        let i_isolate = isolate as *mut isolate::Isolate;
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if !Value::is_array_buffer(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))) {
            throw_error::<38, 38>(isolate, rt::literal(b"First argument must be an ArrayBuffer\0"));
            return;
        }
        if !Value::is_typed_array(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1))) {
            throw_error::<37, 37>(isolate, rt::literal(b"Second argument must be a TypedArray\0"));
            return;
        }
        let enabled_features = WasmEnabledFeatures::from_isolate(i_isolate);
        rt::object!(
            CompileTimeImports,
            compile_time_imports = WasmJs::compile_time_imports_from_argument(
                Utils::open_direct_handle_data(
                    Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 2)) as *const Data
                ),
                i_isolate,
                enabled_features
            )
        );
        // Evaluating compile-time imports calls into JS and can throw.
        if isolate::Isolate::has_exception(i_isolate) {
            return;
        }
        let serialized_bytes_buffer = FunctionCallbackInfo::<Value>::index(info, 0).as_array_buffer();
        let mut wire_bytes_view = FunctionCallbackInfo::<Value>::index(info, 1).as_array_buffer_view();
        // Note: These checks must be executed *after* evaluating compile time
        // imports, as that calls back into JS and can detach buffers.
        if ArrayBufferBase::was_detached(
            Local::<ArrayBuffer>::arrow(&raw const serialized_bytes_buffer) as *const ArrayBufferBase
        ) {
            throw_error::<27, 27>(isolate, rt::literal(b"First argument is detached\0"));
            return;
        }
        if ArrayBufferBase::was_detached(Local::<ArrayBufferBase>::arrow(&ArrayBufferView::get_buffer(Local::<
            ArrayBufferView,
        >::arrow(
            &raw const wire_bytes_view,
        )))) {
            throw_error::<37, 37>(isolate, rt::literal(b"Second argument's buffer is detached\0"));
            return;
        }
        // Make copies of the provided buffers, to avoid manipulation during
        // deserialization.
        // For the wire bytes, we need a new copy anyway for storing in the new
        // NativeModule (if it does not come from the cache).
        rt::local!(wire_bytes_vec, UniqueArray<u8, *const u8>);
        {
            let mut t = rt::room!(WasmDeserializeModuleClosure);
            rt::temp!(t_2, UniqueArray<u8>);
            WasmDeserializeModuleClosure::call(t_2.p(), {
                t = WasmDeserializeModuleClosure { wire_bytes_view: &raw mut wire_bytes_view };
                &raw const t
            });
            UniqueArray::<u8, *const u8>::construct_2(wire_bytes_vec, t_2.live());
        }
        let _wire_bytes_vec = rt::guard(wire_bytes_vec);
        let mut serialized_bytes_vec = rt::room!(UniqueArray<u8>);
        unique_copy_of_with_size::<u8>(
            &raw mut serialized_bytes_vec,
            ArrayBufferBase::data(
                Local::<ArrayBuffer>::arrow(&raw const serialized_bytes_buffer) as *const ArrayBufferBase
            ) as *const u8,
            ArrayBufferBase::byte_length(
                Local::<ArrayBuffer>::arrow(&raw const serialized_bytes_buffer) as *const ArrayBufferBase
            ),
        );
        let _serialized_bytes_vec = rt::guard(&raw mut serialized_bytes_vec);
        // Check that we only try to deserialize bytes that we previously produced via
        // serialization.
        // This is prone to hash collisions, but this check sufficiently prevents
        // fuzzers from passing manipulated bytes (or bytes that do not match the wire
        // bytes) in regular fuzzing.
        {
            let hash = (*Hasher::add_range_u8_span_2(
                Hasher::add_range_u8_span(
                    Hasher::add::<usize>(&mut Hasher::new(), UniqueArray::<u8, *const u8>::size(wire_bytes_vec)),
                    UniqueArray::<u8, *const u8>::as_span(wire_bytes_vec),
                ),
                <UniqueArray<u8>>::as_span(&raw const serialized_bytes_vec),
            ))
            .hash();
            let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(LazyInstanceImplMutex::pointer::<8>(
                WASM_SERIALIZED_BYTES_MUTEX.p(),
            )));
            if UnorderedSetUsize::count(WASM_SERIALIZED_BYTES_HASHES.p(), &raw const hash) == 0 {
                throw_error::<40, 40>(isolate, rt::literal(b"Trying to deserialize manipulated bytes\0"));
                return;
            }
        }
        let mut module_object = DirectHandle::<wasm_objects::WasmModuleObject>::new();
        // For correctness fuzzing, the `serializeModule` function always returns an
        // empty buffer. We thus have to accept this empty buffer again here, and
        // compile the wire bytes directly.
        if (*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool() {
            check!(<UniqueArray<u8>>::empty(&raw const serialized_bytes_vec), c"serialized_bytes_vec.empty()");
            rt::object!(thrower = ErrorThrower::construct(i_isolate, c"d8.wasm.deserializeModule".as_ptr()));
            if {
                rt::temp!(t, CompileTimeImports);
                rt::temp!(t_2, UniqueArray<u8, *const u8>);
                !WasmEngine::sync_compile(
                    get_wasm_engine(),
                    i_isolate,
                    enabled_features,
                    {
                        CompileTimeImports::construct_move(t.p(), compile_time_imports);
                        t.live()
                    },
                    thrower,
                    {
                        UniqueArray::<u8, *const u8>::construct(t_2.p(), wire_bytes_vec);
                        t_2.live()
                    },
                    basic_string_view::<i8, CharTraitsI8>::new(),
                    MaybeDirectHandle::<Map>::new(),
                )
                .to_handle(&raw mut module_object)
            } {
                // Compilation can still fail if compile-time imports do not match;
                // `thrower` schedules the exception on destruction.
                check!(ErrorThrower::error(thrower), c"thrower.error()");
                return;
            }
        } else {
            // Note that {wasm::deserialize_native_module} will allocate. We assume the
            // JSArrayBuffer backing store doesn't get relocated.
            if !deserialize_native_module(
                i_isolate,
                enabled_features,
                ConstVector::<u8>::from_span_2(<UniqueArray<u8>>::as_span(&raw const serialized_bytes_vec)),
                wire_bytes_vec,
                compile_time_imports,
                basic_string_view::<i8, CharTraitsI8>::new(),
            )
            .to_handle(&raw mut module_object)
            {
                // Deserialization failed, probably because of mismatched compile time
                // imports. Invalid wire bytes are unlikely because of the hash check
                // above.
                throw_error::<76, 76>(
                    isolate,
                    rt::literal(b"Deserialization failed, probably because of mismatched compile time imports\0"),
                );
                return;
            }
        }
        ReturnValue::<Value>::set_local::<WasmModuleObject>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Utils::to_local_wasm_module_object(module_object),
        );
    }
}

pub static PRINT_WARNING: rt::Global<atomic<bool, AtomicBaseBool>> = rt::Global::new(atomic::<bool, AtomicBaseBool> {
    base: AtomicBaseBool {
        __a: CxxAtomicImplBool {
            base: __cxx_atomic_base_impl::<bool> { __a_value: true },
            _of: std::marker::PhantomData,
        },
        _of: std::marker::PhantomData,
    },
    _of: std::marker::PhantomData,
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDeserializeModuleClosure {
    pub wire_bytes_view: *mut Local<ArrayBufferView>,
}

impl WasmDeserializeModuleClosure {
    #[inline]
    pub unsafe fn call(ret: *mut UniqueArray<u8>, this: *const Self) {
        let length = ArrayBufferView::byte_length(Local::<ArrayBufferView>::arrow((*this).wire_bytes_view));
        <UniqueArray<u8>>::new_for_overwrite(ret, length);
        let _vec = rt::guard(ret);
        check_eq_3!(
            length,
            ArrayBufferView::copy_contents(
                Local::<ArrayBufferView>::arrow((*this).wire_bytes_view),
                <UniqueArray<u8>>::data(ret) as *mut rt::c_void,
                length
            ),
            c"length == wire_bytes_view->CopyContents(vec.data(), length)"
        );
        // `UniqueArray<uint8_t>` to `UniqueArray<const uint8_t>`.
        core::mem::forget(_vec);
    }
}

impl Shell {
    #[cfg(feature = "shell")]
    pub unsafe fn profiler_set_on_profile_end_listener(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if !Value::is_function(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))) {
            throw_error::<47, 47>(isolate, rt::literal(b"The OnProfileEnd listener has to be a function\0"));
            return;
        }
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(PROFILER_END_CALLBACK_LOCK.p()));
        {
            rt::temp!(t, Global<Function>);
            rt::temp!(t_2, Global<Context>);
            rt::temp!(t_3, PairFunction);
            make_pair_move_2::<Global<Function>, Global<Context>, *mut Global<Context>>(
                t_3.p(),
                {
                    *t.p() = Global::<Function>::with_isolate(
                        isolate,
                        FunctionCallbackInfo::<Value>::index(info, 0).as_function(),
                    );
                    t.live()
                },
                {
                    *t_2.p() = Global::<Context>::with_isolate(isolate, Isolate::get_current_context(isolate));
                    t_2.live()
                },
            );
            let a = t_3.live();
            PairFunction::assign_move_function(MapFunction::index(PROFILER_END_CALLBACK.p(), &raw const isolate), a);
        }
    }

    #[cfg(feature = "shell")]
    pub unsafe fn has_on_profile_end_listener(isolate: *mut Isolate) -> bool {
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(PROFILER_END_CALLBACK_LOCK.p()));
        ne::<*mut Isolate, PairFunction, TreeNodeFunction>(
            MapFunction::find(PROFILER_END_CALLBACK.p(), &raw const isolate),
            MapFunction::end(PROFILER_END_CALLBACK.p()),
        )
    }

    #[cfg(feature = "shell")]
    pub unsafe fn reset_on_profile_end_listener(isolate: *mut Isolate) {
        {
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(PROFILER_END_CALLBACK_LOCK.p()));
            MapFunction::erase_k_isolate(PROFILER_END_CALLBACK.p(), &raw const isolate);
        }
        // If the inspector is enabled, then the installed console is not the
        // D8Console.
        if (*SHELL_OPTIONS.p()).enable_inspector.to_bool() {
            return;
        }
        let i_isolate = isolate as *mut isolate::Isolate;
        let console = isolate::Isolate::console_delegate(i_isolate) as *mut D8Console;
        if !console.is_null() {
            D8Console::dispose_profiler(console);
        }
    }

    /// Best-effort undo of state leaked by previous REPRL executions. Also used by
    /// --bundle-reprl, which is available in all builds.
    #[cfg(feature = "shell")]
    pub unsafe fn reset_isolate_state_for_reprl(isolate: *mut Isolate) {
        // A testcase can terminate itself, for example with %TerminateExecution().
        // Shell::execute_source then keeps the termination requested, which would
        // stop the next testcase at once.
        Isolate::cancel_terminate_execution(isolate);
        let i_isolate = isolate as *mut isolate::Isolate;
        DescriptorLookupCache::clear(isolate::Isolate::descriptor_lookup_cache(i_isolate));
        CompilationCache::clear(isolate::Isolate::compilation_cache(i_isolate));
        isolate::Isolate::set_force_slow_path(i_isolate, (*V8_FLAGS.p()).force_slow_path.to_bool());
        Heap::reset_allocation_timeouts(isolate::Isolate::heap(i_isolate));
        Self::reset_on_profile_end_listener(isolate);
    }

    #[cfg(feature = "shell")]
    pub unsafe fn profiler_trigger_sample(info: *const FunctionCallbackInfo<Value>) {
        // If the inspector is enabled, then the installed console is not the
        // D8Console.
        if (*SHELL_OPTIONS.p()).enable_inspector.to_bool() {
            return;
        }
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let i_isolate = isolate as *mut isolate::Isolate;
        let console = isolate::Isolate::console_delegate(i_isolate) as *mut D8Console;
        if !console.is_null() && !D8Console::profiler(console).is_null() {
            CpuProfiler::collect_sample(isolate, optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT));
        }
    }

    #[cfg(feature = "shell")]
    pub unsafe fn trigger_on_profile_end_listener(isolate: *mut Isolate, profile: *mut basic_string<i8>) {
        check!(Self::has_on_profile_end_listener(isolate), c"HasOnProfileEndListener(isolate)");
        let mut argv: [Local<Value>; 1] = [Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(
            &mut String::new_from_utf8(isolate, <basic_string<i8>>::c_str(profile), NewStringType::Normal, -1),
        ))];
        let callback: Local<Function>;
        let context: Local<Context>;
        {
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(PROFILER_END_CALLBACK_LOCK.p()));
            let callback_pair = MapFunction::index(PROFILER_END_CALLBACK.p(), &raw const isolate);
            callback = PersistentBase::<Function>::get(
                &raw mut (*callback_pair).first as *const PersistentBase<Function>,
                isolate,
            );
            context = PersistentBase::<Context>::get(
                &raw mut (*callback_pair).second as *const PersistentBase<Context>,
                isolate,
            );
        }
        rt::object!(try_catch = TryCatch::construct(isolate));
        TryCatch::set_verbose(try_catch, true);
        use_2!(Use::new::<MaybeLocal<Value>>(&mut Function::call(
            Local::<Function>::arrow(&raw const callback),
            context,
            Local::<Value>::from_local_primitive(undefined(isolate)),
            1,
            &raw mut argv as *mut Local<Value>
        )));
    }
}

pub unsafe fn write_to_file(file: *mut IOFILE, info: *const FunctionCallbackInfo<Value>, first_arg_index: i32) {
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    let mut i = first_arg_index;
    while i < FunctionCallbackInfo::<Value>::length(info) {
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            if i != first_arg_index {
                rt::fprintf(file, c" ".as_ptr(), rt::va!());
            }
            // Explicitly catch potential exceptions in toString().
            rt::object!(try_catch = TryCatch::construct(isolate));
            let mut arg = FunctionCallbackInfo::<Value>::index(info, i);
            let mut str_obj = Local::<String>::new();
            if Value::is_symbol(Local::<Value>::arrow(&raw const arg)) {
                arg = Symbol::description(Local::<Symbol>::arrow(&arg.as_symbol()), isolate);
            }
            if !MaybeLocal::<String>::to_local(
                &Value::to_string(Local::<Value>::arrow(&raw const arg), Isolate::get_current_context(isolate)),
                &raw mut str_obj,
            ) {
                TryCatch::re_throw(try_catch);
                return;
            }
            rt::object!(str_ = Utf8Value::construct(isolate, Local::<Value>::from_local(str_obj)));
            let n = fwrite(Utf8Value::deref(str_) as *const rt::c_void, size_of::<i8>(), Utf8Value::length(str_), file);
            if n != Utf8Value::length(str_) {
                rt::printf(c"Error in fwrite\n".as_ptr(), rt::va!());
                OS::exit_process(1);
            }
        }
        i += 1;
    }
}

pub unsafe fn write_and_flush(file: *mut IOFILE, info: *const FunctionCallbackInfo<Value>) {
    write_to_file(file, info, 0);
    rt::fprintf(file, c"\n".as_ptr(), rt::va!());
    fflush(file);
}

impl Shell {
    pub unsafe fn print(info: *const FunctionCallbackInfo<Value>) { write_and_flush(*stdout.p(), info); }

    pub unsafe fn print_err(info: *const FunctionCallbackInfo<Value>) { write_and_flush(*stderr.p(), info); }

    pub unsafe fn write_stdout(info: *const FunctionCallbackInfo<Value>) { write_to_file(*stdout.p(), info, 0); }

    /// There are two overloads of writeFile().
    ///
    /// The first parameter is always the filename.
    ///
    /// If there are exactly 2 arguments, and the second argument is an ArrayBuffer
    /// or an ArrayBufferView, write the binary contents into the file.
    ///
    /// Otherwise, convert arguments to UTF-8 strings, and write them to the file,
    /// separated by space.
    #[cfg(feature = "shell")]
    pub unsafe fn write_file(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        rt::object!(file_name = SafeUtf8Value::construct(isolate, FunctionCallbackInfo::<Value>::index(info, 0)));
        if !SafeUtf8Value::to_bool(file_name) {
            return;
        }
        let file: *mut IOFILE;
        if FunctionCallbackInfo::<Value>::length(info) == 2
            && (Value::is_array_buffer(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
                || Value::is_array_buffer_view(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1))))
        {
            file = fopen(SafeUtf8Value::deref(file_name), c"wb".as_ptr());
            if file.is_null() {
                throw_error::<19, 19>(isolate, rt::literal(b"Error opening file\0"));
                return;
            }
            let data: *mut rt::c_void;
            let length: usize;
            if Value::is_array_buffer(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1))) {
                let buffer = Local::<ArrayBuffer>::cast(FunctionCallbackInfo::<Value>::index(info, 1));
                length = ArrayBufferBase::byte_length(
                    Local::<ArrayBuffer>::arrow(&raw const buffer) as *const ArrayBufferBase
                );
                data = ArrayBufferBase::data(Local::<ArrayBuffer>::arrow(&raw const buffer) as *const ArrayBufferBase);
            } else {
                let buffer_view = Local::<ArrayBufferView>::cast(FunctionCallbackInfo::<Value>::index(info, 1));
                length = ArrayBufferView::byte_length(Local::<ArrayBufferView>::arrow(&raw const buffer_view));
                data = (ArrayBufferBase::data(Local::<ArrayBufferBase>::arrow(&ArrayBufferView::get_buffer(Local::<
                    ArrayBufferView,
                >::arrow(
                    &raw const buffer_view,
                )))) as *mut u8)
                    .add(ArrayBufferView::byte_offset(Local::<ArrayBufferView>::arrow(&raw const buffer_view)))
                    as *mut rt::c_void;
            }
            fwrite(data, 1, length, file);
        } else {
            file = fopen(SafeUtf8Value::deref(file_name), c"w".as_ptr());
            if file.is_null() {
                throw_error::<19, 19>(isolate, rt::literal(b"Error opening file\0"));
                return;
            }
            write_to_file(file, info, 1);
        }
        fclose(file);
    }

    #[cfg(feature = "shell")]
    pub unsafe fn read_file(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        rt::object!(file_name = SafeUtf8Value::construct(isolate, FunctionCallbackInfo::<Value>::index(info, 0)));
        if !SafeUtf8Value::to_bool(file_name) {
            return;
        }
        if FunctionCallbackInfo::<Value>::length(info) == 2 {
            rt::object!(format = SafeUtf8Value::construct(isolate, FunctionCallbackInfo::<Value>::index(info, 1)));
            if !SafeUtf8Value::to_bool(format) {
                return;
            }
            if strcmp(SafeUtf8Value::deref(format), c"binary".as_ptr()) == 0 {
                Self::read_buffer(info);
                return;
            }
        }
        let mut source = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(
            &Self::read_file_isolate(isolate, SafeUtf8Value::deref(file_name), true),
            &raw mut source,
        ) {
            return;
        }
        ReturnValue::<Value>::set_local::<String>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), source);
    }

    #[cfg(feature = "shell")]
    pub unsafe fn create_wasm_memory_map_descriptor(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        check_3!((*V8_FLAGS.p()).wasm_memory_control, c"i::v8_flags.wasm_memory_control");
        rt::object!(file_name = SafeUtf8Value::construct(isolate, FunctionCallbackInfo::<Value>::index(info, 0)));
        if !SafeUtf8Value::to_bool(file_name) {
            return;
        }
        let file_descriptor = open64(SafeUtf8Value::deref(file_name), 2);
        let wasm_fd = file_descriptor;
        ReturnValue::<Value>::set_local::<WasmMemoryMapDescriptor>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            WasmMemoryMapDescriptor::make(isolate, wasm_fd),
        );
    }

    pub unsafe fn read_from_stdin(isolate: *mut Isolate) -> MaybeLocal<String> {
        rt::local!(buffer, [i8; BUFFER_SIZE as usize]);
        let mut accumulator = String::new_from_utf8_literal(isolate, rt::EMPTY.as_ptr() as *const [i8; 1]);
        // Flush stdout before reading stdin, as stdout isn't guaranteed to be flushed
        // automatically.
        fflush(*stdout.p());
        loop {
            // Continue reading if the line ends with an escape '\\' or the line has
            // not been fully read into the buffer yet (does not end with '\n').
            // If fgets gets an error, throw and give up.
            let input = fgets(buffer as *mut i8, BUFFER_SIZE, *stdin.p());
            if ferror(*stdin.p()) != 0 {
                throw_error::<31, 31>(isolate, rt::literal(b"Error while reading from stdin\0"));
                return MaybeLocal::new();
            }
            if input.is_null() {
                if String::length(Local::<String>::arrow(&raw const accumulator)) == 0 {
                    return MaybeLocal::new();
                }
                return MaybeLocal::from_local(accumulator);
            }
            let length = checked_cast_i32_usize(rt::strlen(buffer as *const i8));
            if length == 0 {
                return MaybeLocal::from_local(accumulator);
            } else if *(buffer as *mut i8).offset(length.wrapping_sub(1) as isize) as u8 != b'\n' {
                accumulator = String::concat(
                    isolate,
                    accumulator,
                    MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                        isolate,
                        buffer as *const i8,
                        NewStringType::Normal,
                        length,
                    )),
                );
            } else if length > 1 && *(buffer as *mut i8).offset((length - 2) as isize) == 92 {
                *(buffer as *mut i8).offset((length - 2) as isize) = b'\n' as i8;
                accumulator = String::concat(
                    isolate,
                    accumulator,
                    MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                        isolate,
                        buffer as *const i8,
                        NewStringType::Normal,
                        length - 1,
                    )),
                );
            } else {
                return MaybeLocal::from_local(String::concat(
                    isolate,
                    accumulator,
                    MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                        isolate,
                        buffer as *const i8,
                        NewStringType::Normal,
                        length.wrapping_sub(1),
                    )),
                ));
            }
            if accumulator.base.base.is_empty() {
                throw_error::<22, 22>(isolate, rt::literal(b"String limit exceeded\0"));
                return MaybeLocal::new();
            }
        }
    }
}

pub const BUFFER_SIZE: i32 = 256;

impl Shell {
    #[cfg(feature = "shell")]
    pub unsafe fn execute_file(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let mut i: i32 = 0;
        while i < FunctionCallbackInfo::<Value>::length(info) {
            {
                if Isolate::is_execution_terminating(isolate) {
                    return;
                }
                let _handle_scope = rt::scoped(HandleScope::new(isolate));
                rt::object!(
                    file_name = SafeUtf8Value::construct(isolate, FunctionCallbackInfo::<Value>::index(info, i))
                );
                if !SafeUtf8Value::to_bool(file_name) {
                    return;
                }
                if !Self::execute_source(
                    isolate,
                    &ShellSource::from_file(SafeUtf8Value::deref(file_name)),
                    SafeUtf8Value::string(file_name),
                    ReportExceptions::NoReportExceptions,
                    std::ptr::null_mut::<Global<Value>>(),
                ) {
                    return;
                }
            }
            i += 1;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetTimeoutTask {
    pub base: Task,
    pub isolate: *mut Isolate,
    pub context: Global<Context>,
    pub callback: Global<Function>,
}

impl SetTimeoutTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const SET_TIMEOUT_TASK_VTABLE.0.0.slots as *const rt::Table;
        Global::<Function>::destroy(&raw mut (*this).callback);
        Global::<Context>::destroy(&raw mut (*this).context);
        Task::destroy(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, context: Local<Context>, callback: Local<Function>) -> Self {
        let mut this = Self {
            base: Task::new(),
            isolate,
            context: Global::<Context>::with_isolate(isolate, context),
            callback: Global::<Function>::with_isolate(isolate, callback),
        };
        this.base.vptr = &raw const SET_TIMEOUT_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let context = PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate);
        let callback = PersistentBase::<Function>::get(&raw const (*this).callback.base, (*this).isolate);
        rt::object!(context_scope = ContextScope::construct(context));
        use_2!(Use::new::<MaybeLocal<Value>>(&mut Function::call(
            Local::<Function>::arrow(&raw const callback),
            context,
            Local::<Value>::from_local_primitive(undefined((*this).isolate)),
            0,
            std::ptr::null_mut::<Local<Value>>()
        )));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetTimeoutTaskVtable {
    pub destroy: unsafe fn(*mut SetTimeoutTask),
    pub delete: unsafe fn(*mut SetTimeoutTask),
    pub run: unsafe fn(*mut SetTimeoutTask),
}

pub static SET_TIMEOUT_TASK_VTABLE: rt::Const<(rt::VTable<SetTimeoutTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SetTimeoutTaskVtable {
        destroy: SetTimeoutTask::destroy,
        delete: |p0| unsafe {
            SetTimeoutTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: SetTimeoutTask::run,
    },
},));

impl Shell {
    #[cfg(feature = "shell")]
    pub unsafe fn set_timeout(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        ReturnValue::<Value>::set_local::<Number>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Number::make_i32(isolate, 0),
        );
        if FunctionCallbackInfo::<Value>::length(info) == 0
            || !Value::is_function(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            return;
        }
        let callback = FunctionCallbackInfo::<Value>::index(info, 0).as_function();
        let context = Isolate::get_current_context(isolate);
        TaskRunner::post_task(
            rt::scoped(Platform::get_foreground_task_runner((*G_PLATFORM.p()).arrow(), isolate)).0.arrow(),
            UniquePtrTask::from_unique_ptr::<UniquePtrSetTimeoutTask, SetTimeoutTask>(
                &mut rt::scoped(make_unique::<SetTimeoutTask>(SetTimeoutTask::new(isolate, context, callback))).0,
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_VALUE.p() }),
        );
    }

    pub unsafe fn get_continuation_preserved_embedder_data(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let mut data = Isolate::get_continuation_preserved_embedder_data(isolate);
        if !Data::is_value(Local::<Data>::arrow(&raw const data)) {
            data = Local::<Data>::from_local_primitive(undefined(isolate));
        }
        ReturnValue::<Value>::set_local::<Value>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Local::<Value>::cast_data(data),
        );
    }

    pub unsafe fn get_extras_binding_object(info: *const FunctionCallbackInfo<Value>) {
        let context = Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info));
        ReturnValue::<Value>::set_local::<Object>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Context::get_extras_binding_object(Local::<Context>::arrow(&raw const context)),
        );
    }

    /// Returns false if any exception occurred. Otherwise returns true.
    pub unsafe fn read_code_type_and_arguments(
        info: *const FunctionCallbackInfo<Value>,
        index: i32,
        code_type: *mut ShellCodeType,
        arguments: *mut Local<Value>,
    ) -> bool {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let i_isolate = isolate as *mut isolate::Isolate;
        if FunctionCallbackInfo::<Value>::length(info) > index
            && Value::is_object(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, index)))
        {
            let object = FunctionCallbackInfo::<Value>::index(info, index).as_();
            let context = Isolate::get_current_context(isolate);
            let mut value = Local::<Value>::new();
            if !MaybeLocal::<Value>::to_local(
                &try_get_value(isolate, context, object, c"type".as_ptr()),
                &raw mut value,
            ) {
                if isolate::Isolate::has_exception(i_isolate) {
                    return false;
                }
                *code_type = ShellCodeType::None;
                return true;
            }
            if !Value::is_string(Local::<Value>::arrow(&raw const value)) {
                *code_type = ShellCodeType::Invalid;
                return true;
            }
            let worker_type_string = MaybeLocal::<String>::to_local_checked(&mut Value::to_string(
                Local::<Value>::arrow(&raw const value),
                context,
            ));
            rt::object!(str_ = Utf8Value::construct(isolate, Local::<Value>::from_local(worker_type_string)));
            if strcmp(c"classic".as_ptr(), Utf8Value::deref(str_)) == 0 {
                *code_type = ShellCodeType::FileName;
            } else if strcmp(c"string".as_ptr(), Utf8Value::deref(str_)) == 0 {
                *code_type = ShellCodeType::String;
            } else if strcmp(c"function".as_ptr(), Utf8Value::deref(str_)) == 0 {
                *code_type = ShellCodeType::Function;
            } else {
                *code_type = ShellCodeType::Invalid;
            }
            if !arguments.is_null() {
                if !MaybeLocal::<Value>::to_local(
                    &try_get_value(isolate, context, object, c"arguments".as_ptr()),
                    arguments,
                ) {
                    if isolate::Isolate::has_exception(i_isolate) {
                        return false;
                    }
                }
            }
        } else {
            *code_type = ShellCodeType::None;
        }
        true
    }

    #[cfg(feature = "shell")]
    pub unsafe fn function_and_arguments_to_string(
        function: Local<Function>,
        arguments: Local<Value>,
        source: *mut Local<String>,
        isolate: *mut Isolate,
    ) -> bool {
        let context = Isolate::get_current_context(isolate);
        let maybe_function_string =
            Function::function_proto_to_string(Local::<Function>::arrow(&raw const function), context);
        let mut function_string = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(&raw const maybe_function_string, &raw mut function_string) {
            throw_error::<37, 37>(isolate, rt::literal(b"Failed to convert function to string\0"));
            return false;
        }
        *source = String::new_from_utf8_literal_with_type::<2, 2>(isolate, rt::literal(b"(\0"), NewStringType::Normal);
        *source = String::concat(isolate, *source, function_string);
        if (*source).base.base.is_empty() {
            throw_error::<22, 22>(isolate, rt::literal(b"String limit exceeded\0"));
            return false;
        }
        let middle =
            String::new_from_utf8_literal_with_type::<3, 3>(isolate, rt::literal(b")(\0"), NewStringType::Normal);
        *source = String::concat(isolate, *source, middle);
        if (*source).base.base.is_empty() {
            throw_error::<22, 22>(isolate, rt::literal(b"String limit exceeded\0"));
            return false;
        }
        if !arguments.base.base.is_empty() && !Value::is_undefined(Local::<Value>::arrow(&raw const arguments)) {
            if !Value::is_array(Local::<Value>::arrow(&raw const arguments)) {
                throw_error::<29, 29>(isolate, rt::literal(b"'arguments' must be an array\0"));
                return false;
            }
            let comma =
                String::new_from_utf8_literal_with_type::<2, 2>(isolate, rt::literal(b",\0"), NewStringType::Normal);
            let array = arguments.as_array();
            let mut i: u32 = 0;
            while i < Array::length(Local::<Array>::arrow(&raw const array)) {
                if i > 0 {
                    *source = String::concat(isolate, *source, comma);
                    if (*source).base.base.is_empty() {
                        throw_error::<22, 22>(isolate, rt::literal(b"String limit exceeded\0"));
                        return false;
                    }
                }
                let maybe_argument =
                    Object::get_u32(Local::<Array>::arrow(&raw const array) as *mut Object, context, i);
                let mut argument = Local::<Value>::new();
                if !MaybeLocal::<Value>::to_local(&raw const maybe_argument, &raw mut argument) {
                    throw_error::<23, 23>(isolate, rt::literal(b"Failed to get argument\0"));
                    return false;
                }
                if !Value::is_object(Local::<Value>::arrow(&raw const argument))
                    && !Value::is_primitive(Local::<Value>::arrow(&raw const argument))
                {
                    throw_error::<53, 53>(
                        isolate,
                        rt::literal(b"Invalid argument, must be a JSON-serializable object\0"),
                    );
                    return false;
                }
                let mut argument_string = Local::<String>::new();
                if !MaybeLocal::<String>::to_local(
                    &JSON::stringify(context, argument, Local::<String>::new()),
                    &raw mut argument_string,
                ) {
                    throw_error::<37, 37>(isolate, rt::literal(b"Failed to convert argument to string\0"));
                    return false;
                }
                *source = String::concat(isolate, *source, argument_string);
                if (*source).base.base.is_empty() {
                    throw_error::<22, 22>(isolate, rt::literal(b"String limit exceeded\0"));
                    return false;
                }
                i += 1;
            }
        }
        let suffix =
            String::new_from_utf8_literal_with_type::<2, 2>(isolate, rt::literal(b")\0"), NewStringType::Normal);
        *source = String::concat(isolate, *source, suffix);
        if (*source).base.base.is_empty() {
            throw_error::<22, 22>(isolate, rt::literal(b"String limit exceeded\0"));
            return false;
        }
        true
    }

    /// read_source() supports reading source code through `info[index]` as specified
    /// by the `default_type` or an optional options bag provided in `info[index+1]`
    /// (e.g. `options={type: 'code_type', arguments:[...]}`).
    #[cfg(feature = "shell")]
    pub unsafe fn read_source(
        info: *const FunctionCallbackInfo<Value>,
        index: i32,
        default_type: ShellCodeType,
    ) -> MaybeLocal<String> {
        let mut code_type = ShellCodeType::FileName;
        let mut arguments = Local::<Value>::new();
        if !Self::read_code_type_and_arguments(info, index.wrapping_add(1), &raw mut code_type, &raw mut arguments) {
            return MaybeLocal::new();
        }
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let mut source = Local::<String>::new();
        if matches!(code_type, ShellCodeType::None) {
            code_type = default_type;
        }
        match code_type {
            ShellCodeType::Function => {
                if !Value::is_function(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, index))) {
                    return MaybeLocal::new();
                }
                // Source: ( function_to_string )( params )
                if !Self::function_and_arguments_to_string(
                    FunctionCallbackInfo::<Value>::index(info, index).as_function(),
                    arguments,
                    &raw mut source,
                    isolate,
                ) {
                    return MaybeLocal::new();
                }
            }
            ShellCodeType::FileName => {
                if !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, index))) {
                    return MaybeLocal::new();
                }
                rt::object!(
                    filename = Utf8Value::construct(isolate, FunctionCallbackInfo::<Value>::index(info, index))
                );
                if !MaybeLocal::<String>::to_local(
                    &Self::read_file_isolate(isolate, Utf8Value::deref(filename), true),
                    &raw mut source,
                ) {
                    return MaybeLocal::new();
                }
            }
            ShellCodeType::String => {
                if !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, index))) {
                    return MaybeLocal::new();
                }
                source = FunctionCallbackInfo::<Value>::index(info, index).as_string();
            }
            ShellCodeType::None | ShellCodeType::Invalid => return MaybeLocal::<String>::new(),
        }
        MaybeLocal::from_local(source)
    }

    #[cfg(feature = "shell")]
    pub unsafe fn worker_new(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo::<Value>::length(info) < 1
            || (!Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
                && !Value::is_function(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))))
        {
            throw_error::<44, 44>(isolate, rt::literal(b"1st argument must be a string or a function\0"));
            return;
        }
        let mut source = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(&Self::read_source(info, 0, ShellCodeType::FileName), &raw mut source) {
            if isolate::Isolate::has_exception(isolate as *mut isolate::Isolate) {
                return;
            }
            throw_error::<17, 17>(isolate, rt::literal(b"Invalid argument\0"));
            return;
        }
        if !FunctionCallbackInfo::<Value>::is_construct_call(info) {
            throw_error::<36, 36>(isolate, rt::literal(b"Worker must be constructed with new\0"));
            return;
        }
        // Initialize the embedder field to 0; if we return early without
        // creating a new Worker (because the main thread is terminating) we can
        // early-out from the instance calls.
        Object::set_internal_field(
            Local::<Object>::arrow(&FunctionCallbackInfo::<Value>::this_(info)),
            0,
            Local::<Data>::from_local_integer(Integer::make(isolate, 0)),
        );
        {
            // Don't allow workers to create more workers if the main thread
            // is waiting for existing running workers to terminate.
            rt::object!(
                lock_guard = ParkedMutexGuard::construct(
                    isolate::Isolate::main_thread_local_isolate(isolate as *mut isolate::Isolate),
                    LazyInstanceImplMutex::pointer::<8>(WORKERS_MUTEX.p())
                )
            );
            if !*ALLOW_NEW_WORKERS.p() {
                return;
            }
            rt::object!(script = Utf8Value::construct(isolate, Local::<Value>::from_local(source)));
            if Utf8Value::deref(script).is_null() || Utf8Value::length(script) > String::MAX_LENGTH as usize {
                throw_error::<24, 24>(isolate, rt::literal(b"Can't get worker script\0"));
                return;
            }
            // The C++ worker object's lifetime is shared between the
            // CppGCManaged<Worker> object on the heap, which the JavaScript object
            // points to, and an internal std::shared_ptr in the worker thread itself.
            rt::scoped!(shared_ptr<Worker>, worker = memory::make_shared(isolate, Utf8Value::deref(script)));
            let i_isolate = isolate as *mut isolate::Isolate;
            let worker_size_estimate = (4i32 * 1024 * 1024) as usize; // stack + heap.
            let managed = DirectHandle::<objects::Object>::from_handle_worker(CppGCManaged::<Worker>::create(
                i_isolate,
                worker_size_estimate,
                <shared_ptr<Worker>>::new_copy(worker),
                AllocationType::Young,
            ));
            Object::set_internal_field(
                Local::<Object>::arrow(&FunctionCallbackInfo::<Value>::this_(info)),
                0,
                Local::<Data>::from_local_value(Utils::to_local_object(managed)),
            );
            let priority: ThreadPriority = if (*SHELL_OPTIONS.p()).apply_priority.to_bool() {
                ThreadPriority::UserBlocking
            } else {
                ThreadPriority::Default
            };
            if !Worker::start_worker_thread(isolate, <shared_ptr<Worker>>::new_copy(worker), priority) {
                throw_error::<19, 19>(isolate, rt::literal(b"Can't start thread\0"));
                return;
            }
            PerIsolateData::register_worker(PerIsolateData::get(isolate), <shared_ptr<Worker>>::new_copy(worker));
        }
    }

    #[cfg(feature = "shell")]
    pub unsafe fn worker_post_message(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo::<Value>::length(info) < 1 {
            throw_error::<17, 17>(isolate, rt::literal(b"Invalid argument\0"));
            return;
        }
        rt::scoped!(
            CppGCManagedPtr<Worker>,
            worker = get_worker_from_internal_field(isolate, FunctionCallbackInfo::<Value>::this_(info))
        );
        if !CppGCManagedPtr::<Worker>::to_bool(&raw const worker) {
            return;
        }
        let message = FunctionCallbackInfo::<Value>::index(info, 0);
        let transfer: Local<Value> = if FunctionCallbackInfo::<Value>::length(info) >= 2 {
            FunctionCallbackInfo::<Value>::index(info, 1)
        } else {
            undefined(isolate).as_value()
        };
        rt::scoped!(UniquePtrSerializationData, data = Self::serialize_value(isolate, message, transfer));
        if data.to_bool() {
            Worker::post_message(
                CppGCManagedPtr::<Worker>::arrow(&raw mut worker),
                UniquePtrSerializationData::new_move(&raw mut data),
            );
        }
    }

    #[cfg(feature = "shell")]
    pub unsafe fn worker_get_message(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            CppGCManagedPtr<Worker>,
            worker = get_worker_from_internal_field(isolate, FunctionCallbackInfo::<Value>::this_(info))
        );
        if !CppGCManagedPtr::<Worker>::to_bool(&raw const worker) {
            return;
        }
        rt::scoped!(
            UniquePtrSerializationData,
            data = Worker::get_message(CppGCManagedPtr::<Worker>::arrow(&raw mut worker), isolate)
        );
        if data.to_bool() {
            let mut value = Local::<Value>::new();
            if MaybeLocal::<Value>::to_local(
                &Self::deserialize_value(isolate, UniquePtrSerializationData::new_move(&raw mut data)),
                &raw mut value,
            ) {
                ReturnValue::<Value>::set_local::<Value>(
                    &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                    value,
                );
            }
        }
    }
}

/// Task processing one onmessage event received from a Worker.
#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnMessageFromWorkerTask {
    pub base: Task,
    pub isolate: *mut Isolate,
    pub context: Global<Context>,
    pub callback: Global<Value>,
    pub data: UniquePtrSerializationData,
}

#[cfg(feature = "shell")]
impl OnMessageFromWorkerTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const ON_MESSAGE_FROM_WORKER_TASK_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrSerializationData::destroy_2::<()>(&raw mut (*this).data);
        Global::<Value>::destroy(&raw mut (*this).callback);
        Global::<Context>::destroy(&raw mut (*this).context);
        Task::destroy(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        context: Local<Context>,
        callback: Local<Value>,
        mut data: UniquePtrSerializationData,
    ) -> Self {
        let _data = rt::guard(&raw mut data);
        let mut this = Self {
            base: Task::new(),
            isolate,
            context: Global::<Context>::with_isolate(isolate, context),
            callback: Global::<Value>::with_isolate(isolate, callback),
            data: UniquePtrSerializationData::new_move(&raw mut data),
        };
        this.base.vptr = &raw const ON_MESSAGE_FROM_WORKER_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let context = PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate);
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        let global = Context::global(Local::<Context>::arrow(&raw const context));
        // Get the message handler.
        let onmessage = PersistentBase::<Value>::get(&raw const (*this).callback.base, (*this).isolate);
        if !Value::is_function(Local::<Value>::arrow(&raw const onmessage)) {
            return;
        }
        let onmessage_fun = onmessage.as_function();
        rt::object!(try_catch = TryCatch::construct((*this).isolate));
        TryCatch::set_verbose(try_catch, true);
        let mut value = Local::<Value>::new();
        if MaybeLocal::<Value>::to_local(
            &Shell::deserialize_value((*this).isolate, UniquePtrSerializationData::new_move(&raw mut (*this).data)),
            &raw mut value,
        ) {
            let event = Object::make((*this).isolate);
            Maybe::<bool>::to_checked(&Object::create_data_property(
                Local::<Object>::arrow(&raw const event),
                context,
                Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<5, 5>(
                    (*this).isolate,
                    rt::literal(b"data\0"),
                    NewStringType::Internalized,
                )),
                value,
            ));
            let mut argv: [Local<Value>; 1] = [Local::<Value>::from_local_object(event)];
            Function::call(
                Local::<Function>::arrow(&raw const onmessage_fun),
                context,
                Local::<Value>::from_local_object(global),
                1,
                &raw mut argv as *mut Local<Value>,
            );
        }
    }
}

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnMessageFromWorkerTaskVtable {
    pub destroy: unsafe fn(*mut OnMessageFromWorkerTask),
    pub delete: unsafe fn(*mut OnMessageFromWorkerTask),
    pub run: unsafe fn(*mut OnMessageFromWorkerTask),
}

#[cfg(feature = "shell")]
pub static ON_MESSAGE_FROM_WORKER_TASK_VTABLE: rt::Const<(rt::VTable<OnMessageFromWorkerTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OnMessageFromWorkerTaskVtable {
            destroy: OnMessageFromWorkerTask::destroy,
            delete: |p0| unsafe {
                OnMessageFromWorkerTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: OnMessageFromWorkerTask::run,
        },
    },));

/// Check, on the main thread, whether a worker has any enqueued any message
/// events. Workers post this task when posting a message, instead of posting
/// OnMessageFromWorkerTask directly, to avoid races between message posting
/// and onmessage subscription.
#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckMessageFromWorkerTask {
    pub base: Task,
    pub isolate: *mut Isolate,
    pub worker: shared_ptr<Worker>,
}

#[cfg(feature = "shell")]
impl CheckMessageFromWorkerTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const CHECK_MESSAGE_FROM_WORKER_TASK_VTABLE.0.0.slots as *const rt::Table;
        <shared_ptr<Worker>>::destroy(&raw mut (*this).worker);
        Task::destroy(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, mut worker: shared_ptr<Worker>) -> Self {
        let _worker = rt::guard(&raw mut worker);
        let mut this = Self { base: Task::new(), isolate, worker: <shared_ptr<Worker>>::new_move(&raw mut worker) };
        this.base.vptr = &raw const CHECK_MESSAGE_FROM_WORKER_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        // Get the callback for onmessage events from this worker. It's important to
        // do this here, and not in OnMessageFromWorkerTask, because we may get a
        // CleanUpWorkerTask scheduled before the posted OnMessageFromWorkerTask
        // executes, which will
        let callback_pair =
            PerIsolateData::get_worker_on_message(PerIsolateData::get((*this).isolate), &raw const (*this).worker);
        // Bail out if there's no callback -- leave the message queue untouched so
        // that we don't lose the messages and can read them with get_message later.
        // This is slightly different to browser behaviour, where events can be
        // missed, but it's helpful for d8's get_message behaviour.
        if callback_pair.second.base.base.is_empty() {
            return;
        }
        rt::scoped!(UniquePtrSerializationData, result = UniquePtrSerializationData::new());
        while (*UniquePtrSerializationData::assign_move_unique_ptr_move(
            &raw mut result,
            &mut rt::scoped(Worker::try_get_message((*this).worker.arrow())).0,
        ))
        .to_bool()
        {
            // Each onmessage callback call is posted as a separate task.
            TaskRunner::post_task(
                rt::scoped(Platform::get_foreground_task_runner((*G_PLATFORM.p()).arrow(), (*this).isolate)).0.arrow(),
                UniquePtrTask::from_unique_ptr::<UniquePtrOnMessageFromWorkerTask, OnMessageFromWorkerTask>(
                    &mut rt::scoped(make_unique_with_args_on_message_from_worker_task(
                        (*this).isolate,
                        callback_pair.first,
                        callback_pair.second,
                        &raw mut result,
                    ))
                    .0,
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_7_VALUE.p() }),
            );
        }
    }
}

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckMessageFromWorkerTaskVtable {
    pub destroy: unsafe fn(*mut CheckMessageFromWorkerTask),
    pub delete: unsafe fn(*mut CheckMessageFromWorkerTask),
    pub run: unsafe fn(*mut CheckMessageFromWorkerTask),
}

#[cfg(feature = "shell")]
pub static CHECK_MESSAGE_FROM_WORKER_TASK_VTABLE: rt::Const<(rt::VTable<CheckMessageFromWorkerTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CheckMessageFromWorkerTaskVtable {
            destroy: CheckMessageFromWorkerTask::destroy,
            delete: |p0| unsafe {
                CheckMessageFromWorkerTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: CheckMessageFromWorkerTask::run,
        },
    },));

pub trait New<T, U>: Sized {
    unsafe fn new(isolate: T, token: U) -> Self;
}

#[cfg(feature = "shell")]
impl New<*mut Isolate, shared_ptr<Worker>> for CheckMessageFromWorkerTask {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate, worker: shared_ptr<Worker>) -> Self {
        CheckMessageFromWorkerTask::new(isolate, worker)
    }
}

/// Unregister the given isolate from message events from the given worker.
/// This must be done before the isolate or worker are destroyed, so that the
/// global handles for context and callback are cleaned up correctly -- thus the
/// event loop blocks until all workers are unregistered.
#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CleanUpWorkerTask {
    pub base: Task,
    pub isolate: *mut Isolate,
    pub worker: shared_ptr<Worker>,
}

#[cfg(feature = "shell")]
impl CleanUpWorkerTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const CLEAN_UP_WORKER_TASK_VTABLE.0.0.slots as *const rt::Table;
        <shared_ptr<Worker>>::destroy(&raw mut (*this).worker);
        Task::destroy(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, mut worker: shared_ptr<Worker>) -> Self {
        let _worker = rt::guard(&raw mut worker);
        let mut this = Self { base: Task::new(), isolate, worker: <shared_ptr<Worker>>::new_move(&raw mut worker) };
        this.base.vptr = &raw const CLEAN_UP_WORKER_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        PerIsolateData::unregister_worker(PerIsolateData::get((*this).isolate), &raw const (*this).worker);
    }
}

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CleanUpWorkerTaskVtable {
    pub destroy: unsafe fn(*mut CleanUpWorkerTask),
    pub delete: unsafe fn(*mut CleanUpWorkerTask),
    pub run: unsafe fn(*mut CleanUpWorkerTask),
}

#[cfg(feature = "shell")]
pub static CLEAN_UP_WORKER_TASK_VTABLE: rt::Const<(rt::VTable<CleanUpWorkerTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CleanUpWorkerTaskVtable {
            destroy: CleanUpWorkerTask::destroy,
            delete: |p0| unsafe {
                CleanUpWorkerTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: CleanUpWorkerTask::run,
        },
    },));

#[cfg(feature = "shell")]
impl New<*mut Isolate, shared_ptr<Worker>> for CleanUpWorkerTask {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate, worker: shared_ptr<Worker>) -> Self { CleanUpWorkerTask::new(isolate, worker) }
}

impl Shell {
    #[cfg(feature = "shell")]
    pub unsafe fn worker_on_message_getter(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            CppGCManagedPtr<Worker>,
            worker = get_worker_from_internal_field(isolate, FunctionCallbackInfo::<Value>::this_(info))
        );
        if !CppGCManagedPtr::<Worker>::to_bool(&raw const worker) {
            return;
        }
        let callback = PerIsolateData::get_worker_on_message(
            PerIsolateData::get(isolate),
            &rt::scoped(CppGCManagedPtr::<Worker>::as_shared_ptr_2(&raw mut worker)).0,
        )
        .second;
        if !callback.base.base.is_empty() {
            ReturnValue::<Value>::set_local::<Function>(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                callback,
            );
        }
    }

    #[cfg(feature = "shell")]
    pub unsafe fn worker_on_message_setter(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo::<Value>::length(info) < 1 {
            throw_error::<17, 17>(isolate, rt::literal(b"Invalid argument\0"));
            return;
        }
        rt::scoped!(
            CppGCManagedPtr<Worker>,
            worker = get_worker_from_internal_field(isolate, FunctionCallbackInfo::<Value>::this_(info))
        );
        if !CppGCManagedPtr::<Worker>::to_bool(&raw const worker) {
            return;
        }
        let callback = FunctionCallbackInfo::<Value>::index(info, 0);
        if !Value::is_function(Local::<Value>::arrow(&raw const callback)) {
            return;
        }
        PerIsolateData::subscribe_worker_on_message(
            PerIsolateData::get(isolate),
            &rt::scoped(CppGCManagedPtr::<Worker>::as_shared_ptr_2(&raw mut worker)).0,
            Isolate::get_current_context(isolate),
            Local::<Function>::cast(callback),
        );
    }

    #[cfg(feature = "shell")]
    pub unsafe fn worker_terminate(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            CppGCManagedPtr<Worker>,
            worker = get_worker_from_internal_field(isolate, FunctionCallbackInfo::<Value>::this_(info))
        );
        if !CppGCManagedPtr::<Worker>::to_bool(&raw const worker) {
            return;
        }
        Worker::terminate(CppGCManagedPtr::<Worker>::arrow(&raw mut worker));
    }

    #[cfg(feature = "shell")]
    pub unsafe fn worker_terminate_and_wait(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            CppGCManagedPtr<Worker>,
            worker = get_worker_from_internal_field(isolate, FunctionCallbackInfo::<Value>::this_(info))
        );
        if !CppGCManagedPtr::<Worker>::to_bool(&raw const worker) {
            return;
        }
        LocalIsolate::execute_main_thread_while_parked_worker_terminate_and_wait_closure(
            isolate::Isolate::main_thread_local_isolate(isolate as *mut isolate::Isolate),
            WorkerTerminateAndWaitClosure { worker: CppGCManagedPtr::<Worker>::new_move(&raw mut worker) },
        );
    }
}

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerTerminateAndWaitClosure {
    pub worker: CppGCManagedPtr<Worker>,
}

#[cfg(feature = "shell")]
impl WorkerTerminateAndWaitClosure {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { worker: CppGCManagedPtr::<Worker>::new_move(&raw mut (*p1).worker) }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, parked: *const ParkedScope) {
        Worker::terminate_and_wait_for_thread(CppGCManagedPtr::<Worker>::arrow(&raw mut (*this).worker), parked);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CppGCManagedPtr::<Worker>::destroy(&raw mut (*this).worker); }
}

#[cfg(feature = "shell")]
impl rt::Destroy for WorkerTerminateAndWaitClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut WorkerTerminateAndWaitClosure) { WorkerTerminateAndWaitClosure::destroy(this) }
}

impl Shell {
    #[cfg(feature = "shell")]
    pub unsafe fn quit_once(info: *mut FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let exit_code = Value::int32_value(
            Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
            Isolate::get_current_context(isolate),
        )
        .from_maybe(&0);
        Self::reset_on_profile_end_listener(isolate);
        // As we exit the process anyway, we do not dispose the platform and other
        // global data and manually unlock to quell DCHECKs. Other isolates might
        // still be running, so disposing here can cause them to crash.
        let i_isolate = isolate as *mut isolate::Isolate;
        if ThreadManager::is_locked_by_current_thread(isolate::Isolate::thread_manager(i_isolate)) {
            ThreadManager::unlock(isolate::Isolate::thread_manager(i_isolate));
        }
        // When disposing the shared space isolate, the workers (client isolates) need
        // to be terminated first.
        if isolate::Isolate::is_shared_space_isolate(i_isolate) {
            LocalIsolate::execute_main_thread_while_parked::<QuitOnceClosure>(
                isolate::Isolate::main_thread_local_isolate(i_isolate),
                QuitOnceClosure { _empty: 0 },
            );
        }
        // Reset thread-locals here only after stopping workers. They are still used
        // e.g. during heap verification in shared GCs.
        Isolate::exit(isolate);
        Self::on_exit(isolate, false);
        OS::exit_process(exit_code)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuitOnceClosure {
    pub _empty: u8,
}

impl QuitOnceClosure {
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) { Shell::wait_for_running_workers(parked); }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, parked: *const ParkedScope);
}

#[cfg(feature = "shell")]
impl Call for QuitOnceClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, parked: *const ParkedScope) { QuitOnceClosure::call(this, parked) }
}

#[cfg(feature = "shell")]
pub unsafe fn skip_termination_for_fuzzing() -> bool {
    // Triggering termination from JS can cause some non-determinism thus we
    // skip it for correctness fuzzing.
    if (*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool() {
        return true;
    }
    // Termination also currently breaks Fuzzilli's REPRL mechanism as the
    // scheduled termination will prevent the next testcase sent by Fuzzilli from
    // being processed. This will in turn desynchronize the communication
    // between d8 and Fuzzilli, leading to a crash.
    if *FUZZILLI_REPRL.p() {
        return true;
    }
    // --bundle-reprl runs the parts of a bundle in the same way as REPRL runs
    // testcases, so it skips termination too.
    if (*SHELL_OPTIONS.p()).bundle_reprl.to_bool() {
        return true;
    }
    false
}

impl Shell {
    #[cfg(feature = "shell")]
    pub unsafe fn terminate_now(info: *const FunctionCallbackInfo<Value>) {
        if skip_termination_for_fuzzing() {
            return;
        }
        let v8_isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        if !Isolate::is_execution_terminating(v8_isolate) {
            // Force a termination exception for immediate termination.
            let i_isolate = v8_isolate as *mut isolate::Isolate;
            isolate::Isolate::terminate_execution(i_isolate);
        }
    }

    #[cfg(feature = "shell")]
    pub unsafe fn schedule_termination(info: *const FunctionCallbackInfo<Value>) {
        if skip_termination_for_fuzzing() {
            return;
        }
        let v8_isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        // Schedule a termination request, handled by an interrupt later.
        if !Isolate::is_execution_terminating(v8_isolate) {
            Isolate::terminate_execution(v8_isolate);
        }
    }

    #[cfg(feature = "shell")]
    pub unsafe fn quit(info: *const FunctionCallbackInfo<Value>) {
        call_once::<FunctionCallbackInfo<Value>>(
            QUIT_ONCE.p(),
            Some(Self::quit_once),
            info as *mut FunctionCallbackInfo<Value>,
        );
    }

    pub unsafe fn version(info: *const FunctionCallbackInfo<Value>) {
        ReturnValue::<Value>::set_local::<String>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                v8_initialization::V8::get_version(),
                NewStringType::Normal,
                -1,
            )),
        );
    }

    #[cfg(feature = "shell")]
    pub unsafe fn report_exception_message(
        isolate: *mut Isolate,
        message: Local<Message>,
        exception_obj: Local<Value>,
    ) {
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut context = Isolate::get_current_context(isolate);
        rt::scoped!(optional_2<ContextScope, OptionalMoveBaseContextScope>, context_scope = optional_2::<ContextScope, OptionalMoveBaseContextScope>::new());
        if context.base.base.is_empty() {
            context = Local::<Context>::make_persistent_base(
                isolate,
                EVALUATION_CONTEXT.p() as *const PersistentBase<Context>,
            );
            optional_2::<ContextScope, OptionalMoveBaseContextScope>::emplace_context(
                &raw mut context_scope,
                &raw mut context,
            );
        }
        // Exception reporting shouldn't recursively trigger exception reporting, so
        // wrap in a TryCatch.
        rt::object!(try_catch = TryCatch::construct(isolate));
        TryCatch::set_verbose(try_catch, false);
        // Light-weight onerror event handling, similar to that in
        // https://html.spec.whatwg.org/multipage/webappapis.html#report-an-exception
        //
        // TODO(leszeks): Really onerror should be an accessor that sets a proper
        // event handler, add this if we ever actually need it.
        let onerror_name =
            String::new_from_utf8_literal_with_type::<8, 8>(isolate, rt::literal(b"onerror\0"), NewStringType::Normal);
        let mut onerror = Local::<Value>::new();
        if MaybeLocal::<Value>::to_local(
            &Object::get(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                context,
                Local::<Value>::from_local(onerror_name),
            ),
            &raw mut onerror,
        ) && Value::is_function(Local::<Value>::arrow(&raw const onerror))
        {
            let fun = Local::<Function>::cast(onerror);
            let mut message_val = Local::<Value>::from_local_primitive(undefined(isolate));
            let mut source_val = Local::<Value>::from_local_primitive(undefined(isolate));
            let mut lineno_val = Local::<Value>::from_local_primitive(undefined(isolate));
            let mut colno_val = Local::<Value>::from_local_primitive(undefined(isolate));
            if !message.base.base.is_empty() {
                message_val = Local::<Value>::from_local(Message::get(Local::<Message>::arrow(&raw const message)));
                source_val = ScriptOrigin::resource_name(&Message::get_script_origin(Local::<Message>::arrow(
                    &raw const message,
                )));
                lineno_val = Local::<Value>::from_local_integer(Integer::make(
                    isolate,
                    Message::get_line_number(Local::<Message>::arrow(&raw const message), context).from_maybe(&0),
                ));
                colno_val = Local::<Value>::from_local_integer(Integer::make(
                    isolate,
                    Message::get_start_column_with_context(Local::<Message>::arrow(&raw const message), context)
                        .from_maybe(&0)
                        .wrapping_add(1),
                ));
            }
            let mut args: [Local<Value>; 5] = [message_val, source_val, lineno_val, colno_val, exception_obj];
            let mut result = Local::<Value>::new();
            if MaybeLocal::<Value>::to_local(
                &Function::call(
                    Local::<Function>::arrow(&raw const fun),
                    context,
                    Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&raw const context))),
                    5,
                    &raw mut args as *mut Local<Value>,
                ),
                &raw mut result,
            ) {
                if Value::is_true(Local::<Value>::arrow(&raw const result)) {
                    return;
                }
            }
        }
        if Isolate::is_execution_terminating(isolate) {
            return;
        }
        // Converts a V8 value to a C string.
        let to_c_string = ReportExceptionClosure { _empty: 0 };
        // Stringify the exception explicitly. Constructing the Utf8Value below would
        // do this implicitly, but exception_obj may carry a user toString that
        // terminates execution (or throws); doing it here lets us bail before
        // re-entering V8 for the message conversions further down.
        let mut exception_str = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(
            &Value::to_string(Local::<Value>::arrow(&raw const exception_obj), context),
            &raw mut exception_str,
        ) {
            return;
        }
        rt::object!(exception = Utf8Value::construct(isolate, Local::<Value>::from_local(exception_str)));
        let exception_string = ReportExceptionClosure::call(&raw const to_c_string, exception);
        if message.base.base.is_empty() {
            // V8 didn't provide any extra information about this error; just
            // print the exception.
            rt::printf(c"%s\n".as_ptr(), rt::va!(exception_string));
        } else if ScriptOrigin::options(&Message::get_script_origin(Local::<Message>::arrow(&raw const message)))
            .is_wasm()
        {
            // Print wasm-function[(function index)]:(offset): (message).
            let function_index = Message::get_wasm_function_index(Local::<Message>::arrow(&raw const message));
            let offset = Maybe::<i32>::from_just_mut(&mut Message::get_start_column_with_context(
                Local::<Message>::arrow(&raw const message),
                context,
            ));
            rt::printf(c"wasm-function[%d]:0x%x: %s\n".as_ptr(), rt::va!(function_index, offset, exception_string));
        } else {
            // Print (filename):(line number): (message).
            rt::object!(
                filename = Utf8Value::construct(
                    isolate,
                    ScriptOrigin::resource_name(&Message::get_script_origin(Local::<Message>::arrow(
                        &raw const message
                    )))
                )
            );
            let filename_string = ReportExceptionClosure::call(&raw const to_c_string, filename);
            let linenum =
                Message::get_line_number(Local::<Message>::arrow(&raw const message), context).from_maybe(&-1);
            rt::printf(c"%s:%i: %s\n".as_ptr(), rt::va!(filename_string, linenum, exception_string));
            let mut sourceline = Local::<String>::new();
            if MaybeLocal::<String>::to_local(
                &Message::get_source_line(Local::<Message>::arrow(&raw const message), context),
                &raw mut sourceline,
            ) {
                // Print line of source code.
                rt::object!(sourcelinevalue = Utf8Value::construct(isolate, Local::<Value>::from_local(sourceline)));
                let sourceline_string = ReportExceptionClosure::call(&raw const to_c_string, sourcelinevalue);
                rt::printf(c"%s\n".as_ptr(), rt::va!(sourceline_string));
                // Print wavy underline (GetUnderline is deprecated).
                let start = Maybe::<i32>::from_just_mut(&mut Message::get_start_column_with_context(
                    Local::<Message>::arrow(&raw const message),
                    context,
                ));
                for _ in 0..start {
                    rt::printf(c" ".as_ptr(), rt::va!());
                }
                let end = Maybe::<i32>::from_just_mut(&mut Message::get_end_column_with_context(
                    Local::<Message>::arrow(&raw const message),
                    context,
                ));
                for _ in start..end {
                    rt::printf(c"^".as_ptr(), rt::va!());
                }
                rt::printf(c"\n".as_ptr(), rt::va!());
            }
        }
        let mut stack_trace_string = Local::<Value>::new();
        if MaybeLocal::<Value>::to_local(
            &TryCatch::stack_trace_with_exception(context, exception_obj),
            &raw mut stack_trace_string,
        ) && Value::is_string(Local::<Value>::arrow(&raw const stack_trace_string))
        {
            rt::object!(
                stack_trace = Utf8Value::construct(isolate, Local::<Value>::from_local(stack_trace_string.as_string()))
            );
            rt::printf(c"%s\n".as_ptr(), rt::va!(ReportExceptionClosure::call(&raw const to_c_string, stack_trace)));
        }
        rt::printf(c"\n".as_ptr(), rt::va!());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReportExceptionClosure {
    pub _empty: u8,
}

impl ReportExceptionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const Utf8Value) -> *const i8 {
        if !Utf8Value::deref_const(value).is_null() {
            Utf8Value::deref_const(value)
        } else {
            c"<string conversion failed>".as_ptr()
        }
    }
}

impl Shell {
    #[cfg(feature = "shell")]
    pub unsafe fn report_exception(isolate: *mut Isolate, try_catch: *const TryCatch) {
        if Isolate::is_execution_terminating(isolate) {
            rt::printf(c"Got Execution Termination Exception\n".as_ptr(), rt::va!());
        } else {
            Self::report_exception_message(isolate, TryCatch::message(try_catch), TryCatch::exception(try_catch));
        }
    }
}

impl Counter {
    pub unsafe fn bind(this: *mut Self, name: *const i8, is_histogram: bool) {
        OS::str_n_cpy(
            &raw mut (*this).name as *mut i8,
            Self::MAX_NAME_SIZE as usize,
            name,
            Self::MAX_NAME_SIZE as usize,
        );
        // Explicitly null-terminate, in case {name} is longer than {MAX_NAME_SIZE}.
        (*this).name[63] = 0;
        (*this).is_histogram = is_histogram;
    }

    pub unsafe fn add_sample(this: *mut Self, sample: i32) {
        AtomicBaseTrue::<i32>::fetch_add(&raw mut (*this).count.base, 1, MEMORY_ORDER_RELAXED);
        AtomicBaseTrue::<i32>::fetch_add(&raw mut (*this).sample_total.base, sample, MEMORY_ORDER_RELAXED);
    }
}

impl CounterCollection {
    pub unsafe fn construct(this: *mut Self) {
        rt::construct_array(&raw mut (*this).counters as *mut Counter, rt::len(&raw const (*this).counters), |e_1| {
            *e_1 = Counter::new()
        });
        (*this).magic_number = 0xDEADFACE;
        (*this).max_counters = Self::MAX_COUNTERS;
        (*this).max_name_size = Counter::MAX_NAME_SIZE as u32;
        (*this).counters_in_use = 0;
    }

    pub unsafe fn get_next_counter(this: *mut Self) -> *mut Counter {
        if (*this).counters_in_use == Self::MAX_COUNTERS {
            return std::ptr::null_mut::<Counter>();
        }
        let v = (*this).counters_in_use;
        (*this).counters_in_use = v.wrapping_add(1);
        (&raw mut (*this).counters as *mut Counter).offset(v as isize)
    }
}

impl Shell {
    pub unsafe fn map_counters(isolate: *mut Isolate, name: *const i8) {
        *COUNTERS_FILE.p() =
            MemoryMappedFile::create(name, size_of::<CounterCollection>(), LOCAL_COUNTERS.p() as *mut rt::c_void);
        let memory: *mut rt::c_void = if (*COUNTERS_FILE.p()).is_null() {
            std::ptr::null_mut::<rt::c_void>()
        } else {
            let object = *COUNTERS_FILE.p() as *const MemoryMappedFile;
            PosixMemoryMappedFile::memory(object as *const PosixMemoryMappedFile)
        };
        if memory.is_null() {
            rt::printf(c"Could not map counters file %s\n".as_ptr(), rt::va!(name));
            OS::exit_process(1);
        }
        *SHELL_COUNTERS.p() = memory as *mut CounterCollection;
    }

    #[cfg(feature = "shell")]
    pub unsafe fn get_counter(name: *const i8, is_histogram: bool) -> *mut Counter {
        let mut counter: *mut Counter = std::ptr::null_mut::<Counter>();
        {
            let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(COUNTER_MUTEX.p()));
            let map_entry: __hash_map_iterator<HashIteratorString_13> = {
                rt::temp!(t, basic_string<i8>);
                UnorderedMapCounter::find(*COUNTER_MAP.p(), {
                    <basic_string<i8>>::construct_with_s(t.p(), name, rt::zeroed!(allocator<i8>));
                    t.live()
                })
            };
            if !eq::<basic_string<i8>, *mut Counter>(map_entry, UnorderedMapCounter::end(*COUNTER_MAP.p())) {
                counter = (*map_entry.arrow()).second;
            }
        }
        if counter.is_null() {
            let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(COUNTER_MUTEX.p()));
            {
                rt::temp!(t, basic_string<i8>);
                counter = *UnorderedMapCounter::index_move(*COUNTER_MAP.p(), {
                    <basic_string<i8>>::construct_with_s(t.p(), name, rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
            if counter.is_null() {
                counter = CounterCollection::get_next_counter(*SHELL_COUNTERS.p());
                if counter.is_null() {
                    // Too many counters.
                    return std::ptr::null_mut::<Counter>();
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    *UnorderedMapCounter::index_move(*COUNTER_MAP.p(), {
                        <basic_string<i8>>::construct_with_s(t.p(), name, rt::zeroed!(allocator<i8>));
                        t.live()
                    }) = counter;
                }
                Counter::bind(counter, name, is_histogram);
            }
        }
        counter
    }

    #[cfg(feature = "shell")]
    pub unsafe fn lookup_counter(name: *const i8) -> *mut i32 {
        let counter = Self::get_counter(name, false);
        if !counter.is_null() { Counter::ptr(counter) } else { std::ptr::null_mut::<i32>() }
    }

    #[cfg(feature = "shell")]
    pub unsafe fn create_histogram(name: *const i8, min: i32, max: i32, buckets: usize) -> *mut rt::c_void {
        Self::get_counter(name, true) as *mut rt::c_void
    }

    pub unsafe fn add_histogram_sample(histogram: *mut rt::c_void, sample: i32) {
        let counter = histogram as *mut Counter;
        Counter::add_sample(counter, sample);
    }

    /// Turn a value into a human-readable string.
    #[cfg(feature = "shell")]
    pub unsafe fn stringify(isolate: *mut Isolate, value: Local<Value>) -> Local<String> {
        let context =
            Local::<Context>::make_persistent_base(isolate, EVALUATION_CONTEXT.p() as *const PersistentBase<Context>);
        if (*STRINGIFY_FUNCTION.p()).base.base.is_empty() {
            let source = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                isolate,
                *STRINGIFY_SOURCE.p(),
                NewStringType::Normal,
                -1,
            ));
            let name = String::new_from_utf8_literal_with_type::<13, 13>(
                isolate,
                rt::literal(b"d8-stringify\0"),
                NewStringType::Normal,
            );
            rt::local!(
                origin = ScriptOrigin::construct(
                    Local::<Value>::from_local(name),
                    0,
                    0,
                    false,
                    -1,
                    Local::<Value>::new(),
                    false,
                    false,
                    false,
                    Local::<Data>::new()
                )
            );
            let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(context, source, origin));
            PersistentBase::<Function>::reset_with_isolate(
                STRINGIFY_FUNCTION.p() as *mut PersistentBase<Function>,
                isolate,
                &MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                    Local::<Script>::arrow(&raw const script),
                    context,
                ))
                .as_function(),
            );
        }
        let fun =
            Local::<Function>::make_persistent_base(isolate, STRINGIFY_FUNCTION.p() as *const PersistentBase<Function>);
        let mut argv: [Local<Value>; 1] = [value];
        rt::object!(try_catch = TryCatch::construct(isolate));
        let mut result = Function::call(
            Local::<Function>::arrow(&raw const fun),
            context,
            Local::<Value>::from_local_primitive(undefined(isolate)),
            1,
            &raw mut argv as *mut Local<Value>,
        );
        if result.is_empty() {
            return String::empty(isolate);
        }
        MaybeLocal::<Value>::to_local_checked(&raw mut result).as_string()
    }

    pub unsafe fn node_type_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        ReturnValue::<Value>::set_local::<Number>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Number::make_i32(isolate, 1),
        );
    }
}

#[repr(u16)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSApiInstanceType {
    /// FunctionTemplateInfo::NO_JS_API_OBJECT_TYPE.
    GenericApiObject = 0,
    EventTarget,
    Node,
    Element,
    HTMLElement,
    HTMLDivElement,
}

pub unsafe fn new_dom_function_template(
    isolate: *mut Isolate,
    instance_type: JSApiInstanceType,
) -> Local<FunctionTemplate> {
    FunctionTemplate::make(
        isolate,
        None,
        Local::<Data>::from_local_value(Local::<Value>::new()),
        Local::<Signature>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        std::ptr::null::<CFunction>(),
        instance_type as u16,
        0,
        0,
    )
}

impl Shell {
    pub unsafe fn create_event_target_template(isolate: *mut Isolate) -> Local<FunctionTemplate> {
        let event_target = new_dom_function_template(isolate, JSApiInstanceType::EventTarget);
        event_target
    }

    #[cfg(feature = "shell")]
    pub unsafe fn create_node_templates(
        isolate: *mut Isolate,
        event_target: Local<FunctionTemplate>,
    ) -> Local<FunctionTemplate> {
        let node = new_dom_function_template(isolate, JSApiInstanceType::Node);
        FunctionTemplate::inherit(Local::<FunctionTemplate>::arrow(&raw const node), event_target);
        let data = PerIsolateData::get(isolate);
        PerIsolateData::set_dom_node_ctor(data, node);
        let proto_template = FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(&raw const node));
        let signature = Signature::make(isolate, node);
        let node_type = FunctionTemplate::make(
            isolate,
            Some(Self::node_type_callback),
            Local::<Data>::from_local_value(Local::<Value>::new()),
            signature,
            0,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            JSApiInstanceType::GenericApiObject as u16,
            JSApiInstanceType::Element as u16,
            JSApiInstanceType::HTMLDivElement as u16,
        );
        FunctionTemplate::set_accept_any_receiver(Local::<FunctionTemplate>::arrow(&raw const node_type), false);
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const proto_template) as *mut Template,
            Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<9, 9>(
                isolate,
                rt::literal(b"nodeType\0"),
                NewStringType::Normal,
            )),
            node_type,
            Local::<FunctionTemplate>::new(),
            NONE,
        );
        let element = new_dom_function_template(isolate, JSApiInstanceType::Element);
        FunctionTemplate::inherit(Local::<FunctionTemplate>::arrow(&raw const element), node);
        let html_element = new_dom_function_template(isolate, JSApiInstanceType::HTMLElement);
        FunctionTemplate::inherit(Local::<FunctionTemplate>::arrow(&raw const html_element), element);
        let div_element = new_dom_function_template(isolate, JSApiInstanceType::HTMLDivElement);
        FunctionTemplate::inherit(Local::<FunctionTemplate>::arrow(&raw const div_element), html_element);
        div_element
    }

    /// Note: the result is cached per isolate (see get_or_create_global_template), so
    /// it must not depend on the context or on state that changes after startup.
    #[cfg(feature = "shell")]
    pub unsafe fn create_global_template(isolate: *mut Isolate) -> Local<ObjectTemplate> {
        let global_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
            Local::<Name>::from_local_symbol(Symbol::get_to_string_tag(isolate)),
            Local::<Data>::from_local(String::new_from_utf8_literal_with_type::<7, 7>(
                isolate,
                rt::literal(b"global\0"),
                NewStringType::Normal,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
            isolate,
            c"onerror".as_ptr(),
            Local::<Data>::from_local_primitive(null(isolate)),
            NONE,
        );
        let version_func_template = FunctionTemplate::make(
            isolate,
            Some(Self::version),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::set_accept_any_receiver(
            Local::<FunctionTemplate>::arrow(&raw const version_func_template),
            false,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
            isolate,
            c"version".as_ptr(),
            Local::<Data>::from_local_function_template(version_func_template),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
            isolate,
            c"print".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::print),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
            isolate,
            c"printErr".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::print_err),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
            isolate,
            c"write".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::write_stdout),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if !(*V8_FLAGS.p()).fuzzing.to_bool() {
            Template::set_isolate(
                Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
                isolate,
                c"writeFile".as_ptr(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::write_file),
                    Local::<Data>::new(),
                    Local::<Signature>::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
            isolate,
            c"read".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::read_file),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
            isolate,
            c"readbuffer".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::read_buffer),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
            isolate,
            c"readline".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::read_line),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
            isolate,
            c"load".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::execute_file),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
            isolate,
            c"setTimeout".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_timeout),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        // Some Emscripten-generated code tries to call 'quit', which in turn would
        // call C's exit(). This would lead to memory leaks, because there is no way
        // we can terminate cleanly then, so we need a way to hide 'quit'.
        if !(*SHELL_OPTIONS.p()).omit_quit.to_bool() {
            Template::set_isolate(
                Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
                isolate,
                c"quit".as_ptr(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::quit),
                    Local::<Data>::new(),
                    Local::<Signature>::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
            isolate,
            c"Realm".as_ptr(),
            Local::<Data>::from_local_object_template(Self::create_realm_template(isolate)),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
            isolate,
            c"performance".as_ptr(),
            Local::<Data>::from_local_object_template(Self::create_performance_template(isolate)),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
            isolate,
            c"Worker".as_ptr(),
            Local::<Data>::from_local_function_template(Self::create_worker_template(isolate)),
            NONE,
        );
        // Prevent fuzzers from creating side effects.
        if !(*V8_FLAGS.p()).fuzzing.to_bool() {
            Template::set_isolate(
                Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
                isolate,
                c"os".as_ptr(),
                Local::<Data>::from_local_object_template(Self::create_os_template(isolate)),
                NONE,
            );
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
            isolate,
            c"d8".as_ptr(),
            Local::<Data>::from_local_object_template(Self::create_d8_template(isolate)),
            NONE,
        );
        if (*V8_FLAGS.p()).expose_async_hooks.to_bool() {
            Template::set_isolate(
                Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
                isolate,
                c"async_hooks".as_ptr(),
                Local::<Data>::from_local_object_template(Self::create_async_hook_template(isolate)),
                NONE,
            );
        }
        global_template
    }

    #[cfg(feature = "shell")]
    pub unsafe fn get_or_create_global_template(isolate: *mut Isolate) -> Local<ObjectTemplate> {
        // Creating the global template is fairly expensive compared to the rest of
        // the context setup, e.g. in REPRL mode, which creates a new context for
        // every script. None of the templates depend on the context, so all contexts
        // of an isolate (including realms) share one global template. In particular,
        // all d8.dom objects of an isolate are instances of the same templates (see
        // set_dom_node_ctor), no matter in which context they were created.
        let data = PerIsolateData::get(isolate);
        if (*data).global_template.base.base.is_empty() {
            PersistentBase::<ObjectTemplate>::reset_with_isolate(
                &raw mut (*data).global_template.base,
                isolate,
                &Self::create_global_template(isolate),
            );
        }
        PersistentBase::<ObjectTemplate>::get(&raw const (*data).global_template.base, isolate)
    }

    /// os.chdir(dir) changes directory to the given directory.  Throws an
    /// exception/ on error.
    #[cfg(feature = "shell")]
    pub unsafe fn change_directory_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        if FunctionCallbackInfo::<Value>::length(info) != 1 {
            throw_error::<27, 27>(isolate, rt::literal(b"chdir() takes one argument\0"));
            return;
        }
        rt::object!(directory = SafeUtf8Value::construct(isolate, FunctionCallbackInfo::<Value>::index(info, 0)));
        if !SafeUtf8Value::to_bool(directory) {
            return;
        }
        if {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), SafeUtf8Value::deref(directory), rt::zeroed!(allocator<i8>));
            !Self::change_working_directory(t.live(), /* print_error= */ false)
        } {
            throw_error::<39, 39>(isolate, rt::literal(b"os.chdir(): Failed to change directory\0"));
        }
    }

    #[cfg(feature = "shell")]
    pub unsafe fn create_os_template(isolate: *mut Isolate) -> Local<ObjectTemplate> {
        let os_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        Self::add_os_methods(isolate, os_template);
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const os_template) as *mut Template,
            isolate,
            c"chdir".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::change_directory_callback),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const os_template) as *mut Template,
            isolate,
            c"name".as_ptr(),
            Local::<Data>::from_local(String::new_from_utf8_literal_with_type::<6, 6>(
                isolate,
                rt::literal(b"linux\0"),
                NewStringType::Normal,
            )),
            READ_ONLY,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const os_template) as *mut Template,
            isolate,
            c"d8Path".as_ptr(),
            Local::<Data>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                isolate,
                ShellOptionsDisallowReassignment::<*const i8, false>::to_str(&raw const (*SHELL_OPTIONS.p()).d8_path),
                NewStringType::Normal,
                -1,
            ))),
            READ_ONLY,
        );
        os_template
    }

    #[cfg(feature = "shell")]
    pub unsafe fn create_worker_template(isolate: *mut Isolate) -> Local<FunctionTemplate> {
        let worker_fun_template = FunctionTemplate::make(
            isolate,
            Some(Self::worker_new),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let worker_signature = Signature::make(isolate, worker_fun_template);
        FunctionTemplate::set_class_name(
            Local::<FunctionTemplate>::arrow(&raw const worker_fun_template),
            String::new_from_utf8_literal_with_type::<7, 7>(isolate, rt::literal(b"Worker\0"), NewStringType::Normal),
        );
        FunctionTemplate::read_only_prototype(Local::<FunctionTemplate>::arrow(&raw const worker_fun_template));
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const worker_fun_template,
            ))) as *mut Template,
            isolate,
            c"terminate".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::worker_terminate),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                worker_signature,
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const worker_fun_template,
            ))) as *mut Template,
            isolate,
            c"terminateAndWait".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::worker_terminate_and_wait),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                worker_signature,
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const worker_fun_template,
            ))) as *mut Template,
            isolate,
            c"postMessage".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::worker_post_message),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                worker_signature,
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const worker_fun_template,
            ))) as *mut Template,
            isolate,
            c"getMessage".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::worker_get_message),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                worker_signature,
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const worker_fun_template,
            ))) as *mut Template,
            Local::<Name>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                isolate,
                c"onmessage".as_ptr(),
                NewStringType::Internalized,
                -1,
            ))),
            FunctionTemplate::make(
                isolate,
                Some(Self::worker_on_message_getter),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                worker_signature,
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            ),
            FunctionTemplate::make(
                isolate,
                Some(Self::worker_on_message_setter),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                worker_signature,
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            ),
            NONE,
        );
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const worker_fun_template,
            ))),
            1,
        );
        worker_fun_template
    }

    #[cfg(feature = "shell")]
    pub unsafe fn create_async_hook_template(isolate: *mut Isolate) -> Local<ObjectTemplate> {
        let async_hooks_templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const async_hooks_templ) as *mut Template,
            isolate,
            c"createHook".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::async_hooks_create_hook),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const async_hooks_templ) as *mut Template,
            isolate,
            c"executionAsyncId".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::async_hooks_execution_async_id),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const async_hooks_templ) as *mut Template,
            isolate,
            c"triggerAsyncId".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::async_hooks_trigger_async_id),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        async_hooks_templ
    }

    #[cfg(feature = "shell")]
    pub unsafe fn create_performance_template(isolate: *mut Isolate) -> Local<ObjectTemplate> {
        let performance_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        if (*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool() {
            // Stubs for differential fuzzing.
            Template::set_isolate(
                Local::<ObjectTemplate>::arrow(&raw const performance_template) as *mut Template,
                isolate,
                c"now".as_ptr(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::performance_stub),
                    Local::<Data>::new(),
                    Local::<Signature>::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
            Template::set_isolate(
                Local::<ObjectTemplate>::arrow(&raw const performance_template) as *mut Template,
                isolate,
                c"mark".as_ptr(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::performance_stub),
                    Local::<Data>::new(),
                    Local::<Signature>::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
            Template::set_isolate(
                Local::<ObjectTemplate>::arrow(&raw const performance_template) as *mut Template,
                isolate,
                c"measure".as_ptr(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::performance_stub),
                    Local::<Data>::new(),
                    Local::<Signature>::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
            Template::set_isolate(
                Local::<ObjectTemplate>::arrow(&raw const performance_template) as *mut Template,
                isolate,
                c"measureMemory".as_ptr(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::performance_stub),
                    Local::<Data>::new(),
                    Local::<Signature>::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
        } else {
            Template::set_isolate(
                Local::<ObjectTemplate>::arrow(&raw const performance_template) as *mut Template,
                isolate,
                c"now".as_ptr(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::performance_now),
                    Local::<Data>::new(),
                    Local::<Signature>::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
            Template::set_isolate(
                Local::<ObjectTemplate>::arrow(&raw const performance_template) as *mut Template,
                isolate,
                c"mark".as_ptr(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::performance_mark),
                    Local::<Data>::new(),
                    Local::<Signature>::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
            Template::set_isolate(
                Local::<ObjectTemplate>::arrow(&raw const performance_template) as *mut Template,
                isolate,
                c"measure".as_ptr(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::performance_measure),
                    Local::<Data>::new(),
                    Local::<Signature>::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
            Template::set_isolate(
                Local::<ObjectTemplate>::arrow(&raw const performance_template) as *mut Template,
                isolate,
                c"measureMemory".as_ptr(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::performance_measure_memory),
                    Local::<Data>::new(),
                    Local::<Signature>::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
        }
        performance_template
    }

    #[cfg(feature = "shell")]
    pub unsafe fn create_realm_template(isolate: *mut Isolate) -> Local<ObjectTemplate> {
        let realm_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const realm_template) as *mut Template,
            isolate,
            c"current".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::realm_current),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const realm_template) as *mut Template,
            isolate,
            c"owner".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::realm_owner),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const realm_template) as *mut Template,
            isolate,
            c"global".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::realm_global),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const realm_template) as *mut Template,
            isolate,
            c"create".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::realm_create),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const realm_template) as *mut Template,
            isolate,
            c"createAllowCrossRealmAccess".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::realm_create_allow_cross_realm_access),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const realm_template) as *mut Template,
            isolate,
            c"navigate".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::realm_navigate),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const realm_template) as *mut Template,
            isolate,
            c"navigateSameOrigin".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::realm_navigate_same_origin),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const realm_template) as *mut Template,
            isolate,
            c"detachGlobal".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::realm_detach_global),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const realm_template) as *mut Template,
            isolate,
            c"dispose".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::realm_dispose),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const realm_template) as *mut Template,
            isolate,
            c"switch".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::realm_switch),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const realm_template) as *mut Template,
            isolate,
            c"eval".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::realm_eval),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const realm_template) as *mut Template,
            Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<7, 7>(
                isolate,
                rt::literal(b"shared\0"),
                NewStringType::Normal,
            )),
            Some(Self::realm_shared_get_plain),
            Some(Self::realm_shared_set_plain),
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        realm_template
    }
}

/// Getter helper for lazily created function template properties: instantiates
/// `templ` in the creation context of the holder, i.e. in the same context in
/// which an eagerly instantiated template property would have been created.
/// This is not necessarily the current context, e.g. when another realm
/// accesses the property first.
pub unsafe fn return_lazy_template_function(info: *const PropertyCallbackInfo<Value>, templ: Local<FunctionTemplate>) {
    let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
    // The holder is an instance of an ObjectTemplate, so it always has a
    // creation context.
    let context = Object::get_creation_context_checked_with_isolate(
        Local::<Object>::arrow(&PropertyCallbackInfo::<Value>::holder(info)),
        isolate,
    );
    let mut function = Local::<Function>::new();
    if MaybeLocal::<Function>::to_local(
        &FunctionTemplate::get_function(Local::<FunctionTemplate>::arrow(&raw const templ), context),
        &raw mut function,
    ) {
        ReturnValue::<Value>::set_local::<Function>(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            function,
        );
    }
}

impl Shell {
    #[cfg(feature = "shell")]
    pub unsafe fn get_or_create_test_fast_c_api_template(isolate: *mut Isolate) -> Local<FunctionTemplate> {
        // create_test_fast_c_api_template registers the template as the test API object
        // constructor, which is_fast_c_api_object() checks against. Creating it only
        // once per isolate makes that check consistent for all contexts.
        let mut templ = PerIsolateData::get_test_api_object_ctor(PerIsolateData::get(isolate));
        if templ.base.base.is_empty() {
            templ = Self::create_test_fast_c_api_template(isolate);
        }
        templ
    }

    #[cfg(feature = "shell")]
    pub unsafe fn get_or_create_leaf_interface_type_template(isolate: *mut Isolate) -> Local<FunctionTemplate> {
        let data = PerIsolateData::get(isolate);
        if (*data).leaf_interface_type_template.base.base.is_empty() {
            PersistentBase::<FunctionTemplate>::reset_with_isolate(
                &raw mut (*data).leaf_interface_type_template.base,
                isolate,
                &Self::create_leaf_interface_type_template(isolate),
            );
        }
        PersistentBase::<FunctionTemplate>::get(&raw const (*data).leaf_interface_type_template.base, isolate)
    }

    #[cfg(feature = "shell")]
    pub unsafe fn create_d8_template(isolate: *mut Isolate) -> Local<ObjectTemplate> {
        let d8_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        let file_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const file_template) as *mut Template,
            isolate,
            c"read".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::read_file),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const file_template) as *mut Template,
            isolate,
            c"execute".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::execute_file),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const file_template) as *mut Template,
            isolate,
            c"exists".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::file_exists),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if (*V8_FLAGS.p()).wasm_memory_control.to_bool() {
            Template::set_isolate(
                Local::<ObjectTemplate>::arrow(&raw const file_template) as *mut Template,
                isolate,
                c"create_wasm_memory_map_descriptor".as_ptr(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::create_wasm_memory_map_descriptor),
                    Local::<Data>::new(),
                    Local::<Signature>::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"file".as_ptr(),
            Local::<Data>::from_local_object_template(file_template),
            NONE,
        );
        let log_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const log_template) as *mut Template,
            isolate,
            c"getAndStop".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::log_get_and_stop),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"log".as_ptr(),
            Local::<Data>::from_local_object_template(log_template),
            NONE,
        );
        let dom_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        let event_target = Self::create_event_target_template(isolate);
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const dom_template) as *mut Template,
            isolate,
            c"EventTarget".as_ptr(),
            Local::<Data>::from_local_function_template(event_target),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const dom_template) as *mut Template,
            isolate,
            c"Div".as_ptr(),
            Local::<Data>::from_local_function_template(Self::create_node_templates(isolate, event_target)),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"dom".as_ptr(),
            Local::<Data>::from_local_object_template(dom_template),
            NONE,
        );
        let test_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        // For different runs of correctness fuzzing the bytecode of a function
        // might get flushed, resulting in spurious errors.
        if !(*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool() {
            Template::set_isolate(
                Local::<ObjectTemplate>::arrow(&raw const test_template) as *mut Template,
                isolate,
                c"verifySourcePositions".as_ptr(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::test_verify_source_positions),
                    Local::<Data>::new(),
                    Local::<Signature>::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
        }
        // Correctness fuzzing will attempt to compare results of tests with and
        // without turbo_fast_api_calls, so we don't expose the fast_c_api
        // constructor when --correctness_fuzzer_suppressions is on.
        if (*SHELL_OPTIONS.p()).expose_fast_api.to_bool()
            && (*V8_FLAGS.p()).turbo_fast_api_calls.to_bool()
            && !(*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool()
        {
            // Instantiating these templates is fairly expensive compared to the rest
            // of the context setup, and most scripts do not use them, so they are
            // only instantiated on first access.
            Template::set_lazy_data_property(
                Local::<ObjectTemplate>::arrow(&raw const test_template) as *mut Template,
                Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<9, 9>(
                    isolate,
                    rt::literal(b"FastCAPI\0"),
                    NewStringType::Normal,
                )),
                ShellCreateD8TemplateClosure::to_fn(&ShellCreateD8TemplateClosure { _empty: 0 }),
                Local::<Data>::new(),
                NONE,
                SideEffectType::HasSideEffect,
                SideEffectType::HasSideEffect,
            );
            Template::set_lazy_data_property(
                Local::<ObjectTemplate>::arrow(&raw const test_template) as *mut Template,
                Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<18, 18>(
                    isolate,
                    rt::literal(b"LeafInterfaceType\0"),
                    NewStringType::Normal,
                )),
                ShellCreateD8TemplateClosure_2::to_fn(&ShellCreateD8TemplateClosure_2 { _empty: 0 }),
                Local::<Data>::new(),
                NONE,
                SideEffectType::HasSideEffect,
                SideEffectType::HasSideEffect,
            );
        }
        // Allows testing code paths that are triggered when Origin Trials are
        // added in the browser.
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const test_template) as *mut Template,
            isolate,
            c"installConditionalFeatures".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::install_conditional_features),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const test_template) as *mut Template,
            isolate,
            c"createInterceptorObject".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::create_interceptor_object),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const test_template) as *mut Template,
            isolate,
            c"createAccessCheckedObject".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::create_access_checked_object),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const test_template) as *mut Template,
            isolate,
            c"createAccessCheckedInterceptorObject".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::create_access_checked_interceptor_object),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const test_template) as *mut Template,
            isolate,
            c"setAccessPolicy".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_access_policy),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"test".as_ptr(),
            Local::<Data>::from_local_object_template(test_template),
            NONE,
        );
        let promise_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const promise_template) as *mut Template,
            isolate,
            c"setHooks".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_promise_hooks),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                Local::<Signature>::new(),
                4,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"promise".as_ptr(),
            Local::<Data>::from_local_object_template(promise_template),
            NONE,
        );
        let debugger_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const debugger_template) as *mut Template,
            isolate,
            c"enable".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::enable_debugger),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const debugger_template) as *mut Template,
            isolate,
            c"disable".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::disable_debugger),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"debugger".as_ptr(),
            Local::<Data>::from_local_object_template(debugger_template),
            NONE,
        );
        let serializer_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const serializer_template) as *mut Template,
            isolate,
            c"serialize".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::serializer_serialize),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const serializer_template) as *mut Template,
            isolate,
            c"deserialize".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::serializer_deserialize),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                Local::<Signature>::new(),
                1,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"serializer".as_ptr(),
            Local::<Data>::from_local_object_template(serializer_template),
            NONE,
        );
        let wasm_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const wasm_template) as *mut Template,
            isolate,
            c"serializeModule".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::wasm_serialize_module),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const wasm_template) as *mut Template,
            isolate,
            c"deserializeModule".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::wasm_deserialize_module),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"wasm".as_ptr(),
            Local::<Data>::from_local_object_template(wasm_template),
            NONE,
        );
        let profiler_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const profiler_template) as *mut Template,
            isolate,
            c"setOnProfileEndListener".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::profiler_set_on_profile_end_listener),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const profiler_template) as *mut Template,
            isolate,
            c"triggerSample".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::profiler_trigger_sample),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"profiler".as_ptr(),
            Local::<Data>::from_local_object_template(profiler_template),
            NONE,
        );
        let constants_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        if !(*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool() {
            // Don't expose these constants in differential-fuzzing builds as they
            // differ with lower-limits mode.
            Template::set(
                Local::<ObjectTemplate>::arrow(&raw const constants_template) as *mut Template,
                Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<22, 22>(
                    isolate,
                    rt::literal(b"maxFixedArrayCapacity\0"),
                    NewStringType::Internalized,
                )),
                Local::<Data>::from_local_number(Number::make_u32(isolate, MAX_FIXED_ARRAY_CAPACITY)),
                NONE,
            );
            Template::set(
                Local::<ObjectTemplate>::arrow(&raw const constants_template) as *mut Template,
                Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<19, 19>(
                    isolate,
                    rt::literal(b"maxFastArrayLength\0"),
                    NewStringType::Internalized,
                )),
                Local::<Data>::from_local_number(Number::make_u32(isolate, JSArray::MAX_FAST_ARRAY_LENGTH)),
                NONE,
            );
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"constants".as_ptr(),
            Local::<Data>::from_local_object_template(constants_template),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"getContinuationPreservedEmbedderDataViaAPIForTesting".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::get_continuation_preserved_embedder_data),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"terminateNow".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::terminate_now),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"terminate".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::schedule_termination),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"getExtrasBindingObject".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::get_extras_binding_object),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if !(*SHELL_OPTIONS.p()).omit_quit.to_bool() {
            Template::set_isolate(
                Local::<ObjectTemplate>::arrow(&raw const d8_template) as *mut Template,
                isolate,
                c"quit".as_ptr(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::quit),
                    Local::<Data>::new(),
                    Local::<Signature>::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
        }
        d8_template
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellCreateD8TemplateClosure {
    pub _empty: u8,
}

impl ShellCreateD8TemplateClosure {
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn __invoke(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        Self::call(std::ptr::null::<Self>(), property, info);
    }

    #[cfg(feature = "shell")]
    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> {
        Some(Self::__invoke_plain)
    }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn call(this: *const Self, property: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        return_lazy_template_function(
            info,
            Shell::get_or_create_test_fast_c_api_template(PropertyCallbackInfo::<Value>::get_isolate(info)),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellCreateD8TemplateClosure_2 {
    pub _empty: u8,
}

impl ShellCreateD8TemplateClosure_2 {
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn __invoke(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        Self::call(std::ptr::null::<Self>(), property, info);
    }

    #[cfg(feature = "shell")]
    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> {
        Some(Self::__invoke_plain)
    }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn call(this: *const Self, property: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        return_lazy_template_function(
            info,
            Shell::get_or_create_leaf_interface_type_template(PropertyCallbackInfo::<Value>::get_isolate(info)),
        );
    }
}

#[cfg(feature = "shell")]
pub unsafe fn print_message_callback(message: Local<Message>, error: Local<Value>) {
    let isolate = Isolate::get_current();
    match Message::error_level(Local::<Message>::arrow(&raw const message)) as MessageErrorLevel {
        Isolate::MESSAGE_WARNING | Isolate::MESSAGE_LOG | Isolate::MESSAGE_INFO | Isolate::MESSAGE_DEBUG => {}
        Isolate::MESSAGE_ERROR => {
            Shell::report_exception_message(isolate, message, error);
            return;
        }
        _ => {
            unreachable!();
        }
    }
    // Converts a V8 value to a C string.
    let to_c_string = PrintMessageCallbackClosure { _empty: 0 };
    rt::object!(
        msg = Utf8Value::construct(
            isolate,
            Local::<Value>::from_local(Message::get(Local::<Message>::arrow(&raw const message)))
        )
    );
    let msg_string = PrintMessageCallbackClosure::call(&raw const to_c_string, msg);
    // Print (filename):(line number): (message).
    rt::object!(
        filename = Utf8Value::construct(
            isolate,
            ScriptOrigin::resource_name(&Message::get_script_origin(Local::<Message>::arrow(&raw const message)))
        )
    );
    let filename_string = PrintMessageCallbackClosure::call(&raw const to_c_string, filename);
    let maybeline =
        Message::get_line_number(Local::<Message>::arrow(&raw const message), Isolate::get_current_context(isolate));
    let linenum: i32 = if maybeline.is_just() { Maybe::<i32>::from_just(&raw const maybeline) } else { -1 };
    rt::printf(c"%s:%i: %s\n".as_ptr(), rt::va!(filename_string, linenum, msg_string));
}

#[cfg(feature = "shell")]
pub unsafe fn print_message_callback_plain(p0: usize, p1: usize) {
    print_message_callback(rt::same_bytes(p0), rt::same_bytes(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintMessageCallbackClosure {
    pub _empty: u8,
}

impl PrintMessageCallbackClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const Utf8Value) -> *const i8 {
        if !Utf8Value::deref_const(value).is_null() {
            Utf8Value::deref_const(value)
        } else {
            c"<string conversion failed>".as_ptr()
        }
    }
}

impl Shell {
    #[cfg(feature = "shell")]
    pub unsafe fn promise_reject_callback(data: PromiseRejectMessage) {
        if (*SHELL_OPTIONS.p()).ignore_unhandled_promises.to_bool() {
            return;
        }
        let promise = PromiseRejectMessage::get_promise(&raw const data);
        let isolate = Isolate::get_current();
        let isolate_data = PerIsolateData::get(isolate);
        if matches!(
            PromiseRejectMessage::get_event(&raw const data),
            PromiseRejectEvent::PromiseHandlerAddedAfterReject
        ) {
            PerIsolateData::remove_unhandled_promise(isolate_data, promise);
            return;
        }
        let i_isolate = isolate as *mut isolate::Isolate;
        let capture_exceptions = isolate::Isolate::get_capture_stack_trace_for_uncaught_exceptions(i_isolate);
        Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, true, 10, StackTrace::OVERVIEW);
        let mut exception = PromiseRejectMessage::get_value(&raw const data);
        let mut message = Local::<Message>::new();
        // Assume that all objects are stack-traces.
        if Value::is_object(Local::<Value>::arrow(&raw const exception)) {
            message = Exception::create_message(isolate, exception);
        }
        if !Value::is_native_error(Local::<Value>::arrow(&raw const exception))
            && (message.base.base.is_empty()
                || Message::get_stack_trace(Local::<Message>::arrow(&raw const message)).base.base.is_empty())
        {
            // If there is no real Error object, manually create a stack trace.
            exception = Exception::error(
                String::new_from_utf8_literal_with_type::<19, 19>(
                    isolate,
                    rt::literal(b"Unhandled Promise.\0"),
                    NewStringType::Normal,
                ),
                Local::<Value>::new(),
            );
            message = Exception::create_message(isolate, exception);
        }
        Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, capture_exceptions, 10, StackTrace::OVERVIEW);
        PerIsolateData::add_unhandled_promise(isolate_data, promise, message, exception);
    }

    #[cfg(feature = "shell")]
    pub unsafe fn initialize_main_thread_counters(isolate: *mut Isolate) {
        {
            let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(COUNTER_MUTEX.p()));
            UnorderedMapCounter::clear(*COUNTER_MAP.p());
        }
        if *(*V8_FLAGS.p()).map_counters.to_str().add(0) != 0 {
            Self::map_counters(isolate, (*V8_FLAGS.p()).map_counters.to_str());
        }
        Self::initialize_default_counters(isolate);
    }

    #[cfg(feature = "shell")]
    pub unsafe fn initialize_default_counters(v8_isolate: *mut Isolate) {
        if !(*SHELL_OPTIONS.p()).dump_counters.to_bool() && !(*SHELL_OPTIONS.p()).dump_counters_nvp.to_bool() {
            return;
        }
        let i_isolate = v8_isolate as *mut isolate::Isolate;
        let counters = isolate::Isolate::counters(i_isolate);
        // Force-initialize common counters that are used in our benchmarks
        // and thus should always be printed if --dump-counters is used.
        StatsCounter::get(Counters::deopts(counters));
        StatsCounter::get(Counters::maps_created(counters));
    }

    #[cfg(feature = "shell")]
    pub unsafe fn initialize(isolate: *mut Isolate, console: *mut D8Console, is_on_main_thread: bool) {
        if !(*SHELL_OPTIONS.p()).can_block.to_bool() {
            Isolate::set_allow_atomics_wait(isolate, false);
        }
        Isolate::set_promise_reject_callback(isolate, Some(Self::promise_reject_callback));
        Isolate::set_wasm_async_resolve_promise_callback(isolate, Some(d8_wasm_async_resolve_promise_callback_plain));
        if is_on_main_thread {
            Self::initialize_main_thread_counters(isolate);
        }
        // Disable default message reporting.
        Isolate::add_message_listener_with_error_level(
            isolate,
            Some(print_message_callback_plain),
            Isolate::MESSAGE_ERROR as i32
                | Isolate::MESSAGE_WARNING as i32
                | Isolate::MESSAGE_INFO as i32
                | Isolate::MESSAGE_DEBUG as i32
                | Isolate::MESSAGE_LOG as i32,
            Local::<Value>::new(),
        );
        Isolate::set_host_import_module_dynamically_callback(isolate, Some(Self::host_import_module_dynamically_plain));
        Isolate::set_host_import_module_with_phase_dynamically_callback(
            isolate,
            Some(Self::host_import_module_with_phase_dynamically_plain),
        );
        Isolate::set_host_initialize_import_meta_object_callback(
            isolate,
            Some(Self::host_initialize_import_meta_object_plain),
        );
        Isolate::set_host_create_shadow_realm_context_callback(
            isolate,
            Some(Self::host_create_shadow_realm_context_plain),
        );
        set_console_delegate(isolate, console as *mut ConsoleDelegate);
    }

    #[cfg(feature = "shell")]
    pub unsafe fn wasm_load_source_map_callback(isolate: *mut Isolate, path: *const i8) -> Local<String> {
        let mut result = Self::read_file_isolate(isolate, path, false);
        if result.is_empty() {
            rt::fprintf(*stderr.p(), c"Error loading Wasm source map file '%s'\n".as_ptr(), rt::va!(path));
            return Local::new();
        }
        MaybeLocal::<String>::to_local_checked(&raw mut result)
    }

    #[cfg(feature = "shell")]
    pub unsafe fn create_evaluation_context(isolate: *mut Isolate) -> MaybeLocal<Context> {
        // This needs to be a critical section since this is not thread-safe
        rt::object!(
            lock_guard = ParkedMutexGuard::construct(
                isolate::Isolate::main_thread_local_isolate(isolate as *mut isolate::Isolate),
                LazyInstanceImplMutex::pointer::<8>(CONTEXT_MUTEX.p())
            )
        );
        // Initialize the global objects
        let global_template = Self::get_or_create_global_template(isolate);
        rt::object!(handle_scope = EscapableHandleScope::construct(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        if context.base.base.is_empty() {
            return MaybeLocal::new();
        }
        if (*V8_FLAGS.p()).perf_prof_annotate_wasm.to_bool() || (*V8_FLAGS.p()).vtune_prof_annotate_wasm.to_bool() {
            Isolate::set_wasm_load_source_map_callback(isolate, Some(Self::wasm_load_source_map_callback));
        }
        &mut rt::scoped(initialize_module_embedder_data(context)).0 as *mut CppGCManagedPtr<ModuleEmbedderData>;
        rt::object!(scope = ContextScope::construct(context));
        if (*SHELL_OPTIONS.p()).include_arguments.to_bool() {
            let args = &raw const (*SHELL_OPTIONS.p()).arguments;
            let size = VectorStrAllocator::size(args) as i32;
            let array = Array::make(isolate, size);
            for i in 0..size {
                let arg = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                    isolate,
                    *VectorStrAllocator::index_const(args, i as usize),
                    NewStringType::Normal,
                    -1,
                ));
                let index = Number::make_i32(isolate, i);
                Maybe::<bool>::from_just_mut(&mut Object::set(
                    Local::<Array>::arrow(&raw const array) as *mut Object,
                    context,
                    Local::<Value>::from_local_number(index),
                    Local::<Value>::from_local(arg),
                ));
            }
            let name = String::new_from_utf8_literal_with_type::<10, 10>(
                isolate,
                rt::literal(b"arguments\0"),
                NewStringType::Internalized,
            );
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                context,
                Local::<Value>::from_local(name),
                Local::<Value>::from_local_array(array),
            ));
        }
        // setup console global.
        let name = String::new_from_utf8_literal_with_type::<8, 8>(
            isolate,
            rt::literal(b"console\0"),
            NewStringType::Internalized,
        );
        let console = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&Context::get_extras_binding_object(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(name),
        ));
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(name),
            console,
        ));
        MaybeLocal::from_local(EscapableHandleScope::escape::<Context>(handle_scope, context))
    }
}

pub unsafe fn line_from_offset(script: Local<debug_interface::Script>, offset: i32) -> i32 {
    let location = debug_interface::Script::get_source_location(
        Local::<debug_interface::Script>::arrow(&raw const script),
        offset,
    );
    Location::get_line_number(&raw const location)
}

pub unsafe fn write_lcov_data_for_range(lines: *mut VectorU32Allocator, start_line: i32, end_line: i32, count: u32) {
    // Ensure space in the array.
    VectorU32Allocator::resize_with_x(
        lines,
        (end_line.wrapping_add(1) as usize).max(VectorU32Allocator::size(lines)),
        &0,
    );
    // Boundary lines could be shared between two functions with different
    // invocation counts. Take the maximum.
    *VectorU32Allocator::index(lines, start_line as usize) =
        (*VectorU32Allocator::index(lines, start_line as usize)).max(count);
    *VectorU32Allocator::index(lines, end_line as usize) =
        (*VectorU32Allocator::index(lines, end_line as usize)).max(count);
    // Invocation counts for non-boundary lines are overwritten.
    for k in start_line.wrapping_add(1)..end_line {
        *VectorU32Allocator::index(lines, k as usize) = count;
    }
}

pub unsafe fn write_lcov_data_for_named_range(
    sink: *mut basic_ostream,
    lines: *mut VectorU32Allocator,
    name: *const basic_string<i8>,
    start_line: i32,
    end_line: i32,
    count: u32,
) {
    write_lcov_data_for_range(lines, start_line, end_line, count);
    basic_ostream::shl(
        print_string(
            print_str(
                basic_ostream::shl_i32(print_str(sink, c"FN:".as_ptr()), start_line.wrapping_add(1)),
                c",".as_ptr(),
            ),
            name,
        ),
        Some(endl),
    );
    basic_ostream::shl(
        print_string(print_str(basic_ostream::shl_u32(print_str(sink, c"FNDA:".as_ptr()), count), c",".as_ptr()), name),
        Some(endl),
    );
}

#[cfg(feature = "shell")]
pub unsafe fn write_wasm_lcov_data(isolate: *mut Isolate, file: *const i8) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(Coverage, coverage = Coverage::collect_wasm_data(isolate));
    let max_path: usize = 4096;
    rt::local!(normalized_js_lcov_file, basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), file, rt::zeroed!(allocator<i8>));
        normalize_path(normalized_js_lcov_file, t.live(), {
            get_working_directory(t_2.p());
            t_2.live()
        });
    }
    let _normalized_js_lcov_file = rt::guard(normalized_js_lcov_file);
    rt::object!(basic_string<i8>, folder_path = dir_name(normalized_js_lcov_file));
    let mut wasm_lcov_file = rt::room!(basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        remove_extension(t.p(), normalized_js_lcov_file);
        add_move_str(&raw mut wasm_lcov_file, t.live(), c"-wasm.lcov".as_ptr());
    }
    let _wasm_lcov_file = rt::guard(&raw mut wasm_lcov_file);
    if <basic_string<i8>>::length(&raw const wasm_lcov_file) >= max_path {
        rt::fprintf(
            *stderr.p(),
            c"Invalid wasm-lcov filename '%s', the path is too long.\n".as_ptr(),
            rt::va!(<basic_string<i8>>::c_str(&raw const wasm_lcov_file)),
        );
        return;
    }
    rt::object!(
        sink = basic_ofstream::construct_with_s(<basic_string<i8>>::c_str(&raw const wasm_lcov_file), ios_base::APP)
    );
    let mut i_script: usize = 0;
    while i_script < Coverage::script_count(&raw const coverage) {
        {
            rt::scoped!(CoverageScriptData, script_data = Coverage::get_script_data(&raw const coverage, i_script));
            let script = CoverageScriptData::get_script(&raw const script_data);
            let wasm_script =
                Utils::open_direct_handle_script_2(Local::<debug_interface::Script>::deref(&raw const script));
            rt::scoped!(
                CppGCManagedPtr<NativeModule>,
                native_module = script::Script::wasm_native_module(wasm_script.arrow().arrow().arrow())
            );
            let wasm_module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module));
            let max_disasm_file_name_size: i32 = 33;
            rt::local!(disasm_file_name, [i8; 33]);
            rt::snprintf(
                disasm_file_name as *mut i8,
                max_disasm_file_name_size as usize,
                c"wasm-%zu.disasm".as_ptr(),
                rt::va!(i_script),
            );
            let mut disasm_file_path = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str_string(t.p(), folder_path, c"/".as_ptr());
                add_move_str(&raw mut disasm_file_path, t.live(), disasm_file_name as *const i8);
            }
            let _disasm_file_path = rt::guard(&raw mut disasm_file_path);
            if <basic_string<i8>>::length(&raw const disasm_file_path) >= max_path {
                rt::fprintf(
                    *stderr.p(),
                    c"Invalid wasm disassembly filename '%s', the path is too long.\n".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(&raw const disasm_file_path)),
                );
                return;
            }
            rt::object!(
                disasm_file = basic_ofstream::construct_with_s(
                    <basic_string<i8>>::c_str(&raw const disasm_file_path),
                    ios_base::OUT
                )
            );
            rt::scoped!(VectorI32Allocator, function_body_offsets = VectorI32Allocator::new());
            rt::object!(bytecode_disasm_offsets = MapU32U32::construct());
            let lines_count = NativeModule::disassemble_for_lcov(
                CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module),
                disasm_file as *mut basic_ostream,
                &raw mut function_body_offsets,
                bytecode_disasm_offsets,
            );
            rt::scoped!(VectorU32Allocator, lines = VectorU32Allocator::new());
            VectorU32Allocator::resize(&raw mut lines, lines_count as usize);
            print_str(sink as *mut basic_ostream, c"SF:".as_ptr());
            basic_ostream::shl(print_string(sink as *mut basic_ostream, &raw const disasm_file_path), Some(endl));
            let mut declared_function_index: usize = 0;
            while declared_function_index < (*wasm_module).num_declared_functions as usize {
                {
                    rt::scoped!(
                        CoverageFunctionData,
                        function_data =
                            CoverageScriptData::get_function_data(&raw const script_data, declared_function_index)
                    );
                    let function = VectorWasmFunction::index_const(
                        &raw const (*wasm_module).functions,
                        (*wasm_module).num_imported_functions as usize + declared_function_index,
                    );
                    // Write function stats.
                    {
                        // {function_body_offsets} contains 2 * num_defined_functions entries,
                        // for each not imported function it contains the bytecode offset of the
                        // first instruction in the function, followed by the end offset.
                        let start_line =
                            *MapU32U32::index_move_3(bytecode_disasm_offsets, &mut (*function).code.offset()) as i32;
                        let first_instruction_offset =
                            *VectorI32Allocator::index(&raw mut function_body_offsets, declared_function_index * 2)
                                as u32;
                        let first_instruction_line =
                            *MapU32U32::index_5(bytecode_disasm_offsets, &raw const first_instruction_offset) as i32;
                        let block_count: u32 = if CoverageFunctionData::block_count(&raw const function_data) == 0 {
                            0
                        } else {
                            CoverageBlockData::count(
                                &rt::scoped(CoverageFunctionData::get_block_data(&raw const function_data, 0)).0,
                            )
                        };
                        let mut function_name = Local::<String>::new();
                        rt::object!(name_stream = basic_stringstream::construct());
                        if MaybeLocal::<String>::to_local(
                            &CoverageFunctionData::name(&raw const function_data),
                            &raw mut function_name,
                        ) {
                            {
                                rt::temp!(t, basic_string<i8>);
                                print_string(
                                    (name_stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                        as *mut basic_ostream,
                                    {
                                        to_stl_string(t.p(), isolate, function_name);
                                        t.live()
                                    },
                                );
                            }
                        } else {
                            print_str(
                                basic_ostream::shl_i32(
                                    print_str(
                                        (name_stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                            as *mut basic_ostream,
                                        c"<".as_ptr(),
                                    ),
                                    start_line,
                                ),
                                c">".as_ptr(),
                            );
                        }
                        // Function header.
                        {
                            rt::temp!(t, basic_string<i8>);
                            basic_stringstream::str(t.p(), name_stream);
                            write_lcov_data_for_named_range(
                                sink as *mut basic_ostream,
                                &raw mut lines,
                                t.live(),
                                start_line,
                                first_instruction_line,
                                block_count,
                            );
                        }
                    }
                    // Process inner blocks.
                    let mut i_block: usize = 0;
                    while i_block < CoverageFunctionData::block_count(&raw const function_data) {
                        {
                            rt::scoped!(
                                CoverageBlockData,
                                block_data = CoverageFunctionData::get_block_data(&raw const function_data, i_block)
                            );
                            let start_offset = CoverageBlockData::start_offset(&raw const block_data)
                                .wrapping_add((*function).code.offset() as i32);
                            let mut it = MapU32U32::upper_bound::<TreeNodeU32U32, (), ()>(
                                bytecode_disasm_offsets,
                                &(start_offset as u32),
                            );
                            let start_line =
                                (*__map_iterator::<TreeIteratorU32U32>::arrow(
                                    __map_iterator::<TreeIteratorU32U32>::dec(&raw mut it),
                                ))
                                .second as i32;
                            let end_offset = CoverageBlockData::end_offset(&raw const block_data)
                                .wrapping_add((*function).code.offset() as i32);
                            it = MapU32U32::upper_bound::<TreeNodeU32U32, (), ()>(
                                bytecode_disasm_offsets,
                                &(end_offset as u32),
                            );
                            let end_line =
                                (*__map_iterator::<TreeIteratorU32U32>::arrow(
                                    __map_iterator::<TreeIteratorU32U32>::dec(&raw mut it),
                                ))
                                .second as i32;
                            write_lcov_data_for_range(
                                &raw mut lines,
                                start_line,
                                end_line,
                                CoverageBlockData::count(&raw const block_data),
                            );
                        }
                        i_block += 1;
                    }
                }
                declared_function_index += 1;
            }
            // Write per-line coverage. LCOV uses 1-based line numbers.
            let mut j: usize = 0;
            while j < VectorU32Allocator::size(&raw const lines) {
                basic_ostream::shl(
                    basic_ostream::shl_u32(
                        print_str(
                            basic_ostream::shl_usize(print_str(sink as *mut basic_ostream, c"DA:".as_ptr()), j + 1),
                            c",".as_ptr(),
                        ),
                        *VectorU32Allocator::index(&raw mut lines, j),
                    ),
                    Some(endl),
                );
                j += 1;
            }
            basic_ostream::shl(print_str(sink as *mut basic_ostream, c"end_of_record".as_ptr()), Some(endl));
        }
        i_script += 1;
    }
    rt::printf(
        c"Wrote WebAssembly LCOV data to %s\n".as_ptr(),
        rt::va!(<basic_string<i8>>::c_str(&raw const wasm_lcov_file)),
    );
}

impl Shell {
    /// Append LCOV coverage data to file.
    /// Write coverage data in LCOV format. See man page for geninfo(1).
    #[cfg(feature = "shell")]
    pub unsafe fn write_lcov_data(isolate: *mut Isolate, file: *const i8) {
        if file.is_null() {
            return;
        }
        if (*V8_FLAGS.p()).wasm_code_coverage.to_bool() {
            write_wasm_lcov_data(isolate, file);
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(Coverage, coverage = Coverage::collect_precise(isolate));
        rt::object!(sink = basic_ofstream::construct_with_s(file, ios_base::APP));
        let mut i: usize = 0;
        while i < Coverage::script_count(&raw const coverage) {
            'next: {
                rt::scoped!(CoverageScriptData, script_data = Coverage::get_script_data(&raw const coverage, i));
                let script = CoverageScriptData::get_script(&raw const script_data);
                // Skip unnamed scripts.
                let mut name = Local::<String>::new();
                if !MaybeLocal::<String>::to_local(
                    &debug_interface::Script::name(Local::<debug_interface::Script>::arrow(&raw const script)),
                    &raw mut name,
                ) {
                    break 'next;
                }
                rt::object!(basic_string<i8>, file_name = to_stl_string(isolate, name));
                // Skip scripts not backed by a file.
                if {
                    rt::temp!(t, basic_ifstream);
                    basic_ifstream::construct_with_s_string(t.p(), file_name, ios_base::IN);
                    !basic_ios::good(rt::virtual_base_const::<basic_ifstream, basic_ios>(t.live(), -3))
                } {
                    break 'next;
                }
                print_str(sink as *mut basic_ostream, c"SF:".as_ptr());
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    normalize_path(t_2.p(), file_name, {
                        get_working_directory(t.p());
                        t.live()
                    });
                    basic_ostream::shl(print_string(sink as *mut basic_ostream, t_2.live()), Some(endl));
                }
                rt::scoped!(VectorU32Allocator, lines = VectorU32Allocator::new());
                let mut j: usize = 0;
                while j < CoverageScriptData::function_count(&raw const script_data) {
                    {
                        rt::scoped!(
                            CoverageFunctionData,
                            function_data = CoverageScriptData::get_function_data(&raw const script_data, j)
                        );
                        // Write function stats.
                        {
                            let start = debug_interface::Script::get_source_location(
                                Local::<debug_interface::Script>::arrow(&raw const script),
                                CoverageFunctionData::start_offset(&raw const function_data),
                            );
                            let end = debug_interface::Script::get_source_location(
                                Local::<debug_interface::Script>::arrow(&raw const script),
                                CoverageFunctionData::end_offset(&raw const function_data),
                            );
                            let start_line = Location::get_line_number(&raw const start);
                            let end_line = Location::get_line_number(&raw const end);
                            let count = CoverageFunctionData::count(&raw const function_data);
                            let mut function_name = Local::<String>::new();
                            rt::object!(name_stream = basic_stringstream::construct());
                            if MaybeLocal::<String>::to_local(
                                &CoverageFunctionData::name(&raw const function_data),
                                &raw mut function_name,
                            ) {
                                {
                                    rt::temp!(t, basic_string<i8>);
                                    print_string(
                                        (name_stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                            as *mut basic_ostream,
                                        {
                                            to_stl_string(t.p(), isolate, function_name);
                                            t.live()
                                        },
                                    );
                                }
                            } else {
                                print_str(
                                    basic_ostream::shl_i32(
                                        print_str(
                                            (name_stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                as *mut basic_ostream,
                                            c"<".as_ptr(),
                                        ),
                                        start_line.wrapping_add(1),
                                    ),
                                    c"-".as_ptr(),
                                );
                                print_str(
                                    basic_ostream::shl_i32(
                                        (name_stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                            as *mut basic_ostream,
                                        Location::get_column_number(&raw const start),
                                    ),
                                    c">".as_ptr(),
                                );
                            }
                            {
                                rt::temp!(t, basic_string<i8>);
                                basic_stringstream::str(t.p(), name_stream);
                                write_lcov_data_for_named_range(
                                    sink as *mut basic_ostream,
                                    &raw mut lines,
                                    t.live(),
                                    start_line,
                                    end_line,
                                    count,
                                );
                            }
                        }
                        // Process inner blocks.
                        let mut k: usize = 0;
                        while k < CoverageFunctionData::block_count(&raw const function_data) {
                            {
                                rt::scoped!(
                                    CoverageBlockData,
                                    block_data = CoverageFunctionData::get_block_data(&raw const function_data, k)
                                );
                                let start_line =
                                    line_from_offset(script, CoverageBlockData::start_offset(&raw const block_data));
                                let end_line = line_from_offset(
                                    script,
                                    CoverageBlockData::end_offset(&raw const block_data).wrapping_sub(1),
                                );
                                let count = CoverageBlockData::count(&raw const block_data);
                                write_lcov_data_for_range(&raw mut lines, start_line, end_line, count);
                            }
                            k += 1;
                        }
                    }
                    j += 1;
                }
                // Write per-line coverage. LCOV uses 1-based line numbers.
                let mut j: usize = 0;
                while j < VectorU32Allocator::size(&raw const lines) {
                    basic_ostream::shl(
                        basic_ostream::shl_u32(
                            print_str(
                                basic_ostream::shl_usize(print_str(sink as *mut basic_ostream, c"DA:".as_ptr()), j + 1),
                                c",".as_ptr(),
                            ),
                            *VectorU32Allocator::index(&raw mut lines, j),
                        ),
                        Some(endl),
                    );
                    j += 1;
                }
                basic_ostream::shl(print_str(sink as *mut basic_ostream, c"end_of_record".as_ptr()), Some(endl));
            }
            i += 1;
        }
    }

    #[cfg(feature = "shell")]
    pub unsafe fn on_exit(isolate: *mut Isolate, dispose: bool) {
        notify_isolate_shutdown(*G_DEFAULT_PLATFORM.p(), isolate);
        let worker = Worker::get_current_worker();
        if !worker.is_null() {
            // When invoking `quit` on a worker isolate, the worker needs to reach
            // State::Terminated before invoking Isolate::Dispose. This is because the
            // main thread tries to terminate all workers at the end, which can happen
            // concurrently to Isolate::Dispose.
            Worker::enter_terminated_state(worker);
        }
        if dispose {
            Isolate::dispose(isolate);
        } else {
            // Normally, Dispose() prints counters. Benchmarks expect counters to be
            // printed on process exit, so do so manually if not disposing.
            Isolate::dump_and_reset_stats(isolate);
        }
        // Simulate errors before disposing V8, as that resets flags (via
        // FlagList::ResetAllFlags()), but error simulation reads the random seed.
        if (*SHELL_OPTIONS.p()).simulate_errors.to_bool() && Self::is_valid_fuzz_script() {
            // Simulate several errors detectable by fuzzers behind a flag if the
            // minimum file size for fuzzing was executed.
            FuzzerMonitor::simulate_errors();
        }
        if dispose {
            v8_initialization::V8::dispose();
            v8_initialization::V8::dispose_platform();
        }
        if (*SHELL_OPTIONS.p()).dump_counters.to_bool() || (*SHELL_OPTIONS.p()).dump_counters_nvp.to_bool() {
            Self::dump_counters();
        }
        if (*SHELL_OPTIONS.p()).dump_system_memory_stats.to_bool() {
            let peak_memory_usage = OS::get_peak_memory_usage_kb();
            basic_ostream::shl(
                basic_ostream::shl_i32(
                    print_str(cout.p(), c"System peak memory usage (kb): ".as_ptr()),
                    peak_memory_usage,
                ),
                Some(endl),
            );
            // TODO(jdapena): call rusage platform independent call, and extract peak
            // memory usage to print it
        }
        // Only delete the counters if we are done executing; after calling `quit`,
        // other isolates might still be running and accessing that memory. This is a
        // memory leak, which is OK in this case.
        if dispose {
            let p = *COUNTERS_FILE.p();
            if !p.is_null() {
                ((**(p as *const *const MemoryMappedFileVtable)).delete)(p);
            }
            let p_2 = *COUNTER_MAP.p();
            if !p_2.is_null() {
                UnorderedMapCounter::destroy_6(p_2);
                rt::operator_delete(p_2 as *mut rt::c_void);
            }
        }
    }

    #[cfg(feature = "shell")]
    pub unsafe fn dump_counters() {
        let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(COUNTER_MUTEX.p()));
        rt::object!(counters = VectorStringPairAllocatorCounter::construct_with_first_first_string___hash_value_type___hash_node_ptr___hash_iterator___hash_map_iterator(UnorderedMapCounter::begin(*COUNTER_MAP.p()), UnorderedMapCounter::end(*COUNTER_MAP.p())));
        sort::<
            __wrap_iter<*mut PairStringBasicStringConstCounterPtr>,
            *mut PairStringBasicStringConstCounterPtr,
            __unwrap_iter_impl<__wrap_iter<*mut PairStringBasicStringConstCounterPtr>>,
        >(VectorStringPairAllocatorCounter::begin(counters), VectorStringPairAllocatorCounter::end(counters));
        if (*SHELL_OPTIONS.p()).dump_counters_nvp.to_bool() {
            // Dump counters as name-value pairs.
            for pair in rt::each(
                VectorStringPairAllocatorCounter::begin(counters).__i,
                VectorStringPairAllocatorCounter::end(counters).__i,
            ) {
                rt::object!(basic_string<i8>, key = <basic_string<i8>>::construct_copy(&raw const (*pair).first));
                let counter = (*pair).second;
                if Counter::is_histogram(counter) {
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(print_string(print_str(cout.p(), c"\"c:".as_ptr()), key), c"\"=".as_ptr()),
                            Counter::count(counter),
                        ),
                        c"\n".as_ptr(),
                    );
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(print_string(print_str(cout.p(), c"\"t:".as_ptr()), key), c"\"=".as_ptr()),
                            Counter::sample_total(counter),
                        ),
                        c"\n".as_ptr(),
                    );
                } else {
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(print_string(print_str(cout.p(), c"\"".as_ptr()), key), c"\"=".as_ptr()),
                            Counter::count(counter),
                        ),
                        c"\n".as_ptr(),
                    );
                }
            }
            return;
        }
        // Dump counters in formatted boxes.
        let name_box_size: i32 = 64;
        let value_box_size: i32 = 13;
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_n(t.p(), name_box_size as usize, b'-' as i8, rt::zeroed!(allocator<i8>));
            print_str(
                print_string(print_str(print_string(cout.p(), t.live()), c"+".as_ptr()), {
                    <basic_string<i8>>::construct_with_n(
                        t_2.p(),
                        (13i32 - 1) as usize,
                        b'-' as i8,
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                }),
                c"\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_str(
                print_string(
                    print_str(
                        print_string(print_str(cout.p(), c"Name".as_ptr()), {
                            <basic_string<i8>>::construct_with_n(
                                t.p(),
                                (64i32 - 4) as usize,
                                b' ' as i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        }),
                        c"| Value".as_ptr(),
                    ),
                    {
                        <basic_string<i8>>::construct_with_n(
                            t_2.p(),
                            (13i32 - 7) as usize,
                            b' ' as i8,
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    },
                ),
                c"\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_n(t.p(), name_box_size as usize, b'-' as i8, rt::zeroed!(allocator<i8>));
            print_str(
                print_string(print_str(print_string(cout.p(), t.live()), c"+".as_ptr()), {
                    <basic_string<i8>>::construct_with_n(
                        t_2.p(),
                        (13i32 - 1) as usize,
                        b'-' as i8,
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                }),
                c"\n".as_ptr(),
            );
        }
        for pair in rt::each(
            VectorStringPairAllocatorCounter::begin(counters).__i,
            VectorStringPairAllocatorCounter::end(counters).__i,
        ) {
            rt::object!(basic_string<i8>, key = <basic_string<i8>>::construct_copy(&raw const (*pair).first));
            let counter = (*pair).second;
            if Counter::is_histogram(counter) {
                print_str(
                    basic_ostream::shl_i32(
                        basic_ostream::shl_2(
                            print___iom_t6(
                                print_string(
                                    basic_ostream::shl_2(
                                        print___iom_t6(print_str(cout.p(), c"c:".as_ptr()), setw(64 - 2)),
                                        Some(left),
                                    ),
                                    key,
                                ),
                                setw(value_box_size),
                            ),
                            Some(right),
                        ),
                        Counter::count(counter),
                    ),
                    c"\n".as_ptr(),
                );
                print_str(
                    basic_ostream::shl_i32(
                        basic_ostream::shl_2(
                            print___iom_t6(
                                print_string(
                                    basic_ostream::shl_2(
                                        print___iom_t6(print_str(cout.p(), c"t:".as_ptr()), setw(64 - 2)),
                                        Some(left),
                                    ),
                                    key,
                                ),
                                setw(value_box_size),
                            ),
                            Some(right),
                        ),
                        Counter::sample_total(counter),
                    ),
                    c"\n".as_ptr(),
                );
            } else {
                print_str(
                    basic_ostream::shl_i32(
                        basic_ostream::shl_2(
                            print___iom_t6(
                                print_string(
                                    basic_ostream::shl_2(print___iom_t6(cout.p(), setw(name_box_size)), Some(left)),
                                    key,
                                ),
                                setw(value_box_size),
                            ),
                            Some(right),
                        ),
                        Counter::count(counter),
                    ),
                    c"\n".as_ptr(),
                );
            }
        }
    }
}

pub unsafe fn dummy(arg: *mut i8) {}

impl FuzzerMonitor {
    #[cfg(feature = "shell")]
    #[inline(never)]
    pub unsafe fn simulate_errors() {
        // Initialize a fresh RNG to not interfere with JS execution.
        rt::scoped!(UniquePtrRandomNumberGenerator, rng = UniquePtrRandomNumberGenerator::new());
        let seed = (*V8_FLAGS.p()).random_seed.to_i32() as isize;
        if seed != 0 {
            UniquePtrRandomNumberGenerator::assign_move_unique_ptr_move_2(
                &raw mut rng,
                &mut rt::scoped(make_unique_random_number_generator(seed)).0,
            );
        } else {
            UniquePtrRandomNumberGenerator::assign_move_unique_ptr_move_2(
                &raw mut rng,
                &mut rt::scoped(make_unique_2::<RandomNumberGenerator>()).0,
            );
        }
        let p = RandomNumberGenerator::next_double(rng.arrow());
        if p < 0.1 {
            Self::control_flow_violation();
        } else if p < 0.2 {
            Self::d_check();
        } else if p < 0.3 {
            Self::fatal();
        } else if p < 0.4 {
            Self::observable_difference();
        } else if p < 0.5 {
            Self::undefined_behavior();
        } else if p < 0.6 {
            Self::use_after_free();
        } else if p < 0.7 {
            Self::use_of_uninitialized_value();
        }
    }

    #[inline(never)]
    pub unsafe fn control_flow_violation() {
        // Control flow violation caught by CFI.
        let func: Option<unsafe fn()> = rt::bit_cast(Some(dummy as unsafe fn(*mut i8)));
        rt::known(func)();
    }

    #[inline(never)]
    pub unsafe fn d_check() {
        // Caught in debug builds.
    }

    #[inline(never)]
    pub unsafe fn fatal() {
        // Caught in all build types.
        fatal!(c"Fake error.")
    }

    #[inline(never)]
    pub unsafe fn observable_difference() {
        // Observable difference caught by differential fuzzing.
        rt::printf(c"___fake_difference___\n".as_ptr(), rt::va!());
    }

    #[inline(never)]
    pub unsafe fn undefined_behavior() {
        // Caught by UBSAN.
    }

    #[cfg(feature = "shell")]
    #[inline(never)]
    pub unsafe fn use_after_free() {
        let storage = rt::operator_new(size_of::<VectorBoolAllocator>()) as *mut VectorBoolAllocator;
        VectorBoolAllocator::construct(storage, 3);
        if !storage.is_null() {
            VectorBoolAllocator::destroy(storage);
            rt::operator_delete(storage as *mut rt::c_void);
        }
        use_2!(Use::new::<__bit_reference<VectorBoolAllocator>>(&mut VectorBoolAllocator::at(storage, 1)));
    }

    #[inline(never)]
    pub unsafe fn use_of_uninitialized_value() {
        // Use-of-uninitialized-value caught by MSAN.

        let uninitialized = rt::room!([i32; 1]);
    }
}

impl Shell {
    #[cfg(feature = "shell")]
    pub unsafe fn read_chars(ret: *mut OptionalI8UniqueArray, name: *const i8) {
        if ShellOptionsDisallowReassignment::<i32, false>::to_i32(&raw const (*SHELL_OPTIONS.p()).read_from_tcp_port)
            >= 0
        {
            Self::read_chars_from_tcp_port(ret, name);
            return;
        }
        let file = OS::f_open(name, c"rb".as_ptr());
        if file.is_null() {
            *ret = OptionalI8UniqueArray::from_nullopt_t(NULLOPT);
            return;
        }
        fseek(file, 0, 2);
        let size = ftell(file) as usize;
        rewind(file);
        let mut chars = rt::room!(UniqueArray<i8>);
        <UniqueArray<i8>>::new_for_overwrite(&raw mut chars, size);
        let _chars = rt::guard(&raw mut chars);
        let mut i: usize = 0;
        while i < size {
            i = i.wrapping_add(fread(
                <UniqueArray<i8>>::index(&raw const chars, i) as *mut rt::c_void,
                1,
                size.wrapping_sub(i),
                file,
            ));
            if ferror(file) != 0 {
                fclose(file);
                *ret = OptionalI8UniqueArray::from_nullopt_t(NULLOPT);
                return;
            }
        }
        fclose(file);
        OptionalI8UniqueArray::construct_from_v_i8_unique_array(ret, &raw mut chars);
    }

    #[cfg(feature = "shell")]
    pub unsafe fn read_lines(isolate: *mut Isolate, name: *const i8) -> MaybeLocal<PrimitiveArray> {
        rt::object!(OptionalI8UniqueArray, data = Self::read_chars(name));
        if !OptionalI8UniqueArray::to_bool(data) {
            return MaybeLocal::new();
        }
        // TODO(C++23): Replace with std::ispanstream once Clang supports it.
        rt::local!(stream, basic_stringstream);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s_and_n(
                t.p(),
                <UniqueArray<i8>>::data(OptionalI8UniqueArray::arrow_mut_2(data)),
                <UniqueArray<i8>>::size(OptionalI8UniqueArray::arrow_mut_2(data)),
                rt::zeroed!(allocator<i8>),
            );
            basic_stringstream::construct_with_s_move(stream, t.live(), ios_base::OUT | ios_base::IN);
        }
        let _stream = rt::guard(stream);
        rt::object!(basic_string<i8>, line = <basic_string<i8>>::construct());
        rt::scoped!(VectorStringAllocator, lines = VectorStringAllocator::new());
        while basic_ios::to_bool(rt::virtual_base_const::<basic_istream, basic_ios>(
            getline_with_dlm(stream as *mut basic_istream, line, b'\n' as i8),
            -3,
        )) {
            VectorStringAllocator::emplace_back_string_ref(&raw mut lines, line);
        }
        // Create a Local<PrimitiveArray> off the read lines.
        let size = checked_cast_i32_usize(VectorStringAllocator::size(&raw const lines));
        let exports = PrimitiveArray::make(isolate, size);
        for i in 0..size {
            let maybe_str = String::new_from_utf8(
                isolate,
                <basic_string<i8>>::c_str(VectorStringAllocator::index(&raw mut lines, i as usize)),
                NewStringType::Normal,
                <basic_string<i8>>::length(VectorStringAllocator::index(&raw mut lines, i as usize)) as i32,
            );
            let mut str_ = Local::<String>::new();
            if !MaybeLocal::<String>::to_local(&raw const maybe_str, &raw mut str_) {
                return MaybeLocal::new();
            }
            PrimitiveArray::set(
                Local::<PrimitiveArray>::arrow(&raw const exports),
                isolate,
                i,
                Local::<Primitive>::from_local(str_),
            );
        }
        MaybeLocal::from_local(exports)
    }

    #[cfg(feature = "shell")]
    pub unsafe fn read_buffer(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        rt::object!(filename = SafeUtf8Value::construct(isolate, FunctionCallbackInfo::<Value>::index(info, 0)));
        if !SafeUtf8Value::to_bool(filename) {
            return;
        }
        rt::object!(OptionalI8UniqueArray, data = Self::read_chars(SafeUtf8Value::deref(filename)));
        if !OptionalI8UniqueArray::to_bool(data) {
            rt::object!(error_msg = basic_ostringstream::construct());
            print_str(
                print_str(
                    print_string_view(
                        print_str(error_msg as *mut basic_ostream, c"Error reading file \"".as_ptr()),
                        basic_string_view::<i8, CharTraitsI8>::with_s(
                            SafeUtf8Value::deref(filename),
                            SafeUtf8Value::length(filename).min(50),
                        ),
                    ),
                    if SafeUtf8Value::length(filename) > 50 { c"[...]".as_ptr() } else { rt::EMPTY.as_ptr() },
                ),
                c"\"".as_ptr(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                basic_ostringstream::str(t.p(), error_msg);
                throw_error_string_view(isolate, <basic_string<i8>>::to_string_view(t.live()));
            }
            return;
        }
        let buffer = ArrayBuffer::make_usize(
            isolate,
            <UniqueArray<i8>>::size(OptionalI8UniqueArray::arrow_mut_2(data)),
            BackingStoreInitializationMode::ZeroInitialized,
        );
        mem_copy(
            BackingStore::data(
                rt::scoped(ArrayBufferBase::get_backing_store(
                    Local::<ArrayBuffer>::arrow(&raw const buffer) as *mut ArrayBufferBase
                ))
                .0
                .arrow(),
            ),
            <UniqueArray<i8>>::data(OptionalI8UniqueArray::arrow_mut_2(data)) as *const rt::c_void,
            <UniqueArray<i8>>::size(OptionalI8UniqueArray::arrow_mut_2(data)),
        );
        ReturnValue::<Value>::set_local::<ArrayBuffer>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            buffer,
        );
    }

    pub unsafe fn read_line(info: *const FunctionCallbackInfo<Value>) {
        let mut input = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(
            &Self::read_from_stdin(FunctionCallbackInfo::<Value>::get_isolate(info)),
            &raw mut input,
        ) {
            // In case of an error or EOF, the empty handle will set the default return
            // value.
            check!(input.base.base.is_empty(), c"input.IsEmpty()");
        }
        ReturnValue::<Value>::set_local::<String>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), input);
    }

    /// Reads a file into a memory blob.
    #[cfg(feature = "shell")]
    pub unsafe fn read_file_data(
        isolate: *mut Isolate,
        name: *const i8,
        should_throw: bool,
    ) -> UniquePtrMemoryMappedFile {
        rt::scoped!(
            UniquePtrMemoryMappedFile,
            file = UniquePtrMemoryMappedFile::with_p(MemoryMappedFile::open(name, FileMode::ReadOnly))
        );
        if !file.to_bool() {
            if should_throw {
                rt::object!(oss = basic_ostringstream::construct());
                print_string_view(
                    print_str(oss as *mut basic_ostream, c"Error loading file: ".as_ptr()),
                    truncate_for_error_str(name),
                );
                throw_error_string_view(isolate, basic_ostringstream::view(oss));
            }
            return UniquePtrMemoryMappedFile::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        UniquePtrMemoryMappedFile::new_move(&raw mut file)
    }

    /// Reads a file into a v8 string.
    #[cfg(feature = "shell")]
    pub unsafe fn read_file_isolate(isolate: *mut Isolate, name: *const i8, should_throw: bool) -> MaybeLocal<String> {
        rt::scoped!(UniquePtrMemoryMappedFile, file = Self::read_file_data(isolate, name, should_throw));
        if !file.to_bool() {
            return MaybeLocal::new();
        }
        let object = file.arrow() as *const MemoryMappedFile;
        let full_file_size: usize = PosixMemoryMappedFile::size(object as *const PosixMemoryMappedFile);
        if full_file_size > String::MAX_LENGTH as usize {
            fatal!(c"Input file too large (%zu bytes)".as_ptr(), full_file_size);
        }
        const { assert!(String::MAX_LENGTH <= MAX_INT) };
        let size = full_file_size as i32;
        let object_2 = file.arrow() as *const MemoryMappedFile;
        let chars = PosixMemoryMappedFile::memory(object_2 as *const PosixMemoryMappedFile) as *mut i8;
        create_string_from_external_data(isolate, basic_string_view::<i8, CharTraitsI8>::with_s(chars, size as usize))
    }

    /// Returns std::nullopt if the file cannot be read.
    /// Reads a file into a std::string.
    pub unsafe fn read_file_to_string(ret: *mut OptionalStringBasicString, name: *const i8) {
        rt::scoped!(
            UniquePtrMemoryMappedFile,
            file = UniquePtrMemoryMappedFile::with_p(MemoryMappedFile::open(name, FileMode::ReadOnly))
        );
        if !file.to_bool() {
            *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
            return;
        }
        let object = file.arrow() as *const MemoryMappedFile;
        if PosixMemoryMappedFile::size(object as *const PosixMemoryMappedFile) == 0 {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct(t.p());
                OptionalStringBasicString::construct_from_v(ret, t.live());
            }
            return;
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s_and_n(
                t.p(),
                {
                    let object_2 = file.arrow() as *const MemoryMappedFile;
                    PosixMemoryMappedFile::memory(object_2 as *const PosixMemoryMappedFile)
                } as *const i8,
                {
                    let object_2 = file.arrow() as *const MemoryMappedFile;
                    PosixMemoryMappedFile::size(object_2 as *const PosixMemoryMappedFile)
                },
                rt::zeroed!(allocator<i8>),
            );
            OptionalStringBasicString::construct_from_v(ret, t.live());
        }
    }

    pub unsafe fn write_chars(name: *const i8, buffer: *mut u8, buffer_size: usize) {
        let file = fopen(name, c"w".as_ptr());
        if file.is_null() {
            return;
        }
        fwrite(buffer as *const rt::c_void, 1, buffer_size, file);
        fclose(file);
    }

    #[cfg(feature = "shell")]
    pub unsafe fn run_shell(isolate: *mut Isolate) {
        rt::scoped!(Global<Context>, context = Global::<Context>::new());
        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            PersistentBase::<Context>::reset_with_isolate(
                &raw mut context.base,
                isolate,
                &Local::<Context>::make_persistent_base(
                    isolate,
                    EVALUATION_CONTEXT.p() as *const PersistentBase<Context>,
                ),
            );
        }
        rt::object!(realm_scope = RealmScope::construct(isolate, &raw const context));
        rt::printf(c"V8 version %s\n".as_ptr(), rt::va!(v8_initialization::V8::get_version()));
        loop {
            rt::scoped!(Global<Value>, global_result = Global::<Value>::new());
            let mut success: bool;
            {
                let _scope = rt::scoped(HandleScope::new(isolate));
                rt::object!(
                    context_scope =
                        ContextScope::construct(PersistentBase::<Context>::get(&raw const context.base, isolate))
                );
                rt::printf(c"d8> ".as_ptr(), rt::va!());
                let mut input = Local::<String>::new();
                if !MaybeLocal::<String>::to_local(&Self::read_from_stdin(isolate), &raw mut input) {
                    break;
                }
                let name = String::new_from_utf8_literal_with_type::<5, 5>(
                    isolate,
                    rt::literal(b"(d8)\0"),
                    NewStringType::Normal,
                );
                success = Self::execute_source(
                    isolate,
                    &ShellSource::from_string(input),
                    name,
                    ReportExceptions::ReportExceptions,
                    &raw mut global_result,
                );
                check_eq_4!(success, !global_result.base.base.is_empty(), c"success == !global_result.IsEmpty()");
            }
            if !Self::finish_executing(isolate, &raw const context) {
                success = false;
            }
            if success {
                let _scope = rt::scoped(HandleScope::new(isolate));
                rt::object!(
                    context_scope =
                        ContextScope::construct(PersistentBase::<Context>::get(&raw const context.base, isolate))
                );
                let result = PersistentBase::<Value>::get(&raw const global_result.base, isolate);
                if (*SHELL_OPTIONS.p()).test_shell {
                    if !Value::is_undefined(Local::<Value>::arrow(&raw const result)) {
                        // If all went well and the result wasn't undefined then print
                        // the returned value.
                        rt::object!(str_ = Utf8Value::construct(isolate, result));
                        fwrite(
                            Utf8Value::deref(str_) as *const rt::c_void,
                            size_of::<i8>(),
                            Utf8Value::length(str_),
                            *stdout.p(),
                        );
                        rt::printf(c"\n".as_ptr(), rt::va!());
                    }
                } else {
                    rt::object!(
                        str_ =
                            Utf8Value::construct(isolate, Local::<Value>::from_local(Self::stringify(isolate, result)))
                    );
                    fwrite(
                        Utf8Value::deref(str_) as *const rt::c_void,
                        size_of::<i8>(),
                        Utf8Value::length(str_),
                        *stdout.p(),
                    );
                    rt::printf(c"\n".as_ptr(), rt::va!());
                }
            }
        }
        rt::printf(c"\n".as_ptr(), rt::va!());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorFrontend {
    pub base: V8InspectorChannel,
    pub isolate: *mut Isolate,
    pub context: Global<Context>,
}

impl InspectorFrontend {
    #[inline]
    pub unsafe fn construct(this: *mut Self, context: Local<Context>) {
        *(this as *mut V8InspectorChannel) = V8InspectorChannel::new();
        (*this).base.vptr = &raw const INSPECTOR_FRONTEND_VTABLE.0.0.slots as *const rt::Table;
        (*this).context = Global::<Context>::new();
        (*this).isolate = Isolate::get_current();
        PersistentBase::<Context>::reset_with_isolate(
            &raw mut (*this).context.base,
            (*this).isolate,
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Global::<Context>::destroy(&raw mut (*this).context);
        V8InspectorChannel::destroy(this as *mut V8InspectorChannel);
    }

    #[inline]
    pub unsafe fn send_response(this: *mut Self, call_id: i32, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
        let object = message.arrow() as *const StringBuffer;
        Self::send(this, &((**(object as *const *const StringBufferVtable)).string)(object));
    }

    #[inline]
    pub unsafe fn send_notification(this: *mut Self, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
        let object = message.arrow() as *const StringBuffer;
        Self::send(this, &((**(object as *const *const StringBufferVtable)).string)(object));
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(this: *mut Self) {}

    #[inline]
    pub unsafe fn send(this: *mut Self, string: *const StringView) {
        rt::object!(allow_script = AllowJavascriptExecutionScope::construct((*this).isolate));
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        let context = PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate);
        rt::object!(context_scope = ContextScope::construct(context));
        if StringView::length(string) > String::MAX_LENGTH as usize {
            rt::fprintf(*stderr.p(), c"Response from inspector exceeds max string length.\n".as_ptr(), rt::va!());
            return;
        }
        let length = StringView::length(string) as i32;
        let message = MaybeLocal::<String>::to_local_checked(&mut if StringView::is8_bit(string) {
            String::new_from_one_byte((*this).isolate, StringView::characters8(string), NewStringType::Normal, length)
        } else {
            String::new_from_two_byte((*this).isolate, StringView::characters16(string), NewStringType::Normal, length)
        });
        let callback_name = String::new_from_utf8_literal_with_type::<8, 8>(
            (*this).isolate,
            rt::literal(b"receive\0"),
            NewStringType::Internalized,
        );
        rt::object!(try_catch = TryCatch::construct((*this).isolate));
        let mut callback = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &Object::get(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                context,
                Local::<Value>::from_local(callback_name),
            ),
            &raw mut callback,
        ) {
            return;
        }
        if Value::is_function(Local::<Value>::arrow(&raw const callback)) {
            let i_isolate = (*this).isolate as *mut isolate::Isolate;
            let i_callback = Utils::open_direct_handle_data(Local::<Value>::deref(&raw const callback) as *const Data);
            let i_receiver =
                DirectHandle::<objects::Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                    isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                ));
            let mut i_args: [DirectHandle<objects::Object>; 1] = [DirectHandle::<objects::Object>::from_direct_handle(
                Utils::open_direct_handle_string(Local::<String>::deref(&raw const message)),
            )];
            let mut maybe_exception = MaybeDirectHandle::<objects::Object>::new();
            __ignore_type::assign::<MaybeDirectHandle<objects::Object>>(
                IGNORE_STATIC.p(),
                &Execution::try_call(
                    i_isolate,
                    i_callback,
                    i_receiver,
                    vector_of_array_ref::<DirectHandle<objects::Object>, 1>(&raw mut i_args)
                        .to_object_direct_handle_vector(),
                    MessageHandling::KeepPending,
                    &raw mut maybe_exception,
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorFrontendVtable {
    pub destroy: unsafe fn(*mut InspectorFrontend),
    pub delete: unsafe fn(*mut InspectorFrontend),
    pub send_response: unsafe fn(*mut InspectorFrontend, i32, usize),
    pub send_notification: unsafe fn(*mut InspectorFrontend, usize),
    pub flush_protocol_notifications: unsafe fn(*mut InspectorFrontend),
}

pub static INSPECTOR_FRONTEND_VTABLE: rt::Const<(rt::VTable<InspectorFrontendVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InspectorFrontendVtable {
            destroy: InspectorFrontend::destroy,
            delete: |p0| unsafe {
                InspectorFrontend::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            send_response: |p0, p1, p2| unsafe { InspectorFrontend::send_response(p0, p1, rt::same_bytes(p2)) },
            send_notification: |p0, p1| unsafe { InspectorFrontend::send_notification(p0, rt::same_bytes(p1)) },
            flush_protocol_notifications: InspectorFrontend::flush_protocol_notifications,
        },
    },));

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorClient {
    pub base: V8InspectorClient,
    pub channel: UniquePtrV8InspectorChannel,
    pub inspector: UniquePtrV8Inspector,
    pub session: UniquePtrV8InspectorSession,
    pub is_paused: bool,
    pub context: Global<Context>,
    pub isolate: *mut Isolate,
}

#[cfg(feature = "shell")]
impl InspectorClient {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        global_context: *const Global<Context>,
        connect: bool,
    ) {
        *(this as *mut V8InspectorClient) = V8InspectorClient::new();
        (*this).base.vptr = &raw const INSPECTOR_CLIENT_VTABLE.0.0.slots as *const rt::Table;
        (*this).channel = UniquePtrV8InspectorChannel::new();
        (*this).inspector = UniquePtrV8Inspector::new();
        (*this).session = UniquePtrV8InspectorSession::new();
        (*this).is_paused = false;
        (*this).context = Global::<Context>::new();
        (*this).isolate = std::ptr::null_mut::<Isolate>();
        if !connect {
            return;
        }
        (*this).isolate = isolate;
        let context = PersistentBase::<Context>::get(global_context as *const PersistentBase<Context>, isolate);
        let p = rt::operator_new(size_of::<InspectorFrontend>()) as *mut InspectorFrontend;
        InspectorFrontend::construct(p, context);
        UniquePtrV8InspectorChannel::reset_v8_inspector_channel(&raw mut (*this).channel, p as *mut V8InspectorChannel);
        UniquePtrV8Inspector::assign_move::<(), ()>(
            &raw mut (*this).inspector,
            &mut rt::scoped(V8Inspector::create((*this).isolate, this as *mut V8InspectorClient)).0,
        );
        let object = (*this).inspector.arrow();
        UniquePtrV8InspectorSession::assign_move::<(), ()>(
            &raw mut (*this).session,
            &mut rt::scoped(V8InspectorImpl::connect(
                object as *mut V8InspectorImpl,
                1,
                (*this).channel.get(),
                StringView::new(),
                ClientTrustLevel::FullyTrusted,
                SessionPauseState::NotWaitingForDebugger,
            ))
            .0,
        );
        Context::set_aligned_pointer_in_embedder_data_void(
            Local::<Context>::arrow(&raw const context),
            INSPECTOR_CLIENT_INDEX as i32,
            this as *mut rt::c_void,
            INSPECTOR_CLIENT_TAG,
        );
        let object_2 = (*this).inspector.arrow();
        V8InspectorImpl::context_created(
            object_2 as *mut V8InspectorImpl,
            &V8ContextInfo::new(context, Self::CONTEXT_GROUP_ID, StringView::new()),
        );
        let function = Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&FunctionTemplate::make(
                    (*this).isolate,
                    Some(Self::send_inspector_message),
                    Local::<Data>::new(),
                    Local::<Signature>::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                context,
            ),
        ));
        let function_name = String::new_from_utf8_literal_with_type::<5, 5>(
            (*this).isolate,
            rt::literal(b"send\0"),
            NewStringType::Internalized,
        );
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                context,
                Local::<Value>::from_local(function_name),
                function
            )),
            c"context->Global()->Set(context, function_name, function).FromJust()"
        );
        PersistentBase::<Context>::reset_with_isolate_persistent_base(
            &raw mut (*this).context.base,
            (*this).isolate,
            global_context as *const PersistentBase<Context>,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const INSPECTOR_CLIENT_VTABLE.0.0.slots as *const rt::Table;
        'body: {
            // The InspectorClient is stack-allocated in run_main_isolate(). Async tasks
            // (e.g. WebAssembly compilation) may outlive that frame and later invoke
            // `send()` in the old context. Clear the raw pointer we stashed in the
            // context's embedder data so those calls fail safely instead of touching
            // dead stack memory.
            if (*this).isolate.is_null() {
                break 'body;
            }
            let _scope = rt::scoped(HandleScope::new((*this).isolate));
            let context = PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate);
            Context::set_aligned_pointer_in_embedder_data_v2_void(
                Local::<Context>::arrow(&raw const context),
                INSPECTOR_CLIENT_INDEX as i32,
                std::ptr::null_mut::<rt::c_void>(),
                INSPECTOR_CLIENT_TAG,
            );
        }
        Global::<Context>::destroy(&raw mut (*this).context);
        UniquePtrV8InspectorSession::destroy::<(), (), ()>(&raw mut (*this).session);
        UniquePtrV8Inspector::destroy::<(), (), ()>(&raw mut (*this).inspector);
        UniquePtrV8InspectorChannel::destroy::<(), (), ()>(&raw mut (*this).channel);
        V8InspectorClient::destroy(this as *mut V8InspectorClient);
    }

    #[inline]
    pub unsafe fn run_message_loop_on_pause(this: *mut Self, context_group_id: i32) {
        rt::object!(allow_script = AllowJavascriptExecutionScope::construct((*this).isolate));
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        rt::object!(try_catch = TryCatch::construct((*this).isolate));
        let callback_name = String::new_from_utf8_literal_with_type::<23, 23>(
            (*this).isolate,
            rt::literal(b"handleInspectorMessage\0"),
            NewStringType::Internalized,
        );
        let context = PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate);
        let mut callback = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &Object::get(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                context,
                Local::<Value>::from_local(callback_name),
            ),
            &raw mut callback,
        ) {
            return;
        }
        if !Value::is_function(Local::<Value>::arrow(&raw const callback)) {
            return;
        }
        // Running the message loop below may trigger the execution of a stackless
        // GC. We need to override the embedder stack state, to force scanning the
        // stack, if this happens.
        let heap = isolate::Isolate::heap((*this).isolate as *mut isolate::Isolate);
        rt::object!(
            stack_scanning_scope = EmbedderStackStateScope::construct(
                heap,
                EmbedderStackStateOrigin::ExplicitInvocation,
                EmbedderStackState::MayContainHeapPointers
            )
        );
        TryCatch::set_verbose(try_catch, true);
        (*this).is_paused = true;
        while (*this).is_paused {
            use_!(Use::new::<MaybeLocal<Value>>(&mut Function::call(
                Local::<Function>::arrow(&callback.as_function()),
                context,
                Local::<Value>::from_local_primitive(undefined((*this).isolate)),
                0,
                std::ptr::null_mut::<Local<Value>>()
            )));
            if TryCatch::has_caught(try_catch) {
                (*this).is_paused = false;
            }
        }
    }

    #[inline]
    pub unsafe fn quit_message_loop_on_pause(this: *mut Self) { (*this).is_paused = false; }

    #[inline]
    pub unsafe fn get_session(context: Local<Context>) -> *mut V8InspectorSession {
        let inspector_client = Context::get_aligned_pointer_from_embedder_data(
            Local::<Context>::arrow(&raw const context),
            INSPECTOR_CLIENT_INDEX as i32,
            INSPECTOR_CLIENT_TAG,
        ) as *mut Self;
        if !inspector_client.is_null() {
            (*inspector_client).session.get()
        } else {
            std::ptr::null_mut::<V8InspectorSession>()
        }
    }

    #[inline]
    pub unsafe fn ensure_default_context_in_group(this: *mut Self, group_id: i32) -> Local<Context> {
        PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate)
    }

    #[inline]
    pub unsafe fn send_inspector_message(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Isolate::get_current_context(isolate);
        ReturnValue::<Value>::set_local::<Primitive>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            undefined(isolate),
        );
        let mut message = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(
            &Value::to_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)), context),
            &raw mut message,
        ) {
            return;
        }
        let session = Self::get_session(context);
        if session.is_null() {
            return;
        }
        let length = String::length(Local::<String>::arrow(&raw const message)) as u32;
        rt::scoped!(
            UniquePtrU16ArrayU16,
            buffer =
                UniquePtrU16ArrayU16::with_ptr(rt::operator_new(rt::array_size::<u16>(length as usize, 0)) as *mut u16)
        );
        String::write(
            Local::<String>::arrow(&raw const message),
            isolate,
            0,
            length,
            buffer.get(),
            WriteFlags::NONE as i32,
        );
        let message_view = StringView::with_characters_u16(buffer.get(), length as usize);
        {
            rt::object!(seal_handle_scope = SealHandleScope::construct(isolate));
            V8InspectorSessionImpl::dispatch_protocol_message(
                session as *mut V8InspectorSessionImpl,
                message_view,
                StringView::new(),
            );
        }
        ReturnValue::<Value>::set_local::<Boolean>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            true_(isolate),
        );
    }

    pub const CONTEXT_GROUP_ID: i32 = 1;
}

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorClientVtable {
    pub destroy: unsafe fn(*mut InspectorClient),
    pub delete: unsafe fn(*mut InspectorClient),
    pub run_message_loop_on_pause: unsafe fn(*mut InspectorClient, i32),
    pub run_message_loop_on_instrumentation_pause: unsafe fn(*mut InspectorClient, i32),
    pub quit_message_loop_on_pause: unsafe fn(*mut InspectorClient),
    pub run_if_waiting_for_debugger: unsafe fn(*mut InspectorClient, i32),
    pub mute_metrics: unsafe fn(*mut InspectorClient, i32),
    pub unmute_metrics: unsafe fn(*mut InspectorClient, i32),
    pub begin_user_gesture: unsafe fn(*mut InspectorClient),
    pub end_user_gesture: unsafe fn(*mut InspectorClient),
    pub deep_serialize: unsafe fn(*mut InspectorClient, usize, i32, usize) -> UniquePtrDeepSerializationResult,
    pub value_subtype: unsafe fn(*mut InspectorClient, usize) -> UniquePtrStringBuffer,
    pub description_for_value_subtype: unsafe fn(*mut InspectorClient, usize, usize) -> UniquePtrStringBuffer,
    pub is_inspectable_heap_object: unsafe fn(*mut InspectorClient, usize) -> bool,
    pub ensure_default_context_in_group: unsafe fn(*mut InspectorClient, i32) -> Local<Context>,
    pub begin_ensure_all_contexts_in_group: unsafe fn(*mut InspectorClient, i32),
    pub end_ensure_all_contexts_in_group: unsafe fn(*mut InspectorClient, i32),
    pub install_additional_command_line_api: unsafe fn(*mut InspectorClient, usize, usize),
    pub console_api_message: unsafe fn(
        *mut InspectorClient,
        i32,
        MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub console_api_message_2: unsafe fn(
        *mut InspectorClient,
        i32,
        i32,
        MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub memory_info: unsafe fn(*mut InspectorClient, *mut Isolate, usize) -> MaybeLocal<Value>,
    pub console_time: unsafe fn(*mut InspectorClient, *mut Isolate, usize),
    pub console_time_end: unsafe fn(*mut InspectorClient, *mut Isolate, usize),
    pub console_time_stamp: unsafe fn(*mut InspectorClient, *mut Isolate, usize),
    pub console_time_stamp_with_args: unsafe fn(*mut InspectorClient, *mut Isolate, usize, *const LocalVector<Value>),
    pub console_clear: unsafe fn(*mut InspectorClient, i32),
    pub current_time_ms: unsafe fn(*mut InspectorClient) -> f64,
    pub start_repeating_timer:
        unsafe fn(*mut InspectorClient, f64, Option<unsafe fn(*mut rt::c_void)>, *mut rt::c_void),
    pub cancel_timer: unsafe fn(*mut InspectorClient, *mut rt::c_void),
    pub can_execute_scripts: unsafe fn(*mut InspectorClient, i32) -> bool,
    pub max_async_call_stack_depth_changed: unsafe fn(*mut InspectorClient, i32),
    pub resource_name_to_url: unsafe fn(*mut InspectorClient, *const StringView) -> UniquePtrStringBuffer,
    pub generate_unique_id: unsafe fn(*mut InspectorClient) -> isize,
    pub dispatch_error: unsafe fn(*mut InspectorClient, usize, usize, usize),
}

#[cfg(feature = "shell")]
impl rt::Destroy for InspectorClient {
    #[inline(always)]
    unsafe fn destroy(this: *mut InspectorClient) { InspectorClient::destroy(this) }
}

#[cfg(feature = "shell")]
pub static INSPECTOR_CLIENT_VTABLE: rt::Const<(rt::VTable<InspectorClientVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorClientVtable {
        destroy: InspectorClient::destroy,
        delete: |p0| unsafe {
            InspectorClient::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_message_loop_on_pause: InspectorClient::run_message_loop_on_pause,
        run_message_loop_on_instrumentation_pause: |p0, p1| unsafe {
            V8InspectorClient::run_message_loop_on_instrumentation_pause(p0 as *mut V8InspectorClient, p1)
        },
        quit_message_loop_on_pause: InspectorClient::quit_message_loop_on_pause,
        run_if_waiting_for_debugger: |p0, p1| unsafe {
            V8InspectorClient::run_if_waiting_for_debugger(p0 as *mut V8InspectorClient, p1)
        },
        mute_metrics: |p0, p1| unsafe { V8InspectorClient::mute_metrics(p0 as *mut V8InspectorClient, p1) },
        unmute_metrics: |p0, p1| unsafe { V8InspectorClient::unmute_metrics(p0 as *mut V8InspectorClient, p1) },
        begin_user_gesture: |p0| unsafe { V8InspectorClient::begin_user_gesture(p0 as *mut V8InspectorClient) },
        end_user_gesture: |p0| unsafe { V8InspectorClient::end_user_gesture(p0 as *mut V8InspectorClient) },
        deep_serialize: |p0, p1, p2, p3| unsafe {
            V8InspectorClient::deep_serialize(p0 as *mut V8InspectorClient, rt::same_bytes(p1), p2, rt::same_bytes(p3))
        },
        value_subtype: |p0, p1| unsafe {
            V8InspectorClient::value_subtype(p0 as *mut V8InspectorClient, rt::same_bytes(p1))
        },
        description_for_value_subtype: |p0, p1, p2| unsafe {
            V8InspectorClient::description_for_value_subtype(
                p0 as *mut V8InspectorClient,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        is_inspectable_heap_object: |p0, p1| unsafe {
            V8InspectorClient::is_inspectable_heap_object(p0 as *mut V8InspectorClient, rt::same_bytes(p1))
        },
        ensure_default_context_in_group: InspectorClient::ensure_default_context_in_group,
        begin_ensure_all_contexts_in_group: |p0, p1| unsafe {
            V8InspectorClient::begin_ensure_all_contexts_in_group(p0 as *mut V8InspectorClient, p1)
        },
        end_ensure_all_contexts_in_group: |p0, p1| unsafe {
            V8InspectorClient::end_ensure_all_contexts_in_group(p0 as *mut V8InspectorClient, p1)
        },
        install_additional_command_line_api: |p0, p1, p2| unsafe {
            V8InspectorClient::install_additional_command_line_api(
                p0 as *mut V8InspectorClient,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        console_api_message: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
            V8InspectorClient::console_api_message(p0 as *mut V8InspectorClient, p1, p2, p3, p4, p5, p6, p7)
        },
        console_api_message_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
            V8InspectorClient::console_api_message_i32(p0 as *mut V8InspectorClient, p1, p2, p3, p4, p5, p6, p7, p8)
        },
        memory_info: |p0, p1, p2| unsafe {
            V8InspectorClient::memory_info(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
        },
        console_time: |p0, p1, p2| unsafe {
            V8InspectorClient::console_time(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
        },
        console_time_end: |p0, p1, p2| unsafe {
            V8InspectorClient::console_time_end(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
        },
        console_time_stamp: |p0, p1, p2| unsafe {
            V8InspectorClient::console_time_stamp(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
        },
        console_time_stamp_with_args: |p0, p1, p2, p3| unsafe {
            V8InspectorClient::console_time_stamp_with_args(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2), p3)
        },
        console_clear: |p0, p1| unsafe { V8InspectorClient::console_clear(p0 as *mut V8InspectorClient, p1) },
        current_time_ms: |p0| unsafe { V8InspectorClient::current_time_ms(p0 as *mut V8InspectorClient) },
        start_repeating_timer: |p0, p1, p2, p3| unsafe {
            V8InspectorClient::start_repeating_timer(p0 as *mut V8InspectorClient, p1, p2, p3)
        },
        cancel_timer: |p0, p1| unsafe { V8InspectorClient::cancel_timer(p0 as *mut V8InspectorClient, p1) },
        can_execute_scripts: |p0, p1| unsafe {
            V8InspectorClient::can_execute_scripts(p0 as *mut V8InspectorClient, p1)
        },
        max_async_call_stack_depth_changed: |p0, p1| unsafe {
            V8InspectorClient::max_async_call_stack_depth_changed(p0 as *mut V8InspectorClient, p1)
        },
        resource_name_to_url: |p0, p1| unsafe {
            V8InspectorClient::resource_name_to_url(p0 as *mut V8InspectorClient, p1)
        },
        generate_unique_id: |p0| unsafe { V8InspectorClient::generate_unique_id(p0 as *mut V8InspectorClient) },
        dispatch_error: |p0, p1, p2, p3| unsafe {
            V8InspectorClient::dispatch_error(
                p0 as *mut V8InspectorClient,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
    },
},));

impl SourceGroup {
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).thread.is_null() {
            ((**((*this).thread as *const *const ThreadVtable)).delete)((*this).thread);
        }
        (*this).thread = std::ptr::null_mut::<Thread>();
        ParkingSemaphore::destroy(&raw mut (*this).done_semaphore);
        ParkingSemaphore::destroy(&raw mut (*this).next_semaphore);
    }
}

pub unsafe fn ends_with(input: *const i8, suffix: *const i8) -> bool {
    let input_length: usize = rt::strlen(input);
    let suffix_length: usize = rt::strlen(suffix);
    if suffix_length <= input_length {
        return strcmp(input.add(input_length).offset((suffix_length as isize).wrapping_neg()), suffix) == 0;
    }
    false
}

#[cfg(feature = "shell")]
pub unsafe fn add_bundle_module(
    isolate: *mut Isolate,
    name: *const basic_string<i8>,
    content: *const basic_string<i8>,
) -> bool {
    {
        rt::object!(
            lock_guard = ParkedMutexGuard::construct(
                isolate::Isolate::main_thread_local_isolate(isolate as *mut isolate::Isolate),
                LazyInstanceImplMutex::pointer::<8>(BUNDLE_MODULE_FILES_MUTEX.p())
            )
        );
        if UnorderedMapStringBasicStringString::emplace::<
            *const basic_string<i8>,
            *const basic_string<i8>,
            *const basic_string<i8>,
            *const basic_string<i8>,
        >(BUNDLE_MODULE_FILES.p(), name, content)
        .second
        {
            return true;
        }
    }
    print_str(print_string(print_str(cout.p(), c"Error: Duplicate bundle module: ".as_ptr()), name), c"\n".as_ptr());
    false
}

pub static BUNDLE_MARKER_PREFIX: rt::Const<[i8; 14]> = rt::Const::new(rt::chars(b"// JS_BUNDLE_"));

pub static BUNDLE_SCRIPT_MARKER: rt::Const<[i8; 20]> = rt::Const::new(rt::chars(b"// JS_BUNDLE_SCRIPT"));

/// One part of a bundle: the marker line (without the line break) and the
/// content up to the next marker.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BundlePart {
    pub header: basic_string<i8>,
    pub content: basic_string<i8>,
}

impl BundlePart {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).header, &raw mut (*p1).header);
        <basic_string<i8>>::construct_move(&raw mut (*this).content, &raw mut (*p1).content);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).content);
        <basic_string<i8>>::destroy(&raw mut (*this).header);
    }
}

impl ConstructCopy<*mut BundlePart, 0, (), (), (), (), (), (), (), (), (), (), 0> for BundlePart {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { BundlePart::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for BundlePart {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BundlePart::destroy(this) }
}

impl rt::Destroy for BundlePart {
    #[inline(always)]
    unsafe fn destroy(this: *mut BundlePart) { BundlePart::destroy(this) }
}

/// Splits a bundle into its parts. Returns false if the content is not a bundle.
#[cfg(feature = "shell")]
pub unsafe fn split_bundle(content: *const basic_string<i8>, parts: *mut VectorBundlePart) -> bool {
    // Find the first // JS_BUNDLE_ comment. It's either
    // "// JS_BUNDLE_SCRIPT", "// JS_BUNDLE_MODULE:filename.mjs", or "//
    // JS_BUNDLE_MODULE_ENTRYPOINT". Then find either the end of the file, or the
    // next // JS_BUNDLE_ comment. Between those locations, we have our file (or
    // module).
    rt::object!(
        basic_string<i8>,
        marker_prefix =
            <basic_string<i8>>::construct_with_s(BUNDLE_MARKER_PREFIX.p() as *const i8, rt::zeroed!(allocator<i8>))
    );
    let mut pos: usize = 0;
    // Skip whitespace and comments before the first marker.
    while pos < <basic_string<i8>>::length(content) {
        if isspace(*<basic_string<i8>>::index(content, pos) as i32) != 0 {
            pos += 1;
            continue;
        }
        if pos.wrapping_add(2) <= <basic_string<i8>>::length(content)
            && *<basic_string<i8>>::index(content, pos) as u8 == b'/'
        {
            if *<basic_string<i8>>::index(content, pos.wrapping_add(1)) as u8 == b'/' {
                // Check if it's a marker.
                if <basic_string<i8>>::compare_usize(
                    content,
                    pos,
                    <basic_string<i8>>::length(marker_prefix),
                    marker_prefix,
                ) == 0
                {
                    break;
                }
                // Skip single line comment.
                pos = <basic_string<i8>>::find_2(content, b'\n' as i8, pos);
                if pos == usize::MAX {
                    return false;
                }
                pos += 1;
                continue;
            } else if *<basic_string<i8>>::index(content, pos.wrapping_add(1)) as u8 == b'*' {
                // Skip multi-line comment.
                pos = <basic_string<i8>>::find_str(content, c"*/".as_ptr(), pos.wrapping_add(2));
                if pos == usize::MAX {
                    return false;
                }
                pos = pos.wrapping_add(2);
                continue;
            }
        }
        // Not a bundle if we encounter anything else.
        return false;
    }
    if pos >= <basic_string<i8>>::length(content) {
        return false;
    }
    while pos < <basic_string<i8>>::length(content) {
        // We expect a marker at pos.
        if <basic_string<i8>>::compare_usize(content, pos, <basic_string<i8>>::length(marker_prefix), marker_prefix)
            != 0
        {
            break;
        }
        let nl_pos = <basic_string<i8>>::find_2(content, b'\n' as i8, pos);
        rt::object!(basic_string<i8>, header = <basic_string<i8>>::construct());
        if nl_pos == usize::MAX {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::substr(t.p(), content, pos, usize::MAX);
                <basic_string<i8>>::assign_move(header, t.live());
            }
            pos = <basic_string<i8>>::length(content);
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::substr(t.p(), content, pos, nl_pos.wrapping_sub(pos));
                <basic_string<i8>>::assign_move(header, t.live());
            }
            if !<basic_string<i8>>::empty(header) && *<basic_string<i8>>::back(header) == 13 {
                <basic_string<i8>>::pop_back(header);
            }
            pos = nl_pos + 1;
        }
        // Find the next marker.
        let next_marker = <basic_string<i8>>::find(content, marker_prefix, pos);
        let part_end: usize = if next_marker == usize::MAX { <basic_string<i8>>::length(content) } else { next_marker };
        {
            rt::temp!(t, BundlePart);
            let v = t.p();
            <basic_string<i8>>::construct_move(&raw mut (*v).header, header);
            <basic_string<i8>>::substr(&raw mut (*v).content, content, pos, part_end.wrapping_sub(pos));
            VectorBundlePart::push_back_move_move_3(parts, t.live());
        }
        pos = part_end;
    }
    true
}

#[cfg(feature = "shell")]
pub unsafe fn try_execute_bundle(
    isolate: *mut Isolate,
    content: *const basic_string<i8>,
    file_name: Local<String>,
    out_success: *mut bool,
) -> bool {
    // We first gather all scripts and modules, and then execute the scripts and
    // the module entrypoints in order.
    rt::scoped!(VectorBundlePart, parts = VectorBundlePart::new());
    if !split_bundle(content, &raw mut parts) {
        return false;
    }
    rt::object!(
        basic_string<i8>,
        script_marker =
            <basic_string<i8>>::construct_with_s(BUNDLE_SCRIPT_MARKER.p() as *const i8, rt::zeroed!(allocator<i8>))
    );
    rt::object!(
        basic_string<i8>,
        module_marker_prefix =
            <basic_string<i8>>::construct_with_s(c"// JS_BUNDLE_MODULE:".as_ptr(), rt::zeroed!(allocator<i8>))
    );
    rt::object!(
        basic_string<i8>,
        entrypoint_marker_prefix = <basic_string<i8>>::construct_with_s(
            c"// JS_BUNDLE_MODULE_ENTRYPOINT".as_ptr(),
            rt::zeroed!(allocator<i8>)
        )
    );
    rt::scoped!(VectorExecutionItem, execution_order = VectorExecutionItem::new());
    for part in rt::each(VectorBundlePart::begin(&raw mut parts).__i, VectorBundlePart::end(&raw mut parts).__i) {
        let header = &raw const (*part).header;
        let part_content = &raw const (*part).content;
        if crate::lib::string::eq(header, script_marker) {
            {
                rt::temp!(t, ExecutionItem);
                let v = t.p();
                (*v).type_ = ExecutionItemType::Script;
                <basic_string<i8>>::construct_copy(&raw mut (*v).content_or_name, part_content);
                VectorExecutionItem::push_back_move_move_3(&raw mut execution_order, t.live());
            }
        } else if <basic_string<i8>>::starts_with(header, <basic_string<i8>>::to_string_view(module_marker_prefix)) {
            let mut m_name = rt::room!(basic_string<i8>);
            <basic_string<i8>>::substr(
                &raw mut m_name,
                header,
                <basic_string<i8>>::length(module_marker_prefix),
                usize::MAX,
            );
            let _m_name = rt::guard(&raw mut m_name);
            rt::local!(normalized_name, basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                get_working_directory(t.p());
                normalize_module_specifier(normalized_name, &raw const m_name, t.live());
            }
            let _normalized_name = rt::guard(normalized_name);
            if !add_bundle_module(isolate, normalized_name, part_content) {
                *out_success = false;
                return true;
            }
        } else if <basic_string<i8>>::starts_with(header, <basic_string<i8>>::to_string_view(entrypoint_marker_prefix))
        {
            rt::object!(basic_string<i8>, m_name = <basic_string<i8>>::construct());
            if <basic_string<i8>>::length(header) > <basic_string<i8>>::length(entrypoint_marker_prefix)
                && *<basic_string<i8>>::index(header, <basic_string<i8>>::length(entrypoint_marker_prefix)) as u8
                    == b':'
            {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::assign_move(m_name, {
                        <basic_string<i8>>::substr(
                            t.p(),
                            header,
                            <basic_string<i8>>::length(entrypoint_marker_prefix).wrapping_add(1),
                            usize::MAX,
                        );
                        t.live()
                    });
                }
            } else {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    <basic_string<i8>>::assign_move(m_name, {
                        add_move_str(
                            t_3.p(),
                            {
                                add_str_move(t_2.p(), c"entrypoint_".as_ptr(), {
                                    to_string(t.p(), {
                                        let v = *BUNDLE_ANON_MODULE_COUNTER.p();
                                        *BUNDLE_ANON_MODULE_COUNTER.p() = v.wrapping_add(1);
                                        v
                                    });
                                    t.live()
                                });
                                t_2.live()
                            },
                            c".mjs".as_ptr(),
                        );
                        t_3.live()
                    });
                }
            }
            rt::local!(normalized_name, basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                normalize_module_specifier(normalized_name, m_name, {
                    get_working_directory(t.p());
                    t.live()
                });
            }
            let _normalized_name = rt::guard(normalized_name);
            if !add_bundle_module(isolate, normalized_name, part_content) {
                *out_success = false;
                return true;
            }
            {
                rt::temp!(t, ExecutionItem);
                let v = t.p();
                (*v).type_ = ExecutionItemType::ModuleEntrypoint;
                <basic_string<i8>>::construct_copy(&raw mut (*v).content_or_name, normalized_name);
                VectorExecutionItem::push_back_move_move_3(&raw mut execution_order, t.live());
            }
        } else {
            print_str(
                print_string(print_str(cout.p(), c"Warning: Unknown bundle marker: ".as_ptr()), header),
                c"\n".as_ptr(),
            );
        }
    }
    // Second pass: Execution
    for item in rt::each(
        VectorExecutionItem::begin(&raw mut execution_order).__i,
        VectorExecutionItem::end(&raw mut execution_order).__i,
    ) {
        Shell::set_script_executed();
        if matches!((*item).type_, ExecutionItemType::Script) {
            let source = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                isolate,
                <basic_string<i8>>::c_str(&raw const (*item).content_or_name),
                NewStringType::Normal,
                -1,
            ));
            if !Shell::execute_source(
                isolate,
                &ShellSource::from_string(source),
                file_name,
                ReportExceptions::ReportExceptions,
                std::ptr::null_mut::<Global<Value>>(),
            ) {
                *out_success = false;
            }
        } else if matches!((*item).type_, ExecutionItemType::ModuleEntrypoint) {
            if !Shell::execute_module(isolate, <basic_string<i8>>::c_str(&raw const (*item).content_or_name)) {
                *out_success = false;
            }
        }
    }
    // Bundle handled successfully (even if execution failed)
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionItem {
    pub type_: ExecutionItemType,
    pub content_or_name: basic_string<i8>,
}

impl ExecutionItem {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).type_ = (*p1).type_;
        <basic_string<i8>>::construct_move(&raw mut (*this).content_or_name, &raw mut (*p1).content_or_name);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).content_or_name); }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExecutionItemType {
    Script,
    ModuleEntrypoint,
}

impl rt::Destroy for ExecutionItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExecutionItem) { ExecutionItem::destroy(this) }
}

impl ConstructCopy<*mut ExecutionItem, 0, (), (), (), (), (), (), (), (), (), (), 0> for ExecutionItem {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { ExecutionItem::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for ExecutionItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ExecutionItem::destroy(this) }
}

impl SourceGroup {
    /// For --bundle-reprl: reads the script parts of the bundle file of this
    /// group. Returns false and prints an error if the group does not have
    /// exactly one bundle file with only script parts.
    #[cfg(feature = "shell")]
    pub unsafe fn read_bundle_reprl_scripts(this: *mut Self, scripts: *mut VectorStringAllocator) -> bool {
        let mut file_name: *const i8 = std::ptr::null::<i8>();
        let mut i = (*this).begin_offset;
        while i < (*this).end_offset {
            'next: {
                let arg = *(*this).argv.offset(i as isize);
                if arg.is_null() {
                    break 'next;
                }
                if strcmp(arg, c"-e".as_ptr()) == 0
                    || strcmp(arg, c"--module".as_ptr()) == 0
                    || strcmp(arg, c"--json".as_ptr()) == 0
                {
                    rt::printf(c"Error: --bundle-reprl does not support %s\n".as_ptr(), rt::va!(arg));
                    return false;
                }
                // Ignore other options. They have been parsed already.
                if *arg.add(0) as u8 == b'-' {
                    break 'next;
                }
                if !file_name.is_null() {
                    rt::printf(c"Error: --bundle-reprl needs exactly one bundle file\n".as_ptr(), rt::va!());
                    return false;
                }
                file_name = arg;
            }
            i += 1;
        }
        if file_name.is_null() {
            rt::printf(c"Error: --bundle-reprl needs exactly one bundle file\n".as_ptr(), rt::va!());
            return false;
        }
        rt::object!(OptionalStringBasicString, content = Shell::read_file_to_string(file_name));
        if !OptionalStringBasicString::to_bool(content) {
            rt::printf(c"Error reading '%s'\n".as_ptr(), rt::va!(file_name));
            return false;
        }
        rt::scoped!(VectorBundlePart, parts = VectorBundlePart::new());
        if !split_bundle(OptionalStringBasicString::deref_mut(content), &raw mut parts) {
            rt::printf(c"Error: '%s' is not a bundle\n".as_ptr(), rt::va!(file_name));
            return false;
        }
        for part in rt::each(VectorBundlePart::begin(&raw mut parts).__i, VectorBundlePart::end(&raw mut parts).__i) {
            if !eq_str(&raw const (*part).header, BUNDLE_SCRIPT_MARKER.p() as *const i8) {
                rt::printf(
                    c"Error: --bundle-reprl supports only %s parts, not: %s\n".as_ptr(),
                    rt::va!(
                        BUNDLE_SCRIPT_MARKER.p() as *const i8,
                        <basic_string<i8>>::c_str(&raw const (*part).header)
                    ),
                );
                return false;
            }
            VectorStringAllocator::push_back_move_string_basic_string(scripts, &raw mut (*part).content);
        }
        true
    }

    /// Returns true on success, false if an uncaught exception was thrown.
    #[cfg(feature = "shell")]
    pub unsafe fn execute(this: *mut Self, isolate: *mut Isolate) -> bool {
        let mut success = true;
        let mut i = (*this).begin_offset;
        'outer: while i < (*this).end_offset {
            'next: {
                let mut arg = *(*this).argv.offset(i as isize);
                if arg.is_null() {
                    break 'next;
                }
                // When we hit -C, switch to the new CWD and stay there
                if i == (*SHELL_OPTIONS.p()).post_filtering_cwd_index {
                    {
                        rt::temp!(t, basic_string<i8>);
                        ShellOptionsDisallowReassignmentString::to_string(t.p(), &raw const (*SHELL_OPTIONS.p()).cwd);
                        Shell::change_working_directory(t.live(), true);
                    }
                    break 'next;
                }
                if strcmp(arg, c"-e".as_ptr()) == 0 && i.wrapping_add(1) < (*this).end_offset {
                    // Execute argument given to -e option directly.
                    let _handle_scope = rt::scoped(HandleScope::new(isolate));
                    let file_name = String::new_from_utf8_literal_with_type::<8, 8>(
                        isolate,
                        rt::literal(b"unnamed\0"),
                        NewStringType::Normal,
                    );
                    let mut source = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                        isolate,
                        *(*this).argv.offset(i.wrapping_add(1) as isize),
                        NewStringType::Normal,
                        -1,
                    ));
                    Shell::set_script_executed();
                    if !Shell::execute_source(
                        isolate,
                        &ShellSource::from_string(source),
                        file_name,
                        ReportExceptions::ReportExceptions,
                        std::ptr::null_mut::<Global<Value>>(),
                    ) {
                        success = false;
                        break 'outer;
                    }
                    i = i.wrapping_add(1);
                    break 'next;
                } else if ends_with(arg, c".mjs".as_ptr()) {
                    Shell::set_script_executed();
                    if !Shell::execute_module(isolate, arg) {
                        success = false;
                        break 'outer;
                    }
                    break 'next;
                } else if strcmp(arg, c"--module".as_ptr()) == 0 && i.wrapping_add(1) < (*this).end_offset {
                    // Treat the next file as a module.
                    i = i.wrapping_add(1);
                    arg = *(*this).argv.offset(i as isize);
                    Shell::set_script_executed();
                    if !Shell::execute_module(isolate, arg) {
                        success = false;
                        break 'outer;
                    }
                    break 'next;
                } else if strcmp(arg, c"--json".as_ptr()) == 0 && i.wrapping_add(1) < (*this).end_offset {
                    // Treat the next file as a JSON file.
                    i = i.wrapping_add(1);
                    arg = *(*this).argv.offset(i as isize);
                    Shell::set_script_executed();
                    if !Shell::load_json(isolate, arg) {
                        success = false;
                        break 'outer;
                    }
                    break 'next;
                } else if *arg.add(0) as u8 == b'-' {
                    // Ignore other options. They have been parsed already.
                    break 'next;
                }
                // Use all other arguments as names of files to load and run.
                let _handle_scope = rt::scoped(HandleScope::new(isolate));
                let file_name = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                    isolate,
                    arg,
                    NewStringType::Normal,
                    -1,
                ));
                if (*SHELL_OPTIONS.p()).bundle.to_bool() {
                    let mut source = Local::<String>::new();
                    if !MaybeLocal::<String>::to_local(&Shell::read_file_isolate(isolate, arg, true), &raw mut source) {
                        rt::printf(c"Error reading '%s'\n".as_ptr(), rt::va!(arg));
                        OS::exit_process(1);
                    }
                    Shell::set_script_executed();
                    Shell::update_script_size(String::length(Local::<String>::arrow(&raw const source)));
                    let mut handled_as_bundle = false;
                    rt::object!(utf8 = Utf8Value::construct(isolate, Local::<Value>::from_local(source)));
                    rt::object!(
                        basic_string<i8>,
                        content = <basic_string<i8>>::construct_with_s_and_n(
                            Utf8Value::deref(utf8),
                            Utf8Value::length(utf8),
                            rt::zeroed!(allocator<i8>)
                        )
                    );
                    if try_execute_bundle(isolate, content, file_name, &raw mut success) {
                        handled_as_bundle = true;
                        if !success {
                            break 'outer;
                        }
                    }
                    if !handled_as_bundle
                        && !Shell::execute_source(
                            isolate,
                            &ShellSource::from_string(source),
                            file_name,
                            ReportExceptions::ReportExceptions,
                            std::ptr::null_mut::<Global<Value>>(),
                        )
                    {
                        success = false;
                        break 'outer;
                    }
                } else {
                    Shell::set_script_executed();
                    if !Shell::execute_source(
                        isolate,
                        &ShellSource::from_file(arg),
                        file_name,
                        ReportExceptions::ReportExceptions,
                        std::ptr::null_mut::<Global<Value>>(),
                    ) {
                        success = false;
                        break 'outer;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        success
    }
}

impl SourceGroupIsolateThread {
    #[cfg(feature = "shell")]
    pub unsafe fn construct(this: *mut Self, group: *mut SourceGroup) {
        Thread::construct(this as *mut Thread, &get_thread_options(c"IsolateThread".as_ptr()));
        (*this).base.vptr = &raw const SOURCE_GROUP_ISOLATE_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).group = group;
    }
}

impl SourceGroup {
    #[cfg(feature = "shell")]
    pub unsafe fn execute_in_thread(this: *mut Self) {
        rt::object!(CreateParams, create_params = get_default_isolate_create_params());
        let mut isolate = Isolate::make(create_params);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
            let console = make_garbage_collected_4::<*mut Isolate, D8Console, { CanContainMixins::Yes as i32 }>(
                CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate)),
                &raw mut isolate,
            );
            Shell::initialize(isolate, console, false);
            rt::object!(data = PerIsolateData::construct(isolate));
            let mut i: i32 = 0;
            while i < ShellOptionsDisallowReassignment::<i32, false>::to_i32(
                &raw const (*SHELL_OPTIONS.p()).stress_runs,
            ) {
                ParkingSemaphore::parked_wait_local_isolate(
                    &raw mut (*this).next_semaphore,
                    isolate::Isolate::main_thread_local_isolate(isolate as *mut isolate::Isolate),
                );
                if AtomicBaseBool::to_bool(&raw const (*this).terminate.base) {
                    break;
                }
                {
                    rt::scoped!(Global<Context>, global_context = Global::<Context>::new());
                    let _scope = rt::scoped(HandleScope::new(isolate));
                    let mut context = Local::<Context>::new();
                    if !MaybeLocal::<Context>::to_local(&Shell::create_evaluation_context(isolate), &raw mut context) {
                        break;
                    }
                    PersistentBase::<Context>::reset_with_isolate(
                        &raw mut global_context.base,
                        isolate,
                        &raw const context,
                    );
                    rt::object!(realm_scope = RealmScope::construct(isolate, &raw const global_context));
                    rt::object!(
                        inspector_client = InspectorClient::construct(
                            isolate,
                            &raw const global_context,
                            (*SHELL_OPTIONS.p()).enable_inspector.to_bool()
                        )
                    );
                    // We cannot use a Context::Scope here, as it keeps a local handle to
                    // the context and SourceGroup::execute may execute a non-nestable
                    // task, e.g. a stackless GC.
                    Context::enter(Local::<Context>::arrow(&PersistentBase::<Context>::get(
                        &raw const global_context.base,
                        isolate,
                    )));
                    Self::execute(this, isolate);
                    Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(
                        &raw const global_context.base,
                        isolate,
                    )));
                    Shell::finish_executing(isolate, &raw const global_context);
                }
                Shell::collect_garbage(isolate);
                Semaphore::signal(&raw mut (*this).done_semaphore.base);
                i += 1;
            }
            Shell::reset_on_profile_end_listener(isolate);
        }
        notify_isolate_shutdown(*G_DEFAULT_PLATFORM.p(), isolate);
        Isolate::dispose(isolate);
    }

    #[cfg(feature = "shell")]
    pub unsafe fn start_execute_in_thread(this: *mut Self) {
        if (*this).thread.is_null() {
            let p = rt::operator_new(size_of::<SourceGroupIsolateThread>()) as *mut SourceGroupIsolateThread;
            SourceGroupIsolateThread::construct(p, this);
            (*this).thread = p as *mut Thread;
            check!(Thread::start((*this).thread), c"thread_->Start()");
        }
        Semaphore::signal(&raw mut (*this).next_semaphore.base);
    }

    pub unsafe fn wait_for_thread(this: *mut Self, parked: *const ParkedScope) {
        if (*this).thread.is_null() {
            return;
        }
        ParkingSemaphore::parked_wait(&raw mut (*this).done_semaphore, parked);
    }

    pub unsafe fn join_thread(this: *mut Self, parked: *const ParkedScope) {
        if (*this).thread.is_null() {
            return;
        }
        atomic::<bool, AtomicBaseBool>::assign(&raw mut (*this).terminate, true);
        Semaphore::signal(&raw mut (*this).next_semaphore.base);
        Thread::join((*this).thread);
        if !(*this).thread.is_null() {
            ((**((*this).thread as *const *const ThreadVtable)).delete)((*this).thread);
        }
        (*this).thread = std::ptr::null_mut::<Thread>();
    }
}

#[cfg(feature = "shell")]
impl SerializationDataQueue {
    pub unsafe fn enqueue(this: *mut Self, mut data: UniquePtrSerializationData) {
        let _data = rt::guard(&raw mut data);
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        VectorSerializationData::push_back_move(&raw mut (*this).data, &raw mut data);
    }

    pub unsafe fn dequeue(this: *mut Self, out_data: *mut UniquePtrSerializationData) -> bool {
        UniquePtrSerializationData::reset::<()>(out_data, std::ptr::null_mut::<SerializationData>());
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        if VectorSerializationData::empty(&raw const (*this).data) {
            return false;
        }
        UniquePtrSerializationData::assign_move_unique_ptr_move(
            out_data,
            VectorSerializationData::index(&raw mut (*this).data, 0),
        );
        VectorSerializationData::erase_unique_ptr_ptr___wrap_iter(
            &raw mut (*this).data,
            __wrap_iter::<*const UniquePtrSerializationData>::from_ptr(VectorSerializationData::begin(
                &raw mut (*this).data,
            )),
        );
        true
    }

    pub unsafe fn is_empty(this: *mut Self) -> bool {
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        VectorSerializationData::empty(&raw const (*this).data)
    }

    pub unsafe fn clear(this: *mut Self) {
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        VectorSerializationData::clear_11(&raw mut (*this).data);
    }
}

#[cfg(feature = "shell")]
impl Worker {
    pub unsafe fn construct(this: *mut Self, parent_isolate: *mut Isolate, script: *const i8) {
        *(this as *mut enable_shared_from_this<Self>) = enable_shared_from_this::<Self>::new();
        ParkingSemaphore::construct(&raw mut (*this).out_semaphore, 0);
        SerializationDataQueue::construct(&raw mut (*this).out_queue);
        (*this).thread = std::ptr::null_mut::<Thread>();
        (*this).script = str_dup(script);
        (*this).state = atomic::<WorkerState, AtomicBaseWorkerState>::new_worker_state();
        (*this).is_joined = false;
        ParkingSemaphore::construct(&raw mut (*this).started_semaphore, 0);
        (*this).task_runner = <shared_ptr<TaskRunner>>::new();
        Mutex::construct(&raw mut (*this).worker_mutex);
        (*this).isolate = std::ptr::null_mut::<Isolate>();
        (*this).parent_isolate = parent_isolate;
        (*this).parent_task_runner = Platform::get_foreground_task_runner((*G_PLATFORM.p()).arrow(), parent_isolate);
        (*this).context = Global::<Context>::new();
        AtomicBaseWorkerState::store(&raw mut (*this).state.base, WorkerState::Ready, MEMORY_ORDER_SEQ_CST);
    }

    pub unsafe fn destroy(this: *mut Self) {
        check!(
            matches!(
                AtomicBaseWorkerState::load(&raw const (*this).state.base, MEMORY_ORDER_SEQ_CST),
                WorkerState::Terminated
            ),
            c"state_.load() == State::kTerminated"
        );
        if !(*this).thread.is_null() {
            ((**((*this).thread as *const *const ThreadVtable)).delete)((*this).thread);
        }
        (*this).thread = std::ptr::null_mut::<Thread>();
        if !(*this).script.is_null() {
            rt::operator_delete((*this).script as *mut rt::c_void);
        }
        (*this).script = std::ptr::null_mut::<i8>();
        Global::<Context>::destroy(&raw mut (*this).context);
        <shared_ptr<TaskRunner>>::destroy(&raw mut (*this).parent_task_runner);
        Mutex::destroy(&raw mut (*this).worker_mutex);
        <shared_ptr<TaskRunner>>::destroy(&raw mut (*this).task_runner);
        ParkingSemaphore::destroy(&raw mut (*this).started_semaphore);
        SerializationDataQueue::destroy(&raw mut (*this).out_queue);
        ParkingSemaphore::destroy(&raw mut (*this).out_semaphore);
        enable_shared_from_this::<Self>::destroy(this as *mut enable_shared_from_this<Self>);
    }
}

#[cfg(feature = "shell")]
impl Destroy<(), (), (), 0, 0, 0> for Worker {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Worker::destroy(this) }
}

#[cfg(feature = "shell")]
impl Worker {
    pub unsafe fn is_running(this: *const Self) -> bool {
        matches!(AtomicBaseWorkerState::load(&raw const (*this).state.base, MEMORY_ORDER_SEQ_CST), WorkerState::Running)
    }

    /// Start running the given worker in another thread.
    pub unsafe fn start_worker_thread(
        requester: *mut Isolate,
        mut worker: shared_ptr<Self>,
        priority: ThreadPriority,
    ) -> bool {
        let _worker = rt::guard(&raw mut worker);
        let mut expected = WorkerState::Ready;
        check!(
            AtomicBaseWorkerState::compare_exchange_strong(
                &raw mut (*worker.arrow()).state.base,
                &raw mut expected,
                WorkerState::PrepareRunning,
                MEMORY_ORDER_SEQ_CST
            ),
            c"worker->state_.compare_exchange_strong(expected, State::kPrepareRunning)"
        );
        let thread = rt::operator_new(size_of::<WorkerThread>()) as *mut WorkerThread;
        WorkerThread::construct(thread, <shared_ptr<Self>>::new_copy(worker), priority);
        (*worker.arrow()).thread = &raw mut (*thread).base.base;
        if !Thread::start(&raw mut (*thread).base.base) {
            // If starting the thread fails, we must clean up the thread object and
            // clear worker->thread. Otherwise, the strong reference cycle (Worker <->
            // WorkerThread) prevents the Worker shared_ptr from being freed, leaking
            // script and the Worker instance.
            // If starting succeeds, this cycle is resolved in WorkerThread::Run().
            (*worker.arrow()).thread = std::ptr::null_mut::<Thread>();
            AtomicBaseWorkerState::store(
                &raw mut (*worker.arrow()).state.base,
                WorkerState::Terminated,
                MEMORY_ORDER_SEQ_CST,
            );
            if !thread.is_null() {
                ((**(thread as *const *const WorkerThreadVtable)).delete)(thread);
            }
            return false;
        }
        // Wait until the worker is ready to receive messages.
        ParkingSemaphore::parked_wait_local_isolate(
            &raw mut (*worker.arrow()).started_semaphore,
            isolate::Isolate::main_thread_local_isolate(requester as *mut isolate::Isolate),
        );
        Shell::add_running_worker(<shared_ptr<Self>>::new_move(&raw mut worker));
        true
    }
}

#[cfg(feature = "shell")]
impl WorkerThread {
    pub unsafe fn run(this: *mut Self) {
        // Prevent a lifetime cycle from Worker -> WorkerThread -> Worker.
        // We must clear the worker field of the thread, but we keep the
        // worker alive via a stack root until the thread finishes execution
        // and removes itself from the running set. Thereafter the only
        // remaining reference can be from a JavaScript object via a Managed.
        rt::scoped!(shared_ptr<Worker>, worker = <shared_ptr<Worker>>::new_move(&raw mut (*this).worker));
        <shared_ptr<Worker>>::assign_move(
            &raw mut (*this).worker,
            &mut rt::scoped(<shared_ptr<Worker>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        );
        Worker::execute_in_thread(worker.arrow());
        // Hand over our reference, so that it is dropped while holding the
        // workers_mutex (see Shell::remove_running_worker). The Worker (and
        // therefore this WorkerThread) may be deleted by this call, so `this` must
        // not be accessed afterwards.
        Shell::remove_running_worker(<shared_ptr<Worker>>::new_move(&raw mut worker));
    }
}

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessMessageTask {
    pub base: CancelableTask,
    pub worker: shared_ptr<Worker>,
    pub data: UniquePtrSerializationData,
}

#[cfg(feature = "shell")]
impl ProcessMessageTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base_cancelable.vptr = &raw const PROCESS_MESSAGE_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_task.vptr = &raw const PROCESS_MESSAGE_TASK_VTABLE.0.1.slots as *const rt::Table;
        UniquePtrSerializationData::destroy_2::<()>(&raw mut (*this).data);
        <shared_ptr<Worker>>::destroy(&raw mut (*this).worker);
        CancelableTask::destroy(this as *mut CancelableTask);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        task_manager: *mut CancelableTaskManager,
        mut worker: shared_ptr<Worker>,
        mut data: UniquePtrSerializationData,
    ) {
        let _worker = rt::guard(&raw mut worker);
        let _data = rt::guard(&raw mut data);
        CancelableTask::construct_from_cancelable_task_manager(this as *mut CancelableTask, task_manager);
        (*this).base.base_cancelable.vptr = &raw const PROCESS_MESSAGE_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_task.vptr = &raw const PROCESS_MESSAGE_TASK_VTABLE.0.1.slots as *const rt::Table;
        (*this).worker = <shared_ptr<Worker>>::new_copy(worker);
        (*this).data = UniquePtrSerializationData::new_move(&raw mut data);
    }

    #[inline]
    pub unsafe fn run_internal(this: *mut Self) {
        Worker::process_message((*this).worker.arrow(), UniquePtrSerializationData::new_move(&raw mut (*this).data));
    }
}

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessMessageTaskVtable {
    pub destroy: unsafe fn(*mut ProcessMessageTask),
    pub delete: unsafe fn(*mut ProcessMessageTask),
    pub run: unsafe fn(*mut ProcessMessageTask),
    pub run_internal: unsafe fn(*mut ProcessMessageTask),
}

#[cfg(feature = "shell")]
pub static PROCESS_MESSAGE_TASK_VTABLE: rt::Const<(rt::VTable<ProcessMessageTaskVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: ProcessMessageTaskVtable {
                destroy: ProcessMessageTask::destroy,
                delete: |p0| unsafe {
                    ProcessMessageTask::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
                run_internal: ProcessMessageTask::run_internal,
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(ProcessMessageTask, base.base_task) as isize),
            type_info: std::ptr::null(),
            slots: TaskVtable {
                destroy: |p0| unsafe {
                    ProcessMessageTask::destroy(
                        (p0 as *mut u8).sub(offset_of!(ProcessMessageTask, base.base_task)) as *mut ProcessMessageTask
                    )
                },
                delete: |p0| unsafe {
                    ProcessMessageTask::destroy(
                        (p0 as *mut u8).sub(offset_of!(ProcessMessageTask, base.base_task)) as *mut ProcessMessageTask
                    );
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(ProcessMessageTask, base.base_task)) as *mut rt::c_void
                    );
                },
                run: |p0| unsafe {
                    CancelableTask::run(
                        (p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask
                    )
                },
            },
        },
    ));

#[cfg(feature = "shell")]
impl Worker {
    /// Post a message to the worker. The worker will take ownership of the
    /// SerializationData. This function should only be called by the thread that
    /// created the Worker.
    pub unsafe fn post_message(this: *mut Self, mut data: UniquePtrSerializationData) {
        let _data = rt::guard(&raw mut data);
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).worker_mutex));
        if !Self::is_running(this) {
            return;
        }
        let p = rt::operator_new(size_of::<ProcessMessageTask>()) as *mut ProcessMessageTask;
        ProcessMessageTask::construct(
            p,
            (*this).task_manager,
            enable_shared_from_this::<Self>::shared_from_this(this as *mut enable_shared_from_this<Self>),
            UniquePtrSerializationData::new_move(&raw mut data),
        );
        rt::scoped!(UniquePtrTask, task = UniquePtrTask::with_p(&raw mut (*p).base.base_task));
        TaskRunner::post_non_nestable_task(
            (*this).task_runner.arrow(),
            UniquePtrTask::new_move(&raw mut task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_8_VALUE.p() }),
        );
    }
}

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateTask {
    pub base: CancelableTask,
    pub worker: shared_ptr<Worker>,
}

#[cfg(feature = "shell")]
impl TerminateTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base_cancelable.vptr = &raw const TERMINATE_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_task.vptr = &raw const TERMINATE_TASK_VTABLE.0.1.slots as *const rt::Table;
        <shared_ptr<Worker>>::destroy(&raw mut (*this).worker);
        CancelableTask::destroy(this as *mut CancelableTask);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, task_manager: *mut CancelableTaskManager, mut worker: shared_ptr<Worker>) {
        let _worker = rt::guard(&raw mut worker);
        CancelableTask::construct_from_cancelable_task_manager(this as *mut CancelableTask, task_manager);
        (*this).base.base_cancelable.vptr = &raw const TERMINATE_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_task.vptr = &raw const TERMINATE_TASK_VTABLE.0.1.slots as *const rt::Table;
        (*this).worker = <shared_ptr<Worker>>::new_copy(worker);
    }

    #[inline]
    pub unsafe fn run_internal(this: *mut Self) {
        let mut expected = WorkerState::Terminating;
        check!(
            AtomicBaseWorkerState::compare_exchange_strong(
                &raw mut (*(*this).worker.arrow()).state.base,
                &raw mut expected,
                WorkerState::Terminated,
                MEMORY_ORDER_SEQ_CST
            ),
            c"worker_->state_.compare_exchange_strong(expected, Worker::State::kTerminated)"
        );
    }
}

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateTaskVtable {
    pub destroy: unsafe fn(*mut TerminateTask),
    pub delete: unsafe fn(*mut TerminateTask),
    pub run: unsafe fn(*mut TerminateTask),
    pub run_internal: unsafe fn(*mut TerminateTask),
}

#[cfg(feature = "shell")]
pub static TERMINATE_TASK_VTABLE: rt::Const<(rt::VTable<TerminateTaskVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: TerminateTaskVtable {
                destroy: TerminateTask::destroy,
                delete: |p0| unsafe {
                    TerminateTask::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
                run_internal: TerminateTask::run_internal,
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(TerminateTask, base.base_task) as isize),
            type_info: std::ptr::null(),
            slots: TaskVtable {
                destroy: |p0| unsafe {
                    TerminateTask::destroy(
                        (p0 as *mut u8).sub(offset_of!(TerminateTask, base.base_task)) as *mut TerminateTask
                    )
                },
                delete: |p0| unsafe {
                    TerminateTask::destroy(
                        (p0 as *mut u8).sub(offset_of!(TerminateTask, base.base_task)) as *mut TerminateTask
                    );
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(TerminateTask, base.base_task)) as *mut rt::c_void
                    );
                },
                run: |p0| unsafe {
                    CancelableTask::run(
                        (p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask
                    )
                },
            },
        },
    ));

#[cfg(feature = "shell")]
impl Worker {
    /// Synchronously retrieve messages from the worker's outgoing message queue.
    /// If there is no message in the queue, block until a message is available.
    /// If there are no messages in the queue and the worker is no longer running,
    /// return nullptr.
    /// This function should only be called by the thread that created the Worker.
    pub unsafe fn get_message(this: *mut Self, requester: *mut Isolate) -> UniquePtrSerializationData {
        let mut result = UniquePtrSerializationData::new();
        let _result = rt::guard(&raw mut result);
        while !SerializationDataQueue::dequeue(&raw mut (*this).out_queue, &raw mut result) {
            // If the worker is no longer running, and there are no messages in the
            // queue, don't expect any more messages from it.
            if !Self::is_running(this) {
                // Do try to read one more message from the queue though, in case a
                // message was posted between the previous Dequeue and the is_running()
                // check.
                SerializationDataQueue::dequeue(&raw mut (*this).out_queue, &raw mut result);
                break;
            }
            ParkingSemaphore::parked_wait_local_isolate(
                &raw mut (*this).out_semaphore,
                isolate::Isolate::main_thread_local_isolate(requester as *mut isolate::Isolate),
            );
        }
        core::mem::forget(_result);
        result
    }

    /// Synchronously retrieve messages from the worker's outgoing message queue.
    /// If there is no message in the queue, or the worker is no longer running,
    /// return nullptr.
    /// This function should only be called by the thread that created the Worker.
    pub unsafe fn try_get_message(this: *mut Self) -> UniquePtrSerializationData {
        rt::scoped!(UniquePtrSerializationData, result = UniquePtrSerializationData::new());
        if !SerializationDataQueue::dequeue(&raw mut (*this).out_queue, &raw mut result) {
            return UniquePtrSerializationData::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        UniquePtrSerializationData::new_move(&raw mut result)
    }

    /// Terminate and join the thread.
    /// This function can be called by any thread.
    pub unsafe fn terminate_and_wait_for_thread(this: *mut Self, parked: *const ParkedScope) {
        Self::terminate(this);
        {
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).worker_mutex));
            // Prevent double-joining.
            if (*this).is_joined {
                return;
            }
            (*this).is_joined = true;
        }
        Thread::join((*this).thread);
    }

    /// Terminate the worker's event loop. Messages from the worker that have been
    /// queued can still be read via get_message().
    /// This function can be called by any thread.
    pub unsafe fn terminate(this: *mut Self) {
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).worker_mutex));
        let mut expected = WorkerState::Running;
        if !AtomicBaseWorkerState::compare_exchange_strong(
            &raw mut (*this).state.base,
            &raw mut expected,
            WorkerState::Terminating,
            MEMORY_ORDER_SEQ_CST,
        ) {
            return;
        }
        let p = rt::operator_new(size_of::<TerminateTask>()) as *mut TerminateTask;
        TerminateTask::construct(
            p,
            (*this).task_manager,
            enable_shared_from_this::<Self>::shared_from_this(this as *mut enable_shared_from_this<Self>),
        );
        rt::scoped!(UniquePtrTask, task = UniquePtrTask::with_p(&raw mut (*p).base.base_task));
        TaskRunner::post_task(
            (*this).task_runner.arrow(),
            UniquePtrTask::new_move(&raw mut task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_5_VALUE.p() }),
        );
        // Also schedule an interrupt in case the worker is running code and never
        // returning to the event queue. Since we checked the state before, and we are
        // holding the {worker_mutex}, it's safe to access the isolate.
        Isolate::terminate_execution((*this).isolate);
    }

    /// Enters State::Terminated for the Worker and resets the task runner.
    pub unsafe fn enter_terminated_state(this: *mut Self) {
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).worker_mutex));
        AtomicBaseWorkerState::store(&raw mut (*this).state.base, WorkerState::Terminated, MEMORY_ORDER_SEQ_CST);
        check!(!Self::is_running(this), c"!is_running()");
        <shared_ptr<TaskRunner>>::reset(&raw mut (*this).task_runner);
        (*this).task_manager = std::ptr::null_mut::<CancelableTaskManager>();
    }

    pub unsafe fn process_message(this: *mut Self, mut data: UniquePtrSerializationData) {
        let _data = rt::guard(&raw mut data);
        if !Self::is_running(this) {
            return;
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let context = PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate);
        rt::object!(context_scope = ContextScope::construct(context));
        let global = Context::global(Local::<Context>::arrow(&raw const context));
        // Get the message handler.
        let maybe_onmessage = Object::get(
            Local::<Object>::arrow(&raw const global),
            context,
            Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<10, 10>(
                (*this).isolate,
                rt::literal(b"onmessage\0"),
                NewStringType::Internalized,
            )),
        );
        let mut onmessage = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(&raw const maybe_onmessage, &raw mut onmessage)
            || !Value::is_function(Local::<Value>::arrow(&raw const onmessage))
        {
            return;
        }
        let onmessage_fun = onmessage.as_function();
        rt::object!(try_catch = TryCatch::construct((*this).isolate));
        TryCatch::set_verbose(try_catch, true);
        let mut value = Local::<Value>::new();
        if MaybeLocal::<Value>::to_local(
            &Shell::deserialize_value((*this).isolate, UniquePtrSerializationData::new_move(&raw mut data)),
            &raw mut value,
        ) {
            let event = Object::make((*this).isolate);
            Maybe::<bool>::to_checked(&Object::create_data_property(
                Local::<Object>::arrow(&raw const event),
                context,
                Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<5, 5>(
                    (*this).isolate,
                    rt::literal(b"data\0"),
                    NewStringType::Internalized,
                )),
                value,
            ));
            let mut argv: [Local<Value>; 1] = [Local::<Value>::from_local_object(event)];
            Function::call(
                Local::<Function>::arrow(&raw const onmessage_fun),
                context,
                Local::<Value>::from_local_object(global),
                1,
                &raw mut argv as *mut Local<Value>,
            );
        }
        if Isolate::is_execution_terminating((*this).isolate) {
            // Re-schedule an interrupt in case the worker is going to run more code
            // and never return to the event queue.
            Isolate::terminate_execution((*this).isolate);
        }
    }

    pub unsafe fn process_messages(this: *mut Self) {
        let i_isolate = (*this).isolate as *mut isolate::Isolate;
        rt::object!(saved_context = SaveAndSwitchContext::construct(i_isolate, <Tagged<contexts::Context>>::new()));
        rt::object!(shs = SealHandleScope::construct((*this).isolate));
        rt::object!(try_catch = TryCatch::construct((*this).isolate));
        TryCatch::set_verbose(try_catch, true);
        while Self::is_running(this)
            && pump_message_loop(*G_DEFAULT_PLATFORM.p(), (*this).isolate, MessageLoopBehavior::WaitForWork)
        {
            if TryCatch::has_caught(try_catch) {
                return;
            }
            if Self::is_running(this) {
                MicrotasksScope::perform_checkpoint((*this).isolate);
            }
        }
    }

    pub unsafe fn set_current_worker(worker: *mut Self) {
        check_null!(*CURRENT_WORKER.p(), c"(current_worker_) == nullptr");
        *CURRENT_WORKER.p() = worker;
    }
}

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const WORKER_TAG: u16 = 8;

#[cfg(feature = "shell")]
impl Worker {
    /// Returns the Worker instance for this thread.
    pub unsafe fn get_current_worker() -> *mut Self { *CURRENT_WORKER.p() }

    pub unsafe fn execute_in_thread(this: *mut Self) {
        rt::object!(CreateParams, create_params = get_default_isolate_create_params());
        (*this).isolate = Isolate::make(create_params);
        // Make the Worker instance available to the whole thread.
        Self::set_current_worker(this);
        <shared_ptr<TaskRunner>>::assign_move(
            &raw mut (*this).task_runner,
            &mut rt::scoped(Platform::get_foreground_task_runner(*G_DEFAULT_PLATFORM.p(), (*this).isolate)).0,
        );
        (*this).task_manager = isolate::Isolate::cancelable_task_manager((*this).isolate as *mut isolate::Isolate);
        let mut expected = WorkerState::PrepareRunning;
        check!(
            AtomicBaseWorkerState::compare_exchange_strong(
                &raw mut (*this).state.base,
                &raw mut expected,
                WorkerState::Running,
                MEMORY_ORDER_SEQ_CST
            ),
            c"state_.compare_exchange_strong(expected, State::kRunning)"
        );
        // The Worker is now ready to receive messages.
        Semaphore::signal(&raw mut (*this).started_semaphore.base);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate));
            let console = make_garbage_collected_4::<*mut Isolate, D8Console, { CanContainMixins::Yes as i32 }>(
                CppHeap::get_allocation_handle(Isolate::get_cpp_heap((*this).isolate)),
                &raw mut (*this).isolate,
            );
            Shell::initialize((*this).isolate, console, false);
            rt::object!(data = PerIsolateData::construct((*this).isolate));
            check!((*this).context.base.base.is_empty(), c"context_.IsEmpty()");
            {
                let _scope = rt::scoped(HandleScope::new((*this).isolate));
                let mut context = Local::<Context>::new();
                if MaybeLocal::<Context>::to_local(&Shell::create_evaluation_context((*this).isolate), &raw mut context)
                {
                    PersistentBase::<Context>::reset_with_isolate(
                        &raw mut (*this).context.base,
                        (*this).isolate,
                        &raw const context,
                    );
                    check!(!(*this).context.base.base.is_empty(), c"!context_.IsEmpty()");
                }
            }
            if !(*this).context.base.base.is_empty() {
                {
                    rt::object!(realm_scope = RealmScope::construct((*this).isolate, &raw const (*this).context));
                    let mut success: bool = {
                        let _scope = rt::scoped(HandleScope::new((*this).isolate));
                        let mut context =
                            PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate);
                        rt::object!(context_scope = ContextScope::construct(context));
                        let global = Context::global(Local::<Context>::arrow(&raw const context));
                        let this_value = Local::<Value>::from_local_external(External::make(
                            (*this).isolate,
                            this as *mut rt::c_void,
                            WORKER_TAG,
                        ));
                        let postmessage_fun_template = FunctionTemplate::make(
                            (*this).isolate,
                            Some(Self::post_message_out),
                            Local::<Data>::from_local_value(this_value),
                            Local::<Signature>::new(),
                            0,
                            ConstructorBehavior::Allow,
                            SideEffectType::HasSideEffect,
                            std::ptr::null::<CFunction>(),
                            0,
                            0,
                            0,
                        );
                        let mut postmessage_fun = Local::<Function>::new();
                        if MaybeLocal::<Function>::to_local(
                            &FunctionTemplate::get_function(
                                Local::<FunctionTemplate>::arrow(&raw const postmessage_fun_template),
                                context,
                            ),
                            &raw mut postmessage_fun,
                        ) {
                            Maybe::<bool>::from_just_mut(&mut Object::set(
                                Local::<Object>::arrow(&raw const global),
                                context,
                                Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<12, 12>(
                                    (*this).isolate,
                                    rt::literal(b"postMessage\0"),
                                    NewStringType::Internalized,
                                )),
                                Local::<Value>::from_local_function(postmessage_fun),
                            ));
                        }
                        let close_fun_template = FunctionTemplate::make(
                            (*this).isolate,
                            Some(Self::close),
                            Local::<Data>::from_local_value(this_value),
                            Local::<Signature>::new(),
                            0,
                            ConstructorBehavior::Allow,
                            SideEffectType::HasSideEffect,
                            std::ptr::null::<CFunction>(),
                            0,
                            0,
                            0,
                        );
                        let mut close_fun = Local::<Function>::new();
                        if MaybeLocal::<Function>::to_local(
                            &FunctionTemplate::get_function(
                                Local::<FunctionTemplate>::arrow(&raw const close_fun_template),
                                context,
                            ),
                            &raw mut close_fun,
                        ) {
                            Maybe::<bool>::from_just_mut(&mut Object::set(
                                Local::<Object>::arrow(&raw const global),
                                context,
                                Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<6, 6>(
                                    (*this).isolate,
                                    rt::literal(b"close\0"),
                                    NewStringType::Internalized,
                                )),
                                Local::<Value>::from_local_function(close_fun),
                            ));
                        }
                        let import_scripts_fun_template = FunctionTemplate::make(
                            (*this).isolate,
                            Some(Self::import_scripts),
                            Local::<Data>::from_local_value(this_value),
                            Local::<Signature>::new(),
                            0,
                            ConstructorBehavior::Allow,
                            SideEffectType::HasSideEffect,
                            std::ptr::null::<CFunction>(),
                            0,
                            0,
                            0,
                        );
                        let mut import_scripts_fun = Local::<Function>::new();
                        if MaybeLocal::<Function>::to_local(
                            &FunctionTemplate::get_function(
                                Local::<FunctionTemplate>::arrow(&raw const import_scripts_fun_template),
                                context,
                            ),
                            &raw mut import_scripts_fun,
                        ) {
                            Maybe::<bool>::from_just_mut(&mut Object::set(
                                Local::<Object>::arrow(&raw const global),
                                context,
                                Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<14, 14>(
                                    (*this).isolate,
                                    rt::literal(b"importScripts\0"),
                                    NewStringType::Internalized,
                                )),
                                Local::<Value>::from_local_function(import_scripts_fun),
                            ));
                        }
                        // First run the script
                        let file_name = String::new_from_utf8_literal_with_type::<8, 8>(
                            (*this).isolate,
                            rt::literal(b"unnamed\0"),
                            NewStringType::Normal,
                        );
                        let source = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                            (*this).isolate,
                            (*this).script,
                            NewStringType::Normal,
                            -1,
                        ));
                        Shell::execute_source(
                            (*this).isolate,
                            &ShellSource::from_string(source),
                            file_name,
                            ReportExceptions::ReportExceptions,
                            std::ptr::null_mut::<Global<Value>>(),
                        )
                    };
                    if !Shell::finish_executing((*this).isolate, &raw const (*this).context) {
                        success = false;
                    }
                    if success {
                        let handler_present: bool = {
                            let _scope = rt::scoped(HandleScope::new((*this).isolate));
                            let mut context =
                                PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate);
                            rt::object!(context_scope = ContextScope::construct(context));
                            let global = Context::global(Local::<Context>::arrow(&raw const context));
                            // Check that there's a message handler
                            let maybe_onmessage = Object::get(
                                Local::<Object>::arrow(&raw const global),
                                context,
                                Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<10, 10>(
                                    (*this).isolate,
                                    rt::literal(b"onmessage\0"),
                                    NewStringType::Internalized,
                                )),
                            );
                            let mut onmessage = Local::<Value>::new();
                            MaybeLocal::<Value>::to_local(&raw const maybe_onmessage, &raw mut onmessage)
                                && Value::is_function(Local::<Value>::arrow(&raw const onmessage))
                        };
                        if handler_present {
                            // Now wait for messages.
                            Self::process_messages(this);
                        }
                    }
                }
                Shell::collect_garbage((*this).isolate);
            }
            Self::enter_terminated_state(this);
            Shell::reset_on_profile_end_listener((*this).isolate);
            PersistentBase::<Context>::reset(&raw mut (*this).context.base);
            notify_isolate_shutdown(*G_DEFAULT_PLATFORM.p(), (*this).isolate);
        }
        Isolate::dispose((*this).isolate);
        (*this).isolate = std::ptr::null_mut::<Isolate>();
        // Post nullptr to wake the thread waiting on get_message() if there is one.
        SerializationDataQueue::enqueue(
            &raw mut (*this).out_queue,
            UniquePtrSerializationData::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
        Semaphore::signal(&raw mut (*this).out_semaphore.base);
        // Also post an cleanup task to the parent isolate, so that it sees that this
        // worker is terminated and can clean it up in a thread-safe way.
        {
            rt::temp!(t, shared_ptr<Self>);
            rt::temp!(t_2, UniquePtrCleanUpWorkerTask);
            TaskRunner::post_task(
                (*this).parent_task_runner.arrow(),
                UniquePtrTask::from_unique_ptr::<UniquePtrCleanUpWorkerTask, CleanUpWorkerTask>({
                    let p = &raw mut (*this).parent_isolate;
                    *t.p() =
                        enable_shared_from_this::<Self>::shared_from_this(this as *mut enable_shared_from_this<Self>);
                    let a = t.live();
                    *t_2.p() = make_unique_with_args_ref::<
                        *mut Isolate,
                        *mut shared_ptr<Self>,
                        CleanUpWorkerTask,
                        shared_ptr<Self>,
                    >(*p, a);
                    t_2.live()
                }),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_3_VALUE.p() }),
            );
        }
    }

    pub unsafe fn post_message_out(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo::<Value>::length(info) < 1 {
            throw_error::<17, 17>(isolate, rt::literal(b"Invalid argument\0"));
            return;
        }
        let message = FunctionCallbackInfo::<Value>::index(info, 0);
        let transfer: Local<Value> = if FunctionCallbackInfo::<Value>::length(info) >= 2 {
            FunctionCallbackInfo::<Value>::index(info, 1)
        } else {
            undefined(isolate).as_value()
        };
        rt::scoped!(UniquePtrSerializationData, data = Shell::serialize_value(isolate, message, transfer));
        if data.to_bool() {
            let this_value = FunctionCallbackInfo::<Value>::data_v2(info).as_external();
            let worker = External::value(Local::<External>::arrow(&raw const this_value), WORKER_TAG) as *mut Self;
            SerializationDataQueue::enqueue(
                &raw mut (*worker).out_queue,
                UniquePtrSerializationData::new_move(&raw mut data),
            );
            Semaphore::signal(&raw mut (*worker).out_semaphore.base);
            {
                rt::temp!(t, shared_ptr<Self>);
                rt::temp!(t_2, UniquePtrCheckMessageFromWorkerTask);
                TaskRunner::post_task(
                    (*worker).parent_task_runner.arrow(),
                    UniquePtrTask::from_unique_ptr::<UniquePtrCheckMessageFromWorkerTask, CheckMessageFromWorkerTask>(
                        {
                            let p = &raw mut (*worker).parent_isolate;
                            *t.p() = enable_shared_from_this::<Self>::shared_from_this(
                                worker as *mut enable_shared_from_this<Self>,
                            );
                            let a = t.live();
                            *t_2.p() = make_unique_with_args_ref::<
                                *mut Isolate,
                                *mut shared_ptr<Self>,
                                CheckMessageFromWorkerTask,
                                shared_ptr<Self>,
                            >(*p, a);
                            t_2.live()
                        },
                    ),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_4_VALUE.p() }),
                );
            }
        }
    }

    pub unsafe fn import_scripts(info: *const FunctionCallbackInfo<Value>) { Shell::execute_file(info); }

    pub unsafe fn close(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let this_value = FunctionCallbackInfo::<Value>::data_v2(info).as_external();
        let worker = External::value(Local::<External>::arrow(&raw const this_value), WORKER_TAG) as *mut Self;
        Self::terminate(worker);
    }
}

/// Match `arg` against `flag`, normalizing '_' to '-' and accepting both '-'
/// and '--' for long flags (as well as "--nofoo" for "--no-foo"), matching
/// FlagList::set_flags_from_command_line. Returns a pointer to the remainder of
/// `arg` after the matched flag name, or nullptr on mismatch.
pub unsafe fn match_flag_prefix(mut arg: *mut i8, mut flag: *const i8) -> *mut i8 {
    if arg.is_null() || *arg.add(0) as u8 != b'-' {
        return std::ptr::null_mut::<i8>();
    }
    flag = flag.add(1);
    arg = arg.add(1);
    let normalize_char = MatchFlagPrefixClosure { _empty: 0 };
    if *flag as u8 == b'-' {
        flag = flag.add(1);
        // The "--" end-of-options separator requires a second '-'.
        if *flag == 0 {
            return if *arg as u8 == b'-' { arg.add(1) } else { std::ptr::null_mut::<i8>() };
        }
        // Long flags ("--foo") accept both "-" and "--" prefixes in `arg`.
        if *arg as u8 == b'-' {
            arg = arg.add(1);
        }
        // Negated flags ("--no-foo") also accept "--nofoo" and "--no_foo".
        if *flag.add(0) as u8 == b'n'
            && *flag.add(1) as u8 == b'o'
            && *flag.add(2) as u8 == b'-'
            && *arg.add(0) as u8 == b'n'
            && *arg.add(1) as u8 == b'o'
        {
            flag = flag.add(3);
            arg = arg.add(2);
            if MatchFlagPrefixClosure::call(&raw const normalize_char, *arg) as u8 == b'-' {
                arg = arg.add(1);
            }
        }
    }
    // Match the remaining characters, normalizing '_' in `arg` to '-'.
    while *flag != 0 {
        if MatchFlagPrefixClosure::call(&raw const normalize_char, *arg) != *flag {
            return std::ptr::null_mut::<i8>();
        }
        flag = flag.add(1);
        arg = arg.add(1);
    }
    arg
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchFlagPrefixClosure {
    pub _empty: u8,
}

impl MatchFlagPrefixClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, ch: i8) -> i8 { if ch as u8 == b'_' { b'-' as i8 } else { ch } }
}

#[cfg(feature = "shell")]
pub unsafe fn flag_matches(flag: *const i8, arg: *mut *mut i8, keep_flag: StrongAlias<KeepFlagTag, bool>) -> bool {
    let rest = match_flag_prefix(*arg, flag) as *const i8;
    if !rest.is_null() && *rest == 0 {
        if !*StrongAlias::<KeepFlagTag, bool>::to_bool(&raw const keep_flag) {
            *arg = std::ptr::null_mut::<i8>();
        }
        return true;
    }
    false
}

pub unsafe fn flag_with_arg_matches(
    flag: *const i8,
    flag_value: *mut *mut i8,
    argc: i32,
    argv: *mut *mut i8,
    i: *mut i32,
    keep_flag: StrongAlias<KeepFlagTag, bool>,
) -> bool {
    let rest = match_flag_prefix(*argv.offset(*i as isize), flag);
    if !rest.is_null() {
        // Match against --flag=value
        if *rest as u8 == b'=' {
            *flag_value = rest.add(1);
            if !*StrongAlias::<KeepFlagTag, bool>::to_bool(&raw const keep_flag) {
                *argv.offset(*i as isize) = std::ptr::null_mut::<i8>();
            }
            return true;
        }
        // Match against --flag value
        if *rest == 0 {
            check_lt!(*i, argc.wrapping_sub(1), c"*i < argc - 1");
            if !*StrongAlias::<KeepFlagTag, bool>::to_bool(&raw const keep_flag) {
                *argv.offset(*i as isize) = std::ptr::null_mut::<i8>();
            }
            *i = (*i).wrapping_add(1);
            *flag_value = *argv.offset(*i as isize);
            if !*StrongAlias::<KeepFlagTag, bool>::to_bool(&raw const keep_flag) {
                *argv.offset(*i as isize) = std::ptr::null_mut::<i8>();
            }
            return true;
        }
    }
    *flag_value = std::ptr::null_mut::<i8>();
    false
}

pub unsafe fn report_flag_warning(format: *const i8, va_: rt::Varargs) {
    OS::print_error(c"Warning: ".as_ptr(), rt::va!());
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    OS::v_print_error(format, &raw mut args as *mut __va_list_tag);
    OS::print_error(c"\n".as_ptr(), rt::va!());
}

impl Shell {
    #[cfg(feature = "shell")]
    pub unsafe fn set_options(mut argc: i32, argv: *mut *mut i8) -> bool {
        FlagValue::<*const i8>::overwrite(&raw mut (*V8_FLAGS.p()).flag_processing_mode, c"abort-on-error".as_ptr());
        ShellOptionsDisallowReassignment::<*const i8, false>::assign(
            &raw mut (*SHELL_OPTIONS.p()).d8_path,
            *argv.add(0),
        );
        let mut disallow_unsafe_flags = false;
        let mut disallow_developer_only_features = false;
        let mut flag_processing_mode_explicitly_set = false;
        let mut i: i32 = 0;
        'outer: while i < argc {
            'next: {
                let mut flag_value: *mut i8 = std::ptr::null_mut::<i8>();
                if flag_matches(
                    c"--".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    i = i.wrapping_add(1);
                    while i < argc {
                        VectorStrAllocator::push_back(
                            &raw mut (*SHELL_OPTIONS.p()).arguments,
                            *argv.offset(i as isize),
                        );
                        *argv.offset(i as isize) = std::ptr::null_mut::<i8>();
                        i = i.wrapping_add(1);
                    }
                    break 'outer;
                } else if flag_matches(
                    c"--no-arguments".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).include_arguments,
                        false,
                    );
                } else if flag_matches(
                    c"--simulate-errors".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).simulate_errors,
                        true,
                    );
                } else if flag_with_arg_matches(
                    c"--flag-processing-mode".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    StrongAlias::<KeepFlagTag, bool>::from_move(true),
                ) {
                    if !flag_processing_mode_explicitly_set {
                        flag_processing_mode_explicitly_set = true;
                        if strcmp(flag_value, c"exit-on-error".as_ptr()) == 0 {
                            *CHECK_D8_FLAG_CONTRADICTIONS.p() = true;
                            *EXIT_ON_FLAG_CONTRADICTIONS.p() = true;
                        } else if strcmp(flag_value, c"ignore-contradictions".as_ptr()) == 0 {
                            *CHECK_D8_FLAG_CONTRADICTIONS.p() = false;
                            *EXIT_ON_FLAG_CONTRADICTIONS.p() = false;
                        } else if strcmp(flag_value, c"abort-on-error".as_ptr()) == 0 {
                            *CHECK_D8_FLAG_CONTRADICTIONS.p() = true;
                            *EXIT_ON_FLAG_CONTRADICTIONS.p() = false;
                        }
                    }
                    // LINT.IfChange(FuzzingImplications)
                } else if flag_matches(
                    c"--fuzzing".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(true),
                ) || flag_matches(
                    c"--sandbox-fuzzing".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(true),
                ) || flag_matches(
                    c"--sandbox-trap-fuzzing".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(true),
                ) || flag_matches(
                    c"--allow-natives-for-differential-fuzzing".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(true),
                ) {
                    // Match --fuzzing and all V8 flags that imply --fuzzing. V8 flag
                    // implications are only processed later in V8::Initialize(), so we need
                    // to manually mirror those implications (including --fuzzing implying
                    // --disallow-unsafe-flags) here for d8 option processing.
                    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).fuzzing, true);
                    disallow_unsafe_flags = true;
                    if !flag_processing_mode_explicitly_set {
                        *CHECK_D8_FLAG_CONTRADICTIONS.p() = false;
                    }
                    // LINT.ThenChange(/src/flags/flag-definitions.h:FuzzingImplications)
                } else if flag_matches(
                    c"--run-as-security-poc".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(true),
                ) || flag_matches(
                    c"--run-as-sandbox-security-poc".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(true),
                ) {
                    // Setting the security poc flag automatically also sets the flag
                    // processing mode. We cannot use a regular implication on V8 flags here
                    // as we want to prevent --fuzzing or other --flag-processing-mode to
                    // override any behavior here.
                    flag_processing_mode_explicitly_set = true;
                    *CHECK_D8_FLAG_CONTRADICTIONS.p() = true;
                    *EXIT_ON_FLAG_CONTRADICTIONS.p() = true;
                    // Flag implications are only processed much later, so we need to manually
                    // establish this link here.
                    disallow_unsafe_flags = true;
                    disallow_developer_only_features = true;
                    FlagValue::<*const i8>::set(
                        &raw mut (*V8_FLAGS.p()).flag_processing_mode,
                        c"exit-on-error".as_ptr(),
                    );
                    // We require `--run-as-security-poc`or `--run-as-sandbox-security-poc` as
                    // first parameter to set the flag processing modes properly. The
                    // configuration then consistently bails out with exit(-1) for flag
                    // contradictions.
                    if i != 1 {
                        report_flag_error(c"Flag '%s' must be the first parameter.".as_ptr(), *argv.offset(i as isize));
                    }
                } else if flag_matches(
                    c"--disallow-unsafe-flags".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(true),
                ) {
                    disallow_unsafe_flags = true;
                } else if flag_matches(
                    c"--disallow-developer-only-features".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(true),
                ) {
                    disallow_developer_only_features = true;
                } else if flag_matches(
                    c"--version".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    rt::printf(c"V8 version %s\n".as_ptr(), rt::va!(v8_initialization::V8::get_version()));
                    OS::exit_process(0);
                } else if flag_matches(
                    c"--shell".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).interactive_shell,
                        true,
                    );
                } else if flag_matches(
                    c"--test".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    (*SHELL_OPTIONS.p()).test_shell = true;
                } else if flag_matches(
                    c"--no-test".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    (*SHELL_OPTIONS.p()).test_shell = false;
                } else if flag_matches(
                    c"--send-idle-notification".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).send_idle_notification,
                        true,
                    );
                } else if flag_matches(
                    c"--invoke-weak-callbacks".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).invoke_weak_callbacks,
                        true,
                    );
                    // TODO(v8:3351): Invoking weak callbacks does not always collect all
                    // available garbage.
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).send_idle_notification,
                        true,
                    );
                } else if flag_matches(
                    c"--omit-quit".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).omit_quit,
                        true,
                    );
                } else if flag_matches(
                    c"--no-wait-for-background-tasks".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    // TODO(herhut) Remove this flag once wasm compilation is fully
                    // isolate-independent.
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).wait_for_background_tasks,
                        false,
                    );
                } else if flag_matches(
                    c"-f".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(true),
                ) {
                    // Ignore any -f flags for compatibility with other stand-alone
                    // JavaScript engines.
                    break 'next;
                } else if flag_with_arg_matches(
                    c"-C".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    StrongAlias::<KeepFlagTag, bool>::from_move(true),
                ) {
                    if ShellOptionsDisallowReassignmentString::was_specified(&raw const (*SHELL_OPTIONS.p()).cwd) {
                        fatal!(c"Only one -C option is allowed.");
                    }
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(t.p(), flag_value, rt::zeroed!(allocator<i8>));
                        ShellOptionsDisallowReassignmentString::assign_string(
                            &raw mut (*SHELL_OPTIONS.p()).cwd,
                            t.live(),
                        );
                    }
                    if flag_value == *argv.offset(i as isize) {
                        // Clear the separate path arg to simplify late -C checks.
                        *argv.offset(i as isize) = std::ptr::null_mut::<i8>();
                    }
                } else if flag_matches(
                    c"--ignore-unhandled-promises".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).ignore_unhandled_promises,
                        true,
                    );
                } else if flag_matches(
                    c"--throws".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).expected_to_throw,
                        true,
                    );
                } else if flag_matches(
                    c"--no-fail".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).no_fail,
                        true,
                    );
                } else if flag_matches(
                    c"--dump-counters".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).dump_counters,
                        true,
                    );
                } else if flag_matches(
                    c"--dump-counters-nvp".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).dump_counters_nvp,
                        true,
                    );
                } else if flag_matches(
                    c"--dump-system-memory-stats".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).dump_system_memory_stats,
                        true,
                    );
                } else if flag_with_arg_matches(
                    c"--icu-data-file".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<*const i8, false>::assign(
                        &raw mut (*SHELL_OPTIONS.p()).icu_data_file,
                        flag_value,
                    );
                } else if flag_with_arg_matches(
                    c"--icu-locale".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<*const i8, false>::assign(
                        &raw mut (*SHELL_OPTIONS.p()).icu_locale,
                        flag_value,
                    );
                } else if flag_with_arg_matches(
                    c"--snapshot-blob".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<*const i8, false>::assign(
                        &raw mut (*SHELL_OPTIONS.p()).snapshot_blob,
                        flag_value,
                    );
                } else if flag_matches(
                    c"--cache".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) || flag_with_arg_matches(
                    c"--cache".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    if flag_value.is_null() || strcmp(flag_value, c"code".as_ptr()) == 0 {
                        ShellOptionsDisallowReassignment::<ScriptCompilerCompileOptions, true>::assign_compile_options(
                            &raw mut (*SHELL_OPTIONS.p()).compile_options,
                            ScriptCompiler::NO_COMPILE_OPTIONS,
                        );
                        ShellOptionsDisallowReassignment::<CodeCacheOptions, true>::assign_code_cache_options(
                            &raw mut (*SHELL_OPTIONS.p()).code_cache_options,
                            CodeCacheOptions::ProduceCache,
                        );
                    } else if strcmp(flag_value, c"none".as_ptr()) == 0 {
                        ShellOptionsDisallowReassignment::<ScriptCompilerCompileOptions, true>::assign_compile_options(
                            &raw mut (*SHELL_OPTIONS.p()).compile_options,
                            ScriptCompiler::NO_COMPILE_OPTIONS,
                        );
                        ShellOptionsDisallowReassignment::<CodeCacheOptions, true>::assign_code_cache_options(
                            &raw mut (*SHELL_OPTIONS.p()).code_cache_options,
                            CodeCacheOptions::NoProduceCache,
                        );
                    } else if strcmp(flag_value, c"after-execute".as_ptr()) == 0 {
                        ShellOptionsDisallowReassignment::<ScriptCompilerCompileOptions, true>::assign_compile_options(
                            &raw mut (*SHELL_OPTIONS.p()).compile_options,
                            ScriptCompiler::NO_COMPILE_OPTIONS,
                        );
                        ShellOptionsDisallowReassignment::<CodeCacheOptions, true>::assign_code_cache_options(
                            &raw mut (*SHELL_OPTIONS.p()).code_cache_options,
                            CodeCacheOptions::ProduceCacheAfterExecute,
                        );
                    } else if strcmp(flag_value, c"full-code-cache".as_ptr()) == 0 {
                        ShellOptionsDisallowReassignment::<ScriptCompilerCompileOptions, true>::assign_compile_options(
                            &raw mut (*SHELL_OPTIONS.p()).compile_options,
                            ScriptCompiler::EAGER_COMPILE,
                        );
                        ShellOptionsDisallowReassignment::<CodeCacheOptions, true>::assign_code_cache_options(
                            &raw mut (*SHELL_OPTIONS.p()).code_cache_options,
                            CodeCacheOptions::ProduceCache,
                        );
                    } else {
                        rt::fprintf(*stderr.p(), c"Unknown option to --cache.\n".as_ptr(), rt::va!());
                        return false;
                    }
                } else if flag_matches(
                    c"--streaming-compile".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).streaming_compile,
                        true,
                    );
                } else if flag_matches(
                    c"--no-streaming-compile".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).streaming_compile,
                        false,
                    );
                } else if flag_matches(
                    c"--enable-tracing".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).trace_enabled,
                        true,
                    );
                } else if flag_with_arg_matches(
                    c"--trace-path".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<*const i8, false>::assign(
                        &raw mut (*SHELL_OPTIONS.p()).trace_path,
                        flag_value,
                    );
                } else if flag_with_arg_matches(
                    c"--trace-config".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<*const i8, false>::assign(
                        &raw mut (*SHELL_OPTIONS.p()).trace_config,
                        flag_value,
                    );
                } else if flag_matches(
                    c"--enable-inspector".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    rt::fprintf(*stderr.p(), c"Warning: --enable-inspector is deprecated (see http://crbug.com/573042262).\nPlease use inspector tests (test/inspector/) instead.\n".as_ptr(), rt::va!());
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).enable_inspector,
                        true,
                    );
                } else if flag_with_arg_matches(
                    c"--lcov".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<*const i8, false>::assign(
                        &raw mut (*SHELL_OPTIONS.p()).lcov_file,
                        flag_value,
                    );
                } else if flag_matches(
                    c"--scope-linux-perf-to-mark-measure".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).scope_linux_perf_to_mark_measure,
                        true,
                    );
                } else if flag_with_arg_matches(
                    c"--perf-ctl-fd".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<i32, false>::assign(
                        &raw mut (*SHELL_OPTIONS.p()).perf_ctl_fd,
                        atoi(flag_value),
                    );
                } else if flag_with_arg_matches(
                    c"--perf-ack-fd".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<i32, false>::assign(
                        &raw mut (*SHELL_OPTIONS.p()).perf_ack_fd,
                        atoi(flag_value),
                    );
                } else if flag_matches(
                    c"--disable-in-process-stack-traces".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).disable_in_process_stack_traces,
                        true,
                    );
                } else if flag_with_arg_matches(
                    c"--read-from-tcp-port".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<i32, false>::assign(
                        &raw mut (*SHELL_OPTIONS.p()).read_from_tcp_port,
                        atoi(flag_value),
                    );
                } else if flag_matches(
                    c"--enable-os-system".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).enable_os_system,
                        true,
                    );
                } else if flag_matches(
                    c"--no-apply-priority".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).apply_priority,
                        false,
                    );
                } else if flag_with_arg_matches(
                    c"--thread-pool-size".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    let requested_size = atoi(flag_value);
                    let clamped_size: i32 = rt::clamp(requested_size, 0i32, 16i32);
                    if clamped_size != requested_size {
                        report_flag_warning(
                            c"clamping --thread-pool-size from %d to %d".as_ptr(),
                            rt::va!(requested_size, clamped_size),
                        );
                    }
                    ShellOptionsDisallowReassignment::<i32, false>::assign(
                        &raw mut (*SHELL_OPTIONS.p()).thread_pool_size,
                        clamped_size,
                    );
                } else if flag_matches(
                    c"--no-can-block".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).can_block,
                        false,
                    );
                } else if flag_matches(
                    c"--stress-delay-tasks".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    // Delay execution of tasks by 0-100ms randomly (based on --random-seed).
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).stress_delay_tasks,
                        true,
                    );
                } else if flag_matches(
                    c"--cpu-profiler".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).cpu_profiler,
                        true,
                    );
                } else if flag_matches(
                    c"--cpu-profiler-print".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).cpu_profiler,
                        true,
                    );
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).cpu_profiler_print,
                        true,
                    );
                } else if flag_matches(
                    c"--stress-deserialize".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).stress_deserialize,
                        true,
                    );
                } else if flag_matches(
                    c"--compile-only".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).compile_only,
                        true,
                    );
                } else if flag_with_arg_matches(
                    c"--repeat-compile".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<i32, false>::assign(
                        &raw mut (*SHELL_OPTIONS.p()).repeat_compile,
                        atoi(flag_value),
                    );
                } else if flag_with_arg_matches(
                    c"--max-serializer-memory".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    // Value is expressed in MB.
                    ShellOptionsDisallowReassignment::<usize, false>::assign(
                        &raw mut (*SHELL_OPTIONS.p()).max_serializer_memory,
                        atoi(flag_value).wrapping_mul(MB) as usize,
                    );
                } else if flag_matches(
                    c"--bundle".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).bundle,
                        true,
                    );
                } else if flag_matches(
                    c"--bundle-reprl".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).bundle_reprl,
                        true,
                    );
                } else if flag_matches(
                    c"--no-fuzzy-module-file-extensions".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).fuzzy_module_file_extensions,
                        false,
                    );
                } else if flag_matches(
                    c"--wasm-trap-handler".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).wasm_trap_handler,
                        true,
                    );
                } else if flag_matches(
                    c"--no-wasm-trap-handler".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).wasm_trap_handler,
                        false,
                    );
                } else if flag_matches(
                    c"--expose-fast-api".as_ptr(),
                    argv.offset(i as isize),
                    StrongAlias::<KeepFlagTag, bool>::from_move(false),
                ) {
                    ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                        &raw mut (*SHELL_OPTIONS.p()).expose_fast_api,
                        true,
                    );
                }
            }
            i = i.wrapping_add(1);
        }
        let usage: *const i8 = c"Synopsis:\n  shell [options] [--shell] [<file>...]\n  d8 [options] [-e <string>] [--shell] [--module|] <file>...]\n\n  -e        execute a string in V8\n  --shell   run an interactive JavaScript shell\n  --module  execute a file as a JavaScript module\n  --version print V8 version and exit\n  -C        set the current working directory before executing subsequent files\n".as_ptr();
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).is_standalone_d8_shell, true);
        FlagList::set_flags_from_command_line(&raw mut argc, argv, true, HelpOptions::new(ExitBehavior::Exit, usage));
        FlagList::resolve_contradictions_when_fuzzing();
        let handle_unsafe_d8_flag = ShellSetOptionsClosure { disallow_unsafe_flags: &raw mut disallow_unsafe_flags };
        // The flags below represent known unsafe configurations. They are blocked by
        // --disallow-unsafe-flags or marked as test_only_unsafe to mitigate spurious
        // reports due to invalid flag combinations/values. To prevent AI agents
        // and/or fuzzers from using a new unsafe flag, add it to the list below.
        ShellSetOptionsClosure::call_bool(
            &raw const handle_unsafe_d8_flag,
            &raw mut (*SHELL_OPTIONS.p()).trace_enabled,
        );
        ShellSetOptionsClosure::call::<*const i8>(
            &raw const handle_unsafe_d8_flag,
            &raw mut (*SHELL_OPTIONS.p()).trace_config,
        );
        ShellSetOptionsClosure::call::<*const i8>(
            &raw const handle_unsafe_d8_flag,
            &raw mut (*SHELL_OPTIONS.p()).trace_path,
        );
        // Inspector security bugs must be shown through the embedder (i.e. Chrome,
        // or content_shell).
        ShellSetOptionsClosure::call_bool(
            &raw const handle_unsafe_d8_flag,
            &raw mut (*SHELL_OPTIONS.p()).enable_inspector,
        );
        ShellSetOptionsClosure::call::<*const i8>(
            &raw const handle_unsafe_d8_flag,
            &raw mut (*SHELL_OPTIONS.p()).lcov_file,
        );
        ShellSetOptionsClosure::call_bool(
            &raw const handle_unsafe_d8_flag,
            &raw mut (*SHELL_OPTIONS.p()).enable_os_system,
        );
        ShellSetOptionsClosure::call::<*const i8>(
            &raw const handle_unsafe_d8_flag,
            &raw mut (*SHELL_OPTIONS.p()).snapshot_blob,
        );
        ShellSetOptionsClosure::call::<*const i8>(
            &raw const handle_unsafe_d8_flag,
            &raw mut (*SHELL_OPTIONS.p()).icu_data_file,
        );
        ShellSetOptionsClosure::call::<i32>(
            &raw const handle_unsafe_d8_flag,
            &raw mut (*SHELL_OPTIONS.p()).perf_ctl_fd,
        );
        ShellSetOptionsClosure::call::<i32>(
            &raw const handle_unsafe_d8_flag,
            &raw mut (*SHELL_OPTIONS.p()).perf_ack_fd,
        );
        ShellSetOptionsClosure::call_bool(
            &raw const handle_unsafe_d8_flag,
            &raw mut (*SHELL_OPTIONS.p()).scope_linux_perf_to_mark_measure,
        );
        let handle_developer_only_d8_flag =
            ShellSetOptionsClosure_2 { disallow_developer_only_features: &raw mut disallow_developer_only_features };
        // Handle d8-only developer-only flags.
        ShellSetOptionsClosure_2::call(
            &raw const handle_developer_only_d8_flag,
            &raw mut (*SHELL_OPTIONS.p()).dump_counters,
        );
        ShellSetOptionsClosure_2::call(
            &raw const handle_developer_only_d8_flag,
            &raw mut (*SHELL_OPTIONS.p()).dump_counters_nvp,
        );
        ShellSetOptionsClosure_2::call(
            &raw const handle_developer_only_d8_flag,
            &raw mut (*SHELL_OPTIONS.p()).dump_system_memory_stats,
        );
        ShellSetOptionsClosure_2::call(
            &raw const handle_developer_only_d8_flag,
            &raw mut (*SHELL_OPTIONS.p()).simulate_errors,
        );
        if (*SHELL_OPTIONS.p()).scope_linux_perf_to_mark_measure.to_bool() {
            if ShellOptionsDisallowReassignment::<i32, false>::to_i32(&raw const (*SHELL_OPTIONS.p()).perf_ctl_fd) == -1
                || ShellOptionsDisallowReassignment::<i32, false>::to_i32(&raw const (*SHELL_OPTIONS.p()).perf_ack_fd)
                    == -1
            {
                rt::fprintf(
                    *stderr.p(),
                    c"Flag --scope-linux-perf-to-mark-measure requires both --perf-ctl-fd and --perf-ack-fd\n".as_ptr(),
                    rt::va!(),
                );
                return false;
            }
            if !send_perf_control_command(c"disable".as_ptr()) {
                rt::fprintf(*stderr.p(), c"Failed to initially disable perf control\n".as_ptr(), rt::va!());
                return false;
            }
        }
        if (*SHELL_OPTIONS.p()).compile_only.to_bool()
            && matches!(
                ShellOptionsDisallowReassignment::<CodeCacheOptions, true>::to_code_cache_options(
                    &raw const (*SHELL_OPTIONS.p()).code_cache_options
                ),
                CodeCacheOptions::ProduceCacheAfterExecute
            )
        {
            rt::fprintf(*stderr.p(), c"Flag --compile-only is incompatible with --cache=after-execute:\n  --compile-only: Only parse and compile; do not execute.\n  --cache=after-execute: Execute first, then serialize and cache the post-execution state.\n".as_ptr(), rt::va!());
            return false;
        }
        if (*V8_FLAGS.p()).stress_snapshot.to_bool()
            && (*SHELL_OPTIONS.p()).expose_fast_api.to_bool()
            && *CHECK_D8_FLAG_CONTRADICTIONS.p()
        {
            fatal!(c"Flag --expose-fast-api is incompatible with --stress-snapshot.");
        }
        if (*SHELL_OPTIONS.p()).trace_enabled.to_bool() && (*V8_FLAGS.p()).predictable.to_bool() {
            if *CHECK_D8_FLAG_CONTRADICTIONS.p() {
                fatal!(c"Flag --enable-tracing is incompatible with --predictable.");
            } else {
                report_flag_warning(c"disabling flag --enable-tracing due to conflicting flags".as_ptr(), rt::va!());
                ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                    &raw mut (*SHELL_OPTIONS.p()).trace_enabled,
                    false,
                );
            }
        }
        // Set up isolated source groups.
        (*SHELL_OPTIONS.p()).num_isolates = 1;
        let mut i: i32 = 1;
        while i < argc {
            if !(*argv.offset(i as isize)).is_null() && strcmp(*argv.offset(i as isize), c"--isolate".as_ptr()) == 0 {
                let p = &raw mut (*SHELL_OPTIONS.p()).num_isolates;
                *p = (*p).wrapping_add(1);
            }
            i += 1;
        }
        if (*SHELL_OPTIONS.p()).bundle_reprl.to_bool() && (*SHELL_OPTIONS.p()).num_isolates > 1 {
            rt::printf(c"Error: --bundle-reprl does not support --isolate\n".as_ptr(), rt::va!());
            return false;
        }
        let n = (*SHELL_OPTIONS.p()).num_isolates as usize;
        let p = rt::start_array::<SourceGroup, _>(
            rt::operator_new(rt::array_size::<SourceGroup>(n, rt::array_cookie::<SourceGroup>())),
            n,
        );
        rt::construct_array(p, n, |e_5| SourceGroup::construct(e_5));
        ShellOptionsDisallowReassignment::<*mut SourceGroup, false>::assign(
            &raw mut (*SHELL_OPTIONS.p()).isolate_sources,
            p,
        );
        *G_NUM_ISOLATES_FOR_TESTING.p() = (*SHELL_OPTIONS.p()).num_isolates;
        let mut current = ShellOptionsDisallowReassignment::<*mut SourceGroup, false>::to_source_group_ptr(
            &raw const (*SHELL_OPTIONS.p()).isolate_sources,
        );
        SourceGroup::begin(current, argv, 1);
        let mut i: i32 = 1;
        while i < argc {
            let str_ = *argv.offset(i as isize) as *const i8;
            if strcmp(str_, c"-C".as_ptr()) == 0 || strncmp(str_, c"-C=".as_ptr(), 3) == 0 {
                (*SHELL_OPTIONS.p()).post_filtering_cwd_index = i;
            } else if strcmp(str_, c"--isolate".as_ptr()) == 0 {
                SourceGroup::end(current, i);
                current = current.add(1);
                SourceGroup::begin(current, argv, i + 1);
            } else if strcmp(str_, c"--module".as_ptr()) == 0 || strcmp(str_, c"--json".as_ptr()) == 0 {
                // Pass on to SourceGroup, which understands these options.
            } else if strncmp(str_, c"--".as_ptr(), 2) == 0 {
                if !(*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool() {
                    report_flag_warning(c"unknown flag %s.\nTry --help for options".as_ptr(), rt::va!(str_));
                }
            } else if strcmp(str_, c"-e".as_ptr()) == 0 && i + 1 < argc {
                Self::set_script_executed();
            } else if strncmp(str_, c"-".as_ptr(), 1) != 0 {
                // Not a flag, so it must be a script to execute.
                Self::set_script_executed();
            }
            i += 1;
        }
        SourceGroup::end(current, argc);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellSetOptionsClosure {
    pub disallow_unsafe_flags: *mut bool,
}

impl ShellSetOptionsClosure {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, flag: *mut ShellOptionsDisallowReassignment<T, false>) {
        if !ShellOptionsDisallowReassignment::<T, false>::was_specified(flag) {
            return;
        }
        if *(*this).disallow_unsafe_flags {
            if *CHECK_D8_FLAG_CONTRADICTIONS.p() {
                report_flag_error(
                    c"Command-line provided flag --%s is prohibited by --disallow-unsafe-flags".as_ptr(),
                    ShellOptionsDisallowReassignment::<T, false>::name(flag),
                );
            } else {
                report_flag_warning(
                    c"resetting d8 flag --%s due to --disallow-unsafe-flags".as_ptr(),
                    rt::va!(ShellOptionsDisallowReassignment::<T, false>::name(flag)),
                );
                ShellOptionsDisallowReassignment::<T, false>::reset(flag);
            }
        } else {
            FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).test_only_unsafe, true);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellSetOptionsClosure_2 {
    pub disallow_developer_only_features: *mut bool,
}

#[cfg(feature = "shell")]
pub unsafe fn wait_for_all_worker_and_isolate_threads(isolate: *mut Isolate) {
    let i_isolate = isolate as *mut isolate::Isolate;
    LocalHeap::execute_main_thread_while_parked::<WaitForAllWorkerAndIsolateThreadsClosure>(
        isolate::Isolate::main_thread_local_heap(i_isolate),
        WaitForAllWorkerAndIsolateThreadsClosure { _empty: 0 },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WaitForAllWorkerAndIsolateThreadsClosure {
    pub _empty: u8,
}

impl WaitForAllWorkerAndIsolateThreadsClosure {
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        let mut i: i32 = 1;
        while i < (*SHELL_OPTIONS.p()).num_isolates {
            if !(*SHELL_OPTIONS.p()).bundle.to_bool() {
                SourceGroup::wait_for_thread(
                    ShellOptionsDisallowReassignment::<*mut SourceGroup, false>::to_source_group_ptr(
                        &raw const (*SHELL_OPTIONS.p()).isolate_sources,
                    )
                    .offset(i as isize),
                    parked,
                );
            }
            i += 1;
        }
        Shell::wait_for_running_workers(parked);
    }
}

#[cfg(feature = "shell")]
impl Call for WaitForAllWorkerAndIsolateThreadsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        WaitForAllWorkerAndIsolateThreadsClosure::call(this, parked)
    }
}

#[cfg(feature = "shell")]
pub unsafe fn join_all_worker_and_isolate_threads(isolate: *mut Isolate) {
    let i_isolate = isolate as *mut isolate::Isolate;
    LocalHeap::execute_main_thread_while_parked::<JoinAllWorkerAndIsolateThreadsClosure>(
        isolate::Isolate::main_thread_local_heap(i_isolate),
        JoinAllWorkerAndIsolateThreadsClosure { _empty: 0 },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JoinAllWorkerAndIsolateThreadsClosure {
    pub _empty: u8,
}

impl JoinAllWorkerAndIsolateThreadsClosure {
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        let mut i: i32 = 1;
        while i < (*SHELL_OPTIONS.p()).num_isolates {
            if !(*SHELL_OPTIONS.p()).bundle.to_bool() {
                SourceGroup::join_thread(
                    ShellOptionsDisallowReassignment::<*mut SourceGroup, false>::to_source_group_ptr(
                        &raw const (*SHELL_OPTIONS.p()).isolate_sources,
                    )
                    .offset(i as isize),
                    parked,
                );
            }
            i += 1;
        }
        Shell::wait_for_running_workers(parked);
    }
}

#[cfg(feature = "shell")]
impl Call for JoinAllWorkerAndIsolateThreadsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        JoinAllWorkerAndIsolateThreadsClosure::call(this, parked)
    }
}

impl Shell {
    /// With `reprl_script`, runs that script instead of the source group of the
    /// main isolate (--bundle-reprl).
    #[cfg(feature = "shell")]
    pub unsafe fn run_main(isolate: *mut Isolate, last_run: bool, reprl_script: OptionalStringView) -> i32 {
        let i_isolate = isolate as *mut isolate::Isolate;
        let mut i: i32 = 1;
        while i < (*SHELL_OPTIONS.p()).num_isolates {
            if !(*SHELL_OPTIONS.p()).bundle.to_bool() {
                SourceGroup::start_execute_in_thread(
                    ShellOptionsDisallowReassignment::<*mut SourceGroup, false>::to_source_group_ptr(
                        &raw const (*SHELL_OPTIONS.p()).isolate_sources,
                    )
                    .offset(i as isize),
                );
            }
            i += 1;
        }
        // The Context object, created inside run_main_isolate, is used after the method
        // returns in some situations:
        let keep_context_alive =
            last_run && (Self::use_interactive_shell() || (*V8_FLAGS.p()).stress_snapshot.to_bool());
        let mut success = Self::run_main_isolate(isolate, keep_context_alive, reprl_script);
        Self::collect_garbage(isolate);
        // Park the main thread here to prevent deadlocks in shared GCs when
        // waiting in join_thread.
        if last_run {
            join_all_worker_and_isolate_threads(isolate);
        } else {
            wait_for_all_worker_and_isolate_threads(isolate);
        }
        // Workers created by the bundles have terminated, so no more bundle modules
        // are needed.
        {
            rt::object!(
                lock_guard = ParkedMutexGuard::construct(
                    isolate::Isolate::main_thread_local_isolate(i_isolate),
                    LazyInstanceImplMutex::pointer::<8>(BUNDLE_MODULE_FILES_MUTEX.p())
                )
            );
            UnorderedMapStringBasicStringString::clear(BUNDLE_MODULE_FILES.p());
        }
        *BUNDLE_ANON_MODULE_COUNTER.p() = 0;
        // Other threads have terminated, we can now run the artificial
        // serialize-deserialize pass (which destructively mutates heap state).
        if success && last_run && (*V8_FLAGS.p()).stress_snapshot.to_bool() {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let context = Local::<Context>::make_persistent_base(
                isolate,
                EVALUATION_CONTEXT.p() as *const PersistentBase<Context>,
            );
            let i_context = DirectHandle::<contexts::Context>::from_direct_handle_native_context(
                Utils::open_direct_handle_context(Local::<Context>::deref(&raw const context)),
            );
            // Stop concurrent compiles before mutating the heap.
            if isolate::Isolate::concurrent_recompilation_enabled(i_isolate) {
                OptimizingCompileDispatcher::start_tear_down(isolate::Isolate::optimizing_compile_dispatcher(
                    i_isolate,
                ));
                OptimizingCompileDispatcher::finish_tear_down(isolate::Isolate::optimizing_compile_dispatcher(
                    i_isolate,
                ));
            }
            if MaglevConcurrentDispatcher::is_enabled(isolate::Isolate::maglev_concurrent_dispatcher(i_isolate)) {
                MaglevConcurrentDispatcher::await_compile_jobs(isolate::Isolate::maglev_concurrent_dispatcher(
                    i_isolate,
                ));
            }
            // TODO(jgruber,v8:10500): Don't deoptimize once we support serialization
            // of optimized code.
            Deoptimizer::deoptimize_all(i_isolate);
            // Trigger GC to better align with production code. Also needed by
            // clear_reconstructable_data_for_serialization to not look into dead objects.
            Heap::collect_all_available_garbage(
                isolate::Isolate::heap(i_isolate),
                GarbageCollectionReason::SnapshotCreator,
            );
            Snapshot::clear_reconstructable_data_for_serialization(i_isolate, CLEAR_RECOMPILABLE_DATA);
            Snapshot::serialize_deserialize_and_verify_for_testing(i_isolate, i_context);
        }
        if AtomicBaseI32::load(&raw const (*UNHANDLED_PROMISE_REJECTIONS.p()).base.base, MEMORY_ORDER_SEQ_CST) > 0 {
            rt::printf(
                c"%i pending unhandled Promise rejection(s) detected.\n".as_ptr(),
                rt::va!(AtomicBaseI32::load(
                    &raw const (*UNHANDLED_PROMISE_REJECTIONS.p()).base.base,
                    MEMORY_ORDER_SEQ_CST
                )),
            );
            success = false;
            // run_main may be executed multiple times, e.g. in REPRL mode, so we have to
            // reset this counter.
            AtomicBaseI32::store(&raw mut (*UNHANDLED_PROMISE_REJECTIONS.p()).base.base, 0, MEMORY_ORDER_SEQ_CST);
        }
        // In order to finish successfully, success must be != expected_to_throw.
        if (*SHELL_OPTIONS.p()).no_fail.to_bool() {
            return 0;
        }
        // Fuzzers aren't expected to use --throws, but may pick it up from testcases.
        // In that case, just ignore the flag.
        if (*V8_FLAGS.p()).fuzzing.to_bool() && (*SHELL_OPTIONS.p()).expected_to_throw.to_bool() {
            return 0;
        }
        if success == (*SHELL_OPTIONS.p()).expected_to_throw.to_bool() { 1 } else { 0 }
    }
}

pub const CLEAR_RECOMPILABLE_DATA: bool = true;

impl Shell {
    /// Runs each script part of a bundle in the same way as the REPRL loop of a
    /// fuzzer runs one testcase: reset the isolate state, then run the part in a new
    /// context. Thus a crash that occurs only after the earlier testcases of a REPRL
    /// session can be reproduced from one file. Returns the result of the last part.
    #[cfg(feature = "shell")]
    pub unsafe fn run_bundle_reprl(isolate: *mut Isolate) -> i32 {
        rt::scoped!(VectorStringAllocator, scripts = VectorStringAllocator::new());
        let read_ok = SourceGroup::read_bundle_reprl_scripts(
            ShellOptionsDisallowReassignment::<*mut SourceGroup, false>::to_source_group_ptr(
                &raw const (*SHELL_OPTIONS.p()).isolate_sources,
            )
            .add(0),
            &raw mut scripts,
        );
        // Do not start the interactive shell, also when the bundle cannot be read.
        Self::set_script_executed();
        if !read_ok {
            return 1;
        }
        let mut result: i32 = 0;
        for script in rt::each(
            VectorStringAllocator::begin(&raw mut scripts).__i,
            VectorStringAllocator::end(&raw mut scripts).__i,
        ) {
            Self::reset_isolate_state_for_reprl(isolate);
            result = Self::run_main(isolate, /* last_run= */ true, OptionalStringView::from_v_string(script));
        }
        result
    }

    /// Runs one script part of a --bundle-reprl bundle in the same way as the REPRL
    /// branch of SourceGroup::execute runs one testcase.
    #[cfg(feature = "shell")]
    pub unsafe fn execute_reprl_script(isolate: *mut Isolate, script: basic_string_view<i8, CharTraitsI8>) -> bool {
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if script.size() > String::MAX_LENGTH as usize {
            rt::printf(c"Error: bundle part too large (%zu bytes)\n".as_ptr(), rt::va!(script.size()));
            return false;
        }
        let file_name = String::new_from_utf8_literal_with_type::<12, 12>(
            isolate,
            rt::literal(b"fuzzcode.js\0"),
            NewStringType::Normal,
        );
        let source = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            script.data(),
            NewStringType::Normal,
            script.size() as i32,
        ));
        Self::set_script_executed();
        Self::execute_source(
            isolate,
            &ShellSource::from_string(source),
            file_name,
            ReportExceptions::ReportExceptions,
            std::ptr::null_mut::<Global<Value>>(),
        )
    }

    #[cfg(feature = "shell")]
    pub unsafe fn run_main_isolate(
        isolate: *mut Isolate,
        keep_context_alive: bool,
        mut reprl_script: OptionalStringView,
    ) -> bool {
        if !ShellOptionsDisallowReassignment::<*const i8, false>::to_str(&raw const (*SHELL_OPTIONS.p()).lcov_file)
            .is_null()
        {
            Coverage::select_mode(isolate, CoverageMode::BlockCount);
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(Global<Context>, global_context = Global::<Context>::new());
        let mut context = Local::<Context>::new();
        if !MaybeLocal::<Context>::to_local(&Self::create_evaluation_context(isolate), &raw mut context) {
            // We must not exit early here in REPRL mode as that would cause the next
            // testcase sent by Fuzzilli to be skipped, which will desynchronize the
            // communication between d8 and Fuzzilli, leading to a crash.
            return true;
        }
        PersistentBase::<Context>::reset_with_isolate(&raw mut global_context.base, isolate, &raw const context);
        if keep_context_alive {
            PersistentBase::<Context>::reset_with_isolate(
                EVALUATION_CONTEXT.p() as *mut PersistentBase<Context>,
                isolate,
                &raw const context,
            );
        }
        rt::object!(realm_scope = RealmScope::construct(isolate, &raw const global_context));
        rt::object!(
            inspector_client = InspectorClient::construct(
                isolate,
                &raw const global_context,
                (*SHELL_OPTIONS.p()).enable_inspector.to_bool()
            )
        );
        let mut success = true;
        // We cannot use a Context::Scope here, as it keeps a local handle to the
        // context and SourceGroup::execute may execute a non-nestable task, e.g. a
        // stackless GC.
        Context::enter(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            &raw const global_context.base,
            isolate,
        )));
        if OptionalStorageBaseStringView::has_value_3(&raw const reprl_script.base.base.base.base.base) {
            if !Self::execute_reprl_script(isolate, *OptionalStringView::deref_mut_2(&raw mut reprl_script)) {
                success = false;
            }
        } else if !SourceGroup::execute(
            ShellOptionsDisallowReassignment::<*mut SourceGroup, false>::to_source_group_ptr(
                &raw const (*SHELL_OPTIONS.p()).isolate_sources,
            )
            .add(0),
            isolate,
        ) {
            success = false;
        }
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            &raw const global_context.base,
            isolate,
        )));
        if !Self::finish_executing(isolate, &raw const global_context) {
            success = false;
        }
        Self::write_lcov_data(
            isolate,
            ShellOptionsDisallowReassignment::<*const i8, false>::to_str(&raw const (*SHELL_OPTIONS.p()).lcov_file),
        );
        success
    }

    #[cfg(feature = "shell")]
    pub unsafe fn collect_garbage(isolate: *mut Isolate) {
        if (*SHELL_OPTIONS.p()).send_idle_notification.to_bool() {
            Isolate::context_disposed_notification_context_dependants(isolate, ContextDependants::SomeDependants);
        }
        if (*SHELL_OPTIONS.p()).invoke_weak_callbacks.to_bool() {
            // By sending a low memory notifications, we will try hard to collect all
            // garbage and will therefore also invoke all weak callbacks of actually
            // unreachable persistent handles.
            Isolate::low_memory_notification(isolate);
        }
    }
}

/// Concurrent compilation doesn't post a task when a job finishes; instead it
/// requests an interrupt which finalizes the job the next time JavaScript runs.
/// Since we might not run any JavaScript any more, wait for the jobs and install
/// their code explicitly. Returns true if any job was finalized.
pub unsafe fn finalize_background_compilation_jobs(i_isolate: *mut isolate::Isolate) -> bool {
    isolate::Isolate::wait_for_concurrent_optimization_jobs(i_isolate);
    // Note that we must not handle the interrupts instead: we're not running
    // JavaScript and there's no current context, which the handlers of the other
    // interrupts (e.g. the API interrupt the inspector uses for pausing) rely on.
    let stack_guard = isolate::Isolate::stack_guard(i_isolate);
    let mut has_finished_jobs = false;
    if StackGuard::check_install_code(stack_guard) {
        StackGuard::clear_install_code(stack_guard);
        OptimizingCompileDispatcher::install_optimized_functions(isolate::Isolate::optimizing_compile_dispatcher(
            i_isolate,
        ));
        has_finished_jobs = true;
    }
    if StackGuard::check_install_maglev_code(stack_guard) {
        StackGuard::clear_install_maglev_code(stack_guard);
        MaglevConcurrentDispatcher::finalize_finished_jobs(isolate::Isolate::maglev_concurrent_dispatcher(i_isolate));
        has_finished_jobs = true;
    }
    has_finished_jobs
}

#[cfg(feature = "shell")]
pub unsafe fn process_messages(
    isolate: *mut Isolate,
    behavior: *const function_2<u8>,
    wait_for_background_tasks: bool,
) -> bool {
    // TODO(marja): now we need to pass the MessageLoopBehavior and
    // wait_for_background_tasks separately - can they be merged?

    let i_isolate = isolate as *mut isolate::Isolate;
    rt::object!(saved_context = SaveAndSwitchContext::construct(i_isolate, <Tagged<contexts::Context>>::new()));
    rt::object!(shs = SealHandleScope::construct(isolate));
    if Isolate::is_execution_terminating(isolate) {
        return true;
    }
    rt::object!(try_catch = TryCatch::construct(isolate));
    TryCatch::set_verbose(try_catch, true);
    let mut exit_with_success = true;
    loop {
        let mut ran_a_task = pump_message_loop(*G_DEFAULT_PLATFORM.p(), isolate, function_2::<u8>::call_fn(behavior));
        if Isolate::is_execution_terminating(isolate) {
            return exit_with_success;
        }
        if TryCatch::has_caught(try_catch) {
            exit_with_success = false;
            TryCatch::reset(try_catch);
        }
        if ran_a_task {
            MicrotasksScope::perform_checkpoint(isolate);
        }
        if Isolate::is_execution_terminating(isolate) {
            return exit_with_success;
        }
        // In predictable mode we push all background tasks into the foreground
        // task queue of the {PROCESS_GLOBAL_PREDICTABLE_PLATFORM_WORKER_TASK_QUEUE}
        // isolate. We execute all background tasks after running one foreground
        // task.
        if (*V8_FLAGS.p()).predictable.to_bool() {
            rt::object!(inner_try_catch = TryCatch::construct(isolate));
            TryCatch::set_verbose(inner_try_catch, true);
            while pump_message_loop(
                *G_DEFAULT_PLATFORM.p(),
                *PROCESS_GLOBAL_PREDICTABLE_PLATFORM_WORKER_TASK_QUEUE.p(),
                MessageLoopBehavior::DoNotWait,
            ) {
                ran_a_task = true;
                if TryCatch::has_caught(inner_try_catch) {
                    return false;
                }
                if Isolate::is_execution_terminating(isolate) {
                    return exit_with_success;
                }
            }
        }
        if !ran_a_task {
            if !wait_for_background_tasks {
                break;
            }
            if !finalize_background_compilation_jobs(i_isolate) {
                break;
            }
            if Isolate::is_execution_terminating(isolate) {
                return exit_with_success;
            }
        }
    }
    let object = *G_DEFAULT_PLATFORM.p();
    if ((**(object as *const *const PlatformVtable)).idle_tasks_enabled)(object, isolate) {
        run_idle_tasks(*G_DEFAULT_PLATFORM.p(), isolate, 50.0 / TimeConstants::MILLISECONDS_PER_SECOND as f64);
        if TryCatch::has_caught(try_catch) {
            return false;
        }
        if Isolate::is_execution_terminating(isolate) {
            return exit_with_success;
        }
    }
    exit_with_success
}

impl Shell {
    #[cfg(feature = "shell")]
    pub unsafe fn complete_message_loop(isolate: *mut Isolate) -> bool {
        let get_waiting_behaviour = ShellCompleteMessageLoopClosure { isolate };
        if (*V8_FLAGS.p()).predictable.to_bool() {
            let ran_tasks: bool = {
                rt::temp!(t, function_2<u8>);
                function_2::<u8>::construct::<ShellCompleteMessageLoopClosure_2>(
                    t.p(),
                    ShellCompleteMessageLoopClosure_2 { _empty: 0 },
                );
                process_messages(isolate, t.live(), false)
            };
            if matches!(
                ShellCompleteMessageLoopClosure::call(&raw const get_waiting_behaviour),
                MessageLoopBehavior::WaitForWork
            ) {
                fatal!(
                    c"There is outstanding work after executing all tasks in predictable mode -- this would deadlock."
                );
            }
            return ran_tasks;
        }
        {
            rt::temp!(t, function_2<u8>);
            function_2::<u8>::construct::<ShellCompleteMessageLoopClosure>(t.p(), get_waiting_behaviour);
            process_messages(isolate, t.live(), (*SHELL_OPTIONS.p()).wait_for_background_tasks.to_bool())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellCompleteMessageLoopClosure {
    pub isolate: *mut Isolate,
}

impl ShellCompleteMessageLoopClosure {
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn call(this: *const Self) -> MessageLoopBehavior {
        if (*SHELL_OPTIONS.p()).wait_for_background_tasks.to_bool()
            && Isolate::has_pending_background_tasks((*this).isolate)
        {
            return MessageLoopBehavior::WaitForWork;
        }
        if PerIsolateData::has_running_subscribed_workers(PerIsolateData::get((*this).isolate)) {
            return MessageLoopBehavior::WaitForWork;
        }
        MessageLoopBehavior::DoNotWait
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellCompleteMessageLoopClosure_2 {
    pub _empty: u8,
}

impl ShellCompleteMessageLoopClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> MessageLoopBehavior { MessageLoopBehavior::DoNotWait }
}

#[cfg(feature = "shell")]
impl selftest_selection::Call<MessageLoopBehavior, 0> for ShellCompleteMessageLoopClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> MessageLoopBehavior { ShellCompleteMessageLoopClosure::call(this) }
}

impl selftest_selection::Call<MessageLoopBehavior, 0> for ShellCompleteMessageLoopClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> MessageLoopBehavior { ShellCompleteMessageLoopClosure_2::call(this) }
}

impl Shell {
    #[cfg(feature = "shell")]
    pub unsafe fn finish_executing(isolate: *mut Isolate, context: *const Global<Context>) -> bool {
        if !Self::complete_message_loop(isolate) {
            return false;
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        // We cannot use a Context::Scope here, as it keeps a local handle to the
        // context and handle_unhandled_promise_rejections may execute a non-nestable
        // task, e.g. a stackless GC.
        Context::enter(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            context as *const PersistentBase<Context>,
            isolate,
        )));
        let result = Self::handle_unhandled_promise_rejections(isolate);
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            context as *const PersistentBase<Context>,
            isolate,
        )));
        result
    }

    #[cfg(feature = "shell")]
    pub unsafe fn empty_message_queues(isolate: *mut Isolate) -> bool {
        rt::temp!(t, function_2<u8>);
        function_2::<u8>::construct::<EmptyMessageQueuesClosure>(t.p(), EmptyMessageQueuesClosure { _empty: 0 });
        process_messages(isolate, t.live(), false)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyMessageQueuesClosure {
    pub _empty: u8,
}

impl EmptyMessageQueuesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> MessageLoopBehavior { MessageLoopBehavior::DoNotWait }
}

impl selftest_selection::Call<MessageLoopBehavior, 0> for EmptyMessageQueuesClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> MessageLoopBehavior { EmptyMessageQueuesClosure::call(this) }
}

impl Shell {
    #[cfg(feature = "shell")]
    pub unsafe fn handle_unhandled_promise_rejections(isolate: *mut Isolate) -> bool {
        if (*SHELL_OPTIONS.p()).ignore_unhandled_promises.to_bool() {
            return true;
        }
        let data = PerIsolateData::get(isolate);
        let count = PerIsolateData::handle_unhandled_promise_rejections(data);
        AtomicBaseI32::store(
            &raw mut (*UNHANDLED_PROMISE_REJECTIONS.p()).base.base,
            AtomicBaseI32::load(&raw const (*UNHANDLED_PROMISE_REJECTIONS.p()).base.base, MEMORY_ORDER_SEQ_CST)
                .wrapping_add(count),
            MEMORY_ORDER_SEQ_CST,
        );
        count == 0
    }
}

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Serializer {
    pub base: ValueSerializerDelegate,
    /// This must come before ValueSerializer as it caches this value.
    pub isolate: *mut Isolate,
    pub serializer: ValueSerializer,
    pub data: UniquePtrSerializationData,
    pub array_buffers: VectorArrayBuffer,
    pub shared_array_buffers: VectorSharedArrayBuffer,
    pub wasm_modules: VectorWasmModuleObjectGlobalAllocator,
    pub backing_stores: VectorBackingStore,
    pub current_memory_usage: usize,
}

#[cfg(feature = "shell")]
impl Serializer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const SERIALIZER_VTABLE.0.0.slots as *const rt::Table;
        VectorBackingStore::destroy_2(&raw mut (*this).backing_stores);
        VectorWasmModuleObjectGlobalAllocator::destroy_2(&raw mut (*this).wasm_modules);
        VectorSharedArrayBuffer::destroy_2(&raw mut (*this).shared_array_buffers);
        VectorArrayBuffer::destroy_2(&raw mut (*this).array_buffers);
        UniquePtrSerializationData::destroy_2::<()>(&raw mut (*this).data);
        ValueSerializer::destroy(&raw mut (*this).serializer);
        ValueSerializerDelegate::destroy(this as *mut ValueSerializerDelegate);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        *(this as *mut ValueSerializerDelegate) = ValueSerializerDelegate::new();
        (*this).base.vptr = &raw const SERIALIZER_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        ValueSerializer::construct_with_delegate(
            &raw mut (*this).serializer,
            isolate,
            this as *mut ValueSerializerDelegate,
            SharedImmutableArrayBufferMode::Enabled,
        );
        (*this).data = UniquePtrSerializationData::new();
        (*this).array_buffers = VectorArrayBuffer::new();
        (*this).shared_array_buffers = VectorSharedArrayBuffer::new();
        (*this).wasm_modules = VectorWasmModuleObjectGlobalAllocator::new();
        (*this).backing_stores = VectorBackingStore::new();
        (*this).current_memory_usage = 0;
    }

    #[inline]
    pub unsafe fn write_value(
        this: *mut Self,
        context: Local<Context>,
        value: Local<Value>,
        transfer: Local<Value>,
    ) -> Maybe<bool> {
        let mut ok = false;
        UniquePtrSerializationData::reset::<()>(
            &raw mut (*this).data,
            rt::new_at(
                rt::operator_new(size_of::<SerializationData>()) as *mut SerializationData,
                SerializationData::new(),
            ),
        );
        if !Maybe::<bool>::to(&Self::prepare_transfer(this, context, transfer), &raw mut ok) {
            return nothing_bool();
        }
        ValueSerializer::write_header(&raw mut (*this).serializer);
        if !Maybe::<bool>::to(&ValueSerializer::write_value(&raw mut (*this).serializer, context, value), &raw mut ok) {
            UniquePtrSerializationData::reset::<()>(&raw mut (*this).data, std::ptr::null_mut::<SerializationData>());
            return nothing_bool();
        }
        if !Maybe::<bool>::to(&Self::finalize_transfer(this), &raw mut ok) {
            return nothing_bool();
        }
        let pair = ValueSerializer::release(&raw mut (*this).serializer);
        unique_ptr::<u8, DataDeleter>::reset_u8(&raw mut (*(*this).data.arrow()).data, pair.first);
        (*(*this).data.arrow()).size = pair.second;
        {
            rt::temp!(t, VectorBackingStore);
            ValueSerializer::release_shared_immutable_backing_stores(t.p(), &raw mut (*this).serializer);
            let a = t.live();
            VectorBackingStore::assign_move_move(&raw mut (*(*this).data.arrow()).shared_immutable_backing_stores, a);
        }
        just_move::<bool>(true)
    }

    #[inline]
    pub unsafe fn release(this: *mut Self) -> UniquePtrSerializationData {
        UniquePtrSerializationData::new_move(&raw mut (*this).data)
    }

    /// Implements ValueSerializer::Delegate.
    #[inline]
    pub unsafe fn throw_data_clone_error(this: *mut Self, message: Local<String>) {
        throw_exception((*this).isolate, Exception::error(message, Local::<Value>::new()));
    }

    #[inline]
    pub unsafe fn get_shared_array_buffer_id(
        this: *mut Self,
        isolate: *mut Isolate,
        mut shared_array_buffer: Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        for index in 0..VectorSharedArrayBuffer::size(&raw const (*this).shared_array_buffers) {
            if PersistentBase::<SharedArrayBuffer>::eq_local(
                VectorSharedArrayBuffer::index(&raw mut (*this).shared_array_buffers, index)
                    as *const PersistentBase<SharedArrayBuffer>,
                &raw const shared_array_buffer,
            ) {
                return just_move::<u32>(index as u32);
            }
        }
        let index = VectorSharedArrayBuffer::size(&raw const (*this).shared_array_buffers);
        VectorSharedArrayBuffer::emplace_back_23::<
            *mut Isolate,
            Local<SharedArrayBuffer>,
            *mut Isolate,
            *mut Local<SharedArrayBuffer>,
        >(&raw mut (*this).shared_array_buffers, &raw mut (*this).isolate, &raw mut shared_array_buffer);
        VectorBackingStore::push_back_move(
            &raw mut (*(*this).data.arrow()).sab_backing_stores,
            &mut rt::scoped(ArrayBufferBase::get_backing_store(Local::<SharedArrayBuffer>::arrow(
                &raw const shared_array_buffer,
            ) as *mut ArrayBufferBase))
            .0,
        );
        just_move::<u32>(index as u32)
    }

    #[inline]
    pub unsafe fn get_wasm_module_transfer_id(
        this: *mut Self,
        isolate: *mut Isolate,
        mut module: Local<WasmModuleObject>,
    ) -> Maybe<u32> {
        for index in 0..VectorWasmModuleObjectGlobalAllocator::size(&raw const (*this).wasm_modules) {
            if PersistentBase::<WasmModuleObject>::eq_local(
                VectorWasmModuleObjectGlobalAllocator::index(&raw mut (*this).wasm_modules, index)
                    as *const PersistentBase<WasmModuleObject>,
                &raw const module,
            ) {
                return just_move::<u32>(index as u32);
            }
        }
        let index = VectorWasmModuleObjectGlobalAllocator::size(&raw const (*this).wasm_modules);
        VectorWasmModuleObjectGlobalAllocator::emplace_back_23::<
            *mut Isolate,
            Local<WasmModuleObject>,
            *mut Isolate,
            *mut Local<WasmModuleObject>,
        >(&raw mut (*this).wasm_modules, &raw mut (*this).isolate, &raw mut module);
        {
            rt::temp!(t, CompiledWasmModule);
            VectorCompiledWasmModule::push_back_move_move_3(&raw mut (*(*this).data.arrow()).compiled_wasm_modules, {
                WasmModuleObject::get_compiled_module(t.p(), Local::<WasmModuleObject>::arrow(&raw const module));
                t.live()
            });
        }
        just_move::<u32>(index as u32)
    }

    #[inline]
    pub unsafe fn reallocate_buffer_memory(
        this: *mut Self,
        old_buffer: *mut rt::c_void,
        size: usize,
        actual_size: *mut usize,
    ) -> *mut rt::c_void {
        // Not accurate, because we don't take into account reallocated buffers,
        // but this is fine for testing.
        (*this).current_memory_usage = (*this).current_memory_usage.wrapping_add(size);
        if (*this).current_memory_usage
            > ShellOptionsDisallowReassignment::<usize, false>::to_usize(
                &raw const (*SHELL_OPTIONS.p()).max_serializer_memory,
            )
        {
            return std::ptr::null_mut::<rt::c_void>();
        }
        let result = realloc(old_buffer, size);
        *actual_size = if !result.is_null() { size } else { 0 };
        result
    }

    #[inline]
    pub unsafe fn free_buffer_memory(this: *mut Self, buffer: *mut rt::c_void) { free(buffer); }

    #[inline]
    pub unsafe fn adopt_shared_value_conveyor(
        this: *mut Self,
        isolate: *mut Isolate,
        conveyor: *mut SharedValueConveyor,
    ) -> bool {
        optional_2::<SharedValueConveyor, OptionalMoveBaseSharedValueConveyor>::emplace_move_2(
            &raw mut (*(*this).data.arrow()).shared_value_conveyor,
            conveyor,
        );
        true
    }

    #[inline]
    pub unsafe fn prepare_transfer(this: *mut Self, context: Local<Context>, transfer: Local<Value>) -> Maybe<bool> {
        if Value::is_array(Local::<Value>::arrow(&raw const transfer)) {
            let transfer_array = transfer.as_array();
            let length = Array::length(Local::<Array>::arrow(&raw const transfer_array));
            for i in 0..length {
                let mut element = Local::<Value>::new();
                if MaybeLocal::<Value>::to_local(
                    &Object::get_u32(Local::<Array>::arrow(&raw const transfer_array) as *mut Object, context, i),
                    &raw mut element,
                ) {
                    if !Value::is_array_buffer(Local::<Value>::arrow(&raw const element)) {
                        throw_error::<47, 47>(
                            (*this).isolate,
                            rt::literal(b"Transfer array elements must be an ArrayBuffer\0"),
                        );
                        return nothing_bool();
                    }
                    let mut array_buffer = element.as_array_buffer();
                    if !eq_wrap_iter::<Global<ArrayBuffer>>(
                        find_ptr___wrap_iter_4::<*mut Global<ArrayBuffer>, Local<ArrayBuffer>>(
                            VectorArrayBuffer::begin(&raw mut (*this).array_buffers),
                            VectorArrayBuffer::end(&raw mut (*this).array_buffers),
                            &raw const array_buffer,
                        ),
                        VectorArrayBuffer::end(&raw mut (*this).array_buffers),
                    ) {
                        throw_error::<56, 56>(
                            (*this).isolate,
                            rt::literal(b"ArrayBuffer occurs in the transfer array more than once\0"),
                        );
                        return nothing_bool();
                    }
                    ValueSerializer::transfer_array_buffer(
                        &raw mut (*this).serializer,
                        VectorArrayBuffer::size(&raw const (*this).array_buffers) as u32,
                        array_buffer,
                    );
                    VectorArrayBuffer::emplace_back_23::<
                        *mut Isolate,
                        Local<ArrayBuffer>,
                        *mut Isolate,
                        *mut Local<ArrayBuffer>,
                    >(
                        &raw mut (*this).array_buffers, &raw mut (*this).isolate, &raw mut array_buffer
                    );
                } else {
                    return nothing_bool();
                }
            }
            just_move::<bool>(true)
        } else if Value::is_undefined(Local::<Value>::arrow(&raw const transfer)) {
            just_move::<bool>(true)
        } else {
            throw_error::<44, 44>((*this).isolate, rt::literal(b"Transfer list must be an Array or undefined\0"));
            nothing_bool()
        }
    }

    #[inline]
    pub unsafe fn finalize_transfer(this: *mut Self) -> Maybe<bool> {
        for global_array_buffer in rt::each(
            VectorArrayBuffer::begin(&raw mut (*this).array_buffers).__i,
            VectorArrayBuffer::end(&raw mut (*this).array_buffers).__i,
        ) {
            let array_buffer = Local::<ArrayBuffer>::make_persistent_base(
                (*this).isolate,
                global_array_buffer as *const PersistentBase<ArrayBuffer>,
            );
            if !ArrayBufferBase::is_detachable(
                Local::<ArrayBuffer>::arrow(&raw const array_buffer) as *const ArrayBufferBase
            ) {
                throw_error::<59, 59>(
                    (*this).isolate,
                    rt::literal(b"ArrayBuffer is not detachable and could not be transferred\0"),
                );
                return nothing_bool();
            }
            rt::scoped!(
                shared_ptr<BackingStore>,
                backing_store = ArrayBufferBase::get_backing_store(
                    Local::<ArrayBuffer>::arrow(&raw const array_buffer) as *mut ArrayBufferBase
                )
            );
            VectorBackingStore::push_back_move(&raw mut (*(*this).data.arrow()).backing_stores, &raw mut backing_store);
            if ArrayBuffer::detach_with_key(Local::<ArrayBuffer>::arrow(&raw const array_buffer), Local::<Value>::new())
                .is_nothing()
            {
                return nothing_bool();
            }
        }
        just_move::<bool>(true)
    }
}

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializerVtable {
    pub destroy: unsafe fn(*mut Serializer),
    pub delete: unsafe fn(*mut Serializer),
    pub throw_data_clone_error: unsafe fn(*mut Serializer, usize),
    pub has_custom_host_object: unsafe fn(*mut Serializer, *mut Isolate) -> bool,
    pub is_host_object: unsafe fn(*mut Serializer, *mut Isolate, usize) -> Maybe<bool>,
    pub write_host_object: unsafe fn(*mut Serializer, *mut Isolate, usize) -> Maybe<bool>,
    pub get_shared_array_buffer_id: unsafe fn(*mut Serializer, *mut Isolate, usize) -> Maybe<u32>,
    pub get_wasm_module_transfer_id: unsafe fn(*mut Serializer, *mut Isolate, usize) -> Maybe<u32>,
    pub adopt_shared_value_conveyor: unsafe fn(*mut Serializer, *mut Isolate, *mut SharedValueConveyor) -> bool,
    pub reallocate_buffer_memory: unsafe fn(*mut Serializer, *mut rt::c_void, usize, *mut usize) -> *mut rt::c_void,
    pub free_buffer_memory: unsafe fn(*mut Serializer, *mut rt::c_void),
}

#[cfg(feature = "shell")]
impl rt::Destroy for Serializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Serializer) { Serializer::destroy(this) }
}

#[cfg(feature = "shell")]
pub static SERIALIZER_VTABLE: rt::Const<(rt::VTable<SerializerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SerializerVtable {
        destroy: Serializer::destroy,
        delete: |p0| unsafe {
            Serializer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        throw_data_clone_error: |p0, p1| unsafe { Serializer::throw_data_clone_error(p0, rt::same_bytes(p1)) },
        has_custom_host_object: |p0, p1| unsafe {
            ValueSerializerDelegate::has_custom_host_object(p0 as *mut ValueSerializerDelegate, p1)
        },
        is_host_object: |p0, p1, p2| unsafe {
            ValueSerializerDelegate::is_host_object(p0 as *mut ValueSerializerDelegate, p1, rt::same_bytes(p2))
        },
        write_host_object: |p0, p1, p2| unsafe {
            ValueSerializerDelegate::write_host_object(p0 as *mut ValueSerializerDelegate, p1, rt::same_bytes(p2))
        },
        get_shared_array_buffer_id: |p0, p1, p2| unsafe {
            Serializer::get_shared_array_buffer_id(p0, p1, rt::same_bytes(p2))
        },
        get_wasm_module_transfer_id: |p0, p1, p2| unsafe {
            Serializer::get_wasm_module_transfer_id(p0, p1, rt::same_bytes(p2))
        },
        adopt_shared_value_conveyor: Serializer::adopt_shared_value_conveyor,
        reallocate_buffer_memory: Serializer::reallocate_buffer_memory,
        free_buffer_memory: Serializer::free_buffer_memory,
    },
},));

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deserializer {
    pub base: ValueDeserializerDelegate,
    pub isolate: *mut Isolate,
    pub deserializer: ValueDeserializer,
    pub data: UniquePtrSerializationData,
}

#[cfg(feature = "shell")]
impl Deserializer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const DESERIALIZER_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrSerializationData::destroy_2::<()>(&raw mut (*this).data);
        ValueDeserializer::destroy(&raw mut (*this).deserializer);
        ValueDeserializerDelegate::destroy(this as *mut ValueDeserializerDelegate);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, mut data: UniquePtrSerializationData) {
        let _data = rt::guard(&raw mut data);
        *(this as *mut ValueDeserializerDelegate) = ValueDeserializerDelegate::new();
        (*this).base.vptr = &raw const DESERIALIZER_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        ValueDeserializer::construct_with_delegate(
            &raw mut (*this).deserializer,
            isolate,
            SerializationData::data(data.arrow()),
            SerializationData::size(data.arrow()),
            this as *mut ValueDeserializerDelegate,
        );
        (*this).data = UniquePtrSerializationData::new_move(&raw mut data);
        ValueDeserializer::set_supports_legacy_wire_format(&raw mut (*this).deserializer, true);
        {
            rt::temp!(t, VectorBackingStore);
            VectorBackingStore::construct_copy_vector_7(
                t.p(),
                SerializationData::shared_immutable_backing_stores((*this).data.arrow()),
            );
            ValueDeserializer::set_shared_immutable_backing_stores(&raw mut (*this).deserializer, t.live());
        }
    }

    #[inline]
    pub unsafe fn read_value(this: *mut Self, context: Local<Context>) -> MaybeLocal<Value> {
        let mut read_header = false;
        if !Maybe::<bool>::to(
            &ValueDeserializer::read_header(&raw mut (*this).deserializer, context),
            &raw mut read_header,
        ) {
            return MaybeLocal::new();
        }
        let mut index: u32 = 0;
        let range = SerializationData::backing_stores((*this).data.arrow());
        for backing_store in
            rt::each(VectorBackingStore::begin_const(range).__i, VectorBackingStore::end_const(range).__i)
        {
            let array_buffer = ArrayBuffer::make((*this).isolate, <shared_ptr<BackingStore>>::new_copy(*backing_store));
            ValueDeserializer::transfer_array_buffer(&raw mut (*this).deserializer, index, array_buffer);
            index = index.wrapping_add(1);
        }
        ValueDeserializer::read_value(&raw mut (*this).deserializer, context)
    }

    #[inline]
    pub unsafe fn get_shared_array_buffer_from_id(
        this: *mut Self,
        isolate: *mut Isolate,
        clone_id: u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        if (clone_id as usize) < VectorBackingStore::size(SerializationData::sab_backing_stores((*this).data.arrow())) {
            return MaybeLocal::from_local(SharedArrayBuffer::make(
                (*this).isolate,
                <shared_ptr<BackingStore>>::new_copy(*VectorBackingStore::at_const(
                    SerializationData::sab_backing_stores((*this).data.arrow()),
                    clone_id as usize,
                )),
            ));
        }
        MaybeLocal::new()
    }

    #[inline]
    pub unsafe fn get_wasm_module_from_id(
        this: *mut Self,
        isolate: *mut Isolate,
        transfer_id: u32,
    ) -> MaybeLocal<WasmModuleObject> {
        if transfer_id as usize
            >= VectorCompiledWasmModule::size(SerializationData::compiled_wasm_modules((*this).data.arrow()))
        {
            return MaybeLocal::new();
        }
        WasmModuleObject::from_compiled_module(
            (*this).isolate,
            VectorCompiledWasmModule::at_const(
                SerializationData::compiled_wasm_modules((*this).data.arrow()),
                transfer_id as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn get_shared_value_conveyor(this: *mut Self, isolate: *mut Isolate) -> *const SharedValueConveyor {
        if optional_2::<SharedValueConveyor, OptionalMoveBaseSharedValueConveyor>::to_bool(
            SerializationData::shared_value_conveyor((*this).data.arrow()),
        ) {
            return optional_2::<SharedValueConveyor, OptionalMoveBaseSharedValueConveyor>::value(
                SerializationData::shared_value_conveyor((*this).data.arrow()),
            );
        }
        std::ptr::null::<SharedValueConveyor>()
    }
}

#[cfg(feature = "shell")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializerVtable {
    pub destroy: unsafe fn(*mut Deserializer),
    pub delete: unsafe fn(*mut Deserializer),
    pub read_host_object: unsafe fn(*mut Deserializer, *mut Isolate) -> MaybeLocal<Object>,
    pub get_wasm_module_from_id: unsafe fn(*mut Deserializer, *mut Isolate, u32) -> MaybeLocal<WasmModuleObject>,
    pub get_shared_array_buffer_from_id:
        unsafe fn(*mut Deserializer, *mut Isolate, u32) -> MaybeLocal<SharedArrayBuffer>,
    pub get_shared_value_conveyor: unsafe fn(*mut Deserializer, *mut Isolate) -> *const SharedValueConveyor,
}

#[cfg(feature = "shell")]
impl rt::Destroy for Deserializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Deserializer) { Deserializer::destroy(this) }
}

#[cfg(feature = "shell")]
pub static DESERIALIZER_VTABLE: rt::Const<(rt::VTable<DeserializerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeserializerVtable {
        destroy: Deserializer::destroy,
        delete: |p0| unsafe {
            Deserializer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        read_host_object: |p0, p1| unsafe {
            ValueDeserializerDelegate::read_host_object(p0 as *mut ValueDeserializerDelegate, p1)
        },
        get_wasm_module_from_id: Deserializer::get_wasm_module_from_id,
        get_shared_array_buffer_from_id: Deserializer::get_shared_array_buffer_from_id,
        get_shared_value_conveyor: Deserializer::get_shared_value_conveyor,
    },
},));

impl Shell {
    #[cfg(feature = "shell")]
    pub unsafe fn serialize_value(
        isolate: *mut Isolate,
        value: Local<Value>,
        transfer: Local<Value>,
    ) -> UniquePtrSerializationData {
        let mut ok = false;
        let context = Isolate::get_current_context(isolate);
        rt::object!(serializer = Serializer::construct(isolate));
        let mut data = UniquePtrSerializationData::new();
        let _data = rt::guard(&raw mut data);
        if Maybe::<bool>::to(&Serializer::write_value(serializer, context, value, transfer), &raw mut ok) {
            UniquePtrSerializationData::assign_move_unique_ptr_move(
                &raw mut data,
                &mut rt::scoped(Serializer::release(serializer)).0,
            );
        }
        core::mem::forget(_data);
        data
    }

    #[cfg(feature = "shell")]
    pub unsafe fn deserialize_value(isolate: *mut Isolate, mut data: UniquePtrSerializationData) -> MaybeLocal<Value> {
        let _data = rt::guard(&raw mut data);
        let context = Isolate::get_current_context(isolate);
        rt::object!(
            deserializer = Deserializer::construct(isolate, UniquePtrSerializationData::new_move(&raw mut data))
        );
        Deserializer::read_value(deserializer, context)
    }

    #[cfg(feature = "shell")]
    pub unsafe fn add_running_worker(mut worker: shared_ptr<Worker>) {
        let _worker = rt::guard(&raw mut worker);
        Mutex::assert_held(LazyInstanceImplMutex::pointer::<8>(WORKERS_MUTEX.p())); // caller should hold the mutex.
        UnorderedSetWorker::insert_x(RUNNING_WORKERS.p(), &raw const worker);
    }

    #[cfg(feature = "shell")]
    pub unsafe fn remove_running_worker(mut worker: shared_ptr<Worker>) {
        let _worker = rt::guard(&raw mut worker);
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(LazyInstanceImplMutex::pointer::<8>(WORKERS_MUTEX.p())));
        UnorderedSetWorker::erase_k(RUNNING_WORKERS.p(), &raw const worker);
        // Drop the caller's reference while still holding the workers_mutex. If this
        // was the last reference, the Worker is destroyed here on the worker thread.
        // Doing this under the mutex ensures that the destruction (including freeing
        // any ArrayBuffer backing stores still held in its message queues) happens
        // before wait_for_running_workers() acquires the mutex on the main thread, and
        // therefore before V8 is disposed. Otherwise, the worker would no longer be
        // in running_workers, so the main thread would not join its thread, and the
        // destruction could race with V8::Dispose().
        <shared_ptr<Worker>>::reset(&raw mut worker);
    }

    #[cfg(feature = "shell")]
    pub unsafe fn wait_for_running_workers(parked: *const ParkedScope) {
        // Make a copy of running_workers, because we don't want to call
        // Worker::Terminate while holding the workers_mutex lock. Otherwise, if a
        // worker is about to create a new Worker, it would deadlock.
        rt::scoped!(UnorderedSetWorker, workers_copy = UnorderedSetWorker::new());
        {
            let _lock_guard =
                rt::scoped(LockGuard::<Mutex>::new(LazyInstanceImplMutex::pointer::<8>(WORKERS_MUTEX.p())));
            *ALLOW_NEW_WORKERS.p() = false;
            UnorderedSetWorker::swap(&raw mut workers_copy, RUNNING_WORKERS.p());
        }
        let mut begin = UnorderedSetWorker::begin(&raw mut workers_copy);
        let end = UnorderedSetWorker::end(&raw mut workers_copy);
        while ne_hash_const_iterator::<shared_ptr<Worker>, shared_ptr<Worker>>(begin, end) {
            let worker = begin.deref();
            Worker::terminate_and_wait_for_thread((*worker).arrow(), parked);
            __hash_const_iterator::<*mut HashNodeWorker>::inc(&raw mut begin);
        }
        // Now that all workers are terminated, we can re-enable Worker creation.
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(LazyInstanceImplMutex::pointer::<8>(WORKERS_MUTEX.p())));
        *ALLOW_NEW_WORKERS.p() = true;
    }
}

pub unsafe fn d8_sigterm_handler(signal: i32, info: *mut siginfo_t, context: *mut rt::c_void) {
    // Dump stacktraces when terminating d8 instances with SIGTERM.
    // SIGKILL is not intercepted.
    if signal == 15 { fatal!(c"d8: Received SIGTERM signal (likely due to a TIMEOUT)\n") } else { unreachable!() }
}

pub unsafe fn d8_install_sigterm_handler() {
    check!(!(*V8_FLAGS.p()).fuzzing.to_bool(), c"!i::v8_flags.fuzzing");
    rt::local!(sa, sigaction);
    *(*sa).__sigaction_handler.sa_sigaction() =
        rt::c_callback(Some(d8_sigterm_handler as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
    sigemptyset(&raw mut (*sa).sa_mask);
    (*sa).sa_flags = 0;
    if rt::sigaction(15i32, sa as *const rt::c_void, std::ptr::null_mut::<rt::c_void>()) == -1 {
        fatal!(c"Could not install SIGTERM handler");
    }
}

#[cfg(feature = "shell")]
pub unsafe fn configure_partition_alloc_if_enabled() {
    configure_partitions_for_testing();
    enable_thread_cache_if_supported(imports::allocator(DEFAULT_PARTITION_INDEX));
    // Use the same limits Chrome uses for the foreground mode.
    set_largest_cached_size(THREAD_CACHE_LARGE_SIZE_THRESHOLD);
    // Adjust slot span ring size to 1024. Keep it aligned with constants in
    // partition_alloc_constants.h
    adjust_slot_span_ring(
        imports::allocator(DEFAULT_PARTITION_INDEX),
        SLOT_SPAN_RING_SIZE as i16,
        FOREGROUND_MAX_EMPTY_SLOT_SPANS_DIRTY_BYTES_SHIFT,
    );
}

/// Use the same limits Chrome uses for the foreground mode.
pub const THREAD_CACHE_LARGE_SIZE_THRESHOLD: usize = 1 << 15;

/// Adjust slot span ring size to 1024. Keep it aligned with constants in
/// partition_alloc_constants.h
pub const FOREGROUND_MAX_EMPTY_SLOT_SPANS_DIRTY_BYTES_SHIFT: i32 = 2;

pub const SLOT_SPAN_RING_SIZE: i32 = 1 << 10;

impl Shell {
    #[cfg(feature = "shell")]
    pub unsafe fn main(argc: i32, argv: *mut *mut i8) -> i32 {
        configure_partition_alloc_if_enabled();
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).sandbox_prohibit_insecure_mode, true);
        if !Self::set_options(argc, argv) {
            return 1;
        }
        if !(*V8_FLAGS.p()).fuzzing.to_bool() {
            d8_install_sigterm_handler();
        }
        if !v8_initialization::V8::initialize_icu_default_location(
            *argv.add(0),
            ShellOptionsDisallowReassignment::<*const i8, false>::to_str(&raw const (*SHELL_OPTIONS.p()).icu_data_file),
        ) {
            rt::fprintf(*stderr.p(), c"%s: Failed to initialize ICU\n".as_ptr(), rt::va!(*argv.add(0)));
            return 1;
        }
        if !ShellOptionsDisallowReassignment::<*const i8, false>::to_str(&raw const (*SHELL_OPTIONS.p()).icu_locale)
            .is_null()
        {
            rt::object!(
                Locale,
                locale = construct_with_language(
                    ShellOptionsDisallowReassignment::<*const i8, false>::to_str(
                        &raw const (*SHELL_OPTIONS.p()).icu_locale
                    ),
                    std::ptr::null::<i8>(),
                    std::ptr::null::<i8>(),
                    std::ptr::null::<i8>()
                )
            );
            let mut error_code = U_ZERO_ERROR;
            set_default(locale, &raw mut error_code);
        }
        let in_process_stack_dumping: InProcessStackDumping =
            if (*SHELL_OPTIONS.p()).disable_in_process_stack_traces.to_bool() {
                InProcessStackDumping::Disabled
            } else {
                InProcessStackDumping::Enabled
            };
        rt::object!(trace_file = basic_ofstream::construct());
        rt::scoped!(UniquePtrTracingController_2, tracing = UniquePtrTracingController_2::new());
        if (*SHELL_OPTIONS.p()).trace_enabled.to_bool() && !(*V8_FLAGS.p()).predictable.to_bool() {
            UniquePtrTracingController_2::assign_move::<(), ()>(
                &raw mut tracing,
                &mut rt::scoped(make_unique_2::<TracingController>()).0,
            );
            if !(*SHELL_OPTIONS.p()).enable_etw_stack_walking.to_bool() {
                // Default to protobuf format when Perfetto is used and without json
                // export.
                let trace_path: *const i8 = if !ShellOptionsDisallowReassignment::<*const i8, false>::to_str(
                    &raw const (*SHELL_OPTIONS.p()).trace_path,
                )
                .is_null()
                {
                    ShellOptionsDisallowReassignment::<*const i8, false>::to_str(
                        &raw const (*SHELL_OPTIONS.p()).trace_path,
                    )
                } else {
                    c"v8_trace.json".as_ptr()
                };
                basic_ofstream::open_str(trace_file, trace_path, ios_base::OUT);
                if !basic_ios::good(rt::virtual_base_const::<basic_ofstream, basic_ios>(trace_file, -3)) {
                    rt::printf(
                        c"Cannot open trace file '%s' for writing: %s.\n".as_ptr(),
                        rt::va!(trace_path, strerror(*__errno_location())),
                    );
                    return 1;
                }
            }
            let mut trace_buffer: *mut TraceBuffer = std::ptr::null_mut::<TraceBuffer>();
            if trace_buffer.is_null() {
                trace_buffer = TraceBuffer::create_trace_buffer_ring_buffer(
                    TraceBuffer::RING_BUFFER_CHUNKS,
                    TraceWriter::create_json_trace_writer(trace_file as *mut basic_ostream),
                );
            }
            TracingController::initialize(tracing.arrow(), trace_buffer);
        }
        SandboxHardwareSupport::initialize_before_thread_creation();
        let tracing_controller = tracing.get();
        if (*V8_FLAGS.p()).single_threaded.to_bool() {
            UniquePtrPlatform::assign_move::<(), ()>(
                G_PLATFORM.p(),
                &mut rt::scoped(new_single_threaded_default_platform(
                    IdleTaskSupport::Enabled,
                    in_process_stack_dumping,
                    UniquePtrTracingController::from_unique_ptr::<UniquePtrTracingController_2, TracingController>(
                        &raw mut tracing,
                    ),
                ))
                .0,
            );
        } else {
            UniquePtrPlatform::assign_move::<(), ()>(
                G_PLATFORM.p(),
                &mut rt::scoped(new_default_platform(
                    ShellOptionsDisallowReassignment::<i32, false>::to_i32(
                        &raw const (*SHELL_OPTIONS.p()).thread_pool_size,
                    ),
                    IdleTaskSupport::Enabled,
                    in_process_stack_dumping,
                    UniquePtrTracingController::from_unique_ptr::<UniquePtrTracingController_2, TracingController>(
                        &raw mut tracing,
                    ),
                    if (*SHELL_OPTIONS.p()).apply_priority.to_bool() {
                        PriorityMode::Apply
                    } else {
                        PriorityMode::DontApply
                    },
                ))
                .0,
            );
        }
        *G_DEFAULT_PLATFORM.p() = (*G_PLATFORM.p()).get();
        if (*V8_FLAGS.p()).predictable.to_bool() {
            UniquePtrPlatform::assign_move::<(), ()>(
                G_PLATFORM.p(),
                &mut rt::scoped(make_predictable_platform(UniquePtrPlatform::new_move(G_PLATFORM.p()))).0,
            );
        }
        if (*SHELL_OPTIONS.p()).stress_delay_tasks.to_bool() {
            let mut random_seed = (*V8_FLAGS.p()).fuzzer_random_seed.to_i32() as isize;
            if random_seed == 0 {
                random_seed = (*V8_FLAGS.p()).random_seed.to_i32() as isize;
            }
            // If random_seed is still 0 here, the {DelayedTasksPlatform} will choose a
            // random seed.
            UniquePtrPlatform::assign_move::<(), ()>(
                G_PLATFORM.p(),
                &mut rt::scoped(make_delayed_tasks_platform(UniquePtrPlatform::new_move(G_PLATFORM.p()), random_seed))
                    .0,
            );
        }
        v8_initialization::V8::initialize_platform((*G_PLATFORM.p()).get());
        // Disable flag freezing if we are producing a code cache, because for that we
        // modify v8_flags.hash_seed (below).
        if !matches!(
            ShellOptionsDisallowReassignment::<CodeCacheOptions, true>::to_code_cache_options(
                &raw const (*SHELL_OPTIONS.p()).code_cache_options
            ),
            CodeCacheOptions::NoProduceCache
        ) {
            FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).freeze_flags_after_init, false);
        }
        v8_initialization::V8::initialize();
        if !ShellOptionsDisallowReassignment::<*const i8, false>::to_str(&raw const (*SHELL_OPTIONS.p()).snapshot_blob)
            .is_null()
        {
            v8_initialization::V8::initialize_external_startup_data_from_file(ShellOptionsDisallowReassignment::<
                *const i8,
                false,
            >::to_str(
                &raw const (*SHELL_OPTIONS.p()).snapshot_blob,
            ));
        } else {
            v8_initialization::V8::initialize_external_startup_data(*argv.add(0));
        }
        v8_initialization::V8::set_in_sandbox_allocator(<shared_ptr<Allocator>>::from_shared_ptr_move_2::<
            PAInSandboxAllocator,
        >(
            &mut rt::scoped(make_shared::<*mut Sandbox, PAInSandboxAllocator, *mut Sandbox>(Sandbox::current())).0,
        ));
        let mut result: i32 = 0;
        rt::object!(CreateParams, create_params = get_default_isolate_create_params());
        rt::scoped!(
            UniquePtrArrayBufferAllocator,
            default_allocator = UniquePtrArrayBufferAllocator::with_p(ArrayBufferAllocator::new_default_allocator())
        );
        let mut mock_arraybuffer_allocator = MockArrayBufferAllocator::new(default_allocator.get());
        let memory_limit = (*V8_FLAGS.p())
            .mock_arraybuffer_allocator_limit
            .to_usize()
            .wrapping_mul((*SHELL_OPTIONS.p()).num_isolates as usize);
        let mut mock_arraybuffer_allocator_with_limit = MockArrayBufferAllocatorWithLimit::new(
            default_allocator.get(),
            if memory_limit >= (*V8_FLAGS.p()).mock_arraybuffer_allocator_limit.to_usize() {
                memory_limit
            } else {
                usize::MAX
            },
        );
        rt::object!(multi_mapped_mock_allocator = MultiMappedAllocator::construct(default_allocator.get()));
        if (*V8_FLAGS.p()).mock_arraybuffer_allocator.to_bool() {
            if memory_limit != 0 {
                *ARRAY_BUFFER_ALLOCATOR.p() = &raw mut mock_arraybuffer_allocator_with_limit.base.base;
            } else {
                *ARRAY_BUFFER_ALLOCATOR.p() = &raw mut mock_arraybuffer_allocator as *mut ArrayBufferAllocator;
            }
        } else if (*V8_FLAGS.p()).multi_mapped_mock_allocator.to_bool() {
            *ARRAY_BUFFER_ALLOCATOR.p() = multi_mapped_mock_allocator as *mut ArrayBufferAllocator;
        } else {
            *ARRAY_BUFFER_ALLOCATOR.p() = default_allocator.get();
        }
        (*create_params).array_buffer_allocator = *ARRAY_BUFFER_ALLOCATOR.p();
        *COUNTER_MAP.p() = rt::new_at(
            rt::operator_new(size_of::<UnorderedMapCounter>()) as *mut UnorderedMapCounter,
            UnorderedMapCounter::new(),
        );
        if (*SHELL_OPTIONS.p()).dump_counters.to_bool()
            || (*SHELL_OPTIONS.p()).dump_counters_nvp.to_bool()
            || (*V8_FLAGS.p()).trace_number_string_cache.to_bool()
            || TracingFlags::is_gc_stats_enabled()
            || *(*V8_FLAGS.p()).map_counters.to_str().add(0) != 0
        {
            (*create_params).counter_lookup_callback = Some(Self::lookup_counter);
            (*create_params).create_histogram_callback = Some(Self::create_histogram);
            (*create_params).add_histogram_sample_callback = Some(Self::add_histogram_sample);
        }
        // TODO(429173713): currently we need to disable the trap handler if hardware
        // sandboxing is active and the kernel version is too old.
        if !hardware_sandboxing_disabled_or_supports_signal_delivery_in_sandbox() {
            rt::fprintf(*stderr.p(), c"Disabling Wasm trap handler as the kernel is too old\n".as_ptr(), rt::va!());
            ShellOptionsDisallowReassignment::<bool, true>::assign_bool(
                &raw mut (*SHELL_OPTIONS.p()).wasm_trap_handler,
                false,
            );
        }
        if (*SHELL_OPTIONS.p()).wasm_trap_handler.to_bool() {
            let use_default_trap_handler = true;
            if !v8_initialization::V8::enable_web_assembly_trap_handler(use_default_trap_handler) {
                fatal!(c"Could not register trap handler");
            }
        }
        if (*V8_FLAGS.p()).experimental.to_bool() {
            // This message is printed to stderr so that it is also visible in
            // Clusterfuzz reports.
            rt::fprintf(
                *stderr.p(),
                c"V8 is running with experimental features enabled. Stability and security will suffer.\n".as_ptr(),
                rt::va!(),
            );
        }
        if (*V8_FLAGS.p()).test_only_unsafe.to_bool() {
            rt::fprintf(*stderr.p(), c"V8 is running with an unsupported configuration. Important subsystems are mocked or disabled, or unsupported features / modes are enabled. Bugs reported under this configuration will be considered invalid.\n".as_ptr(), rt::va!());
        }
        if (*V8_FLAGS.p()).developer_only_features.to_bool() {
            rt::fprintf(
                *stderr.p(),
                c"V8 is running with developer-only features enabled. Stability and security will suffer.\n".as_ptr(),
                rt::va!(),
            );
        }
        let mut isolate = Isolate::make(create_params);
        {
            let _scope = rt::scoped(IsolateScope::new(isolate));
            let console = make_garbage_collected_4::<*mut Isolate, D8Console, { CanContainMixins::Yes as i32 }>(
                CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate)),
                &raw mut isolate,
            );
            Self::initialize(isolate, console, true);
            rt::object!(data = PerIsolateData::construct(isolate));
            if (*V8_FLAGS.p()).sandbox_trap_fuzzing.to_bool() {
                rt::printf(c"Trap-based sandbox fuzzing is not available on this platform.".as_ptr(), rt::va!());
                OS::exit_process(1);
            }
            // Fuzzilli REPRL = read-eval-print-loop
            loop {
                result = 0;
                if (*SHELL_OPTIONS.p()).trace_enabled.to_bool() {
                    let trace_config: *mut TraceConfig;
                    if !ShellOptionsDisallowReassignment::<*const i8, false>::to_str(
                        &raw const (*SHELL_OPTIONS.p()).trace_config,
                    )
                    .is_null()
                    {
                        rt::object!(
                            OptionalI8UniqueArray,
                            trace_config_json_str =
                                Self::read_chars(ShellOptionsDisallowReassignment::<*const i8, false>::to_str(
                                    &raw const (*SHELL_OPTIONS.p()).trace_config
                                ))
                        );
                        if !OptionalI8UniqueArray::to_bool(trace_config_json_str) {
                            rt::printf(
                                c"Failed to read trace config from '%s'\n".as_ptr(),
                                rt::va!(ShellOptionsDisallowReassignment::<*const i8, false>::get(
                                    &raw const (*SHELL_OPTIONS.p()).trace_config
                                )),
                            );
                            OS::exit_process(1);
                        }
                        trace_config = create_trace_config_from_json(
                            isolate,
                            Vector::<i8>::from_span(<UniqueArray<i8>>::as_span(OptionalI8UniqueArray::arrow_mut_2(
                                trace_config_json_str,
                            ))),
                        );
                    } else {
                        trace_config = TraceConfig::create_default_trace_config();
                        if (*SHELL_OPTIONS.p()).enable_system_instrumentation.to_bool() {
                            TraceConfig::add_included_category(
                                trace_config,
                                c"disabled-by-default-v8.compile".as_ptr(),
                            );
                        }
                    }
                    TracingController::start_tracing(tracing_controller, trace_config);
                }
                let mut cpu_profiler = std::ptr::null_mut::<CpuProfiler>();
                if (*SHELL_OPTIONS.p()).cpu_profiler.to_bool() {
                    cpu_profiler = CpuProfiler::make(
                        isolate,
                        CpuProfilingNamingMode::DebugNaming,
                        CpuProfilingLoggingMode::LazyLogging,
                    );
                    {
                        rt::temp!(t, CpuProfilingOptions);
                        CpuProfiler::start_profiling_cpu_profiling_options(
                            cpu_profiler,
                            String::empty(isolate),
                            {
                                CpuProfilingOptions::construct(
                                    t.p(),
                                    CpuProfilingMode::LeafNodeLineNumbers,
                                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                                    0,
                                    MaybeLocal::<Context>::new(),
                                    CpuProfileSource::Unspecified,
                                );
                                t.live()
                            },
                            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                        );
                    }
                }
                if (*V8_FLAGS.p()).stress_runs.to_i32() > 0 {
                    ShellOptionsDisallowReassignment::<i32, false>::assign(
                        &raw mut (*SHELL_OPTIONS.p()).stress_runs,
                        (*V8_FLAGS.p()).stress_runs.to_i32(),
                    );
                    let mut i: i32 = 0;
                    while i < ShellOptionsDisallowReassignment::<i32, false>::to_i32(
                        &raw const (*SHELL_OPTIONS.p()).stress_runs,
                    ) {
                        rt::printf(
                            c"============ Run %d/%d ============\n".as_ptr(),
                            rt::va!(
                                i + 1,
                                ShellOptionsDisallowReassignment::<i32, false>::get(
                                    &raw const (*SHELL_OPTIONS.p()).stress_runs
                                )
                            ),
                        );
                        let is_last_run = i
                            == ShellOptionsDisallowReassignment::<i32, false>::to_i32(
                                &raw const (*SHELL_OPTIONS.p()).stress_runs,
                            )
                            .wrapping_sub(1);
                        let this_result =
                            Self::run_main(isolate, is_last_run, OptionalStringView::from_nullopt_t(NULLOPT));
                        if this_result != 0 {
                            result = this_result;
                            if !is_last_run {
                                join_all_worker_and_isolate_threads(isolate);
                            }
                            break;
                        }
                        i += 1;
                    }
                } else if !matches!(
                    ShellOptionsDisallowReassignment::<CodeCacheOptions, true>::to_code_cache_options(
                        &raw const (*SHELL_OPTIONS.p()).code_cache_options
                    ),
                    CodeCacheOptions::NoProduceCache
                ) {
                    // Park the main thread here in case the new isolate wants to perform
                    // a shared GC to prevent a deadlock.
                    LocalIsolate::execute_main_thread_while_parked::<MainClosure>(
                        isolate::Isolate::main_thread_local_isolate(isolate as *mut isolate::Isolate),
                        MainClosure { result: &raw mut result },
                    );
                    // Change the options to consume cache
                    ShellOptionsDisallowReassignment::<ScriptCompilerCompileOptions, true>::overwrite(
                        &raw mut (*SHELL_OPTIONS.p()).compile_options,
                        ScriptCompiler::CONSUME_CODE_CACHE,
                    );
                    ShellOptionsDisallowReassignment::<CodeCacheOptions, true>::overwrite(
                        &raw mut (*SHELL_OPTIONS.p()).code_cache_options,
                        CodeCacheOptions::NoProduceCache,
                    );
                    rt::printf(c"============ Run: Consume code cache ============\n".as_ptr(), rt::va!());
                    // Second run to consume the cache in current isolate
                    result =
                        Self::run_main(isolate, /* last_run= */ true, OptionalStringView::from_nullopt_t(NULLOPT));
                    ShellOptionsDisallowReassignment::<ScriptCompilerCompileOptions, true>::overwrite(
                        &raw mut (*SHELL_OPTIONS.p()).compile_options,
                        ScriptCompiler::NO_COMPILE_OPTIONS,
                    );
                } else if (*SHELL_OPTIONS.p()).bundle_reprl.to_bool() && !*FUZZILLI_REPRL.p() {
                    result = Self::run_bundle_reprl(isolate);
                } else {
                    result =
                        Self::run_main(isolate, /* last_run= */ true, OptionalStringView::from_nullopt_t(NULLOPT));
                }
                // Run interactive shell if explicitly requested or if no script has been
                // executed, but never on --test
                if Self::use_interactive_shell() {
                    Self::run_shell(isolate);
                }
                if (*SHELL_OPTIONS.p()).cpu_profiler.to_bool() {
                    let profile = CpuProfiler::stop_profiling(cpu_profiler, String::empty(isolate));
                    if (*SHELL_OPTIONS.p()).cpu_profiler_print.to_bool() {
                        let root = CpuProfile::get_top_down_root(profile) as *const ProfileNode;
                        ProfileNode::print(root, 0);
                    }
                    CpuProfile::delete(profile);
                    CpuProfiler::dispose(cpu_profiler);
                }
                if !*FUZZILLI_REPRL.p() {
                    break;
                }
            }
            // Shut down contexts and collect garbage.
            MapCachedData::clear_string(CACHED_CODE_MAP.p());
            PersistentBase::<Context>::reset(EVALUATION_CONTEXT.p() as *mut PersistentBase<Context>);
            PersistentBase::<Function>::reset(STRINGIFY_FUNCTION.p() as *mut PersistentBase<Function>);
            Self::reset_on_profile_end_listener(isolate);
            Self::collect_garbage(isolate);
        }
        Self::on_exit(isolate, true);
        // Delete the platform explicitly here to write the tracing output to the
        // tracing file.
        if (*SHELL_OPTIONS.p()).trace_enabled.to_bool() {
            TracingController::stop_tracing(tracing_controller);
        }
        *G_DEFAULT_PLATFORM.p() = std::ptr::null_mut::<Platform>();
        UniquePtrPlatform::reset_platform(G_PLATFORM.p(), std::ptr::null_mut::<Platform>());
        *ARRAY_BUFFER_ALLOCATOR.p() = std::ptr::null_mut::<ArrayBufferAllocator>();
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainClosure {
    pub result: *mut i32,
}

impl MainClosure {
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::printf(c"============ Run: Produce code cache ============\n".as_ptr(), rt::va!());
        // First run to produce the cache
        rt::object!(CreateParams, create_params2 = get_default_isolate_create_params());
        // Use a different hash seed.
        FlagValue::<usize>::overwrite(&raw mut (*V8_FLAGS.p()).hash_seed, (*V8_FLAGS.p()).hash_seed.to_usize() ^ 1337);
        let mut isolate2 = Isolate::make(create_params2);
        // Restore old hash seed.
        FlagValue::<usize>::overwrite(&raw mut (*V8_FLAGS.p()).hash_seed, (*V8_FLAGS.p()).hash_seed.to_usize() ^ 1337);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate2));
            let console2 = make_garbage_collected_4::<*mut Isolate, D8Console, { CanContainMixins::Yes as i32 }>(
                CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate2)),
                &raw mut isolate2,
            );
            Shell::initialize(isolate2, console2, true);
            rt::object!(data2 = PerIsolateData::construct(isolate2));
            *(*this).result =
                Shell::run_main(isolate2, /* last_run= */ false, OptionalStringView::from_nullopt_t(NULLOPT));
            Shell::reset_on_profile_end_listener(isolate2);
        }
        // D8WasmAsyncResolvePromiseTask may be still in the runner at
        // this point. We need to terminate the task runners before the
        // Isolate to avoid retaining stray tasks with v8::Global pointing
        // into a reclaimed Isolate.
        notify_isolate_shutdown(*G_DEFAULT_PLATFORM.p(), isolate2);
        Isolate::dispose(isolate2);
    }
}

#[cfg(feature = "shell")]
impl Call_2 for MainClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { MainClosure::call(this) }
}

#[cfg(feature = "shell")]
pub unsafe fn main_(argc: i32, argv: *mut *mut i8) -> i32 { Shell::main(argc, argv) }
