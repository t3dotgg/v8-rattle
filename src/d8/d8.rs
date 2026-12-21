// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/d8/d8.cc, src/d8/d8.h

use std::marker::PhantomData;
use std::ptr;
use crate::imports;
use crate::builtin::__va_list_tag;
use crate::copies::lib::istream::{getline_with_dlm, istream};
use crate::imports::{
    __errno_location, adjust_slot_span_ring, alloc_269, alloc_271, construct_15, construct_with_language, cout,
    dispose_47, enable_thread_cache_if_supported, ferror, fflush, fseek, ftell, fwrite, getcwd, init,
    init_configurable_pool, init_with_partition_options, mmap, mremap, munmap, open64, rewind, set_default,
    set_largest_cached_size, sigemptyset, stderr, stdin, stdout, strcmp, strerror, strncmp, write,
};
use crate::include::{v8_initialization, v8_microtask_queue, v8_platform, v8_primitive};
use crate::include::cppgc::allocation::make_garbage_collected_4;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, MessageLoopBehavior, PriorityMode};
use crate::include::libplatform::v8_tracing::{TraceBuffer, TraceConfig, TraceWriter, TracingController};
use crate::include::v8_array_buffer::{
    ArrayBuffer, ArrayBufferAllocator, ArrayBufferView, BackingStore, BackingStoreInitializationMode, SharedArrayBuffer,
};
use crate::include::v8_callbacks::{ModuleImportPhase, WasmAsyncSuccess};
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::{Data, FixedArray};
use crate::include::v8_debug::StackTrace;
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_external::{EXTERNAL_POINTER_TYPE_TAG_DEFAULT, External};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_inspector::{
    ClientTrustLevel, DeepSerializationResult, SessionPauseState, StringBuffer, StringView, V8ContextInfo, V8Inspector,
    V8InspectorChannel, V8InspectorClient, V8InspectorSession, V8StackTrace,
};
use crate::include::v8_internal::{MB, ManagedTypeId, ValueHelper};
use crate::include::v8_isolate::{
    AllowJavascriptExecutionScope, ContextDependants, CreateParams, Isolate, IsolateScope, MessageErrorLevel,
};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, Local, LocalVector, MaybeLocal, SealHandleScope};
use crate::include::v8_maybe::{Maybe, NewWithZone, just, nothing};
use crate::include::v8_message::{Message, ScriptOrigin, ScriptOriginOptions};
use crate::include::v8_microtask::MicrotasksPolicy;
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::{NONE, Object, READ_ONLY, SideEffectType};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::{
    Allocator, PageAllocator, PagePermissions, Platform, Task, TaskRunner, TaskVtable, VirtualAddressSpace,
};
use crate::include::v8_primitive::{
    Boolean, ExternalOneByteStringResource, Integer, NewStringType, Number, PrimitiveArray, String, Symbol, Utf8Value,
    WriteFlags, null, true_, undefined,
};
use crate::include::v8_profiler::{
    CpuProfileSource, CpuProfiler, CpuProfilingLoggingMode, CpuProfilingMode, CpuProfilingNamingMode,
    CpuProfilingOptions,
};
use crate::include::v8_promise::{Promise, PromiseRejectEvent, PromiseRejectMessage, PromiseResolver, PromiseState};
use crate::include::v8_sandbox::SandboxHardwareSupport;
use crate::include::v8_script::{
    BufferPolicy, CachedData, ExternalSourceStream, Module, NoCacheReason, Script, ScriptCompiler,
    ScriptCompilerCompileOptions, ScriptCompilerSource, ScriptStreamingTask, ScriptType, StreamedSource,
    StreamedSourceEncoding, UnboundScript,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_statistics::{MeasureMemoryDelegate, MeasureMemoryExecution, MeasureMemoryMode};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature};
use crate::include::v8_typed_array::Uint8Array;
use crate::include::v8_unwinder::StateTag;
use crate::include::v8_value::Value;
use crate::include::v8_value_serializer::{
    SharedImmutableArrayBufferMode, SharedValueConveyor, ValueDeserializer, ValueDeserializerDelegate, ValueSerializer,
    ValueSerializerDelegate,
};
use crate::include::v8_wasm::{CompiledWasmModule, WasmMemoryMapDescriptor, WasmModuleObject};
use crate::lib::algorithm::{__unwrap_iter_impl, copy_2, find_ptr_wrap_iter, find_ptr_wrap_iter_4, replace, sort};
use crate::lib::array::to_array;
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicBool, AtomicWorkerState, MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, __atomic_base,
    __cxx_atomic_base_impl, __cxx_atomic_impl, atomic,
};
use crate::lib::compare::strong_ordering;
use crate::lib::ctype::isspace;
use crate::lib::fstream::{ifstream, ofstream};
use crate::lib::functional::{equal_to, function_3};
use crate::lib::hash_table::{HashNodeStringBasicStringModule, __hash_iterator, ne_hash_const_iterator};
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::ios::{ios, ios_base, left_plain, right_plain};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::{
    MapCachedData, MapContextPair, MapFunction, MapIteratorModule, MapIteratorObject, MapModuleStringPair, MapObject,
    MapU32U32, eq_tree_const_iterator, ne,
};
use crate::lib::memory::{
    DefaultDeleteArray, NewWithIsolateAndToken, UniquePtrArray, allocator, default_delete, enable_shared_from_this,
    make_shared_with_arg, make_unique, make_unique_with_args_ref, make_unique_with_n, shared_ptr, unique_ptr,
};
use crate::lib::optional::{
    NULLOPT, OptionalContextScope, OptionalMoveBaseI8UniqueArray, OptionalScriptOrigin, OptionalSharedValueConveyor,
    OptionalStringBasicString, OptionalUtf8Value, __optional_destruct_base, __optional_storage_base, optional,
    optional_2, optional_3,
};
use crate::lib::ostream::{ostream, print_str, print_string, print_string_view};
use crate::lib::set::SetWorker;
use crate::lib::source_location::source_location;
use crate::lib::span::span;
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::stdlib::atoi;
use crate::lib::string::{
    CharTraitsI8, add_str, add_str_copy, add_string, add_string_copy, add_string_string_copy, eq_str, string,
};
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::utypes::U_ZERO_ERROR;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_alloc::PartitionAllocator;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_alloc_constants::MAX_EMPTY_SLOT_SPAN_RING_SIZE;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_root::PartitionOptions;
use crate::lib::third_party::partition_alloc::src::partition_alloc::shim::allocator_shim_default_dispatch_to_partition_alloc::{DEFAULT_PARTITION_INDEX,
configure_partitions_for_testing};
use crate::lib::third_party::partition_alloc::src::partition_alloc::thread_isolation::pkey::INVALID_PKEY_STATIC;
use crate::lib::tree::{TreeNodeU32U32, __tree_node};
use crate::lib::tuple::{IGNORE_STATIC, TuplePromise, get_copy_1_tuple, get_copy_2_2, get_mut_0};
use crate::lib::unordered_map::{
    CounterMap, UnorderedMapF64, UnorderedMapStringBasicStringString, UnorderedMapVoidVoid, __hash_map_iterator, eq,
};
use crate::lib::unordered_set::{UnorderedSetDynamicImportData, UnorderedSetUsize, UnorderedSetWorker};
use crate::lib::utility::{
    PairStringPairConstModule, PairStringPairConstObject, PairWorkerConst, make_pair_2, make_pair_4, pair,
};
use crate::lib::vector::{
    VectorArrayBuffer, VectorBackingStore, VectorSerializationData, VectorSharedArrayBuffer, VectorStringPairCounter,
    VectorStringPairGlobal, VectorWasmModuleObjectGlobal, vector,
};
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::stdio2::{fgets, fread};
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::opaque::ValueTypeContext;
use crate::src::api::api::Utils;
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::hashing::Hasher;
use crate::src::base::lazy_instance::LazyMutex;
use crate::src::base::logging::{
    check, check_2, check_3, check_4, check_5, check_eq, check_lt, check_not_null, check_null, fatal, unreachable,
    v8_fatal,
};
use crate::src::base::macros::{Use, round_up_usize, use_, use_2};
use crate::src::base::memcopy::mem_copy;
use crate::src::base::numerics::safe_conversions::checked_cast_i32_usize;
use crate::src::base::once::call_once;
use crate::src::base::platform::memory::{free, realloc};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{FileMode, MemoryMappedFile, OS, Thread, ThreadOptions, ThreadPriority};
use crate::src::base::platform::platform_posix::PosixMemoryMappedFile;
use crate::src::base::platform::time::{TimeConstants, TimeDelta, TimeTicks, add_time_ticks};
use crate::src::base::platform::wrappers::{fclose, fopen};
use crate::src::base::small_vector::NewWithObject;
use crate::src::base::strong_alias::{KeepFlag, ReportStatisticsMode};
use crate::src::base::sys_info::SysInfo;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_with_size};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{Vector, vector_of_2};
use crate::src::baseline::bytecode_offset_iterator::BytecodeOffsetIterator;
use crate::src::common::globals::{
    AllocationType, GarbageCollectionReason, MAX_INT, NativesFlag, REPLMode, construct_language_mode,
};
use crate::src::copies::lib::memory::{make_unique_bytecode_offset_iterator, make_unique_tracing_controller};
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::copies::lib::sstream::istringstream;
use crate::src::copies::lib::string::add_copy;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::d8::async_hooks_wrapper::AsyncHooks;
use crate::src::d8::copies::lib::memory;
use crate::src::d8::copies::lib::iterator::ostream_iterator;
use crate::src::d8::copies::lib::memory::{make_shared, make_unique_isize, make_unique_with_args_context};
use crate::src::d8::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_2_VALUE, SOURCE_LOCATION_IMPL_3_VALUE, SOURCE_LOCATION_IMPL_4_VALUE,
    SOURCE_LOCATION_IMPL_5_VALUE, SOURCE_LOCATION_IMPL_6_VALUE, SOURCE_LOCATION_IMPL_7_VALUE,
    SOURCE_LOCATION_IMPL_8_VALUE,
};
use crate::src::d8::copies::lib::unordered_map::UnorderedMapStringBasicStringModule;
use crate::src::d8::copies::src::base::hashing::hash_combine;
use crate::src::d8::copies::src::base::logging::{cmp_eq_impl, cmp_ne_impl};
use crate::src::d8::copies::src::tracing::trace_event::add_trace_event_with_timestamp;
use crate::src::d8::d8_console::D8Console;
use crate::src::d8::d8_js::STRINGIFY_SOURCE;
use crate::src::d8::d8_platforms::{
    PROCESS_GLOBAL_PREDICTABLE_PLATFORM_WORKER_TASK_QUEUE, make_delayed_tasks_platform, make_predictable_platform,
};
use crate::src::debug::debug_interface;
use crate::src::debug::debug_interface::{
    Coverage, CoverageBlockData, CoverageFunctionData, CoverageScriptData, DEBUG_DELEGATE_VTABLE, DebugDelegate,
    set_console_delegate, set_debug_delegate,
};
use crate::src::debug::interface_types::CoverageMode;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::isolate;
use crate::src::execution::execution::{Execution, MessageHandling};
use crate::src::execution::isolate::{SaveAndSwitchContext, StackLimitCheck};
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::{ExitBehavior, FlagList, HelpOptions, V8_FLAGS};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleModuleEmbedderData, DirectHandleWorker, Handle, Handle_2, handle,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::heap::{EmbedderStackStateOrigin, EmbedderStackStateScope};
use crate::src::heap::parked_scope::{ParkedMutexGuard, ParkedScope, ParkingSemaphore};
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::libplatform::default_platform::{
    new_default_platform, new_single_threaded_default_platform, notify_isolate_shutdown, pump_message_loop,
    run_idle_tasks,
};
use crate::src::logging::log_file::LogFile;
use crate::src::logging::tracing_flags::TracingFlags;
use crate::src::objects::{contexts, fixed_array, objects, script};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array_base::MAX_FIXED_ARRAY_CAPACITY;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::{
    HeapObject, is_js_bound_function_heap_object, is_js_function_or_bound_function_or_wrapped_function_heap_object,
    is_js_global_proxy_heap_object, is_js_wrapped_function_heap_object,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::{
    JSBoundFunction, JSFunction, JSFunctionOrBoundFunctionOrWrappedFunction, JSWrappedFunction,
};
use crate::src::objects::js_objects::{JSGlobalProxy, JSReceiver};
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr, TypeIdForManaged};
use crate::src::objects::object_predicates::{is_heap_object, is_smi_object};
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::{Tagged, TaggedUnion};
use crate::src::objects::union::JSCallable;
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parsing::parse_program;
use crate::src::profiler::profile_generator::ProfileNode;
use crate::src::runtime::runtime::G_NUM_ISOLATES_FOR_TESTING;
use crate::src::sandbox::hardware_support::hardware_sandboxing_disabled_or_supports_signal_delivery_in_sandbox;
use crate::src::sandbox::sandbox::Sandbox;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::snapshot::snapshot::Snapshot;
use crate::src::strings::owning_external_string_resource::OwningExternalOneByteStringResource;
use crate::src::tasks::cancelable_task::{CancelableTask, CancelableTaskManager};
use crate::src::tracing::trace_event;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS, NO_ID,
    TraceEventHelper, TraceID,
};
use crate::src::utils::allocation::{allocate_page_size, str_dup};
use crate::src::utils::utils::{printf, read_file_io_file};
use crate::src::wasm::wasm_objects;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_js::WasmJs;
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_serialization::{WasmSerializer, deserialize_native_module};
use crate::third_party::libc__::src::src::string::to_string;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::api::api::validate_callback_info_boolean, src::api::api::validate_callback_info_value,
    src::api::api::validate_callback_info_value_property_callback_info,
};

// For V8_ENABLE_HARDWARE_WATCHPOINT_SUPPORT.

#[inline]
pub unsafe fn throw_error<const N_2: i32, const N: usize>(
    isolate: Ptr<Isolate>,
    message: Ptr<[i8; N]>,
) -> Local<Value> {
    if isolate.is_execution_terminating() {
        return Local::from_local_primitive(undefined(isolate));
    }
    isolate.throw_error::<N_2, _>(message)
}

#[inline]
pub unsafe fn truncate_for_error(message: string_view) -> string_view {
    let max_error_message_length: usize = 1024;
    message.substr_i8(0, max_error_message_length)
}

#[inline]
pub unsafe fn truncate_for_error_str(message: Ptr<i8>) -> string_view {
    let max_error_message_length: usize = 1024;
    let end = CharTraitsI8::find_2(message, max_error_message_length, 0);
    let length: usize = if !end.is_null() { rt::ptr_diff(end, message) as usize } else { max_error_message_length };
    string_view::with_value(message, length)
}

#[inline]
pub unsafe fn throw_error_string_view(isolate: Ptr<Isolate>, mut message: string_view) -> Local<Value> {
    if isolate.is_execution_terminating() {
        return Local::from_local_primitive(undefined(isolate));
    }
    message = truncate_for_error(message);
    let exception =
        Ptr::to(&mut String::new_from_utf8(isolate, message.data(), NewStringType::Normal, message.length() as i32))
            .to_local_checked();
    isolate.throw_error_string(exception)
}

#[inline]
pub unsafe fn throw_error_string(isolate: Ptr<Isolate>, message: Local<String>) -> Local<Value> {
    if isolate.is_execution_terminating() {
        return Local::from_local_primitive(undefined(isolate));
    }
    isolate.throw_error_string(message)
}

#[inline]
pub unsafe fn throw_exception(isolate: Ptr<Isolate>, exception: Local<Value>) -> Local<Value> {
    if isolate.is_execution_terminating() {
        return Local::from_local_primitive(undefined(isolate));
    }
    isolate.throw_exception(exception)
}

/// Converts a v8::Value to a UTF-8 string safely.
/// Unlike v8::String::Utf8Value, this does not swallow user exceptions or
/// terminate silently on string conversion failure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafeUtf8Value {
    pub str_: Local<String>,
    pub utf8: OptionalUtf8Value,
}

impl SafeUtf8Value {
    #[inline]
    pub unsafe fn destroy(&self) { self.utf8.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, value: Local<Value>) {
        self.construct_with_context(isolate, isolate.get_current_context(), value);
    }

    #[inline]
    pub unsafe fn construct_with_context(
        &self,
        mut isolate: Ptr<Isolate>,
        context: Local<Context>,
        value: Local<Value>,
    ) {
        self.m().str_ = Local::<String>::new();
        self.m().utf8 = OptionalUtf8Value::new();
        if value.base.is_empty() {
            return;
        }
        if value.to_string(context).to_local(self.str_.p()) {
            self.utf8.emplace(isolate.p(), self.str_.p());
        }
    }

    #[inline]
    pub unsafe fn is_valid(&self) -> bool {
        __optional_storage_base::<Utf8Value, __optional_destruct_base<Utf8Value>>::has_value(&self.utf8.base)
    }

    #[inline]
    pub unsafe fn to_bool(&self) -> bool { self.is_valid() }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<i8> {
        if self.is_valid() { (*self.utf8.deref_mut()).deref_mut() } else { Ptr::null() }
    }

    #[inline]
    pub unsafe fn length(&self) -> usize { if self.is_valid() { self.utf8.arrow().length() } else { 0 } }

    #[inline]
    pub unsafe fn string(&self) -> Local<String> { self.str_ }
}

impl rt::Destroy for SafeUtf8Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut SafeUtf8Value) { SafeUtf8Value::destroy(&*this) }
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
    pub count: atomic<i32, __atomic_base<i32>>,
    pub sample_total: atomic<i32, __atomic_base<i32>>,
    pub is_histogram: bool,
    pub name: [i8; Counter::MAX_NAME_SIZE as usize],
}

impl Counter {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            count: atomic::new(),
            sample_total: atomic::new(),
            is_histogram: false,
            name: [0; Self::MAX_NAME_SIZE as usize],
        }
    }

    pub const MAX_NAME_SIZE: i32 = 64;

    /// TODO(12482): Return pointer to an atomic.
    #[inline]
    pub unsafe fn ptr(&self) -> Ptr<i32> { self.count.p().cast() }

    #[inline]
    pub unsafe fn count(&self) -> i32 { self.count.load(MEMORY_ORDER_RELAXED) }

    #[inline]
    pub unsafe fn sample_total(&self) -> i32 { self.sample_total.load(MEMORY_ORDER_RELAXED) }

    #[inline]
    pub unsafe fn is_histogram(&self) -> bool { self.is_histogram }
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
    pub thread: Ptr<Thread>,
    pub terminate: AtomicBool,
    pub argv: Ptr<Ptr<i8>>,
    pub begin_offset: i32,
    pub end_offset: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceGroupIsolateThread {
    pub base: Thread,
    pub group: Ptr<SourceGroup>,
}

rt::derives!(SourceGroupIsolateThread, base: Thread);

impl SourceGroupIsolateThread {
    #[inline]
    pub unsafe fn run(&self) { self.group.execute_in_thread(); }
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
    pub unsafe fn construct(&self) {
        self.next_semaphore.construct(0);
        self.done_semaphore.construct(0);
        self.m().thread = Ptr::null();
        self.m().terminate = AtomicBool::from_value(false);
        self.m().argv = Ptr::null();
        self.m().begin_offset = 0;
        self.m().end_offset = 0;
    }

    #[inline]
    pub unsafe fn begin(&self, argv: Ptr<Ptr<i8>>, offset: i32) {
        self.m().argv = argv;
        self.m().begin_offset = offset;
    }

    #[inline]
    pub unsafe fn end(&self, offset: i32) { self.m().end_offset = offset; }
}

impl SourceGroupIsolateThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }
}

pub static SOURCE_GROUP_ISOLATE_THREAD_VTABLE: rt::Const<(rt::VTable<SourceGroupIsolateThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SourceGroupIsolateThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },));

impl rt::Destroy for SourceGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourceGroup) { SourceGroup::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializationData {
    pub data: unique_ptr<u8, DataDeleter>,
    pub size: usize,
    pub backing_stores: VectorBackingStore,
    pub sab_backing_stores: VectorBackingStore,
    pub shared_immutable_backing_stores: VectorBackingStore,
    pub compiled_wasm_modules: vector<CompiledWasmModule, allocator<CompiledWasmModule>>,
    pub shared_value_conveyor: OptionalSharedValueConveyor,
}

impl SerializationData {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.shared_value_conveyor.destroy();
        self.compiled_wasm_modules.destroy_2();
        self.shared_immutable_backing_stores.destroy_2();
        self.sab_backing_stores.destroy_2();
        self.backing_stores.destroy_2();
        self.data.destroy::<(), (), (), ()>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataDeleter {
    pub _empty: u8,
}

impl DataDeleter {
    #[inline]
    pub unsafe fn call(self, p: Ptr<u8>) { free(p.cast()); }
}

impl SerializationData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            data: unique_ptr::new(),
            size: 0,
            backing_stores: VectorBackingStore::new(),
            sab_backing_stores: VectorBackingStore::new(),
            shared_immutable_backing_stores: VectorBackingStore::new(),
            compiled_wasm_modules: vector::new(),
            shared_value_conveyor: OptionalSharedValueConveyor::new(),
        }
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<u8> { self.data.get() }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.size }

    #[inline]
    pub unsafe fn backing_stores(&self) -> Ptr<VectorBackingStore> { self.backing_stores.p() }

    #[inline]
    pub unsafe fn sab_backing_stores(&self) -> Ptr<VectorBackingStore> { self.sab_backing_stores.p() }

    #[inline]
    pub unsafe fn compiled_wasm_modules(&self) -> Ptr<vector<CompiledWasmModule, allocator<CompiledWasmModule>>> {
        self.compiled_wasm_modules.p()
    }

    #[inline]
    pub unsafe fn shared_immutable_backing_stores(&self) -> Ptr<VectorBackingStore> {
        self.shared_immutable_backing_stores.p()
    }

    #[inline]
    pub unsafe fn shared_value_conveyor(&self) -> Ptr<OptionalSharedValueConveyor> { self.shared_value_conveyor.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializationDataQueue {
    pub mutex: Mutex,
    pub data: VectorSerializationData,
}

impl SerializationDataQueue {
    #[inline]
    pub unsafe fn construct(&self) {
        self.mutex.construct();
        self.m().data = VectorSerializationData::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.data.destroy_2();
        self.mutex.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worker {
    pub base: enable_shared_from_this<Worker>,
    pub out_semaphore: ParkingSemaphore,
    pub out_queue: SerializationDataQueue,
    pub thread: Ptr<Thread>,
    pub script: Ptr<i8>,
    pub state: AtomicWorkerState,
    pub is_joined: bool,
    /// For signalling that the worker has started.
    pub started_semaphore: ParkingSemaphore,
    /// For posting tasks to the worker
    pub task_runner: shared_ptr<TaskRunner>,
    pub task_manager: Ptr<CancelableTaskManager>,
    /// Protects reading / writing task_runner. (The TaskRunner itself doesn't
    /// need locking, but accessing the Worker's data member does.)
    pub worker_mutex: Mutex,
    /// The isolate should only be accessed by the worker itself, or when holding
    /// the worker_mutex and after checking the worker state.
    pub isolate: Ptr<Isolate>,
    pub parent_isolate: Ptr<Isolate>,
    pub parent_task_runner: shared_ptr<TaskRunner>,
    /// Only accessed by the worker thread.
    pub context: Global<Context>,
}

rt::derives!(Worker, base: enable_shared_from_this<Worker>);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WorkerState {
    Ready,
    PrepareRunning,
    Running,
    Terminating,
    Terminated,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerThread {
    pub base: SandboxableThread,
    pub worker: shared_ptr<Worker>,
}

rt::derives!(WorkerThread, base: SandboxableThread);

impl WorkerThread {
    #[inline]
    pub unsafe fn construct(&self, mut worker: shared_ptr<Worker>, priority: ThreadPriority) {
        let _worker = rt::guard(worker.p());
        SandboxableThread::construct(
            self,
            Ptr::to(&mut ThreadOptions::with_name_and_priority(c"WorkerThread".p(), priority, 0)),
        );
        self.m().vptr = Ptr::new(rt::table!(WORKER_THREAD_VTABLE));
        self.m().worker = shared_ptr::new_move(worker.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerThreadVtable {
    pub destroy: unsafe fn(*mut WorkerThread),
    pub delete: unsafe fn(*mut WorkerThread),
    pub run: unsafe fn(*mut WorkerThread),
    pub notify_started_and_dispatch: unsafe fn(*mut WorkerThread),
    pub dispatch: unsafe fn(*mut WorkerThread),
}

impl Worker {
    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::D8Worker;
}

impl WorkerThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<WorkerThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WORKER_THREAD_VTABLE));
        self.worker.destroy();
        SandboxableThread::destroy(self);
    }
}

pub static WORKER_THREAD_VTABLE: rt::Const<(rt::VTable<WorkerThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WorkerThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
    },
},));

impl Worker {
    pub unsafe fn post_message_out_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::post_message_out(Ptr::new(p0))
    }

    pub unsafe fn import_scripts_plain(p0: *const FunctionCallbackInfo<Value>) { Self::import_scripts(Ptr::new(p0)) }

    pub unsafe fn close_plain(p0: *const FunctionCallbackInfo<Value>) { Self::close(Ptr::new(p0)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Realm {
    pub context: Global<Context>,
}

impl Realm {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.context.construct_move(other.context.p()); }

    #[inline]
    pub unsafe fn destroy(&self) { self.context.destroy(); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, ctx: Ptr<Global<Context>>) -> Self {
        Self { context: Global::with_isolate_persistent_base(isolate, ctx.cast()) }
    }

    #[inline]
    pub unsafe fn new_local(isolate: Ptr<Isolate>, ctx: Local<Context>) -> Self {
        Self { context: Global::with_isolate(isolate, ctx) }
    }
}

rt::forward!(Realm as NewWithObject<Ptr<Isolate>, Ptr<Global<Context>>>: new(isolate: Ptr<Isolate>, ctx: Ptr<Global<Context>>) -> Self = Self::new);
rt::forward!(Realm as NewWithObject<Ptr<Isolate>, Local<Context>>: new(isolate: Ptr<Isolate>, ctx: Local<Context>) -> Self = Self::new_local);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerIsolateData {
    pub isolate: Ptr<Isolate>,
    pub realm_current: i32,
    pub realm_switch: i32,
    pub realms: vector<Realm, allocator<Realm>>,
    pub realm_shared: Global<Value>,
    pub ignore_unhandled_promises: bool,
    pub unhandled_promises: vector<TuplePromise, allocator<TuplePromise>>,
    pub realm_stack: vector<i32, allocator<i32>>,
    pub async_hooks_wrapper: Ptr<AsyncHooks>,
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
    pub worker_message_callbacks: MapContextPair,
    pub performance_mark_map: UnorderedMapF64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RealmScope {
    pub data: Ptr<PerIsolateData>,
}

impl rt::Destroy for RealmScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut RealmScope) { RealmScope::destroy(&*this) }
}

/// Contrary to RealmScope (which creates a new Realm), ExplicitRealmScope
/// allows for entering an existing Realm, as specified by its index.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitRealmScope {
    pub data: Ptr<PerIsolateData>,
    pub realm: Local<Context>,
    pub index: i32,
    pub previous_index: i32,
}

impl rt::Destroy for ExplicitRealmScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExplicitRealmScope) { ExplicitRealmScope::destroy(&*this) }
}

impl PerIsolateData {
    #[inline]
    pub unsafe fn get(isolate: Ptr<Isolate>) -> Ptr<Self> { isolate.get_data(0).cast() }

    #[inline]
    pub unsafe fn get_async_hooks(&self) -> Ptr<AsyncHooks> { self.async_hooks_wrapper }

    pub const MAIN_REALM_INDEX: i32 = 0;
}

impl rt::Destroy for PerIsolateData {
    #[inline(always)]
    unsafe fn destroy(this: *mut PerIsolateData) { PerIsolateData::destroy(&*this) }
}

#[inline]
pub unsafe fn report_flag_error(format: Ptr<i8>, name: Ptr<i8>) {
    if *EXIT_ON_FLAG_CONTRADICTIONS.p() {
        OS::print_error(format, rt::va!(name));
        OS::print_error(c"\n".p(), rt::va!());
        OS::exit_process(-1)
    } else {
        fatal!(format, name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellOptions {
    pub can_block: DisallowReassignment<bool, true>,
    pub d8_path: DisallowReassignment<Ptr<i8>, false>,
    pub cwd: DisallowReassignment<string, false>,
    pub post_filtering_cwd_index: i32,
    pub fuzzilli_coverage_statistics: DisallowReassignment<bool, true>,
    pub fuzzilli_enable_builtins_coverage: DisallowReassignment<bool, true>,
    pub send_idle_notification: DisallowReassignment<bool, true>,
    pub invoke_weak_callbacks: DisallowReassignment<bool, true>,
    pub omit_quit: DisallowReassignment<bool, true>,
    pub wait_for_background_tasks: DisallowReassignment<bool, true>,
    pub simulate_errors: DisallowReassignment<bool, true>,
    /// Whether d8 disposes of its isolate and of V8 when it ends. Leak checkers and
    /// builds that count what runs need that, and so do some of V8's flags, which
    /// write their output then.
    pub dispose_at_exit: DisallowReassignment<bool, true>,
    pub stress_runs: DisallowReassignment<i32, false>,
    pub interactive_shell: DisallowReassignment<bool, true>,
    pub test_shell: bool,
    pub expected_to_throw: DisallowReassignment<bool, true>,
    pub no_fail: DisallowReassignment<bool, true>,
    pub dump_counters: DisallowReassignment<bool, true>,
    pub dump_counters_nvp: DisallowReassignment<bool, true>,
    pub dump_system_memory_stats: DisallowReassignment<bool, true>,
    pub ignore_unhandled_promises: DisallowReassignment<bool, true>,
    /// This flag enables a bare-bones InspectorClient implementation in the shell.
    /// It is only a harness for basic tests in `test/debugger`, and not shipped
    /// in production. `test/inspector` uses the `inspector-test` binary instead.
    pub enable_inspector: DisallowReassignment<bool, true>,
    pub num_isolates: i32,
    pub compile_options: DisallowReassignment<ScriptCompilerCompileOptions, true>,
    pub code_cache_options: DisallowReassignment<CodeCacheOptions, true>,
    pub streaming_compile: DisallowReassignment<bool, true>,
    pub isolate_sources: DisallowReassignment<Ptr<SourceGroup>, false>,
    pub icu_data_file: DisallowReassignment<Ptr<i8>, false>,
    pub icu_locale: DisallowReassignment<Ptr<i8>, false>,
    pub snapshot_blob: DisallowReassignment<Ptr<i8>, false>,
    pub trace_enabled: DisallowReassignment<bool, true>,
    pub trace_path: DisallowReassignment<Ptr<i8>, false>,
    pub trace_config: DisallowReassignment<Ptr<i8>, false>,
    pub lcov_file: DisallowReassignment<Ptr<i8>, false>,
    /// Allow linux perf to be started and stopped by performance.mark and
    /// performance.measure, respectively.
    pub scope_linux_perf_to_mark_measure: DisallowReassignment<bool, true>,
    pub perf_ctl_fd: DisallowReassignment<i32, false>,
    pub perf_ack_fd: DisallowReassignment<i32, false>,
    pub disable_in_process_stack_traces: DisallowReassignment<bool, true>,
    pub read_from_tcp_port: DisallowReassignment<i32, false>,
    pub enable_os_system: DisallowReassignment<bool, true>,
    pub apply_priority: DisallowReassignment<bool, true>,
    pub thread_pool_size: DisallowReassignment<i32, false>,
    pub stress_delay_tasks: DisallowReassignment<bool, true>,
    pub arguments: vector<Ptr<i8>, allocator<Ptr<i8>>>,
    pub include_arguments: DisallowReassignment<bool, true>,
    pub cpu_profiler: DisallowReassignment<bool, true>,
    pub cpu_profiler_print: DisallowReassignment<bool, true>,
    pub fuzzy_module_file_extensions: DisallowReassignment<bool, true>,
    pub enable_system_instrumentation: DisallowReassignment<bool, true>,
    pub enable_etw_stack_walking: DisallowReassignment<bool, true>,
    /// Applies to JSON deserialization.
    pub stress_deserialize: DisallowReassignment<bool, true>,
    pub compile_only: DisallowReassignment<bool, true>,
    pub repeat_compile: DisallowReassignment<i32, false>,
    pub wasm_trap_handler: DisallowReassignment<bool, true>,
    pub expose_fast_api: DisallowReassignment<bool, true>,
    pub max_serializer_memory: DisallowReassignment<usize, false>,
    pub bundle: DisallowReassignment<bool, true>,
    pub bundle_reprl: DisallowReassignment<bool, true>,
}

impl ShellOptions {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().can_block = DisallowReassignment::<bool, true>::new(c"can_block".p(), true);
        self.m().d8_path = DisallowReassignment::<Ptr<i8>, false>::new(c"d8-path".p(), Ptr::new(rt::EMPTY.as_ptr()));
        self.m().cwd = {
            DisallowReassignment::<string, false>::new_string(
                c"C".p(),
                Ptr::to(
                    &mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0,
                ),
            )
        };
        self.m().post_filtering_cwd_index = -1;
        self.m().fuzzilli_coverage_statistics =
            DisallowReassignment::<bool, true>::new(c"fuzzilli-coverage-statistics".p(), false);
        self.m().fuzzilli_enable_builtins_coverage =
            DisallowReassignment::<bool, true>::new(c"fuzzilli-enable-builtins-coverage".p(), false);
        self.m().send_idle_notification = DisallowReassignment::<bool, true>::new(c"send-idle-notification".p(), false);
        self.m().invoke_weak_callbacks = DisallowReassignment::<bool, true>::new(c"invoke-weak-callbacks".p(), false);
        self.m().omit_quit = DisallowReassignment::<bool, true>::new(c"omit-quit".p(), false);
        self.m().wait_for_background_tasks =
            DisallowReassignment::<bool, true>::new(c"wait-for-background-tasks".p(), true);
        self.m().simulate_errors = DisallowReassignment::<bool, true>::new(c"simulate-errors".p(), false);
        self.m().dispose_at_exit = DisallowReassignment::<bool, true>::new(c"dispose-at-exit".p(), false);
        self.m().stress_runs = DisallowReassignment::<i32, false>::new(c"stress-runs".p(), 1);
        self.m().interactive_shell = DisallowReassignment::<bool, true>::new(c"shell".p(), false);
        self.m().test_shell = false;
        self.m().expected_to_throw = DisallowReassignment::<bool, true>::new(c"throws".p(), false);
        self.m().no_fail = DisallowReassignment::<bool, true>::new(c"no-fail".p(), false);
        self.m().dump_counters = DisallowReassignment::<bool, true>::new(c"dump-counters".p(), false);
        self.m().dump_counters_nvp = DisallowReassignment::<bool, true>::new(c"dump-counters-nvp".p(), false);
        self.m().dump_system_memory_stats =
            DisallowReassignment::<bool, true>::new(c"dump-system-memory-stats".p(), false);
        self.m().ignore_unhandled_promises =
            DisallowReassignment::<bool, true>::new(c"ignore-unhandled-promises".p(), false);
        self.m().enable_inspector = DisallowReassignment::<bool, true>::new(c"enable-inspector".p(), false);
        self.m().num_isolates = 1;
        self.m().compile_options = DisallowReassignment::<ScriptCompilerCompileOptions, true>::new(
            c"cache".p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
        );
        self.m().code_cache_options =
            DisallowReassignment::<CodeCacheOptions, true>::new(c"cache".p(), CodeCacheOptions::NoProduceCache);
        self.m().streaming_compile = DisallowReassignment::<bool, true>::new(c"streaming-compile".p(), false);
        self.m().isolate_sources =
            DisallowReassignment::<Ptr<SourceGroup>, false>::new(c"isolate-sources".p(), Ptr::null());
        self.m().icu_data_file = DisallowReassignment::<Ptr<i8>, false>::new(c"icu-data-file".p(), Ptr::null());
        self.m().icu_locale = DisallowReassignment::<Ptr<i8>, false>::new(c"icu-locale".p(), Ptr::null());
        self.m().snapshot_blob = DisallowReassignment::<Ptr<i8>, false>::new(c"snapshot_blob".p(), Ptr::null());
        self.m().trace_enabled = DisallowReassignment::<bool, true>::new(c"trace-enabled".p(), false);
        self.m().trace_path = DisallowReassignment::<Ptr<i8>, false>::new(c"trace-path".p(), Ptr::null());
        self.m().trace_config = DisallowReassignment::<Ptr<i8>, false>::new(c"trace-config".p(), Ptr::null());
        self.m().lcov_file = DisallowReassignment::<Ptr<i8>, false>::new(c"lcov".p(), Ptr::null());
        self.m().scope_linux_perf_to_mark_measure =
            DisallowReassignment::<bool, true>::new(c"scope-linux-perf-to-mark-measure".p(), false);
        self.m().perf_ctl_fd = DisallowReassignment::<i32, false>::new(c"perf-ctl-fd".p(), -1);
        self.m().perf_ack_fd = DisallowReassignment::<i32, false>::new(c"perf-ack-fd".p(), -1);
        self.m().disable_in_process_stack_traces =
            DisallowReassignment::<bool, true>::new(c"disable-in-process-stack-traces".p(), false);
        self.m().read_from_tcp_port = DisallowReassignment::<i32, false>::new(c"read-from-tcp-port".p(), -1);
        self.m().enable_os_system = DisallowReassignment::<bool, true>::new(c"enable-os-system".p(), false);
        self.m().apply_priority = DisallowReassignment::<bool, true>::new(c"apply-priority".p(), true);
        self.m().thread_pool_size = DisallowReassignment::<i32, false>::new(c"thread-pool-size".p(), 0);
        self.m().stress_delay_tasks = DisallowReassignment::<bool, true>::new(c"stress-delay-tasks".p(), false);
        self.m().arguments = vector::<Ptr<i8>, allocator<Ptr<i8>>>::new();
        self.m().include_arguments = DisallowReassignment::<bool, true>::new(c"arguments".p(), true);
        self.m().cpu_profiler = DisallowReassignment::<bool, true>::new(c"cpu-profiler".p(), false);
        self.m().cpu_profiler_print = DisallowReassignment::<bool, true>::new(c"cpu-profiler-print".p(), false);
        self.m().fuzzy_module_file_extensions =
            DisallowReassignment::<bool, true>::new(c"fuzzy-module-file-extensions".p(), true);
        self.m().enable_system_instrumentation =
            DisallowReassignment::<bool, true>::new(c"enable-system-instrumentation".p(), false);
        self.m().enable_etw_stack_walking =
            DisallowReassignment::<bool, true>::new(c"enable-etw-stack-walking".p(), false);
        self.m().stress_deserialize = DisallowReassignment::<bool, true>::new(c"stress-deserialize".p(), false);
        self.m().compile_only = DisallowReassignment::<bool, true>::new(c"compile-only".p(), false);
        self.m().repeat_compile = DisallowReassignment::<i32, false>::new(c"repeat-compile".p(), 1);
        self.m().wasm_trap_handler = DisallowReassignment::<bool, true>::new(c"wasm-trap-handler".p(), true);
        self.m().expose_fast_api = DisallowReassignment::<bool, true>::new(c"expose-fast-api".p(), false);
        self.m().max_serializer_memory =
            DisallowReassignment::<usize, false>::new(c"max-serializer-memory".p(), (1 * MB) as usize);
        self.m().bundle = DisallowReassignment::<bool, true>::new(c"bundle".p(), false);
        self.m().bundle_reprl = DisallowReassignment::<bool, true>::new(c"bundle-reprl".p(), false);
    }
}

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
pub struct DisallowReassignment<T, const ALLOW_IDENTICAL_ASSIGNMENT: bool> {
    pub name: Ptr<i8>,
    pub value: T,
    pub default_value: T,
    pub specified: bool,
}

impl<T: Copy, const ALLOW_IDENTICAL_ASSIGNMENT: bool> DisallowReassignment<T, ALLOW_IDENTICAL_ASSIGNMENT> {
    #[inline]
    pub unsafe fn new(name: Ptr<i8>, value: T) -> Self { Self { name, value, default_value: value, specified: false } }

    #[inline]
    pub unsafe fn to_value(&self) -> T { self.value }

    #[inline]
    pub unsafe fn overwrite(&self, value: T) { self.m().value = value; }

    #[inline]
    pub unsafe fn reset(&self) {
        self.m().value = self.default_value;
        self.m().specified = false;
    }
}

impl DisallowReassignment<string, false> {
    #[inline]
    pub unsafe fn new_string(name: Ptr<i8>, value: Ptr<string>) -> Self {
        Self { name, value: string::new_copy(value), default_value: string::new_copy(value), specified: false }
    }

    #[inline]
    pub unsafe fn to_string(&self, ret: Ptr<string>) { *ret.m() = string::new_copy(self.value.p()); }

    #[inline]
    pub unsafe fn assign_string(&self, value: Ptr<string>) -> Ptr<Self> {
        if *CHECK_D8_FLAG_CONTRADICTIONS.p() {
            if self.specified {
                report_flag_error(c"Repeated specification of d8 flag --%s".p(), self.name);
            }
        }
        self.value.assign_str_str_2(value);
        self.m().specified = true;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.default_value.destroy();
        self.value.destroy();
    }
}

impl DisallowReassignment<bool, true> {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.value }

    #[inline]
    pub unsafe fn assign(&self, value: bool) -> Ptr<Self> {
        if *CHECK_D8_FLAG_CONTRADICTIONS.p() {
            if self.specified && self.value != value {
                report_flag_error(c"Contradictory values for d8 flag --%s".p(), self.name);
            }
        }
        self.m().value = value;
        self.m().specified = true;
        self.p()
    }

    #[inline]
    pub unsafe fn was_specified(self) -> bool { self.specified }

    #[inline]
    pub unsafe fn name(self) -> Ptr<i8> { self.name }
}

impl<T: Copy> DisallowReassignment<T, false> {
    #[inline]
    pub unsafe fn get(&self) -> T { self.value }

    #[inline]
    pub unsafe fn assign(&self, value: T) -> Ptr<Self> {
        if *CHECK_D8_FLAG_CONTRADICTIONS.p() {
            if self.specified {
                report_flag_error(c"Repeated specification of d8 flag --%s".p(), self.name);
            }
        }
        self.m().value = value;
        self.m().specified = true;
        self.p()
    }

    #[inline]
    pub unsafe fn was_specified(&self) -> bool { self.specified }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<i8> { self.name }
}

impl DisallowReassignment<ScriptCompilerCompileOptions, true> {
    #[inline]
    pub unsafe fn assign(&self, value: ScriptCompilerCompileOptions) -> Ptr<Self> {
        if *CHECK_D8_FLAG_CONTRADICTIONS.p() {
            if self.specified && self.value != value {
                report_flag_error(c"Contradictory values for d8 flag --%s".p(), self.name);
            }
        }
        self.m().value = value;
        self.m().specified = true;
        self.p()
    }
}

impl DisallowReassignment<CodeCacheOptions, true> {
    #[inline]
    pub unsafe fn assign(&self, value: CodeCacheOptions) -> Ptr<Self> {
        if *CHECK_D8_FLAG_CONTRADICTIONS.p() {
            if self.specified && self.value != value {
                report_flag_error(c"Contradictory values for d8 flag --%s".p(), self.name);
            }
        }
        self.m().value = value;
        self.m().specified = true;
        self.p()
    }
}

impl ShellOptions {
    #[inline]
    pub unsafe fn destroy(&self) {
        let p = self.isolate_sources.to_value();
        if !p.is_null() {
            rt::destroy_array(p, rt::array_count(p));
            rt::operator_delete_array(rt::array_room(p));
        }
        self.arguments.destroy();
        self.cwd.destroy();
    }
}

impl rt::Destroy for ShellOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShellOptions) { ShellOptions::destroy(&*this) }
}

rt::forward!(DisallowReassignment<bool, true> as WasSpecified: was_specified(self) -> bool = Self::was_specified);

impl<T: Copy> WasSpecified for DisallowReassignment<T, false> {
    #[inline(always)]
    unsafe fn was_specified(&self) -> bool { DisallowReassignment::<T, false>::was_specified(self) }
}

rt::forward!(DisallowReassignment<bool, true> as Name: name(self) -> Ptr<i8> = Self::name);

impl<T: Copy> Name for DisallowReassignment<T, false> {
    #[inline(always)]
    unsafe fn name(&self) -> Ptr<i8> { DisallowReassignment::<T, false>::name(self) }
}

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
    pub filename: Ptr<i8>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShellSourceType {
    String,
    File,
}

impl ShellSource {
    #[inline]
    pub unsafe fn from_string(string: Local<String>) -> Self { Self::new(ShellSourceType::String, string, Ptr::null()) }

    #[inline]
    pub unsafe fn from_file(filename: Ptr<i8>) -> Self { Self::new(ShellSourceType::File, Local::new(), filename) }

    #[inline]
    pub unsafe fn type_(&self) -> ShellSourceType { self.type_ }

    #[inline]
    pub unsafe fn string(&self) -> Local<String> { self.string }

    #[inline]
    pub unsafe fn filename(&self) -> Ptr<i8> { self.filename }

    #[inline]
    pub unsafe fn new(type_: ShellSourceType, string: Local<String>, filename: Ptr<i8>) -> Self {
        Self { type_, string, filename }
    }
}

impl Shell {
    pub unsafe fn read_file_plain(p0: *const FunctionCallbackInfo<Value>) { Self::read_file(Ptr::new(p0)) }

    pub unsafe fn read_buffer_plain(p0: *const FunctionCallbackInfo<Value>) { Self::read_buffer(Ptr::new(p0)) }

    pub unsafe fn read_line_plain(p0: *const FunctionCallbackInfo<Value>) { Self::read_line(Ptr::new(p0)) }

    pub unsafe fn file_exists_plain(p0: *const FunctionCallbackInfo<Value>) { Self::file_exists(Ptr::new(p0)) }

    pub unsafe fn do_host_import_module_dynamically_plain(p0: usize) {
        Self::do_host_import_module_dynamically(rt::same_bytes(p0))
    }

    #[inline]
    pub unsafe fn set_script_executed() {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&*SCRIPT_EXECUTED.p(), true, MEMORY_ORDER_SEQ_CST);
    }

    #[inline]
    pub unsafe fn use_interactive_shell() -> bool {
        (SHELL_OPTIONS.interactive_shell.to_bool()
            || !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(
                &*SCRIPT_EXECUTED.p(),
                MEMORY_ORDER_SEQ_CST,
            ))
            && !SHELL_OPTIONS.test_shell
    }

    #[inline]
    pub unsafe fn update_script_size(size: i32) {
        if size > 0 {
            AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
                &*VALID_FUZZ_SCRIPT.p(),
                true,
                MEMORY_ORDER_SEQ_CST,
            );
        }
    }

    #[inline]
    pub unsafe fn is_valid_fuzz_script() -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&*VALID_FUZZ_SCRIPT.p(), MEMORY_ORDER_SEQ_CST)
    }

    #[inline]
    pub unsafe fn deserialization_run_count() -> i32 {
        if SHELL_OPTIONS.stress_deserialize.to_bool() { 1000 } else { 1 }
    }

    pub unsafe fn create_interceptor_object_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::create_interceptor_object(Ptr::new(p0))
    }

    pub unsafe fn create_access_checked_object_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::create_access_checked_object(Ptr::new(p0))
    }

    pub unsafe fn create_access_checked_interceptor_object_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::create_access_checked_interceptor_object(Ptr::new(p0))
    }

    pub unsafe fn set_access_policy_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::set_access_policy(Ptr::new(p0))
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
rt::thread_local! { pub static CURRENT_WORKER: Ptr<Worker>; }

pub const INSPECTOR_CLIENT_TAG: u16 = 1;

/// Modules declared by all bundles executed in the current run. Worker threads
/// read this map when importing modules, so accesses need to hold
/// bundle_module_files_mutex.
pub static BUNDLE_MODULE_FILES_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

pub static BUNDLE_MODULE_FILES: rt::Global<UnorderedMapStringBasicStringString> = rt::Global::zeroed();

pub unsafe fn start_bundle_module_files() {
    *BUNDLE_MODULE_FILES.p().m() = UnorderedMapStringBasicStringString::new();
    rt::at_exit!(BUNDLE_MODULE_FILES.p());
}

/// Used for naming anonymous bundle entrypoints. Only accessed on the main
/// thread.
pub static BUNDLE_ANON_MODULE_COUNTER: rt::Global<i32> = rt::Global::new(0);

pub static FUZZILLI_REPRL: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn get_default_isolate_create_params(ret: Ptr<CreateParams>) {
    ret.construct();
    let _create_params = rt::guard(ret);
    ret.constraints.configure_defaults(
        SysInfo::amount_of_physical_memory() as usize,
        SysInfo::amount_of_virtual_memory() as usize,
    );
    ret.m().array_buffer_allocator = *ARRAY_BUFFER_ALLOCATOR.p();
    core::mem::forget(_create_params);
}

/// ArrayBuffer allocator that never allocates over 10MB.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockArrayBufferAllocator {
    pub base: ArrayBufferAllocator,
    pub allocator: Ptr<ArrayBufferAllocator>,
}

rt::derives!(MockArrayBufferAllocator, base: ArrayBufferAllocator);

impl MockArrayBufferAllocator {
    #[inline]
    pub unsafe fn destroy(&self) { ArrayBufferAllocator::destroy(self); }

    #[inline]
    pub unsafe fn new(allocator: Ptr<ArrayBufferAllocator>) -> Self {
        let mut this = Self { base: ArrayBufferAllocator::new(), allocator };
        this.vptr = Ptr::new(rt::table!(MOCK_ARRAY_BUFFER_ALLOCATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn allocate(&self, length: usize) -> Ptr<rt::c_void> { self.allocator.allocate(self.adjust(length)) }

    #[inline]
    pub unsafe fn allocate_uninitialized(&self, length: usize) -> Ptr<rt::c_void> {
        self.allocator.allocate_uninitialized(self.adjust(length))
    }

    #[inline]
    pub unsafe fn free(&self, data: Ptr<rt::c_void>, length: usize) { self.allocator.free(data, self.adjust(length)); }

    #[inline]
    pub unsafe fn get_page_allocator(&self) -> Ptr<PageAllocator> { self.allocator.dyn_get_page_allocator() }

    #[inline]
    pub unsafe fn adjust(&self, length: usize) -> usize {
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
        type_info: ptr::null(),
        slots: MockArrayBufferAllocatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            allocate: |p0, p1| unsafe { (*p0).allocate(p1).raw() },
            allocate_uninitialized: |p0, p1| unsafe { (*p0).allocate_uninitialized(p1).raw() },
            free: |p0, p1, p2| unsafe { (*p0).free(Ptr::new(p1), p2) },
            max_allocation_size: |p0| unsafe { Ptr::new(p0 as *mut ArrayBufferAllocator).max_allocation_size() },
            get_page_allocator: |p0| unsafe {
                let p_ = (*p0).get_page_allocator();
                p_.raw()
            },
        },
    },));

/// ArrayBuffer allocator that can be equipped with a limit to simulate system
/// OOM.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockArrayBufferAllocatorWithLimit {
    pub base: MockArrayBufferAllocator,
    pub limit: usize,
    pub space_left: atomic<usize, __atomic_base<usize>>,
}

rt::derives!(MockArrayBufferAllocatorWithLimit, base: MockArrayBufferAllocator);

impl MockArrayBufferAllocatorWithLimit {
    #[inline]
    pub unsafe fn destroy(&self) { MockArrayBufferAllocator::destroy(self); }

    #[inline]
    pub unsafe fn new(allocator: Ptr<ArrayBufferAllocator>, allocation_limit: usize) -> Self {
        let mut this = Self {
            base: MockArrayBufferAllocator::new(allocator),
            limit: allocation_limit,
            space_left: atomic::from_value(allocation_limit),
        };
        this.vptr = Ptr::new(rt::table!(MOCK_ARRAY_BUFFER_ALLOCATOR_WITH_LIMIT_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn allocate(&self, length: usize) -> Ptr<rt::c_void> {
        if length > self.space_left.to_value() {
            return Ptr::null();
        }
        self.space_left.sub_assign(length);
        MockArrayBufferAllocator::allocate(self, length)
    }

    #[inline]
    pub unsafe fn allocate_uninitialized(&self, length: usize) -> Ptr<rt::c_void> {
        if length > self.space_left.to_value() {
            return Ptr::null();
        }
        self.space_left.sub_assign(length);
        MockArrayBufferAllocator::allocate_uninitialized(self, length)
    }

    #[inline]
    pub unsafe fn free(&self, data: Ptr<rt::c_void>, length: usize) {
        self.space_left.add_assign(length);
        MockArrayBufferAllocator::free(self, data, length);
    }

    #[inline]
    pub unsafe fn max_allocation_size(&self) -> usize { self.limit }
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
    type_info: ptr::null(),
    slots: MockArrayBufferAllocatorWithLimitVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        allocate: |p0, p1| unsafe { (*p0).allocate(p1).raw() },
        allocate_uninitialized: |p0, p1| unsafe { (*p0).allocate_uninitialized(p1).raw() },
        free: |p0, p1, p2| unsafe { (*p0).free(Ptr::new(p1), p2) },
        max_allocation_size: |p0| unsafe { (*p0).max_allocation_size() },
        get_page_allocator: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut MockArrayBufferAllocator).get_page_allocator();
            p_.raw()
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
    pub allocator: Ptr<ArrayBufferAllocator>,
    pub regions: UnorderedMapVoidVoid,
    pub regions_mutex: Mutex,
}

rt::derives!(MultiMappedAllocator, base: ArrayBufferAllocator);

impl MultiMappedAllocator {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MULTI_MAPPED_ALLOCATOR_VTABLE));
        self.regions_mutex.destroy();
        self.regions.destroy_2();
        ArrayBufferAllocator::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, allocator: Ptr<ArrayBufferAllocator>) {
        *self.p().cast::<ArrayBufferAllocator>().m() = ArrayBufferAllocator::new();
        self.m().vptr = Ptr::new(rt::table!(MULTI_MAPPED_ALLOCATOR_VTABLE));
        self.m().allocator = allocator;
        self.m().regions = UnorderedMapVoidVoid::new();
        self.regions_mutex.construct();
    }

    #[inline]
    pub unsafe fn allocate(&self, length: usize) -> Ptr<rt::c_void> {
        if length < Self::CHUNK_SIZE {
            return self.allocator.allocate(length);
        }
        // We use mmap, which initializes pages to zero anyway.
        self.allocate_uninitialized(length)
    }

    #[inline]
    pub unsafe fn allocate_uninitialized(&self, length: usize) -> Ptr<rt::c_void> {
        if length < Self::CHUNK_SIZE {
            return self.allocator.allocate_uninitialized(length);
        }
        let rounded_length = round_up_usize(length, Self::CHUNK_SIZE as isize);
        let prot: i32 = 1 | 2;
        // We have to specify MAP_SHARED to make {mremap} below do what we want.
        let flags: i32 = 1 | 0x20;
        let real_alloc = Ptr::new(mmap(ptr::null_mut(), Self::CHUNK_SIZE, prot, flags, -1, 0));
        if real_alloc.raw() as usize as isize == -1 {
            // If we ran into some limit (physical or virtual memory, or number
            // of mappings, etc), return {nullptr}, which callers can handle.
            if *__errno_location() == 12 {
                return Ptr::null();
            }
            // Other errors may be bugs which we want to learn about.
            v8_fatal(
                c"mmap (real) failed with error %d: %s".p(),
                rt::va!(*__errno_location(), Ptr::new(strerror(*__errno_location()))),
            );
        }
        // The backing memory must be allocated inside the sandbox as it will be
        // used for array buffer contents.
        // Here we go into somewhat less-well-defined territory by using the
        // sandbox's virtual address space to essentially just reserve a number of
        // OS pages inside the sandbox, but then using mremap to replace these
        // pages directly afterwards. In practice, this works fine however.
        let vas = Sandbox::current().address_space();
        let in_sandbox_page_reservation = vas.allocate_pages(
            VirtualAddressSpace::NO_HINT,
            rounded_length,
            vas.allocation_granularity(),
            PagePermissions::NoAccess,
        );
        let virtual_alloc: Ptr<rt::c_void> = if in_sandbox_page_reservation != 0 {
            Ptr::new(in_sandbox_page_reservation as *mut rt::c_void)
        } else {
            Ptr::new(usize::MAX as *mut rt::c_void)
        };
        if virtual_alloc.raw() as usize as isize == -1 {
            if *__errno_location() == 12 {
                // Undo earlier, successful mappings.
                munmap(real_alloc.raw(), Self::CHUNK_SIZE);
                return Ptr::null();
            }
            v8_fatal(
                c"mmap (virtual) failed with error %d: %s".p(),
                rt::va!(*__errno_location(), Ptr::new(strerror(*__errno_location()))),
            );
        }
        let virtual_base = virtual_alloc.raw() as usize;
        let virtual_end = virtual_base.wrapping_add(rounded_length);
        let mut to_map = virtual_base;
        while to_map < virtual_end {
            // Specifying 0 as the "old size" causes the existing map entry to not
            // get deleted, which is important so that we can remap it again in the
            // next iteration of this loop.
            let result = Ptr::new(mremap(
                real_alloc.raw(),
                0,
                Self::CHUNK_SIZE,
                1 | 2,
                Ptr::new(to_map as *mut rt::c_void).raw(),
            ));
            if result.raw() as usize as isize == -1 {
                if *__errno_location() == 12 {
                    // Undo earlier, successful mappings.
                    munmap(real_alloc.raw(), Self::CHUNK_SIZE);
                    vas.free_pages(in_sandbox_page_reservation, rounded_length);
                    return Ptr::null();
                }
                v8_fatal(
                    c"mremap failed with error %d: %s".p(),
                    rt::va!(*__errno_location(), Ptr::new(strerror(*__errno_location()))),
                );
            }
            to_map = to_map.wrapping_add(Self::CHUNK_SIZE);
        }
        let _lock_guard = rt::scoped(MutexGuard::new(self.regions_mutex.p()));
        *self.regions.index_copy_2(virtual_alloc.p()).m() = real_alloc;
        virtual_alloc
    }

    #[inline]
    pub unsafe fn free(&self, data: Ptr<rt::c_void>, length: usize) {
        if length < Self::CHUNK_SIZE {
            self.allocator.free(data, length);
            return;
        }
        let _lock_guard = rt::scoped(MutexGuard::new(self.regions_mutex.p()));
        let real_alloc = *self.regions.index_copy_2(data.p());
        munmap(real_alloc.raw(), Self::CHUNK_SIZE);
        let rounded_length = round_up_usize(length, Self::CHUNK_SIZE as isize);
        let vas = Sandbox::current().address_space();
        vas.free_pages(data.raw() as usize, rounded_length);
        self.regions.erase_value(data.p());
    }

    #[inline]
    pub unsafe fn get_page_allocator(&self) -> Ptr<PageAllocator> { self.allocator.dyn_get_page_allocator() }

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

impl rt::Destroy for MultiMappedAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiMappedAllocator) { MultiMappedAllocator::destroy(&*this) }
}

pub static MULTI_MAPPED_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<MultiMappedAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MultiMappedAllocatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            allocate: |p0, p1| unsafe { (*p0).allocate(p1).raw() },
            allocate_uninitialized: |p0, p1| unsafe { (*p0).allocate_uninitialized(p1).raw() },
            free: |p0, p1, p2| unsafe { (*p0).free(Ptr::new(p1), p2) },
            max_allocation_size: |p0| unsafe { Ptr::new(p0 as *mut ArrayBufferAllocator).max_allocation_size() },
            get_page_allocator: |p0| unsafe {
                let p_ = (*p0).get_page_allocator();
                p_.raw()
            },
        },
    },));

pub static G_DEFAULT_PLATFORM: rt::Global<Ptr<Platform>> = rt::Global::zeroed();

pub static G_PLATFORM: rt::Global<unique_ptr<Platform, default_delete<Platform>>> = rt::Global::zeroed();

pub unsafe fn start_g_platform() {
    rt::at_exit!(G_PLATFORM.p());
}

pub unsafe fn try_get_value(
    isolate: Ptr<Isolate>,
    context: Local<Context>,
    object: Local<Object>,
    property: Ptr<i8>,
) -> MaybeLocal<Value> {
    let v8_str = String::new_from_utf8(isolate, property, NewStringType::Normal, -1);
    if v8_str.is_empty() {
        return MaybeLocal::new();
    }
    object.get(context, Local::from_local(v8_str.to_local_checked()))
}

pub unsafe fn get_worker_from_internal_field(isolate: Ptr<Isolate>, object: Local<Object>) -> CppGCManagedPtr<Worker> {
    if object.internal_field_count() != 1 {
        throw_error::<21, 21>(isolate, Ptr::new(rt::literal(b"this is not a Worker\0")));
        return CppGCManagedPtr::new();
    }
    let handle = Utils::open_direct_handle_data(object.get_internal_field(0).deref());
    if is_smi_object(handle.deref_object()) {
        throw_error::<53, 53>(
            isolate,
            Ptr::new(rt::literal(b"Worker is defunct because main thread is terminating\0")),
        );
        return CppGCManagedPtr::new();
    }
    let managed = cast::<CppGCManaged<Worker>, objects::Object, _, DirectHandleWorker>(handle);
    managed.arrow().arrow().arrow().ptr::<{ TypeIdForManaged::<Worker>::VALUE as u32 }>()
}

pub unsafe fn get_thread_options(name: Ptr<i8>) -> ThreadOptions {
    // On some systems (OSX 10.6) the stack size default is 0.5Mb or less
    // which is not enough to parse the big literal expressions used in tests.
    // The stack size should be at least StackGuard::kLimitSize + some
    // OS-specific padding for thread startup code.  2Mbytes seems to be enough.
    ThreadOptions::with_name(name, 2 * MB)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PAInSandboxAllocator {
    pub base: Allocator,
    pub partition: PartitionAllocator,
}

rt::derives!(PAInSandboxAllocator, base: Allocator);

impl PAInSandboxAllocator {
    #[inline]
    pub unsafe fn construct(&self, sandbox: Ptr<Sandbox>) {
        *self.p().cast::<Allocator>().m() = Allocator::new();
        self.m().vptr = Ptr::new(rt::table!(PA_IN_SANDBOX_ALLOCATOR_VTABLE));
        construct_15(self.partition.p().raw());
        let max_pool_size: usize = 17179869184;
        let min_pool_size: usize = 1073741824;
        let mut pool_size = max_pool_size;
        // Try to reserve the maximum size of the pool at first, then keep halving
        // the size on failure until it succeeds.
        let mut pool_base: usize = 0;
        while pool_base == 0 && pool_size >= min_pool_size {
            pool_base = sandbox.address_space().allocate_pages(
                VirtualAddressSpace::NO_HINT,
                pool_size,
                pool_size,
                PagePermissions::NoAccess,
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
            Ptr::to(&mut sandbox.address_space().active_memory_protection_key()).value_or_move(INVALID_PKEY_STATIC.p()),
        );
        rt::local!(opts = PartitionOptions::construct());
        opts.m().backup_ref_ptr = PartitionOptions::DISABLED;
        opts.m().use_configurable_pool = PartitionOptions::ALLOWED;
        opts.m().allow_giga_allocations = PartitionOptions::ALLOWED;
        {
            rt::local!(t = PartitionOptions::construct_copy(opts));
            init_with_partition_options(self.partition.p().raw(), t.raw());
        }
        // Also adjust the limits for dirty bytes and slot span ring size in the
        // ArrayBuffer partition root assuming we are running foregrounded.
        let foreground_max_empty_slot_spans_dirty_bytes_shift: i32 = 2;
        adjust_slot_span_ring(
            self.partition.root().raw(),
            MAX_EMPTY_SLOT_SPAN_RING_SIZE as i16,
            foreground_max_empty_slot_spans_dirty_bytes_shift,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        dispose_47(self.partition.p().raw());
        Allocator::destroy(self);
    }

    #[inline]
    pub unsafe fn allocate(&self, size: usize) -> Ptr<rt::c_void> { self.allocate_internal_3(size) }

    #[inline]
    pub unsafe fn allocate_uninitialized(&self, size: usize) -> Ptr<rt::c_void> {
        self.allocate_internal_return_null(size)
    }

    #[inline]
    pub unsafe fn allocate_uninitialized_or_crash(&self, size: usize) -> Ptr<rt::c_void> {
        let result = self.allocate_uninitialized(size);
        if result.is_null() {
            V8::fatal_process_out_of_memory(
                Ptr::null(),
                c"PAInSandboxAllocator::AllocateUninitializedOrCrash()".p(),
                NO_OOM_DETAILS.p(),
            );
        }
        result
    }

    #[inline]
    pub unsafe fn free(&self, ptr: Ptr<rt::c_void>) { self.partition.root().free(ptr); }

    #[inline]
    pub unsafe fn allocate_internal_3(&self, length: usize) -> Ptr<rt::c_void> {
        // The V8 sandbox requires all ArrayBuffer backing stores to be allocated
        // inside the sandbox address space. This isn't guaranteed if allocation
        // override hooks (which are e.g. used by GWP-ASan) are enabled or if a
        // memory tool (e.g. ASan) overrides malloc, so disable both.
        Ptr::new(alloc_271(self.partition.root().raw(), length, c"PAInSandboxAllocator".as_ptr()))
    }

    #[inline]
    pub unsafe fn allocate_internal_return_null(&self, length: usize) -> Ptr<rt::c_void> {
        // The V8 sandbox requires all ArrayBuffer backing stores to be allocated
        // inside the sandbox address space. This isn't guaranteed if allocation
        // override hooks (which are e.g. used by GWP-ASan) are enabled or if a
        // memory tool (e.g. ASan) overrides malloc, so disable both.
        Ptr::new(alloc_269(self.partition.root().raw(), length, c"PAInSandboxAllocator".as_ptr()))
    }
}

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

pub static PA_IN_SANDBOX_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<PAInSandboxAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PAInSandboxAllocatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete_aligned(Ptr::new(p0 as *mut rt::c_void), 64usize);
            },
            allocate: |p0, p1| unsafe { (*p0).allocate(p1).raw() },
            allocate_uninitialized: |p0, p1| unsafe { (*p0).allocate_uninitialized(p1).raw() },
            allocate_uninitialized_or_crash: |p0, p1| unsafe { (*p0).allocate_uninitialized_or_crash(p1).raw() },
            free: |p0, p1| unsafe { (*p0).free(Ptr::new(p1)) },
        },
    },));

pub static INCLUDED_CATEGORIES_PARAM: rt::Const<[i8; 20]> = rt::Const::new(rt::chars(b"included_categories"));

pub static TRACE_CONFIG_PARAM: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"trace_config"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceConfigParser {
    pub _empty: u8,
}

impl TraceConfigParser {
    #[inline]
    pub unsafe fn fill_trace_config(isolate: Ptr<Isolate>, trace_config: Ptr<TraceConfig>, json_str: Vector<i8>) {
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(try_catch = TryCatch::construct(isolate));
        Self::fill_trace_config_impl(isolate, context, trace_config, json_str);
        if try_catch.has_caught() {
            rt::printf(c"Failed to parse trace config.\n\n".p(), rt::va!());
            Shell::report_exception(isolate, try_catch);
            OS::exit_process(1);
        }
    }

    #[inline]
    pub unsafe fn fill_trace_config_impl(
        isolate: Ptr<Isolate>,
        context: Local<Context>,
        trace_config: Ptr<TraceConfig>,
        json_str: Vector<i8>,
    ) {
        if json_str.size() > String::MAX_LENGTH as usize {
            isolate.throw_error::<25, 25>(Ptr::new(rt::literal(b"Trace config is too big.\0")));
            return;
        }
        let length = checked_cast_i32_usize(json_str.size());
        let source = Ptr::to(&mut String::new_from_utf8(isolate, json_str.data(), NewStringType::Normal, length))
            .to_local_checked();
        let mut result = Local::<Value>::new();
        if !JSON::parse(context, source, OptionalScriptOrigin::from_nullopt_t(NULLOPT)).to_local(result.p()) {
            return;
        }
        check!(result.is_object(), c"result->IsObject()");
        let mut trace_config_object = result.as_();
        // Try reading 'trace_config' property from a full chrome trace config.
        // https://chromium.googlesource.com/chromium/src/+/master/docs/memory-infra/memory_infra_startup_tracing.md#the-advanced-way
        let mut maybe_trace_config_object = Local::<Value>::new();
        if try_get_value(isolate, context, trace_config_object, TRACE_CONFIG_PARAM.p().cast())
            .to_local(maybe_trace_config_object.p())
            && maybe_trace_config_object.is_object()
        {
            trace_config_object = maybe_trace_config_object.as_();
        }
        Self::update_included_categories_list(isolate, context, trace_config_object, trace_config);
    }

    #[inline]
    pub unsafe fn update_included_categories_list(
        isolate: Ptr<Isolate>,
        context: Local<Context>,
        object: Local<Object>,
        trace_config: Ptr<TraceConfig>,
    ) -> i32 {
        let mut value = Local::<Value>::new();
        if !try_get_value(isolate, context, object, INCLUDED_CATEGORIES_PARAM.p().cast()).to_local(value.p()) {
            return 0;
        }
        if value.is_array() {
            let v8_array = value.as_array_();
            let mut i: i32 = 0;
            let length = v8_array.length() as i32;
            while i < length {
                {
                    let mut v = Local::<Value>::new();
                    if !v8_array.get_u32(context, i as u32).to_local(v.p()) {
                        return 0;
                    }
                    let mut str_val = Local::<String>::new();
                    if !v.to_string(context).to_local(str_val.p()) {
                        return 0;
                    }
                    rt::object!(str_ = Utf8Value::construct(isolate, Local::from_local(str_val)));
                    trace_config.add_included_category((*str_).deref_mut());
                }
                i += 1;
            }
            return v8_array.length() as i32;
        }
        0
    }
}

pub unsafe fn create_trace_config_from_json(isolate: Ptr<Isolate>, json_str: Vector<i8>) -> Ptr<TraceConfig> {
    let trace_config = rt::new_at(rt::operator_new(size_of::<TraceConfig>()).cast::<TraceConfig>(), TraceConfig::new());
    TraceConfigParser::fill_trace_config(isolate, trace_config, json_str);
    trace_config
}

/// static variables:
pub static COUNTER_MAP: rt::Global<Ptr<CounterMap>> = rt::Global::zeroed();

pub static COUNTER_MUTEX: rt::Global<Mutex> = rt::Global::zeroed();

pub unsafe fn start_counter_mutex() {
    COUNTER_MUTEX.p().construct();
    rt::at_exit!(COUNTER_MUTEX.p());
}

pub static COUNTERS_FILE: rt::Global<Ptr<MemoryMappedFile>> = rt::Global::new(Ptr::null());

pub static LOCAL_COUNTERS: rt::Global<CounterCollection> = rt::Global::zeroed();

pub unsafe fn start_local_counters() { LOCAL_COUNTERS.p().construct(); }

pub static SHELL_COUNTERS: rt::Global<Ptr<CounterCollection>> = rt::Global::new(LOCAL_COUNTERS.p());

pub static CONTEXT_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

pub unsafe fn start_context_mutex() { *CONTEXT_MUTEX.p().m() = LazyMutex::new(); }

pub static INITIAL_TICKS: rt::Late<TimeTicks> = rt::Late::zeroed();

pub unsafe fn start_initial_ticks() { *INITIAL_TICKS.start().m() = TimeTicks::now(); }

pub static STRINGIFY_FUNCTION: rt::Global<Global<Function>> = rt::Global::zeroed();

pub unsafe fn start_stringify_function() {
    rt::at_exit!(STRINGIFY_FUNCTION.p());
}

pub static PROFILER_END_CALLBACK_LOCK: rt::Global<Mutex> = rt::Global::zeroed();

pub unsafe fn start_profiler_end_callback_lock() {
    PROFILER_END_CALLBACK_LOCK.p().construct();
    rt::at_exit!(PROFILER_END_CALLBACK_LOCK.p());
}

pub static PROFILER_END_CALLBACK: rt::Global<MapFunction> = rt::Global::zeroed();

pub unsafe fn start_profiler_end_callback() {
    PROFILER_END_CALLBACK.p().construct();
    rt::at_exit!(PROFILER_END_CALLBACK.p());
}

pub static WORKERS_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

pub unsafe fn start_workers_mutex() { *WORKERS_MUTEX.p().m() = LazyMutex::new(); }

pub static ALLOW_NEW_WORKERS: rt::Global<bool> = rt::Global::new(true);

pub static RUNNING_WORKERS: rt::Global<UnorderedSetWorker> = rt::Global::zeroed();

pub unsafe fn start_running_workers() {
    *RUNNING_WORKERS.p().m() = UnorderedSetWorker::new();
    rt::at_exit!(RUNNING_WORKERS.p());
}

pub static SCRIPT_EXECUTED: rt::Global<AtomicBool> = rt::Global::zeroed();

pub static VALID_FUZZ_SCRIPT: rt::Global<AtomicBool> = rt::Global::zeroed();

pub static CACHED_CODE_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

pub unsafe fn start_cached_code_mutex() { *CACHED_CODE_MUTEX.p().m() = LazyMutex::new(); }

pub static CACHED_CODE_MAP: rt::Global<MapCachedData> = rt::Global::zeroed();

pub unsafe fn start_cached_code_map() {
    CACHED_CODE_MAP.p().construct();
    rt::at_exit!(CACHED_CODE_MAP.p());
}

pub static UNHANDLED_PROMISE_REJECTIONS: rt::Global<atomic<i32, __atomic_base<i32>>> = rt::Global::zeroed();

pub static FUZZILLI_REPRL_FAILED: rt::Global<bool> = rt::Global::new(false);

pub static WASM_SERIALIZED_BYTES_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

pub unsafe fn start_wasm_serialized_bytes_mutex() { *WASM_SERIALIZED_BYTES_MUTEX.p().m() = LazyMutex::new(); }

pub static WASM_SERIALIZED_BYTES_HASHES: rt::Global<UnorderedSetUsize> = rt::Global::zeroed();

pub unsafe fn start_wasm_serialized_bytes_hashes() {
    *WASM_SERIALIZED_BYTES_HASHES.p().m() = UnorderedSetUsize::new();
    rt::at_exit!(WASM_SERIALIZED_BYTES_HASHES.p());
}

pub static EVALUATION_CONTEXT: rt::Global<Global<Context>> = rt::Global::zeroed();

pub unsafe fn start_evaluation_context() {
    rt::at_exit!(EVALUATION_CONTEXT.p());
}

pub static ARRAY_BUFFER_ALLOCATOR: rt::Global<Ptr<ArrayBufferAllocator>> = rt::Global::zeroed();

pub static CHECK_D8_FLAG_CONTRADICTIONS: rt::Global<bool> = rt::Global::new(true);

pub static EXIT_ON_FLAG_CONTRADICTIONS: rt::Global<bool> = rt::Global::new(false);

pub static SHELL_OPTIONS: rt::Global<ShellOptions> = rt::Global::zeroed();

pub unsafe fn start_shell_options() {
    SHELL_OPTIONS.p().construct();
    rt::at_exit!(SHELL_OPTIONS.p());
}

pub static QUIT_ONCE: rt::Global<atomic<u8, __atomic_base<u8>>> = rt::Global::zeroed();

impl Shell {
    pub unsafe fn lookup_code_cache(
        isolate: Ptr<Isolate>,
        source: Local<Value>,
        mut type_: ScriptType,
    ) -> Ptr<CachedData> {
        rt::object!(
            lock_guard = ParkedMutexGuard::construct(
                isolate.cast::<isolate::Isolate>().main_thread_local_isolate(),
                CACHED_CODE_MUTEX.p().pointer::<8>()
            )
        );
        check!(source.is_string(), c"source->IsString()");
        rt::object!(source_str = Utf8Value::construct(isolate, source));
        rt::dcheck!(!(*source_str).deref_mut().is_null());
        rt::scoped!(pair<string, ScriptType>, key = pair::with_u1_10((*source_str).deref_mut(), type_.p()));
        let entry = CACHED_CODE_MAP.p().find_mut(key.p());
        if ne(entry, CACHED_CODE_MAP.p().end_mut()) && entry.arrow().second.to_bool() {
            let length = entry.arrow().second.length;
            let cache = rt::operator_new_array(rt::array_size::<u8>(length as usize, 0)).cast::<u8>();
            rt::memcpy(cache.cast::<rt::c_void>(), entry.arrow().second.data.cast::<rt::c_void>(), length as usize);
            let cached_data = rt::operator_new(size_of::<CachedData>()).cast::<CachedData>();
            cached_data.construct(cache, length, BufferPolicy::BufferOwned);
            return cached_data;
        }
        Ptr::null()
    }

    pub unsafe fn store_in_code_cache(
        isolate: Ptr<Isolate>,
        source: Local<Value>,
        cache_data: Ptr<CachedData>,
        mut type_: ScriptType,
    ) {
        rt::object!(
            lock_guard = ParkedMutexGuard::construct(
                isolate.cast::<isolate::Isolate>().main_thread_local_isolate(),
                CACHED_CODE_MUTEX.p().pointer::<8>()
            )
        );
        check!(source.is_string(), c"source->IsString()");
        if cache_data.is_null() {
            return;
        }
        rt::object!(source_str = Utf8Value::construct(isolate, source));
        rt::dcheck!(!(*source_str).deref_mut().is_null());
        let length = cache_data.length;
        let cache = rt::operator_new_array(rt::array_size::<u8>(length as usize, 0)).cast::<u8>();
        rt::memcpy(cache.cast::<rt::c_void>(), cache_data.data.cast::<rt::c_void>(), length as usize);
        rt::scoped!(pair<string, ScriptType>, key = pair::with_u1_10((*source_str).deref_mut(), type_.p()));
        let p = rt::operator_new(size_of::<CachedData>()).cast::<CachedData>();
        p.construct(cache, length, BufferPolicy::BufferOwned);
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, t = unique_ptr::<CachedData, default_delete<CachedData>>::with_ptr(p));
        CACHED_CODE_MAP.p().index_copy(key.p()).assign_move::<(), (), ()>(t.p());
    }
}

pub unsafe fn create_string_from_external_data(isolate: Ptr<Isolate>, source: string_view) -> MaybeLocal<String> {
    if source.starts_with_2(*UTF8_BOM.p()) {
        source.remove_prefix(3);
    }
    let size = source.size() as i32;
    if V8_FLAGS.use_external_strings.to_value()
        && crate::src::objects::string::String::is_ascii(source.data(), size as u32)
    {
        let resource = rt::new_at(
            rt::operator_new(size_of::<OwningExternalOneByteStringResource>())
                .cast::<OwningExternalOneByteStringResource>(),
            OwningExternalOneByteStringResource::new(source),
        )
        .cast::<ExternalOneByteStringResource>();
        return String::new_external_one_byte(isolate, resource);
    }
    String::new_from_utf8(isolate, source.data(), NewStringType::Normal, size)
}

pub static UTF8_BOM: rt::Const<string_view> = rt::Const::new(string_view::of(c"\xef\xbb\xbf"));

/// Dummy external source stream which returns the whole source in one go.
/// TODO(leszeks): Also test chunking the data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileSourceStream {
    pub base: ExternalSourceStream,
}

rt::derives!(CompileSourceStream, base: ExternalSourceStream);

impl CompileSourceStream {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ExternalSourceStream::new() };
        this.vptr = Ptr::new(rt::table!(COMPILE_SOURCE_STREAM_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CompileSourceStreamVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { ExternalSourceStream::destroy(self); }

    #[inline(always)]
    pub unsafe fn get_source_string(&self, isolate: Ptr<Isolate>) -> MaybeLocal<String> {
        ((*self.p().cast::<Ptr<CompileSourceStreamVtable>>()).get_source_string)(self.p().raw(), isolate.raw())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileSourceStreamVtable {
    pub destroy: unsafe fn(*mut CompileSourceStream),
    pub delete: unsafe fn(*mut CompileSourceStream),
    pub get_more_data: unsafe fn(*mut CompileSourceStream, *mut Ptr<u8>) -> usize,
    pub get_source_string: unsafe fn(*mut CompileSourceStream, *mut Isolate) -> MaybeLocal<String>,
}

pub static COMPILE_SOURCE_STREAM_VTABLE: rt::Const<(rt::VTable<CompileSourceStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CompileSourceStreamVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub source_buffer: UniquePtrArray<DefaultDeleteArray<[u16; 0]>, u16>,
    pub done: bool,
}

rt::derives!(DummySourceStream, base: CompileSourceStream);

impl DummySourceStream {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DummySourceStreamVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DUMMY_SOURCE_STREAM_VTABLE));
        self.source_buffer.destroy();
        CompileSourceStream::destroy(self);
    }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, source: Local<String>) -> Self {
        let mut this = Self {
            base: CompileSourceStream::new(),
            source,
            source_length: 0,
            source_buffer: UniquePtrArray::new(),
            done: false,
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DUMMY_SOURCE_STREAM_VTABLE));
        this.source_length = source.length() as u32;
        this.source_buffer
            .assign_move(Ptr::to(&mut rt::scoped(make_unique_with_n::<u16>(this.source_length as usize)).0));
        source.write(isolate, 0, this.source_length, this.source_buffer.get(), WriteFlags::NONE as i32);
        this
    }

    #[inline]
    pub unsafe fn get_more_data(&self, src: Ptr<Ptr<u8>>) -> usize {
        if self.done {
            return 0;
        }
        *src.m() = self.source_buffer.release().cast();
        self.m().done = true;
        self.source_length.wrapping_mul(2) as usize
    }

    #[inline]
    pub unsafe fn get_source_string(&self, isolate: Ptr<Isolate>) -> MaybeLocal<String> {
        MaybeLocal::from_local(self.source)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummySourceStreamVtable {
    pub destroy: unsafe fn(*mut DummySourceStream),
    pub delete: unsafe fn(*mut DummySourceStream),
    pub get_more_data: unsafe fn(*mut DummySourceStream, *mut Ptr<u8>) -> usize,
    pub get_source_string: unsafe fn(*mut DummySourceStream, *mut Isolate) -> MaybeLocal<String>,
}

pub static DUMMY_SOURCE_STREAM_VTABLE: rt::Const<(rt::VTable<DummySourceStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DummySourceStreamVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_more_data: |p0, p1| unsafe { (*p0).get_more_data(Ptr::new(p1)) },
            get_source_string: |p0, p1| unsafe { (*p0).get_source_string(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileSourceStream {
    pub base: CompileSourceStream,
    pub file: Ptr<IOFILE>,
    pub data: string,
}

rt::derives!(FileSourceStream, base: CompileSourceStream);

impl FileSourceStream {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, filename: Ptr<i8>) -> Self {
        let mut this = Self { base: CompileSourceStream::new(), file: Ptr::null(), data: string::new() };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FILE_SOURCE_STREAM_VTABLE));
        this.file = fopen(filename, c"rb".p());
        if this.file.is_null() {
            rt::object!(oss = ostringstream::construct());
            print_string_view(
                print_str(oss.cast(), c"Error loading file for streaming: ".p()),
                truncate_for_error_str(filename),
            );
            throw_error_string_view(isolate, oss.view());
        }
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<FileSourceStreamVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FILE_SOURCE_STREAM_VTABLE));
        if !self.file.is_null() {
            fclose(self.file);
        }
        self.data.destroy();
        CompileSourceStream::destroy(self);
    }

    #[inline]
    pub unsafe fn get_more_data(&self, src: Ptr<Ptr<u8>>) -> usize {
        if self.file.is_null() {
            return 0;
        }
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>,
            buffer = make_unique_with_n::<u8>(Self::CHUNK_SIZE)
        );
        let bytes_read = fread(buffer.get().raw() as *mut rt::c_void, 1, Self::CHUNK_SIZE, self.file.raw());
        if bytes_read == 0 {
            return 0;
        }
        if self.data.size().wrapping_add(bytes_read) > String::MAX_LENGTH as usize {
            fatal!(c"Input file too large (> %d bytes)".p(), String::MAX_LENGTH);
        }
        self.data.append_with_n(buffer.get().cast(), bytes_read);
        *src.m() = buffer.release();
        bytes_read
    }

    #[inline]
    pub unsafe fn is_valid(&self) -> bool { !self.file.is_null() }

    #[inline]
    pub unsafe fn get_source_string(&self, isolate: Ptr<Isolate>) -> MaybeLocal<String> {
        create_string_from_external_data(isolate, self.data.to_basic_string_view())
    }

    pub const CHUNK_SIZE: usize = 4096;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileSourceStreamVtable {
    pub destroy: unsafe fn(*mut FileSourceStream),
    pub delete: unsafe fn(*mut FileSourceStream),
    pub get_more_data: unsafe fn(*mut FileSourceStream, *mut Ptr<u8>) -> usize,
    pub get_source_string: unsafe fn(*mut FileSourceStream, *mut Isolate) -> MaybeLocal<String>,
}

pub static FILE_SOURCE_STREAM_VTABLE: rt::Const<(rt::VTable<FileSourceStreamVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FileSourceStreamVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_more_data: |p0, p1| unsafe { (*p0).get_more_data(Ptr::new(p1)) },
        get_source_string: |p0, p1| unsafe { (*p0).get_source_string(Ptr::new(p1)) },
    },
},));

/// Run a ScriptStreamingTask in a separate thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamerThread {
    pub base: Thread,
    pub task: Ptr<ScriptStreamingTask>,
}

rt::derives!(StreamerThread, base: Thread);

impl StreamerThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn start_thread_for_task_and_join(task: Ptr<ScriptStreamingTask>) {
        rt::object!(thread = Self::construct(task));
        check!(thread.start(), c"thread.Start()");
        thread.join();
    }

    #[inline]
    pub unsafe fn construct(&self, task: Ptr<ScriptStreamingTask>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::new()));
        self.m().vptr = Ptr::new(rt::table!(STREAMER_THREAD_VTABLE));
        self.m().task = task;
    }

    #[inline]
    pub unsafe fn run(&self) { self.task.run(); }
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
    unsafe fn destroy(this: *mut StreamerThread) { StreamerThread::destroy(&*this) }
}

pub static STREAMER_THREAD_VTABLE: rt::Const<(rt::VTable<StreamerThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StreamerThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
    },
},));

pub unsafe fn compile_streamed(
    context: Local<Context>,
    v8_source: Ptr<StreamedSource>,
    full_source_string: Local<String>,
    origin: Ptr<ScriptOrigin>,
) -> MaybeLocal<Script> {
    ScriptCompiler::compile_streamed_source(context, v8_source, full_source_string, origin)
}

rt::forward!(Local<Context> as CompileStreamed<Script>: compile_streamed(context: Self, v8_source: Ptr<StreamedSource>, full_source_string: Local<String>, origin: Ptr<ScriptOrigin>) -> MaybeLocal<Script> = compile_streamed);

pub unsafe fn compile_streamed_module(
    context: Local<Context>,
    v8_source: Ptr<StreamedSource>,
    full_source_string: Local<String>,
    origin: Ptr<ScriptOrigin>,
) -> MaybeLocal<Module> {
    ScriptCompiler::compile_module_context(context, v8_source, full_source_string, origin)
}

rt::forward!(Local<Context> as CompileStreamed<Module>: compile_streamed(context: Self, v8_source: Ptr<StreamedSource>, full_source_string: Local<String>, origin: Ptr<ScriptOrigin>) -> MaybeLocal<Module> = compile_streamed_module);

pub unsafe fn compile(
    context: Local<Context>,
    source: Ptr<ScriptCompilerSource>,
    options: ScriptCompilerCompileOptions,
) -> MaybeLocal<Script> {
    ScriptCompiler::compile(context, source, options, NoCacheReason::NoCacheNoReason)
}

rt::forward!(Local<Context> as Compile<Script>: compile(context: Self, source: Ptr<ScriptCompilerSource>, options: ScriptCompilerCompileOptions) -> MaybeLocal<Script> = compile);

pub unsafe fn compile_module(
    context: Local<Context>,
    source: Ptr<ScriptCompilerSource>,
    options: ScriptCompilerCompileOptions,
) -> MaybeLocal<Module> {
    ScriptCompiler::compile_module(Isolate::get_current(), source, options, NoCacheReason::NoCacheNoReason)
}

rt::forward!(Local<Context> as Compile<Module>: compile(context: Self, source: Ptr<ScriptCompilerSource>, options: ScriptCompilerCompileOptions) -> MaybeLocal<Module> = compile_module);

impl ShellSource {
    pub unsafe fn convert_to_string(&self, isolate: Ptr<Isolate>) -> MaybeLocal<String> {
        if matches!(self.type_, ShellSourceType::String) {
            return MaybeLocal::from_local(self.string);
        }
        rt::dcheck!(matches!(self.type_, ShellSourceType::File));
        let result = Shell::read_file_isolate(isolate, self.filename, true);
        if result.is_empty() {
            let i_isolate = isolate.cast::<isolate::Isolate>();
            if i_isolate.has_pending_message() {
                i_isolate.report_pending_messages(true);
            }
        }
        result
    }
}

pub trait CompileStreamed<T>: Sized {
    unsafe fn compile_streamed(
        context: Local<Context>,
        v8_source: Ptr<StreamedSource>,
        full_source_string: Local<String>,
        origin: Ptr<ScriptOrigin>,
    ) -> MaybeLocal<T>;
}

pub trait Compile<T>: Sized {
    unsafe fn compile(
        context: Local<Context>,
        source: Ptr<ScriptCompilerSource>,
        options: ScriptCompilerCompileOptions,
    ) -> MaybeLocal<T>;
}

impl Shell {
    pub unsafe fn compile_source<T: Copy, const N: i32>(
        isolate: Ptr<Isolate>,
        context: Local<Context>,
        source: Ptr<ShellSource>,
        origin: Ptr<ScriptOrigin>,
    ) -> MaybeLocal<T>
    where
        Local<Context>: CompileStreamed<T> + Compile<T>,
    {
        if SHELL_OPTIONS.streaming_compile.to_bool() {
            rt::scoped!(unique_ptr<CompileSourceStream, default_delete<CompileSourceStream>>, source_stream = unique_ptr::<CompileSourceStream, default_delete<CompileSourceStream>>::new());
            let mut encoding = StreamedSourceEncoding::ONE_BYTE;
            if matches!(source.type_(), ShellSourceType::String) {
                source_stream.assign(Ptr::to(
                    &mut rt::scoped(
                        make_unique::<_, unique_ptr<DummySourceStream, default_delete<DummySourceStream>>>(
                            DummySourceStream::new(isolate, source.string()),
                        ),
                    )
                    .0,
                ));
                encoding = StreamedSourceEncoding::TWO_BYTE;
            } else {
                // DCHECK_EQ(source.type(), Source::Type::File);
                rt::scoped!(unique_ptr<FileSourceStream, default_delete<FileSourceStream>>, file_stream = make_unique::<_, unique_ptr<FileSourceStream, default_delete<FileSourceStream>>>(FileSourceStream::new(isolate, source.filename())));
                if !file_stream.is_valid() {
                    let i_isolate = isolate.cast::<isolate::Isolate>();
                    if i_isolate.has_pending_message() {
                        i_isolate.report_pending_messages(true);
                    }
                    return MaybeLocal::new();
                }
                source_stream.assign(file_stream.p());
                encoding = StreamedSourceEncoding::UTF8;
            }
            rt::object!(
                streamed_source = StreamedSource::construct_external_source_stream(
                    unique_ptr::<ExternalSourceStream, default_delete<ExternalSourceStream>>::from_unique_ptr(
                        source_stream.p()
                    ),
                    encoding
                )
            );
            rt::scoped!(unique_ptr<ScriptStreamingTask, default_delete<ScriptStreamingTask>>, streaming_task = unique_ptr::<ScriptStreamingTask, default_delete<ScriptStreamingTask>>::with_ptr(ScriptCompiler::start_streaming(isolate, streamed_source, ScriptType::from_raw(N), ScriptCompiler::NO_COMPILE_OPTIONS, None, Ptr::null())));
            if streaming_task.to_bool() {
                StreamerThread::start_thread_for_task_and_join(streaming_task.get());
                let stream = streamed_source.impl_().source_stream.get().cast::<CompileSourceStream>();
                let mut source_string = Local::<String>::new();
                if !stream.get_source_string(isolate).to_local(source_string.p()) {
                    return MaybeLocal::new();
                }
                Self::update_script_size(source_string.length());
                return <Local<Context> as CompileStreamed<T>>::compile_streamed(
                    context,
                    streamed_source,
                    source_string,
                    origin,
                );
            }
        }
        let mut source_string = Local::<String>::new();
        if !source.convert_to_string(isolate).to_local(source_string.p()) {
            return MaybeLocal::new();
        }
        Self::update_script_size(source_string.length());
        let mut cached_code: Ptr<CachedData> = Ptr::null();
        if (SHELL_OPTIONS.compile_options.to_value() & ScriptCompiler::CONSUME_CODE_CACHE) as i32 != 0 {
            cached_code = Self::lookup_code_cache(isolate, Local::from_local(source_string), ScriptType::from_raw(N));
        }
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(source_string, origin, cached_code, Ptr::null())
        );
        let result = <Local<Context> as Compile<T>>::compile(
            context,
            script_source.p(),
            if !cached_code.is_null() {
                ScriptCompiler::CONSUME_CODE_CACHE
            } else {
                ScriptCompiler::NO_COMPILE_OPTIONS
            },
        );
        if !cached_code.is_null() {
            check!(!cached_code.rejected, c"!cached_code->rejected");
        }
        result
    }
}

/// For testing.
pub const HOST_DEFINED_OPTIONS_LENGTH: i32 = 2;

pub const HOST_DEFINED_OPTIONS_MAGIC_CONSTANT: u32 = 0xF1F2F3F0;

pub static DATA_URL_PREFIX: rt::Const<[i8; 22]> = rt::Const::new(rt::chars(b"data:text/javascript,"));

pub unsafe fn to_stl_string(ret: Ptr<string>, isolate: Ptr<Isolate>, v8_str: Local<String>) {
    rt::object!(utf8 = Utf8Value::construct(isolate, Local::from_local(v8_str)));
    // Should not be able to fail since the input is a String.
    check_2!((*utf8).deref_mut(), c"*utf8");
    *ret.m() = string::with_value((*utf8).deref_mut(), rt::zeroed!(allocator<i8>));
}

/// Per-context Module data, allowing sharing of module maps
/// across top-level module loads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleEmbedderData {
    pub isolate: Ptr<Isolate>,
    /// Map from (normalized module specifier, module type) pair to Module.
    pub module_map: MapModuleStringPair,
    /// Map from (normalized module specifier, module type) pair to ModuleSource.
    pub module_source_map: MapObject,
    /// Map from Module to its URL as defined in the ScriptOrigin
    pub module_to_specifier_map: UnorderedMapStringBasicStringModule,
    /// Origin location used for resolving modules when referrer is null.
    pub origin: string,
    /// List of compiled JavaScript modules awaiting code cache production.
    pub modules_pending_code_cache: VectorStringPairGlobal,
    /// Modules inserted during the current fetch_module_tree call, for rollback on
    /// failure.
    pub inserted_modules: vector<MapIteratorModule, allocator<MapIteratorModule>>,
}

impl ModuleEmbedderData {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.inserted_modules.destroy();
        self.modules_pending_code_cache.destroy_2();
        self.origin.destroy();
        self.module_to_specifier_map.destroy();
        self.module_source_map.destroy();
        self.module_map.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGlobalHash {
    pub isolate: Ptr<Isolate>,
}

impl ModuleGlobalHash {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self { Self { isolate } }

    #[inline]
    pub unsafe fn call(self, module: Ptr<Global<Module>>) -> usize {
        module.get(self.isolate).get_identity_hash() as usize
    }
}

impl ModuleEmbedderData {
    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::D8ModuleEmbedderData;

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.module_map.construct();
        self.module_source_map.construct();
        self.module_to_specifier_map.construct(
            10,
            ModuleGlobalHash::new(isolate),
            rt::zeroed!(equal_to<Global<Module>>),
        );
        self.m().origin = string::new();
        self.m().modules_pending_code_cache = VectorStringPairGlobal::new();
        self.m().inserted_modules = vector::<MapIteratorModule, allocator<MapIteratorModule>>::new();
    }

    #[inline]
    pub unsafe fn get_module_specifier(&self, ret: Ptr<string>, module: Local<Module>) {
        rt::scoped!(Global<Module>, global_module = Global::with_isolate(self.isolate, module));
        let specifier_it = self.module_to_specifier_map.find(global_module.p());
        check!(!eq(specifier_it, self.module_to_specifier_map.end()), c"specifier_it != module_to_specifier_map.end()");
        *ret.m() = string::new_copy(specifier_it.second.p());
    }

    #[inline]
    pub unsafe fn get_module(&self, module_specifier_and_type: Ptr<pair<string, ModuleType>>) -> Local<Module> {
        let module_it = self.module_map.find_mut(module_specifier_and_type);
        check!(ne(module_it, self.module_map.end_mut()), c"module_it != module_map.end()");
        module_it.arrow().second.get(self.isolate)
    }

    #[inline]
    pub unsafe fn get_module_source(&self, module_specifier_and_type: Ptr<pair<string, ModuleType>>) -> Local<Object> {
        let module_source_it = self.module_source_map.find_mut(module_specifier_and_type);
        check!(ne(module_source_it, self.module_source_map.end_mut()), c"module_source_it != module_source_map.end()");
        module_source_it.arrow().second.get(self.isolate)
    }

    #[inline]
    pub unsafe fn module_type_from_import_specifier_and_attributes(
        specifier: Ptr<string>,
        import_attributes: Local<FixedArray>,
        has_positions: bool,
    ) -> ModuleType {
        let isolate = Isolate::get_current();
        let v8_assertion_entry_size: i32 = if has_positions { 3 } else { 2 };
        let mut i: i32 = 0;
        while i < import_attributes.length() {
            {
                let v8_assertion_key = import_attributes.get(i).as_string();
                rt::object!(string, assertion_key = to_stl_string(isolate, v8_assertion_key));
                if eq_str(assertion_key, c"type".p()) {
                    let v8_assertion_value = import_attributes.get(i + 1).as_string();
                    rt::object!(string, assertion_value = to_stl_string(isolate, v8_assertion_value));
                    if eq_str(assertion_value, c"json".p()) {
                        return ModuleType::JSON;
                    } else if eq_str(assertion_value, c"text".p()) && V8_FLAGS.js_import_text.to_value() {
                        return ModuleType::Text;
                    } else if eq_str(assertion_value, c"bytes".p()) && V8_FLAGS.js_import_bytes.to_value() {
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
        if specifier.ends_with_str(c".wasm".p()) {
            return ModuleType::WebAssembly;
        }
        ModuleType::JavaScript
    }
}

pub type Enum = u32;
pub const MODULE_EMBEDDER_DATA_INDEX: Enum = 0;
pub const INSPECTOR_CLIENT_INDEX: Enum = 1;

pub unsafe fn initialize_module_embedder_data(context: Local<Context>) -> CppGCManagedPtr<ModuleEmbedderData> {
    let i_isolate = isolate::Isolate::Current();
    let module_embedder_data_estimate = (4i32 * 1024) as usize; // module map.
    let module_data_managed = DirectHandleModuleEmbedderData::from_handle(CppGCManaged::<ModuleEmbedderData>::create(
        i_isolate,
        module_embedder_data_estimate,
        make_shared_with_arg::<_, _, Ptr<Isolate>>(i_isolate.cast()),
        AllocationType::Young,
    ));
    let module_data = Local::<Data>::from_local_value(Utils::to_local_object(DirectHandle::<
        objects::Object,
        Handle<objects::Object>,
    >::from_direct_handle_module_embedder_data(
        module_data_managed
    )));
    context.set_embedder_data_v3(MODULE_EMBEDDER_DATA_INDEX as i32, module_data);
    module_data_managed.arrow().arrow().arrow().ptr::<{ TypeIdForManaged::<ModuleEmbedderData>::VALUE as u32 }>()
}

pub unsafe fn get_module_data_from_context(context: Local<Context>) -> CppGCManagedPtr<ModuleEmbedderData> {
    let module_data = context.get_embedder_data_v2(MODULE_EMBEDDER_DATA_INDEX as i32);
    let module_data_managed =
        cast::<CppGCManaged<ModuleEmbedderData>, objects::Object, _, DirectHandleModuleEmbedderData>(
            Utils::open_direct_handle::<_, objects::Object, Handle<objects::Object>>(module_data),
        );
    module_data_managed.arrow().arrow().arrow().ptr::<{ TypeIdForManaged::<ModuleEmbedderData>::VALUE as u32 }>()
}

pub unsafe fn create_script_origin(
    isolate: Ptr<Isolate>,
    resource_name: Local<String>,
    type_: ScriptType,
) -> ScriptOrigin {
    let options = PrimitiveArray::make(isolate, HOST_DEFINED_OPTIONS_LENGTH);
    options.set(
        isolate,
        0,
        Local::from_local_integer(Integer::make(isolate, HOST_DEFINED_OPTIONS_MAGIC_CONSTANT as i32)),
    );
    options.set(isolate, 1, Local::from_local(resource_name));
    rt::local!(
        v = ScriptOrigin::construct(
            Local::from_local(resource_name),
            0,
            0,
            false,
            -1,
            Local::new(),
            false,
            false,
            matches!(type_, ScriptType::Module),
            Local::<Data>::from_local_primitive_array(options)
        )
    );
    *v
}

pub unsafe fn is_valid_host_defined_options(
    context: Local<Context>,
    options: Local<Data>,
    resource_name: Local<Value>,
) -> bool {
    if !options.is_fixed_array() {
        return false;
    }
    let array = options.as_fixed_array();
    if array.length() != HOST_DEFINED_OPTIONS_LENGTH {
        return false;
    }
    let mut magic: u32 = 0;
    if !array.get(0).as_value().uint32_value(context).to(magic.p()) {
        return false;
    }
    if magic != HOST_DEFINED_OPTIONS_MAGIC_CONSTANT {
        return false;
    }
    array.get(1).as_string().strict_equals(resource_name)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D8WasmAsyncResolvePromiseTask {
    pub base: Task,
    pub isolate: Ptr<Isolate>,
    pub context: Global<Context>,
    pub resolver: Global<PromiseResolver>,
    pub result: Global<Value>,
    pub success: WasmAsyncSuccess,
}

rt::derives!(D8WasmAsyncResolvePromiseTask, base: Task);

impl D8WasmAsyncResolvePromiseTask {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<D8WasmAsyncResolvePromiseTaskVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(D8_WASM_ASYNC_RESOLVE_PROMISE_TASK_VTABLE));
        self.result.destroy();
        self.resolver.destroy();
        self.context.destroy();
        Task::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
        context: Local<Context>,
        resolver: Local<PromiseResolver>,
        result: Local<Value>,
        success: WasmAsyncSuccess,
    ) -> Self {
        let mut this = Self {
            base: Task::new(),
            isolate,
            context: Global::with_isolate(isolate, context),
            resolver: Global::with_isolate(isolate, resolver),
            result: Global::with_isolate(isolate, result),
            success,
        };
        this.vptr = Ptr::new(rt::table!(D8_WASM_ASYNC_RESOLVE_PROMISE_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let context = self.context.get(self.isolate);
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        let resolver = self.resolver.get(self.isolate);
        let result = self.result.get(self.isolate);
        let ret_: Maybe<bool> = if matches!(self.success, WasmAsyncSuccess::Success) {
            resolver.resolve(context, result)
        } else {
            resolver.reject(context, result)
        };
        // It's guaranteed that no exceptions will be thrown by these
        // operations, but execution might be terminating.
        check!(
            (if ret_.is_just() { ret_.from_just() } else { self.isolate.is_execution_terminating() }),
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
        type_info: ptr::null(),
        slots: D8WasmAsyncResolvePromiseTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
        },
    },));

pub unsafe fn d8_wasm_async_resolve_promise_callback(
    isolate: Ptr<Isolate>,
    context: Local<Context>,
    resolver: Local<PromiseResolver>,
    result: Local<Value>,
    success: WasmAsyncSuccess,
) {
    // We have to resolve the promise in a separate task which is not a cancelable
    // task, to avoid a deadlock when {quit()} is called in the then-handler of
    // the result promise.
    rt::scoped(G_PLATFORM.p().get_foreground_task_runner(isolate)).0.post_task(
        unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<
                _,
                unique_ptr<D8WasmAsyncResolvePromiseTask, default_delete<D8WasmAsyncResolvePromiseTask>>,
            >(D8WasmAsyncResolvePromiseTask::new(
                isolate, context, resolver, result, success,
            )))
            .0,
        )),
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_8_VALUE.p() }),
    );
}

pub unsafe fn d8_wasm_async_resolve_promise_callback_plain(p0: *mut Isolate, p1: usize, p2: usize, p3: usize, p4: i32) {
    d8_wasm_async_resolve_promise_callback(
        Ptr::new(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        WasmAsyncSuccess::from_raw(p4),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RethrowIfNotReportingScope {
    pub try_catch: Ptr<TryCatch>,
    pub report_exceptions: ReportExceptions,
}

impl RethrowIfNotReportingScope {
    #[inline]
    pub unsafe fn new(try_catch: Ptr<TryCatch>, report_exceptions: ReportExceptions) -> Self {
        Self { try_catch, report_exceptions }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if matches!(self.report_exceptions, ReportExceptions::NoReportExceptions)
            && self.try_catch.has_caught()
            && !self.try_catch.has_terminated()
        {
            self.try_catch.re_throw();
        }
    }
}

impl rt::Destroy for RethrowIfNotReportingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut RethrowIfNotReportingScope) { RethrowIfNotReportingScope::destroy(&*this) }
}

impl Shell {
    /// Boolean return values (for any method below) typically denote "success".
    /// We return `false` on uncaught exceptions, except for termination
    /// exceptions. For `execute_source`, `ReportExceptions` reports and clears
    /// caught exceptions, whereas `NoReportExceptions` rethrows them.
    /// Executes a source within the current v8 context.
    pub unsafe fn execute_source(
        isolate: Ptr<Isolate>,
        source: Ptr<ShellSource>,
        name: Local<String>,
        report_exceptions: ReportExceptions,
        out_result: Ptr<Global<Value>>,
    ) -> bool {
        let i_isolate = isolate.cast::<isolate::Isolate>();
        if i_isolate.is_execution_terminating() {
            return true;
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(try_catch = TryCatch::construct(isolate));
        try_catch.set_verbose(matches!(report_exceptions, ReportExceptions::ReportExceptions));
        let _rethrow_scope = rt::scoped(RethrowIfNotReportingScope::new(try_catch, report_exceptions));
        let mut source_str = Local::<String>::new();
        if V8_FLAGS.parse_only.to_value()
            || matches!(SHELL_OPTIONS.code_cache_options.to_value(), CodeCacheOptions::ProduceCache)
            || matches!(SHELL_OPTIONS.code_cache_options.to_value(), CodeCacheOptions::ProduceCacheAfterExecute)
        {
            if !source.convert_to_string(isolate).to_local(source_str.p()) {
                return false;
            }
        }
        if V8_FLAGS.parse_only.to_value() {
            let _state = rt::scoped(VMState::<{ StateTag::PARSER as u16 }>::new(i_isolate));
            let str_ = Utils::open_direct_handle_string(source_str.deref());
            // Set up ParseInfo.
            rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
            rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(i_isolate));
            let flags = UnoptimizedCompileFlags::for_toplevel_compile(
                i_isolate,
                true,
                construct_language_mode(V8_FLAGS.use_strict.to_value()),
                REPLMode::No,
                ScriptType::Classic,
                V8_FLAGS.lazy.to_value(),
            );
            if (SHELL_OPTIONS.compile_options.to_value() & ScriptCompiler::EAGER_COMPILE) as i32 != 0 {
                flags.set_is_eager(true);
            }
            rt::object!(parse_info = ParseInfo::construct(i_isolate, flags, compile_state.p(), reusable_state));
            let mut script = parse_info.create_script_isolate(
                i_isolate,
                str_,
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                ScriptOriginOptions::with_is_shared_cross_origin(false, false, false, false),
                NativesFlag::NOT_NATIVES_CODE,
            );
            if !parse_program(parse_info, DirectHandle::from_handle(script), i_isolate, ReportStatisticsMode::new(true))
            {
                parse_info.pending_error_handler().prepare_errors(i_isolate, parse_info.ast_value_factory());
                parse_info.pending_error_handler().report_errors(i_isolate, script);
                rt::fprintf(*stderr.p(), c"Failed parsing\n".p(), rt::va!());
                return false;
            }
            return true;
        }
        // Explicitly check for stack overflows. This method can be called
        // recursively, and since we consume quite some stack space for the C++
        // frames, the stack check in the called frame might be too late.
        if StackLimitCheck::new(i_isolate).has_overflowed() {
            i_isolate.stack_overflow();
            if matches!(report_exceptions, ReportExceptions::ReportExceptions) {
                i_isolate.report_pending_messages(true);
            }
            return false;
        }
        let data = PerIsolateData::get(isolate);
        let realm =
            Local::make_persistent_base(isolate, data.realms.index_mut(data.realm_current as usize).context.base.p());
        rt::object!(context_scope = ContextScope::construct(realm));
        let context = isolate.get_current_context();
        let origin = create_script_origin(isolate, name, ScriptType::Classic);
        let mut i: i32 = 1;
        while i < SHELL_OPTIONS.repeat_compile.to_value() {
            {
                let _handle_scope_for_compiling = rt::scoped(HandleScope::new(isolate));
                if Self::compile_source::<Script, { ScriptType::Classic as i32 }>(isolate, context, source, origin.p())
                    .is_empty()
                {
                    return false;
                }
            }
            i += 1;
        }
        let mut script = Local::<Script>::new();
        if !Self::compile_source::<Script, { ScriptType::Classic as i32 }>(isolate, context, source, origin.p())
            .to_local(script.p())
        {
            return false;
        }
        rt::scoped!(CppGCManagedPtr<ModuleEmbedderData>, module_data = get_module_data_from_context(realm));
        {
            rt::object!(string, t = to_stl_string(isolate, name));
            module_data.arrow_mut().origin.assign_move(t);
        }
        if matches!(SHELL_OPTIONS.code_cache_options.to_value(), CodeCacheOptions::ProduceCache) {
            // Serialize and store it in memory for the next execution.
            let cached_data = ScriptCompiler::create_code_cache(script.get_unbound_script());
            Self::store_in_code_cache(isolate, Local::from_local(source_str), cached_data, ScriptType::Classic);
            if !cached_data.is_null() {
                cached_data.destroy();
                rt::operator_delete(cached_data.cast::<rt::c_void>());
            }
        }
        if SHELL_OPTIONS.compile_only.to_bool() {
            return true;
        }
        if (SHELL_OPTIONS.compile_options.to_value() & ScriptCompiler::CONSUME_CODE_CACHE) as i32 != 0 {
            let i_script = <DirectHandle<script::Script>>::with_object(
                cast::<script::Script, HeapObject, _, Tagged<script::Script>>(
                    Utils::open_direct_handle_script(script.deref()).shared().script(),
                ),
                i_isolate,
            );
            // TODO(cbruni, chromium:1244145): remove once context-allocated.
            i_script.set_host_defined_options(
                cast::<fixed_array::FixedArray, objects::Object, _, _>(
                    Utils::open_direct_handle_data(origin.get_host_defined_options().deref()).deref_object(),
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        let maybe_result = script.run(realm);
        if matches!(SHELL_OPTIONS.code_cache_options.to_value(), CodeCacheOptions::ProduceCacheAfterExecute)
            && !isolate.is_execution_terminating()
        {
            // Serialize and store it in memory for the next execution.
            let cached_data = ScriptCompiler::create_code_cache(script.get_unbound_script());
            Self::store_in_code_cache(isolate, Local::from_local(source_str), cached_data, ScriptType::Classic);
            if !cached_data.is_null() {
                cached_data.destroy();
                rt::operator_delete(cached_data.cast::<rt::c_void>());
            }
        }
        data.m().realm_current = data.realm_switch;
        let mut result = Local::<Value>::new();
        if !maybe_result.to_local(result.p()) {
            if try_catch.has_terminated() {
                // Re-request terminate execution as it's been cleared, so
                // Shell::finish_executing doesn't waste time draining all enqueued tasks
                // and microtasks.
                isolate.terminate_execution();
                return true;
            }
            rt::dcheck!(try_catch.has_caught());
            return false;
        } else if !out_result.is_null() {
            out_result.reset_with_isolate(isolate, result.p());
        }
        // It's possible that a FinalizationRegistry cleanup task threw an error.
        !try_catch.has_caught()
    }
}

pub unsafe fn is_absolute_path(path: Ptr<string>) -> bool { *path.index(0) as u8 == b'/' }

pub unsafe fn get_working_directory(ret: Ptr<string>) {
    rt::local!(curdir, [i8; 4096]);
    check_not_null!(Ptr::new(getcwd(curdir.raw() as *mut i8, 4096)), c"(getcwd(curdir, 4096)) != nullptr");
    *ret.m() = string::with_value(curdir.cast(), rt::zeroed!(allocator<i8>));
}

/// Returns the directory part of path, without the trailing '/'.
pub unsafe fn dir_name(ret: Ptr<string>, path: Ptr<string>) {
    if !is_absolute_path(path) {
        get_working_directory(ret);
        return;
    }
    let last_slash = path.find_last_of_i8(b'/' as i8, usize::MAX);
    rt::dcheck!(last_slash != usize::MAX);
    path.substr(ret, 0, last_slash);
}

/// Resolves path to an absolute path if necessary, and does some
/// normalization (eliding references to the current directory
/// and replacing backslashes with slashes).
pub unsafe fn normalize_path(ret: Ptr<string>, path: Ptr<string>, dir_name: Ptr<string>) {
    rt::dcheck!(!path.starts_with_str(DATA_URL_PREFIX.p().cast()));
    rt::scoped!(string, absolute_path = string::new());
    if is_absolute_path(path) {
        absolute_path.assign_str_str_2(path);
    } else {
        rt::object!(string, t = add_copy(dir_name, b'/' as i8));
        rt::object!(string, t_2 = add_string_string_copy(t, path));
        absolute_path.assign_move(t_2);
    }
    replace(absolute_path.begin_mut(), absolute_path.end_mut(), Ptr::to(&mut 92), Ptr::to(&mut (b'/' as i8)));
    rt::scoped!(vector<string, allocator<string>>, segments = vector::<string, allocator<string>>::new());
    rt::object!(segment_stream = istringstream::construct_copy(absolute_path.p(), ios_base::IN));
    rt::scoped!(string, segment = string::new());
    while rt::virtual_base::<istream, ios>(getline_with_dlm(segment_stream.cast(), segment.p(), b'/' as i8), -3)
        .to_bool()
    {
        if eq_str(segment.p(), c"..".p()) {
            if !segments.empty() {
                segments.pop_back_2();
            }
        } else if !eq_str(segment.p(), Ptr::new(rt::EMPTY.as_ptr())) && !eq_str(segment.p(), c".".p()) {
            segments.push_back_copy_3(segment.p());
        }
    }
    // Join path segments.
    rt::object!(os = ostringstream::construct());
    print_str(os.cast(), c"/".p());
    if segments.size() > 1 {
        copy_2(segments.begin_mut(), segments.end_mut().sub(1), ostream_iterator::new(os.cast(), c"/".p()));
        print_string(os.cast(), segments.rbegin_mut().deref());
    } else if segments.size() == 1 {
        print_string(os.cast(), segments.index_mut(0));
    }
    os.str(ret);
}

/// Resolves specifier to an absolute path if necessary, and does some
/// normalization (eliding references to the current directory
/// and replacing backslashes with slashes).
///
/// If specifier is a data URL or a regular URL, it is returned unchanged.
pub unsafe fn normalize_module_specifier(ret: Ptr<string>, specifier: Ptr<string>, dir_name: Ptr<string>) {
    if specifier.starts_with_str(DATA_URL_PREFIX.p().cast())
        || specifier.starts_with_str(c"http://".p())
        || specifier.starts_with_str(c"https://".p())
    {
        *ret.m() = string::new_copy(specifier);
        return;
    }
    normalize_path(ret, specifier, dir_name);
}

pub unsafe fn remove_extension(ret: Ptr<string>, file_path: Ptr<string>) {
    let last_slash = file_path.find_last_of(c"/\\".p(), usize::MAX);
    let last_dot = file_path.find_last_of_i8(b'.' as i8, usize::MAX);
    // Check that the dot is part of the file name.
    if last_dot != usize::MAX && (last_slash == usize::MAX || last_dot > last_slash) {
        file_path.substr(ret, 0, last_dot);
        return;
    }
    // No extension to remove
    *ret.m() = string::new_copy(file_path);
}

pub unsafe fn resolve_module_callback(
    context: Local<Context>,
    specifier: Local<String>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    let isolate = Isolate::get_current();
    rt::scoped!(CppGCManagedPtr<ModuleEmbedderData>, module_data = get_module_data_from_context(context));
    rt::object!(string, mut referrer_specifier = module_data.arrow_mut().get_module_specifier(referrer));
    rt::object!(string, stl_specifier = to_stl_string(isolate, specifier));
    rt::local!(absolute_path, string);
    {
        rt::object!(string, t = dir_name(referrer_specifier.p()));
        normalize_module_specifier(absolute_path, stl_specifier, t);
    }
    let _absolute_path = rt::guard(absolute_path);
    let mut module_type =
        ModuleEmbedderData::module_type_from_import_specifier_and_attributes(stl_specifier, import_attributes, true);
    rt::temp!(t, pair<string, ModuleType>);
    MaybeLocal::from_local(module_data.arrow_mut().get_module({
        make_pair_2::<Ptr<string>, Ptr<ModuleType>, string, _, _>(t.p(), absolute_path, module_type.p());
        t.live()
    }))
}

pub unsafe fn resolve_module_callback_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal<Module> {
    resolve_module_callback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

pub unsafe fn resolve_module_source_callback(
    context: Local<Context>,
    specifier: Local<String>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Object> {
    let isolate = Isolate::get_current();
    rt::scoped!(CppGCManagedPtr<ModuleEmbedderData>, module_data = get_module_data_from_context(context));
    rt::object!(string, mut referrer_specifier = module_data.arrow_mut().get_module_specifier(referrer));
    rt::object!(string, stl_specifier = to_stl_string(isolate, specifier));
    rt::local!(absolute_path, string);
    {
        rt::object!(string, t = dir_name(referrer_specifier.p()));
        normalize_module_specifier(absolute_path, stl_specifier, t);
    }
    let _absolute_path = rt::guard(absolute_path);
    let mut module_type =
        ModuleEmbedderData::module_type_from_import_specifier_and_attributes(stl_specifier, import_attributes, true);
    rt::temp!(t, pair<string, ModuleType>);
    MaybeLocal::from_local(module_data.arrow_mut().get_module_source({
        make_pair_2::<Ptr<string>, Ptr<ModuleType>, string, _, _>(t.p(), absolute_path, module_type.p());
        t.live()
    }))
}

pub unsafe fn resolve_module_source_callback_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal<Object> {
    resolve_module_source_callback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

impl Shell {
    pub unsafe fn fetch_module_source(
        referrer: Local<Module>,
        context: Local<Context>,
        module_specifier: Ptr<string>,
        mut module_type: ModuleType,
    ) -> MaybeLocal<Object> {
        let isolate = Isolate::get_current();
        rt::scoped!(CppGCManagedPtr<ModuleEmbedderData>, module_data = get_module_data_from_context(context));
        // Loading modules is only allowed for local absolute paths.
        if !is_absolute_path(module_specifier) {
            rt::object!(msg = ostringstream::construct());
            print_str(
                print_string_view(
                    print_str(msg.cast(), c"d8: Reading module from ".p()),
                    truncate_for_error(module_specifier.to_basic_string_view()),
                ),
                c" is not supported.".p(),
            );
            if !referrer.base.is_empty() {
                rt::object!(string, mut referrer_specifier = module_data.arrow_mut().get_module_specifier(referrer));
                print_string(print_str(msg.cast(), c"\n    imported by ".p()), referrer_specifier.p());
            }
            throw_error_string_view(isolate, msg.view());
            return MaybeLocal::new();
        }
        rt::scoped!(unique_ptr<MemoryMappedFile, default_delete<MemoryMappedFile>>, file = Self::read_file_data(isolate, module_specifier.c_str(), true));
        if !file.to_bool() {
            rt::object!(msg = ostringstream::construct());
            print_string_view(
                print_str(msg.cast(), c"d8: Error reading module from ".p()),
                truncate_for_error(module_specifier.to_basic_string_view()),
            );
            if !referrer.base.is_empty() {
                rt::object!(string, mut referrer_specifier = module_data.arrow_mut().get_module_specifier(referrer));
                rt::object!(string, t = add_str_copy(c"\n    imported by ".p(), referrer_specifier.p()));
                print_string(msg.cast(), t);
            }
            throw_error_string_view(isolate, msg.view());
            return MaybeLocal::new();
        }
        let mut module_source = Local::<Object>::new();
        match module_type {
            ModuleType::WebAssembly => {
                if !WasmModuleObject::compile(
                    isolate,
                    span::with_first(
                        file.arrow().cast::<PosixMemoryMappedFile>().memory().cast(),
                        file.arrow().cast::<PosixMemoryMappedFile>().size(),
                    ),
                )
                .to_local_2(module_source.p())
                {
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
                            Ptr::new(rt::literal(b"Module source can not be imported for type\0")),
                            NewStringType::Normal,
                        ),
                        Local::new(),
                    ),
                );
                return MaybeLocal::new();
            }
        }
        rt::check!(!{
            rt::temp!(t, pair<string, ModuleType>);
            rt::temp!(t_3, Global<Object>);
            rt::temp!(t_2, PairStringPairConstObject);
            !module_data.arrow_mut().module_source_map.insert_pair({
                make_pair_2::<Ptr<string>, Ptr<ModuleType>, string, _, _>(t.p(), module_specifier, module_type.p());
                let a = t.live();
                *t_3.p().m() = Global::with_isolate(isolate, module_source);
                make_pair_4::<pair<string, ModuleType>, Global<Object>, pair<string, ModuleType>, Global<Object>, _>(t_2.p(), a, t_3.live());
                t_2.live()
            }).second
        }, v8_fatal, c"module_data->module_source_map .insert(std::make_pair(std::make_pair(module_specifier, module_type), Global<Object>(isolate, module_source))) .second");
        MaybeLocal::from_local(module_source)
    }

    /// file_name must be either an absolute path to the filesystem or a data URL.
    pub unsafe fn fetch_module_tree(
        referrer: Local<Module>,
        context: Local<Context>,
        module_specifier: Ptr<string>,
        mut module_type: ModuleType,
    ) -> MaybeLocal<Module> {
        let isolate = Isolate::get_current();
        if matches!(module_type, ModuleType::WebAssembly) {
            throw_error::<67, 67>(
                isolate,
                Ptr::new(rt::literal(b"d8: WebAssembly modules are only supported in source phase imports\0")),
            );
            return MaybeLocal::new();
        }
        rt::scoped!(CppGCManagedPtr<ModuleEmbedderData>, module_data = get_module_data_from_context(context));
        // DCHECK_IMPLIES(referrer.is_empty(), module_data->inserted_modules.empty());
        let mut source_text = MaybeLocal::<String>::new();
        rt::scoped!(unique_ptr<MemoryMappedFile, default_delete<MemoryMappedFile>>, raw_file = unique_ptr::<MemoryMappedFile, default_delete<MemoryMappedFile>>::new());
        let mut found_in_bundle = false;
        if SHELL_OPTIONS.bundle.to_bool() {
            rt::object!(
                lock_guard = ParkedMutexGuard::construct(
                    isolate.cast::<isolate::Isolate>().main_thread_local_isolate(),
                    BUNDLE_MODULE_FILES_MUTEX.p().pointer::<8>()
                )
            );
            let it = BUNDLE_MODULE_FILES.p().find_mut(module_specifier);
            if !eq(it, BUNDLE_MODULE_FILES.p().end_mut()) {
                source_text = String::new_from_utf8(isolate, it.second.c_str(), NewStringType::Normal, -1);
                found_in_bundle = true;
            }
        }
        if !found_in_bundle {
            if module_specifier.starts_with_str(DATA_URL_PREFIX.p().cast()) {
                if module_specifier.length() <= String::MAX_LENGTH as usize {
                    source_text =
                        String::new_from_utf8(isolate, module_specifier.c_str().add(21), NewStringType::Normal, -1);
                }
            } else if is_absolute_path(module_specifier) {
                if matches!(module_type, ModuleType::Bytes) {
                    raw_file.assign_move::<(), (), ()>(Ptr::to(
                        &mut rt::scoped(Self::read_file_data(isolate, module_specifier.c_str(), false)).0,
                    ));
                } else {
                    source_text = Self::read_file_isolate(isolate, module_specifier.c_str(), false);
                    if source_text.is_empty() && SHELL_OPTIONS.fuzzy_module_file_extensions.to_bool() {
                        rt::object!(string, mut fallback_file_name = add_string_copy(module_specifier, c".js".p()));
                        source_text = Self::read_file_isolate(isolate, fallback_file_name.c_str(), false);
                        if source_text.is_empty() {
                            {
                                rt::object!(string, t = add_string_copy(module_specifier, c".mjs".p()));
                                fallback_file_name.assign_move(t);
                            }
                            source_text = Self::read_file_isolate(isolate, fallback_file_name.c_str(), true);
                        }
                    }
                }
            } else {
                // Loading modules is only allowed for local absolute paths.
                rt::object!(msg = ostringstream::construct());
                print_str(
                    print_string_view(
                        print_str(msg.cast(), c"d8: Reading module from ".p()),
                        truncate_for_error(module_specifier.to_basic_string_view()),
                    ),
                    c" is not supported.".p(),
                );
                if !referrer.base.is_empty() {
                    rt::object!(string, mut referrer_specifier = module_data.arrow_mut().get_module_specifier(referrer));
                    print_string(print_str(msg.cast(), c"\n    imported by ".p()), referrer_specifier.p());
                }
                throw_error_string_view(isolate, msg.view());
                return MaybeLocal::new();
            }
        }
        let mut resource_name = Local::<String>::new();
        if (matches!(module_type, ModuleType::Bytes) && !raw_file.to_bool())
            || (!matches!(module_type, ModuleType::Bytes) && source_text.is_empty())
            || !String::new_from_utf8(isolate, module_specifier.c_str(), NewStringType::Normal, -1)
                .to_local(resource_name.p())
        {
            rt::object!(msg = ostringstream::construct());
            print_string_view(
                print_str(msg.cast(), c"d8: Error reading module from ".p()),
                truncate_for_error(module_specifier.to_basic_string_view()),
            );
            if !referrer.base.is_empty() {
                rt::object!(string, mut referrer_specifier = module_data.arrow_mut().get_module_specifier(referrer));
                rt::object!(string, t = add_str_copy(c"\n    imported by ".p(), referrer_specifier.p()));
                print_string(msg.cast(), t);
            }
            throw_error_string_view(isolate, msg.view());
            return MaybeLocal::new();
        }
        let origin = create_script_origin(isolate, resource_name, ScriptType::Module);
        let mut module = Local::<Module>::new();
        if matches!(module_type, ModuleType::JavaScript) {
            let _source = rt::scoped(ScriptCompilerSource::with_origin(
                source_text.to_local_checked(),
                origin.p(),
                Ptr::null(),
                Ptr::null(),
            ));
            if !Self::compile_source::<Module, { ScriptType::Module as i32 }>(
                isolate,
                context,
                Ptr::to(&mut ShellSource::from_string(source_text.to_local_checked())),
                origin.p(),
            )
            .to_local(module.p())
            {
                return MaybeLocal::new();
            }
            if matches!(SHELL_OPTIONS.code_cache_options.to_value(), CodeCacheOptions::ProduceCache) {
                let cached_data =
                    ScriptCompiler::create_code_cache_unbound_module_script(module.get_unbound_module_script());
                Self::store_in_code_cache(
                    isolate,
                    Local::from_local(source_text.to_local_checked()),
                    cached_data,
                    ScriptType::Module,
                );
                if !cached_data.is_null() {
                    cached_data.destroy();
                    rt::operator_delete(cached_data.cast::<rt::c_void>());
                }
            } else if matches!(SHELL_OPTIONS.code_cache_options.to_value(), CodeCacheOptions::ProduceCacheAfterExecute)
            {
                module_data.arrow_mut().modules_pending_code_cache.emplace_back_global::<Global<Module>>(
                    Ptr::to(&mut rt::scoped(Global::with_isolate(isolate, source_text.to_local_checked())).0),
                    Ptr::to(&mut rt::scoped(Global::with_isolate(isolate, module)).0),
                );
            }
        } else if matches!(module_type, ModuleType::JSON) {
            let mut parsed_json = Local::<Value>::new();
            if !JSON::parse(context, source_text.to_local_checked(), OptionalScriptOrigin::from_nullopt_t(NULLOPT))
                .to_local(parsed_json.p())
            {
                return MaybeLocal::new();
            }
            let mut export_names = to_array::<Local<String>>(Ptr::to(&mut [Ptr::to(&mut String::new_from_utf8(
                isolate,
                c"default".p(),
                NewStringType::Normal,
                -1,
            ))
            .to_local_checked()]));
            module = Module::create_synthetic_module(
                isolate,
                resource_name,
                Ptr::to(&mut span::from_array_mut(export_names.p())),
                Some(Self::json_module_evaluation_steps_plain),
                Local::<Data>::from_local_value(parsed_json),
            );
        } else if matches!(module_type, ModuleType::Text) {
            let mut export_names = to_array::<Local<String>>(Ptr::to(&mut [Ptr::to(&mut String::new_from_utf8(
                isolate,
                c"default".p(),
                NewStringType::Normal,
                -1,
            ))
            .to_local_checked()]));
            module = Module::create_synthetic_module(
                isolate,
                resource_name,
                Ptr::to(&mut span::from_array_mut(export_names.p())),
                Some(Self::text_module_evaluation_steps_plain),
                Local::from_local(source_text.to_local_checked()),
            );
        } else if matches!(module_type, ModuleType::Bytes) {
            check_5!(raw_file, c"raw_file");
            let buffer = ArrayBuffer::make_usize(
                isolate,
                raw_file.arrow().cast::<PosixMemoryMappedFile>().size(),
                BackingStoreInitializationMode::ZeroInitialized,
            );
            if raw_file.arrow().cast::<PosixMemoryMappedFile>().size() > 0 {
                rt::memcpy(
                    rt::scoped(buffer.get_backing_store()).0.data(),
                    raw_file.arrow().cast::<PosixMemoryMappedFile>().memory(),
                    raw_file.arrow().cast::<PosixMemoryMappedFile>().size(),
                );
            }
            let i_buffer = Utils::open_direct_handle_array_buffer(buffer.deref());
            i_buffer.make_immutable(isolate.cast());
            let uint8_array = Uint8Array::make(
                Local::from_local_array_buffer(buffer),
                0,
                raw_file.arrow().cast::<PosixMemoryMappedFile>().size(),
            );
            let mut export_names = to_array::<Local<String>>(Ptr::to(&mut [Ptr::to(&mut String::new_from_utf8(
                isolate,
                c"default".p(),
                NewStringType::Normal,
                -1,
            ))
            .to_local_checked()]));
            module = Module::create_synthetic_module(
                isolate,
                resource_name,
                Ptr::to(&mut span::from_array_mut(export_names.p())),
                Some(Self::bytes_module_evaluation_steps_plain),
                Local::from_local_uint8_array(uint8_array),
            );
        } else {
            unreachable!();
        }
        let module_map_inserted: pair<MapIteratorModule, bool> = {
            rt::temp!(t, pair<string, ModuleType>);
            rt::temp!(t_2, Global<Module>);
            rt::temp!(t_3, PairStringPairConstModule);
            module_data.arrow_mut().module_map.insert_pair({
                make_pair_2::<Ptr<string>, Ptr<ModuleType>, string, _, _>(t.p(), module_specifier, module_type.p());
                let a = t.live();
                *t_2.p().m() = Global::with_isolate(isolate, module);
                make_pair_4::<pair<string, ModuleType>, Global<Module>, pair<string, ModuleType>, Global<Module>, _>(
                    t_3.p(),
                    a,
                    t_2.live(),
                );
                t_3.live()
            })
        };
        check!(module_map_inserted.second, c"module_map_inserted.second");
        module_data.arrow_mut().inserted_modules.push_back_copy(module_map_inserted.first);
        let module_to_specifier_map_inserted: pair<
            __hash_map_iterator<__hash_iterator<Ptr<HashNodeStringBasicStringModule>>>,
            bool,
        > = {
            rt::temp!(t, Global<Module>);
            rt::temp!(t_2, pair<Global<Module>, string>);
            module_data.arrow_mut().module_to_specifier_map.insert({
                *t.p().m() = Global::with_isolate(isolate, module);
                make_pair_4::<Global<Module>, Ptr<string>, Global<Module>, _, Ptr<Global<Module>>>(
                    t_2.p(),
                    t.live(),
                    module_specifier,
                );
                t_2.live()
            })
        };
        check!(module_to_specifier_map_inserted.second, c"module_to_specifier_map_inserted.second");
        rt::object!(string, dir_name = self::dir_name(module_specifier));
        let mut result = MaybeLocal::from_local(module);
        let module_requests = module.get_module_requests();
        let mut i: i32 = 0;
        let length = module_requests.length();
        'outer: while i < length {
            'next: {
                let module_request = module_requests.get(i).as_module_request();
                rt::object!(string, specifier = to_stl_string(isolate, module_request.get_specifier()));
                rt::object!(string, normalized_specifier = normalize_module_specifier(specifier, dir_name));
                let import_attributes = module_request.get_import_attributes();
                let mut request_module_type = ModuleEmbedderData::module_type_from_import_specifier_and_attributes(
                    normalized_specifier,
                    import_attributes,
                    true,
                );
                if matches!(request_module_type, ModuleType::Invalid) {
                    throw_error::<33, 33>(isolate, Ptr::new(rt::literal(b"Invalid module type was asserted\0")));
                    result = MaybeLocal::<Module>::new();
                    break 'outer;
                }
                if matches!(module_request.get_phase(), ModuleImportPhase::Source) {
                    if {
                        rt::temp!(t, pair<string, ModuleType>);
                        module_data.arrow_mut().module_source_map.count::<strong_ordering>({
                            make_pair_2::<Ptr<string>, Ptr<ModuleType>, string, _, _>(
                                t.p(),
                                normalized_specifier,
                                request_module_type.p(),
                            );
                            t.live()
                        }) != 0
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
                        rt::temp!(t, pair<string, ModuleType>);
                        module_data.arrow_mut().module_map.count::<strong_ordering>({
                            make_pair_2::<Ptr<string>, Ptr<ModuleType>, string, _, _>(
                                t.p(),
                                normalized_specifier,
                                request_module_type.p(),
                            );
                            t.live()
                        }) != 0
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
        if referrer.base.is_empty() {
            if result.is_empty() {
                let range = module_data.arrow_mut().inserted_modules.p();
                for it in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    module_data.arrow_mut().module_to_specifier_map.erase(it.arrow().second.p());
                    module_data.arrow_mut().module_map.erase_tree_iterator(it);
                }
            }
            module_data.arrow_mut().inserted_modules.clear();
        }
        result
    }

    pub unsafe fn json_module_evaluation_steps(context: Local<Context>, module: Local<Module>) -> MaybeLocal<Promise> {
        let isolate = Isolate::get_current();
        let json_value = module.get_synthetic_module_host_defined_options().as_value();
        rt::object!(try_catch = TryCatch::construct(isolate));
        let result = module.set_synthetic_module_export(
            isolate,
            String::new_from_utf8_literal_with_type::<8, 8>(
                isolate,
                Ptr::new(rt::literal(b"default\0")),
                NewStringType::Internalized,
            ),
            json_value,
        );
        // Setting the default export should never fail.
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(!result.is_nothing() && result.from_just(), c"!result.IsNothing() && result.FromJust()");
        let resolver = Ptr::to(&mut PromiseResolver::make(context)).to_local_checked();
        resolver.resolve(context, Local::from_local_primitive(undefined(isolate))).to_checked();
        MaybeLocal::from_local(resolver.get_promise())
    }

    pub unsafe fn text_module_evaluation_steps(context: Local<Context>, module: Local<Module>) -> MaybeLocal<Promise> {
        let isolate = Isolate::get_current();
        let text_value = module.get_synthetic_module_host_defined_options().as_value();
        rt::object!(try_catch = TryCatch::construct(isolate));
        let result = module.set_synthetic_module_export(
            isolate,
            String::new_from_utf8_literal_with_type::<8, 8>(
                isolate,
                Ptr::new(rt::literal(b"default\0")),
                NewStringType::Internalized,
            ),
            text_value,
        );
        // Setting the default export should never fail.
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(!result.is_nothing() && result.from_just(), c"!result.IsNothing() && result.FromJust()");
        let resolver = Ptr::to(&mut PromiseResolver::make(context)).to_local_checked();
        resolver.resolve(context, Local::from_local_primitive(undefined(isolate))).to_checked();
        MaybeLocal::from_local(resolver.get_promise())
    }

    pub unsafe fn bytes_module_evaluation_steps(context: Local<Context>, module: Local<Module>) -> MaybeLocal<Promise> {
        let isolate = Isolate::get_current();
        let bytes_value = module.get_synthetic_module_host_defined_options().as_value();
        rt::object!(try_catch = TryCatch::construct(isolate));
        let result = module.set_synthetic_module_export(
            isolate,
            String::new_from_utf8_literal_with_type::<8, 8>(
                isolate,
                Ptr::new(rt::literal(b"default\0")),
                NewStringType::Internalized,
            ),
            bytes_value,
        );
        // Setting the default export should never fail.
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(!result.is_nothing() && result.from_just(), c"!result.IsNothing() && result.FromJust()");
        let resolver = Ptr::to(&mut PromiseResolver::make(context)).to_local_checked();
        resolver.resolve(context, Local::from_local_primitive(undefined(isolate))).to_checked();
        MaybeLocal::from_local(resolver.get_promise())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DynamicImportData {
    pub isolate: Ptr<Isolate>,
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
    pub unsafe fn destroy(&self) {
        self.resolver.destroy();
        self.import_attributes.destroy();
        self.specifier.destroy();
        self.referrer.destroy();
        self.context.destroy();
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate_: Ptr<Isolate>,
        context_: Local<Context>,
        referrer_: Local<Value>,
        specifier_: Local<String>,
        phase_: ModuleImportPhase,
        import_attributes_: Local<FixedArray>,
        resolver_: Local<PromiseResolver>,
    ) {
        self.m().isolate = isolate_;
        self.m().context = Global::<Context>::new();
        self.m().referrer = Global::<Value>::new();
        self.m().specifier = Global::<String>::new();
        self.m().phase = phase_;
        self.m().import_attributes = Global::<FixedArray>::new();
        self.m().resolver = Global::<PromiseResolver>::new();
        self.context.reset_with_isolate(self.isolate, context_.p());
        self.referrer.reset_with_isolate(self.isolate, referrer_.p());
        self.specifier.reset_with_isolate(self.isolate, specifier_.p());
        self.import_attributes.reset_with_isolate(self.isolate, import_attributes_.p());
        self.resolver.reset_with_isolate(self.isolate, resolver_.p());
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ModuleResolutionDataIndex {
    Resolver = 0,
    NamespaceOrSource = 1,
}

impl Shell {
    pub unsafe fn module_resolution_success_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let module_resolution_data = info.data_v2().as_value().as_array_();
        let context = isolate.get_current_context();
        let resolver =
            Ptr::to(&mut module_resolution_data.get_u32(context, ModuleResolutionDataIndex::Resolver as u32))
                .to_local_checked()
                .as_promise_resolver();
        let namespace_or_source =
            Ptr::to(&mut module_resolution_data.get_u32(context, ModuleResolutionDataIndex::NamespaceOrSource as u32))
                .to_local_checked();
        let data = PerIsolateData::get(isolate);
        let realm = data.realms.index_mut(data.realm_current as usize).context.get(isolate);
        rt::object!(context_scope = ContextScope::construct(realm));
        resolver.resolve(realm, namespace_or_source).to_checked();
    }

    pub unsafe fn module_resolution_success_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::module_resolution_success_callback(Ptr::new(p0))
    }

    pub unsafe fn module_resolution_failure_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let module_resolution_data = info.data_v2().as_value().as_array_();
        let context = isolate.get_current_context();
        let resolver =
            Ptr::to(&mut module_resolution_data.get_u32(context, ModuleResolutionDataIndex::Resolver as u32))
                .to_local_checked()
                .as_promise_resolver();
        let data = PerIsolateData::get(isolate);
        let realm = data.realms.index_mut(data.realm_current as usize).context.get(isolate);
        rt::object!(context_scope = ContextScope::construct(realm));
        rt::dcheck!(info.length() == 1);
        resolver.reject(realm, info.index(0)).to_checked();
    }

    pub unsafe fn module_resolution_failure_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::module_resolution_failure_callback(Ptr::new(p0))
    }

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
        if !maybe_resolver.to_local(resolver.p()) {
            return MaybeLocal::new();
        }
        if !(*resource_name.arrow()).is_null()
            && !is_valid_host_defined_options(context, host_defined_options, resource_name)
        {
            resolver
                .reject(
                    context,
                    Exception::type_error(
                        String::new_from_utf8_literal_with_type::<29, 29>(
                            isolate,
                            Ptr::new(rt::literal(b"Invalid host defined options\0")),
                            NewStringType::Normal,
                        ),
                        Local::new(),
                    ),
                )
                .to_checked();
            return MaybeLocal::from_local(resolver.get_promise());
        }
        let microtask_queue = context.get_microtask_queue();
        if microtask_queue.is_null() {
            // The context is detached, so we reject the import.
            resolver
                .reject(
                    context,
                    Exception::error(
                        String::new_from_utf8_literal_with_type::<46, 46>(
                            isolate,
                            Ptr::new(rt::literal(b"Cannot import module from an inactive context\0")),
                            NewStringType::Normal,
                        ),
                        Local::new(),
                    ),
                )
                .to_checked();
            return MaybeLocal::from_local(resolver.get_promise());
        }
        let data = rt::operator_new(size_of::<DynamicImportData>()).cast::<DynamicImportData>();
        data.construct(isolate, context, resource_name, specifier, phase, import_attributes, resolver);
        PerIsolateData::get(isolate).add_dynamic_import_data(data);
        microtask_queue.cast::<MicrotaskQueue>().enqueue_microtask_isolate_fn_data(
            isolate,
            Some(Self::do_host_import_module_dynamically_plain),
            Local::from_local_external(External::make(isolate, data.cast(), EXTERNAL_POINTER_TYPE_TAG_DEFAULT)),
        );
        MaybeLocal::from_local(resolver.get_promise())
    }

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
            ModuleImportPhase::from_raw(p4),
            rt::same_bytes(p5),
        )
    }

    pub unsafe fn host_initialize_import_meta_object(
        context: Local<Context>,
        module: Local<Module>,
        meta: Local<Object>,
    ) {
        let isolate = Isolate::get_current();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(CppGCManagedPtr<ModuleEmbedderData>, module_data = get_module_data_from_context(context));
        rt::object!(string, mut specifier = module_data.arrow_mut().get_module_specifier(module));
        let url_key = String::new_from_utf8_literal_with_type::<4, 4>(
            isolate,
            Ptr::new(rt::literal(b"url\0")),
            NewStringType::Internalized,
        );
        let url = Ptr::to(&mut String::new_from_utf8(isolate, specifier.c_str(), NewStringType::Normal, -1))
            .to_local_checked();
        meta.create_data_property(context, Local::from_local(url_key), Local::from_local(url)).to_checked();
    }

    pub unsafe fn host_initialize_import_meta_object_plain(p0: usize, p1: usize, p2: usize) {
        Self::host_initialize_import_meta_object(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn host_create_shadow_realm_context(initiator_context: Local<Context>) -> MaybeLocal<Context> {
        let isolate = Isolate::get_current();
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        if context.base.is_empty() {
            throw_error::<37, 37>(isolate, Ptr::new(rt::literal(b"Failed to create ShadowRealm context\0")));
            return MaybeLocal::new();
        }
        rt::scoped!(CppGCManagedPtr<ModuleEmbedderData>, shadow_realm_data = initialize_module_embedder_data(context));
        rt::scoped!(
            CppGCManagedPtr<ModuleEmbedderData>,
            initiator_data = get_module_data_from_context(initiator_context)
        );
        // ShadowRealms are synchronously accessible and are always in the same origin
        // as the initiator context.
        context.set_security_token(initiator_context.get_security_token());
        shadow_realm_data.arrow_mut().origin.assign_str_str_2(initiator_data.arrow_mut().origin.p());
        MaybeLocal::from_local(context)
    }

    pub unsafe fn host_create_shadow_realm_context_plain(p0: usize) -> MaybeLocal<Context> {
        Self::host_create_shadow_realm_context(rt::same_bytes(p0))
    }
}

pub unsafe fn reject_promise_if_execution_is_not_terminating(
    isolate: Ptr<Isolate>,
    realm: Local<Context>,
    resolver: Local<PromiseResolver>,
    try_catch: Ptr<TryCatch>,
) {
    check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    if isolate.is_execution_terminating() {
        Shell::report_exception(isolate, try_catch);
        // Re-request terminate execution as it's been cleared, so
        // Shell::finish_executing doesn't waste time draining all enqueued tasks
        // and microtasks.
        isolate.terminate_execution();
    } else {
        resolver.reject(realm, try_catch.exception()).to_checked();
    }
}

pub unsafe fn chain_dynamic_import_promise(
    isolate: Ptr<Isolate>,
    realm: Local<Context>,
    resolver: Local<PromiseResolver>,
    result_promise: Local<Promise>,
    namespace_or_source: Local<Value>,
) -> Maybe<bool> {
    let module_resolution_data = Array::make(isolate, 0);
    if module_resolution_data.set_prototype(realm, Local::from_local_primitive(null(isolate))).is_nothing() {
        return nothing::<bool>();
    }
    if module_resolution_data
        .set_u32(realm, ModuleResolutionDataIndex::Resolver as u32, Local::from_local_promise_resolver(resolver))
        .is_nothing()
    {
        return nothing::<bool>();
    }
    if module_resolution_data
        .set_u32(realm, ModuleResolutionDataIndex::NamespaceOrSource as u32, namespace_or_source)
        .is_nothing()
    {
        return nothing::<bool>();
    }
    let mut callback_success = Local::<Function>::new();
    if !Function::make(
        realm,
        Some(Shell::module_resolution_success_callback_plain),
        Local::from_local_array(module_resolution_data),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
    )
    .to_local(callback_success.p())
    {
        return nothing::<bool>();
    }
    let mut callback_failure = Local::<Function>::new();
    if !Function::make(
        realm,
        Some(Shell::module_resolution_failure_callback_plain),
        Local::from_local_array(module_resolution_data),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
    )
    .to_local(callback_failure.p())
    {
        return nothing::<bool>();
    }
    if result_promise.then_with_on_rejected(realm, callback_success, callback_failure).is_empty() {
        return nothing::<bool>();
    }
    just(true)
}

impl Shell {
    /// Data is of type DynamicImportData* wrapped in v8::External.
    pub unsafe fn do_host_import_module_dynamically(data: Local<Data>) {
        let current_isolate = isolate::Isolate::Current().cast::<Isolate>();
        let raw_data = data.as_external().value(EXTERNAL_POINTER_TYPE_TAG_DEFAULT);
        let import_data = PerIsolateData::get(current_isolate).lookup_import_data(raw_data);
        check_eq!(current_isolate, import_data.isolate, c"current_isolate == import_data->isolate");
        let isolate = import_data.isolate;
        rt::scoped!(Global<Context>, global_realm = Global::<Context>::new());
        rt::scoped!(Global<PromiseResolver>, global_resolver = Global::<PromiseResolver>::new());
        rt::scoped!(Global<Promise>, global_result_promise = Global::<Promise>::new());
        rt::scoped!(Global<Value>, global_namespace_or_source = Global::<Value>::new());
        rt::object!(try_catch = TryCatch::construct(isolate));
        try_catch.set_verbose(true);
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let realm = import_data.context.get(isolate);
            let referrer = import_data.referrer.get(isolate);
            let v8_specifier = import_data.specifier.get(isolate);
            let phase = import_data.phase;
            let import_attributes = import_data.import_attributes.get(isolate);
            let resolver = import_data.resolver.get(isolate);
            global_realm.reset_with_isolate(isolate, realm.p());
            global_resolver.reset_with_isolate(isolate, resolver.p());
            PerIsolateData::get(isolate).delete_dynamic_import_data(import_data);
            rt::object!(context_scope = ContextScope::construct(realm));
            rt::object!(string, specifier = to_stl_string(isolate, v8_specifier));
            let mut module_type = ModuleEmbedderData::module_type_from_import_specifier_and_attributes(
                specifier,
                import_attributes,
                false,
            );
            if matches!(module_type, ModuleType::Invalid) {
                throw_error::<33, 33>(isolate, Ptr::new(rt::literal(b"Invalid module type was asserted\0")));
                reject_promise_if_execution_is_not_terminating(isolate, realm, resolver, try_catch);
                return;
            }
            rt::scoped!(CppGCManagedPtr<ModuleEmbedderData>, module_data = get_module_data_from_context(realm));
            let mut source_url = rt::room!(string);
            if (*referrer.arrow()).is_null() {
                source_url = string::new_copy(module_data.arrow_mut().origin.p());
            } else {
                to_stl_string(source_url.p(), isolate, referrer.as_string());
            }
            let _source_url = rt::guard(source_url.p());
            rt::local!(dir_name, string);
            {
                rt::object!(string, t = get_working_directory());
                rt::object!(string, t_2 = normalize_module_specifier(source_url.p(), t));
                self::dir_name(dir_name, t_2);
            }
            let _dir_name = rt::guard(dir_name);
            rt::object!(string, absolute_path = normalize_module_specifier(specifier, dir_name));
            match phase {
                ModuleImportPhase::Source => 'switch: {
                    let mut module_source = Local::<Object>::new();
                    let module_it: MapIteratorObject = {
                        rt::temp!(t, pair<string, ModuleType>);
                        module_data.arrow_mut().module_source_map.find_mut({
                            make_pair_2::<Ptr<string>, Ptr<ModuleType>, string, _, _>(
                                t.p(),
                                absolute_path,
                                module_type.p(),
                            );
                            t.live()
                        })
                    };
                    if ne(module_it, module_data.arrow_mut().module_source_map.end_mut()) {
                        module_source = module_it.arrow().second.get(isolate);
                    } else if !Self::fetch_module_source(Local::new(), realm, absolute_path, module_type)
                        .to_local(module_source.p())
                    {
                        break 'switch;
                    }
                    let module_resolver = Ptr::to(&mut PromiseResolver::make(realm)).to_local_checked();
                    module_resolver.resolve(realm, Local::from_local_object(module_source)).to_checked();
                    global_namespace_or_source.reset_with_isolate_2::<Object>(isolate, module_source.p());
                    global_result_promise.reset_with_isolate(isolate, Ptr::to(&mut module_resolver.get_promise()));
                }
                ModuleImportPhase::Defer | ModuleImportPhase::Evaluation => 'switch: {
                    let mut root_module = Local::<Module>::new();
                    let module_it: MapIteratorModule = {
                        rt::temp!(t, pair<string, ModuleType>);
                        module_data.arrow_mut().module_map.find_mut({
                            make_pair_2::<Ptr<string>, Ptr<ModuleType>, string, _, _>(
                                t.p(),
                                absolute_path,
                                module_type.p(),
                            );
                            t.live()
                        })
                    };
                    if ne(module_it, module_data.arrow_mut().module_map.end_mut()) {
                        root_module = module_it.arrow().second.get(isolate);
                    } else if !Self::fetch_module_tree(Local::new(), realm, absolute_path, module_type)
                        .to_local(root_module.p())
                    {
                        break 'switch;
                    }
                    if root_module
                        .instantiate_module_2(
                            realm,
                            Some(resolve_module_callback_plain),
                            Some(resolve_module_source_callback_plain),
                        )
                        .from_maybe(Ptr::to(&mut false))
                    {
                        if matches!(phase, ModuleImportPhase::Evaluation) {
                            let maybe_result = MaybeLocal::from_maybe_local(root_module.evaluate(realm));
                            if maybe_result.is_empty() {
                                break 'switch;
                            }
                            global_result_promise.reset_with_isolate(
                                isolate,
                                Ptr::to(&mut maybe_result.to_local_checked().as_promise()),
                            );
                            global_namespace_or_source
                                .reset_with_isolate(isolate, Ptr::to(&mut root_module.get_module_namespace(phase)));
                        } else {
                            rt::dcheck!(matches!(phase, ModuleImportPhase::Defer));
                            let maybe_result =
                                MaybeLocal::from_maybe_local(root_module.evaluate_for_import_defer(realm));
                            if maybe_result.is_empty() {
                                break 'switch;
                            }
                            global_result_promise.reset_with_isolate(
                                isolate,
                                Ptr::to(&mut maybe_result.to_local_checked().as_promise()),
                            );
                            global_namespace_or_source
                                .reset_with_isolate(isolate, Ptr::to(&mut root_module.get_module_namespace(phase)));
                        }
                    }
                }
            }
        }
        if global_result_promise.is_empty() {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let realm = global_realm.get(isolate);
            let resolver = global_resolver.get(isolate);
            reject_promise_if_execution_is_not_terminating(isolate, realm, resolver, try_catch);
            return;
        }
        {
            // This method is invoked from a microtask, where in general we may have
            // a non-trivial stack. Emptying the message queue below may trigger the
            // execution of a stackless GC. We need to override the embedder stack
            // state, to force scanning the stack, if this happens.
            let heap = isolate.cast::<isolate::Isolate>().heap_mut();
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
        let realm = global_realm.get(isolate);
        let resolver = global_resolver.get(isolate);
        let result_promise = global_result_promise.get(isolate);
        let namespace_or_source = global_namespace_or_source.get(isolate);
        rt::object!(context_scope = ContextScope::construct(realm));
        // Chaining the promise generally does not throw, but execution may be
        // terminating (e.g. when within a worker being terminated). Check the return
        // value to display a helpful message.
        if chain_dynamic_import_promise(isolate, realm, resolver, result_promise, namespace_or_source).is_nothing() {
            reject_promise_if_execution_is_not_terminating(isolate, realm, resolver, try_catch);
        }
    }

    pub unsafe fn produce_module_code_cache_after_execute(isolate: Ptr<Isolate>) {
        if !matches!(SHELL_OPTIONS.code_cache_options.to_value(), CodeCacheOptions::ProduceCacheAfterExecute)
            || isolate.is_execution_terminating()
        {
            return;
        }
        let data = PerIsolateData::get(isolate);
        let realm = data.realms.index_mut(data.realm_current as usize).context.get(isolate);
        rt::object!(context_scope = ContextScope::construct(realm));
        rt::scoped!(CppGCManagedPtr<ModuleEmbedderData>, module_data = get_module_data_from_context(realm));
        let range = module_data.arrow_mut().modules_pending_code_cache.p();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !eq_wrap_iter(begin, end) {
            let parts = begin.deref();
            let source_str = parts.first.p();
            let mod_ = parts.second.p();
            let m = mod_.get(isolate);
            let cached_data = ScriptCompiler::create_code_cache_unbound_module_script(m.get_unbound_module_script());
            Self::store_in_code_cache(
                isolate,
                Local::from_local(source_str.get(isolate)),
                cached_data,
                ScriptType::Module,
            );
            if !cached_data.is_null() {
                cached_data.destroy();
                rt::operator_delete(cached_data.cast::<rt::c_void>());
            }
            begin.inc();
        }
        module_data.arrow_mut().modules_pending_code_cache.clear_2();
    }

    pub unsafe fn execute_module(isolate: Ptr<Isolate>, file_name: Ptr<i8>) -> bool {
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
            let realm = data.realms.index_mut(data.realm_current as usize).context.get(isolate);
            rt::object!(context_scope = ContextScope::construct(realm));
            rt::local!(absolute_path, string);
            {
                rt::scoped!(string, t = string::with_value(file_name, rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = get_working_directory());
                normalize_module_specifier(absolute_path, t.p(), t_2);
            }
            let _absolute_path = rt::guard(absolute_path);
            rt::scoped!(CppGCManagedPtr<ModuleEmbedderData>, module_data = get_module_data_from_context(realm));
            let mut root_module = Local::<Module>::new();
            let module_it: MapIteratorModule = {
                let mut t = rt::room!(ModuleType);
                rt::temp!(t_2, pair<string, ModuleType>);
                module_data.arrow_mut().module_map.find_mut({
                    t = ModuleType::JavaScript;
                    make_pair_2::<Ptr<string>, ModuleType, string, _, _>(t_2.p(), absolute_path, t.p());
                    t_2.live()
                })
            };
            if ne(module_it, module_data.arrow_mut().module_map.end_mut()) {
                root_module = module_it.arrow().second.get(isolate);
            } else if !Self::fetch_module_tree(Local::new(), realm, absolute_path, ModuleType::JavaScript)
                .to_local(root_module.p())
            {
                check!(try_catch.has_caught(), c"try_catch.HasCaught()");
                Self::report_exception(isolate, try_catch);
                return false;
            }
            global_root_module.reset_with_isolate(isolate, root_module.p());
            module_data.arrow_mut().origin.assign_str_str_2(absolute_path);
            if SHELL_OPTIONS.compile_only.to_bool() {
                return true;
            }
            if root_module
                .instantiate_module_2(
                    realm,
                    Some(resolve_module_callback_plain),
                    Some(resolve_module_source_callback_plain),
                )
                .from_maybe(Ptr::to(&mut false))
            {
                let mut result = Local::<Value>::new();
                if root_module.evaluate(realm).to_local_2(result.p()) {
                    global_result_promise.reset_with_isolate(isolate, Ptr::to(&mut result.as_promise()));
                } else {
                    check!(try_catch.has_terminated(), c"try_catch.HasTerminated()");
                    // Re-request terminate execution as it's been cleared, so
                    // Shell::finish_executing doesn't waste time draining all enqueued tasks
                    // and microtasks.
                    isolate.terminate_execution();
                    return true;
                }
            }
        }
        if !global_result_promise.is_empty() {
            Self::empty_message_queues(isolate);
        } else {
            rt::dcheck!(try_catch.has_caught());
            Self::report_exception(isolate, try_catch);
            return false;
        }
        // Loop until module execution finishes
        while !try_catch.has_terminated()
            && (isolate.has_pending_background_tasks()
                || (matches!(
                    ValueHelper::handle_as_value_global(global_result_promise.p()).state(),
                    PromiseState::Pending
                ) && isolate.cast::<isolate::Isolate>().default_microtask_queue().size() > 0))
        {
            Self::complete_message_loop(isolate);
        }
        if try_catch.has_terminated() {
            // Re-request terminate execution as it's been cleared, so
            // Shell::finish_executing doesn't waste time draining all enqueued tasks
            // and microtasks.
            isolate.terminate_execution();
            return true;
        }
        {
            let result_promise = global_result_promise.get(isolate);
            let mut root_module = global_root_module.get(isolate);
            if matches!(result_promise.state(), PromiseState::Rejected) {
                // If the exception has been caught by the promise pipeline, we rethrow
                // here in order to report_exception.
                // TODO(cbruni): Clean this up after we create a new API for the case
                // where TLA is enabled.
                if !try_catch.has_caught() {
                    throw_exception(isolate, result_promise.result());
                    // DCHECK_EQ(try_catch.Exception(), result_promise->Result());
                }
                Self::report_exception(isolate, try_catch);
                return false;
            }
            rt::object!(
                pair<LocalVector<Module>, LocalVector<Message>>,
                parts = root_module.get_stalled_top_level_await_messages(isolate)
            );
            let stalled_messages = parts.second.p();
            // DCHECK_EQ(stalled_modules.size(), stalled_messages.size());
            if stalled_messages.size() > 0 {
                let message = *stalled_messages.index(0);
                Self::report_exception_message(isolate, message, Exception::error(message.get(), Local::new()));
                return false;
            }
        }
        Self::produce_module_code_cache_after_execute(isolate);
        rt::dcheck!(!try_catch.has_caught());
        true
    }

    /// Treat every line as a JSON value and parse it.
    pub unsafe fn load_json(isolate: Ptr<Isolate>, file_name: Ptr<i8>) -> bool {
        if string_view::from_value(file_name).starts_with_str_2(c"data:".p()) {
            rt::printf(c"d8: --json does not support data URLs\n".p(), rt::va!());
            OS::exit_process(1);
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let isolate_data = PerIsolateData::get(isolate);
        let realm = isolate_data.realms.index_mut(isolate_data.realm_current as usize).context.get(isolate);
        rt::object!(context_scope = ContextScope::construct(realm));
        rt::object!(try_catch = TryCatch::construct(isolate));
        rt::local!(absolute_path, string);
        {
            rt::scoped!(string, t = string::with_value(file_name, rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = get_working_directory());
            normalize_path(absolute_path, t.p(), t_2);
        }
        let _absolute_path = rt::guard(absolute_path);
        rt::object!(
            optional<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>,
            data = Self::read_chars(absolute_path.c_str())
        );
        if !data.to_bool() {
            rt::printf(c"Error reading '%s'\n".p(), rt::va!(file_name));
            OS::exit_process(1);
        }
        // TODO(C++23): Replace with std::ispanstream once Clang supports it.
        rt::object!(
            stream = stringstream::construct_with_string(
                Ptr::to(
                    &mut rt::scoped(string::with_value_and_n(
                        data.arrow_mut_2().data(),
                        data.arrow_mut_2().size(),
                        rt::zeroed!(allocator<i8>)
                    ))
                    .0
                ),
                ios_base::OUT | ios_base::IN
            )
        );
        rt::scoped!(string, line = string::new());
        while rt::virtual_base::<istream, ios>(getline_with_dlm(stream.cast(), line.p(), b'\n' as i8), -3).to_bool() {
            let mut r: i32 = 0;
            while r < Self::deserialization_run_count() {
                let source = Ptr::to(&mut String::new_from_utf8(isolate, line.c_str(), NewStringType::Normal, -1))
                    .to_local_checked();
                let maybe_value = JSON::parse(realm, source, OptionalScriptOrigin::from_nullopt_t(NULLOPT));
                let mut value = Local::<Value>::new();
                if !maybe_value.to_local(value.p()) {
                    rt::dcheck!(try_catch.has_caught());
                    Self::report_exception(isolate, try_catch);
                    return false;
                }
                r += 1;
            }
        }
        true
    }
}

impl PerIsolateData {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().realms = vector::<Realm, allocator<Realm>>::new();
        self.m().realm_shared = Global::<Value>::new();
        self.m().unhandled_promises = vector::<TuplePromise, allocator<TuplePromise>>::new();
        self.m().realm_stack = vector::<i32, allocator<i32>>::new();
        self.m().import_data = UnorderedSetDynamicImportData::new();
        self.m().test_api_object_ctor = Global::<FunctionTemplate>::new();
        self.m().dom_node_ctor = Global::<FunctionTemplate>::new();
        self.m().leaf_interface_type_template = Global::<FunctionTemplate>::new();
        self.m().global_template = Global::<ObjectTemplate>::new();
        self.registered_workers.construct();
        self.worker_message_callbacks.construct();
        self.m().performance_mark_map = UnorderedMapF64::new();
        isolate.set_data(0, self.p().cast());
        if V8_FLAGS.expose_async_hooks.to_value() {
            let p = rt::operator_new(size_of::<AsyncHooks>()).cast::<AsyncHooks>();
            p.construct(isolate);
            self.m().async_hooks_wrapper = p;
        }
        self.m().ignore_unhandled_promises = false;
    }

    pub unsafe fn destroy(&self) {
        self.isolate.set_data(0, Ptr::null()); // Not really needed, just to be sure...
        if V8_FLAGS.expose_async_hooks.to_value() {
            if !self.async_hooks_wrapper.is_null() {
                self.async_hooks_wrapper.destroy();
                rt::operator_delete(self.async_hooks_wrapper.cast::<rt::c_void>());
            }
        }
        let begin = self.import_data.begin_mut();
        let end = self.import_data.end_mut();
        while ne_hash_const_iterator(begin, end) {
            let data = *begin.deref();
            if !data.is_null() {
                data.destroy();
                rt::operator_delete(data.cast::<rt::c_void>());
            }
            begin.inc();
        }
        self.performance_mark_map.destroy();
        self.worker_message_callbacks.destroy();
        self.registered_workers.destroy_3();
        self.global_template.destroy();
        self.leaf_interface_type_template.destroy();
        self.dom_node_ctor.destroy();
        self.test_api_object_ctor.destroy();
        self.import_data.destroy();
        self.realm_stack.destroy();
        self.unhandled_promises.destroy_2();
        self.realm_shared.destroy();
        self.realms.destroy_2();
    }

    pub unsafe fn remove_unhandled_promise(&self, promise: Local<Promise>) {
        if self.ignore_unhandled_promises {
            return;
        }
        // Remove handled promises from the list
        rt::dcheck!(Isolate::get_current() == self.isolate);
        let it = self.unhandled_promises.begin_mut();
        while !eq_wrap_iter(it, self.unhandled_promises.end_mut()) {
            let unhandled_promise = get_mut_0(it.deref()).get(self.isolate);
            if unhandled_promise.eq(promise.p()) {
                self.unhandled_promises.erase(__wrap_iter::from_ptr(it.post_dec(0)));
            }
            it.inc();
        }
    }

    pub unsafe fn add_unhandled_promise(
        &self,
        promise: Local<Promise>,
        message: Local<Message>,
        exception: Local<Value>,
    ) {
        if self.ignore_unhandled_promises {
            return;
        }
        rt::dcheck!(Isolate::get_current() == self.isolate);
        self.unhandled_promises.emplace_back_value(
            Ptr::to(&mut rt::scoped(Global::with_isolate(self.isolate, promise)).0),
            Ptr::to(&mut rt::scoped(Global::with_isolate(self.isolate, message)).0),
            Ptr::to(&mut rt::scoped(Global::with_isolate(self.isolate, exception)).0),
        );
    }

    pub unsafe fn handle_unhandled_promise_rejections(&self) -> i32 {
        // Avoid recursive calls to handle_unhandled_promise_rejections.
        if self.ignore_unhandled_promises {
            return 0;
        }
        if self.isolate.is_execution_terminating() {
            return 0;
        }
        self.m().ignore_unhandled_promises = true;
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        // Ignore promises that get added during error reporting.
        let mut i: usize = 0;
        while i < self.unhandled_promises.size() {
            let tuple = self.unhandled_promises.index_mut(i);
            let message = get_copy_1_tuple(tuple).get(self.isolate);
            let value = get_copy_2_2(tuple).get(self.isolate);
            Shell::report_exception_message(self.isolate, message, value);
            i += 1;
        }
        self.unhandled_promises.clear_2();
        self.m().ignore_unhandled_promises = false;
        i as i32
    }

    /// Keep track of DynamicImportData so we can prevent leaks and unauthorized
    /// uses.
    pub unsafe fn add_dynamic_import_data(&self, data: Ptr<DynamicImportData>) {
        let _cmp = cmp_eq_impl(self.import_data.end_mut(), self.import_data.find_mut(data.p()));
        rt::check!(_cmp, v8_fatal, c"import_data_.end() == import_data_.find(data)");
        self.import_data.insert_copy(data.p());
    }

    pub unsafe fn delete_dynamic_import_data(&self, data: Ptr<DynamicImportData>) {
        let _cmp = cmp_ne_impl(self.import_data.end_mut(), self.import_data.find_mut(data.p()));
        rt::check!(_cmp, v8_fatal, c"import_data_.end() != import_data_.find(data)");
        self.import_data.erase_value(data.p());
        if !data.is_null() {
            data.destroy();
            rt::operator_delete(data.cast::<rt::c_void>());
        }
    }

    pub unsafe fn lookup_import_data(&self, data: Ptr<rt::c_void>) -> Ptr<DynamicImportData> {
        let result = data.cast::<DynamicImportData>();
        let _cmp = cmp_ne_impl(self.import_data.end_mut(), self.import_data.find_mut(result.p()));
        rt::check!(_cmp, v8_fatal, c"import_data_.end() != import_data_.find(result)");
        result
    }

    pub unsafe fn get_test_api_object_ctor(&self) -> Local<FunctionTemplate> {
        self.test_api_object_ctor.get(self.isolate)
    }

    pub unsafe fn set_test_api_object_ctor(&self, ctor: Local<FunctionTemplate>) {
        self.test_api_object_ctor.reset_with_isolate(self.isolate, ctor.p());
    }

    pub unsafe fn get_dom_node_ctor(&self) -> Local<FunctionTemplate> { self.dom_node_ctor.get(self.isolate) }

    pub unsafe fn set_dom_node_ctor(&self, ctor: Local<FunctionTemplate>) {
        self.dom_node_ctor.reset_with_isolate(self.isolate, ctor.p());
    }

    pub unsafe fn has_running_subscribed_workers(&self) -> bool {
        // Only consider subscribed workers, so that code that spawns a worker and
        // never subscribes to message events will quit.
        !self.worker_message_callbacks.empty()
    }

    pub unsafe fn register_worker(&self, mut worker: shared_ptr<Worker>) {
        let _worker = rt::guard(worker.p());
        self.registered_workers.insert_move_2(worker.p());
    }

    pub unsafe fn subscribe_worker_on_message(
        &self,
        worker: Ptr<shared_ptr<Worker>>,
        context: Local<Context>,
        callback: Local<Function>,
    ) {
        if !self.registered_workers.contains_2(worker) {
            // The worker has already terminated, so it won't be posting any more
            // messages. Don't try to subscribe to its events.
            rt::fprintf(*stderr.p(), c"Trying to subscribe to message events from a terminated worker -- consider registering the event handler before the event loop runs.\n".p(), rt::va!());
            return;
        }
        rt::scoped!(Global<Context>, t = Global::with_isolate(self.isolate, context));
        rt::scoped!(Global<Function>, t_2 = Global::with_isolate(self.isolate, callback));
        rt::object!(
            pair<Global<Context>, Global<Function>>,
            t_3 = make_pair_4::<
                Global<Context>,
                Global<Function>,
                Global<Context>,
                Global<Function>,
                Ptr<Global<Context>>,
            >(t.p(), t_2.p())
        );
        self.worker_message_callbacks.emplace::<Ptr<shared_ptr<Worker>>, pair<Global<Context>, Global<Function>>, _, __tree_node<ValueTypeContext, PairWorkerConst>, allocator<__tree_node<ValueTypeContext, PairWorkerConst>>>(worker, t_3);
    }

    pub unsafe fn get_worker_on_message(
        &self,
        worker: Ptr<shared_ptr<Worker>>,
    ) -> pair<Local<Context>, Local<Function>> {
        let it = self.worker_message_callbacks.find(worker);
        if eq_tree_const_iterator(it, self.worker_message_callbacks.end()) {
            return pair::new();
        }
        pair::with_u1(it.arrow().second.first.get(self.isolate), it.arrow().second.second.get(self.isolate))
    }

    pub unsafe fn unregister_worker(&self, worker: Ptr<shared_ptr<Worker>>) {
        self.registered_workers.erase_value_worker(worker);
        self.worker_message_callbacks.erase_value_2(worker);
    }
}

impl RealmScope {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, context: Ptr<Global<Context>>) {
        self.m().data = PerIsolateData::get(isolate);
        // Verify that we start with a clean microtask queue.
        check_eq!(
            0,
            isolate.cast::<isolate::Isolate>().default_microtask_queue().size(),
            c"0 == reinterpret_cast<i::Isolate*>(isolate) ->default_microtask_queue() ->size()"
        );
        self.data.m().realm_current = 0;
        self.data.m().realm_switch = 0;
        self.data.realms.clear_2();
        self.data.realms.emplace_back_with_2_args_4::<Ptr<Isolate>, Global<Context>>(self.data.isolate.p(), context);
    }

    pub unsafe fn destroy(&self) {
        // Discard all pending microtasks to prevent them from leaking outside this
        // realm scope.
        self.data.isolate.cast::<isolate::Isolate>().default_microtask_queue().clear_microtasks();
        // Drop realms to avoid keeping them alive.
        self.data.realms.clear_2();
    }
}

impl ExplicitRealmScope {
    pub unsafe fn construct(&self, data: Ptr<PerIsolateData>, index: i32) {
        self.m().data = data;
        self.m().realm = Local::<Context>::new();
        self.m().index = index;
        self.m().realm =
            Local::make_persistent_base(data.isolate, data.realms.index_mut(self.index as usize).context.base.p());
        self.realm.enter();
        self.m().previous_index = data.realm_current;
        data.realm_stack.push_back_copy(self.previous_index);
        data.m().realm_switch = self.index;
        data.m().realm_current = data.realm_switch;
    }

    pub unsafe fn destroy(&self) {
        // DCHECK_EQ(data->realm_stack.back(), previous_index);
        self.data.realm_stack.pop_back();
        self.realm.exit();
        let p = self.data.realm_switch.p();
        *p.m() = self.previous_index;
        self.data.m().realm_current = *p;
    }

    pub unsafe fn context(&self) -> Local<Context> { self.realm }
}

impl PerIsolateData {
    pub unsafe fn realm_find(&self, context: Local<Context>) -> i32 {
        for i in 0..self.realms.size() {
            if self.realms.index_mut(i).context.eq_local(context.p()) {
                return i as i32;
            }
        }
        -1
    }

    pub unsafe fn realm_index_or_throw(&self, info: Ptr<FunctionCallbackInfo<Value>>, arg_offset: i32) -> i32 {
        let isolate = info.get_isolate();
        if info.length() < arg_offset || !info.index(arg_offset).is_number() {
            throw_error::<17, 17>(isolate, Ptr::new(rt::literal(b"Invalid argument\0")));
            return -1;
        }
        let index = info.index(arg_offset).int32_value(isolate.get_current_context()).from_maybe(Ptr::to(&mut -1));
        if index < 0 || index as usize >= self.realms.size() || self.realms.index_mut(index as usize).context.is_empty()
        {
            throw_error::<20, 20>(isolate, Ptr::new(rt::literal(b"Invalid realm index\0")));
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
        if V8_FLAGS.predictable.to_value() {
            G_PLATFORM.p().monotonically_increasing_time()
        } else {
            let delta = TimeTicks::now().sub(*INITIAL_TICKS.p());
            delta.in_milliseconds_f()
        }
    }

    pub unsafe fn get_tracing_timestamp_from_performance_timestamp(performance_timestamp: f64) -> usize {
        // Don't use this in --predictable mode, predictable timestamps don't
        // work well with tracing.
        // DCHECK(!i::v8_flags.predictable);
        let delta = TimeDelta::from_milliseconds_d(performance_timestamp);
        // See TracingController::current_timestamp_microseconds().
        let internal_value = add_time_ticks(delta, *INITIAL_TICKS.p()).to_internal_value();
        rt::dcheck!(internal_value >= 0);
        internal_value as usize
    }
}

pub unsafe fn send_perf_control_command(command: Ptr<i8>) -> bool {
    if SHELL_OPTIONS.perf_ctl_fd.to_value() != -1 && SHELL_OPTIONS.perf_ack_fd.to_value() != -1 {
        let command_len: usize = rt::strlen(command);
        let mut ret_ = write(SHELL_OPTIONS.perf_ctl_fd.to_value(), command.raw() as *const rt::c_void, command_len);
        if ret_ == -1 {
            rt::fprintf(
                *stderr.p(),
                c"perf_ctl write error: %s\n".p(),
                rt::va!(Ptr::new(strerror(*__errno_location()))),
            );
            return false;
        }
        if ret_ != command_len as isize {
            rt::fprintf(*stderr.p(), c"perf_ctl write failed to write all bytes\n".p(), rt::va!());
            return false;
        }
        let mut ack: [i8; 6] = [0; 6];
        ret_ = read(SHELL_OPTIONS.perf_ack_fd.to_value(), ack.p().raw() as *mut rt::c_void, 5);
        ack[5] = 0;
        if ret_ == -1 {
            rt::fprintf(
                *stderr.p(),
                c"perf_ack read error: %s\n".p(),
                rt::va!(Ptr::new(strerror(*__errno_location()))),
            );
            return false;
        }
        if ret_ != 5 {
            rt::fprintf(*stderr.p(), c"perf_ack read failed to read all bytes\n".p(), rt::va!());
            return false;
        }
        if strcmp(ack.p().raw() as *const i8, c"ack\n".as_ptr()) != 0 {
            rt::fprintf(*stderr.p(), c"perf_ack received invalid ack: %s\n".p(), rt::va!(ack.p().cast::<i8>()));
            return false;
        }
    }
    true
}

impl Shell {
    /// performance.now() returns get_timestamp().
    pub unsafe fn performance_now(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        Ptr::to(&mut info.get_return_value()).set_f64(Self::get_timestamp());
    }

    pub unsafe fn performance_now_plain(p0: *const FunctionCallbackInfo<Value>) { Self::performance_now(Ptr::new(p0)) }

    /// performance.mark() records and returns a PerformanceEntry with the current
    /// timestamp.
    pub unsafe fn performance_mark(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let data = PerIsolateData::get(isolate);
        let context = isolate.get_current_context();
        if info.length() < 1 || !info.index(0).is_string() {
            throw_error::<24, 24>(isolate, Ptr::new(rt::literal(b"Invalid 'name' argument\0")));
            return;
        }
        let name = info.index(0).as_string();
        let timestamp = Self::get_timestamp();
        {
            rt::object!(utf8_name = Utf8Value::construct(isolate, Local::from_local(name)));
            *data
                .performance_mark_map
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value((*utf8_name).deref_mut(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = timestamp;
        }
        let performance_entry = Object::make(isolate);
        performance_entry
            .define_own_property(
                context,
                Local::from_local(String::new_from_utf8_literal_with_type::<10, 10>(
                    isolate,
                    Ptr::new(rt::literal(b"entryType\0")),
                    NewStringType::Normal,
                )),
                Local::from_local(String::new_from_utf8_literal_with_type::<5, 5>(
                    isolate,
                    Ptr::new(rt::literal(b"mark\0")),
                    NewStringType::Normal,
                )),
                READ_ONLY,
            )
            .check();
        performance_entry
            .define_own_property(
                context,
                Local::from_local(String::new_from_utf8_literal_with_type::<5, 5>(
                    isolate,
                    Ptr::new(rt::literal(b"name\0")),
                    NewStringType::Normal,
                )),
                Local::from_local(name),
                READ_ONLY,
            )
            .check();
        performance_entry
            .define_own_property(
                context,
                Local::from_local(String::new_from_utf8_literal_with_type::<10, 10>(
                    isolate,
                    Ptr::new(rt::literal(b"startTime\0")),
                    NewStringType::Normal,
                )),
                Local::from_local_number(Number::make_f64(isolate, timestamp)),
                READ_ONLY,
            )
            .check();
        performance_entry
            .define_own_property(
                context,
                Local::from_local(String::new_from_utf8_literal_with_type::<9, 9>(
                    isolate,
                    Ptr::new(rt::literal(b"duration\0")),
                    NewStringType::Normal,
                )),
                Local::from_local_integer(Integer::make(isolate, 0)),
                READ_ONLY,
            )
            .check();
        Ptr::to(&mut info.get_return_value()).set_local(performance_entry);
        if SHELL_OPTIONS.scope_linux_perf_to_mark_measure.to_bool() {
            if !send_perf_control_command(c"enable".p()) {
                SHELL_OPTIONS.perf_ctl_fd.overwrite(-1);
                SHELL_OPTIONS.perf_ack_fd.overwrite(-1);
            }
        }
    }

    pub unsafe fn performance_mark_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::performance_mark(Ptr::new(p0))
    }

    pub unsafe fn lookup_performance_mark(isolate: Ptr<Isolate>, name: Local<String>, result: Ptr<f64>) -> bool {
        rt::object!(utf8_name = Utf8Value::construct(isolate, Local::from_local(name)));
        let data = PerIsolateData::get(isolate);
        if !eq(
            data.performance_mark_map.find_mut(Ptr::to(
                &mut rt::scoped(string::with_value((*utf8_name).deref_mut(), rt::zeroed!(allocator<i8>))).0,
            )),
            data.performance_mark_map.end_mut(),
        ) {
            *result.m() = *data.performance_mark_map.index(Ptr::to(
                &mut rt::scoped(string::with_value((*utf8_name).deref_mut(), rt::zeroed!(allocator<i8>))).0,
            ));
            return true;
        }
        rt::object!(msg = ostringstream::construct());
        print_str(msg.cast(), c"Invalid performance.mark \"".p());
        print_str(
            print_string_view(msg.cast(), truncate_for_error_str((*utf8_name).deref_mut())),
            c"\" does not exist".p(),
        );
        {
            rt::object!(string, t = msg.str());
            throw_error_string_view(isolate, t.to_basic_string_view());
        }
        false
    }

    /// performance.measure() records and returns a PerformanceEntry with a duration
    /// since a given mark, or since zero.
    pub unsafe fn performance_measure(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let context = isolate.get_current_context();
        if info.length() < 1 || !info.index(0).is_string() {
            throw_error::<24, 24>(isolate, Ptr::new(rt::literal(b"Invalid 'name' argument\0")));
            return;
        }
        let name = info.index(0).as_string();
        let mut start_timestamp: f64 = 0.0;
        let mut end_timestamp = Self::get_timestamp();
        if SHELL_OPTIONS.scope_linux_perf_to_mark_measure.to_bool() {
            if !send_perf_control_command(c"disable".p()) {
                SHELL_OPTIONS.perf_ctl_fd.overwrite(-1);
                SHELL_OPTIONS.perf_ack_fd.overwrite(-1);
            }
        }
        let start_mark = info.index(1).as__2();
        if start_mark.is_string() {
            if !Self::lookup_performance_mark(isolate, start_mark.as_string(), start_timestamp.p()) {
                return;
            }
            if info.length() == 3 {
                let end_mark = info.index(2).as__2();
                if !end_mark.is_string() {
                    throw_error::<27, 27>(isolate, Ptr::new(rt::literal(b"Expect string as end mark.\0")));
                    return;
                } else if !Self::lookup_performance_mark(isolate, end_mark.as_string(), end_timestamp.p()) {
                    return;
                }
            }
        } else if start_mark.is_undefined() {
            // Just use the default start_timestamp = 0;
        } else if !start_mark.is_object() {
            throw_error::<44, 44>(isolate, Ptr::new(rt::literal(b"Invalid 'startMark' argument: Not an Object\0")));
            return;
        } else if info.length() > 2 {
            throw_error::<19, 19>(isolate, Ptr::new(rt::literal(b"Too many arguments\0")));
            return;
        } else {
            // Legacy d8 behavior, not spec-compliant, because we expect a
            // PerformanceMark-like object here, not the measureOptions argument
            // as per the spec.
            let mut start_time_field = Local::<Value>::new();
            if !start_mark
                .as_()
                .get(
                    context,
                    Local::from_local(String::new_from_utf8_literal_with_type::<10, 10>(
                        isolate,
                        Ptr::new(rt::literal(b"startTime\0")),
                        NewStringType::Normal,
                    )),
                )
                .to_local(start_time_field.p())
            {
                return;
            }
            if !start_time_field.is_number() {
                throw_error::<59, 59>(
                    isolate,
                    Ptr::new(rt::literal(b"Invalid 'startMark' argument: No numeric 'startTime' field\0")),
                );
                return;
            }
            start_timestamp = start_time_field.as_number().value();
        }
        if SHELL_OPTIONS.trace_enabled.to_bool() {
            let hash = hash_combine(name.get_identity_hash(), start_timestamp.p(), end_timestamp.p());
            rt::object!(utf8 = Utf8Value::construct(isolate, Local::from_local(name)));
            let mut trace_event_unique_category_group_enabled =
                Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC2848.p().raw()) as usize as *mut u8);
            if trace_event_unique_category_group_enabled.is_null() {
                trace_event_unique_category_group_enabled =
                    TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC2848.p().raw(),
                    trace_event_unique_category_group_enabled.raw() as usize as isize,
                );
            }
            if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
                & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                    | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                != 0
            {
                let mut trace_event_flags: u32 = (1 << 0) | (1 << 1);
                let trace_event_trace_id = TraceID::new(hash, trace_event_flags.p());
                add_trace_event_with_timestamp(
                    b'b' as i8,
                    trace_event_unique_category_group_enabled,
                    (*utf8).deref_mut(),
                    trace_event_trace_id.scope(),
                    trace_event_trace_id.raw_id(),
                    NO_ID,
                    trace_event_flags,
                    Self::get_tracing_timestamp_from_performance_timestamp(start_timestamp) as isize,
                    c"startTime".p(),
                    start_timestamp,
                );
            }
            let mut trace_event_unique_category_group_enabled_2 =
                Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC2851.p().raw()) as usize as *mut u8);
            if trace_event_unique_category_group_enabled_2.is_null() {
                trace_event_unique_category_group_enabled_2 =
                    TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC2851.p().raw(),
                    trace_event_unique_category_group_enabled_2.raw() as usize as isize,
                );
            }
            if (relaxed_load_i8(trace_event_unique_category_group_enabled_2.raw() as *const i8) as i32
                & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                    | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                != 0
            {
                let mut trace_event_flags: u32 = (1 << 0) | (1 << 1);
                let trace_event_trace_id = TraceID::new(hash, trace_event_flags.p());
                trace_event::add_trace_event_with_timestamp(
                    b'e' as i8,
                    trace_event_unique_category_group_enabled_2,
                    (*utf8).deref_mut(),
                    trace_event_trace_id.scope(),
                    trace_event_trace_id.raw_id(),
                    NO_ID,
                    trace_event_flags,
                    Self::get_tracing_timestamp_from_performance_timestamp(end_timestamp) as isize,
                );
            }
        }
        let performance_entry = Object::make(isolate);
        performance_entry
            .define_own_property(
                context,
                Local::from_local(String::new_from_utf8_literal_with_type::<10, 10>(
                    isolate,
                    Ptr::new(rt::literal(b"entryType\0")),
                    NewStringType::Normal,
                )),
                Local::from_local(String::new_from_utf8_literal_with_type::<8, 8>(
                    isolate,
                    Ptr::new(rt::literal(b"measure\0")),
                    NewStringType::Normal,
                )),
                READ_ONLY,
            )
            .check();
        performance_entry
            .define_own_property(
                context,
                Local::from_local(String::new_from_utf8_literal_with_type::<5, 5>(
                    isolate,
                    Ptr::new(rt::literal(b"name\0")),
                    NewStringType::Normal,
                )),
                Local::from_local(name),
                READ_ONLY,
            )
            .check();
        performance_entry
            .define_own_property(
                context,
                Local::from_local(String::new_from_utf8_literal_with_type::<10, 10>(
                    isolate,
                    Ptr::new(rt::literal(b"startTime\0")),
                    NewStringType::Normal,
                )),
                Local::from_local_number(Number::make_f64(isolate, start_timestamp)),
                READ_ONLY,
            )
            .check();
        performance_entry
            .define_own_property(
                context,
                Local::from_local(String::new_from_utf8_literal_with_type::<9, 9>(
                    isolate,
                    Ptr::new(rt::literal(b"duration\0")),
                    NewStringType::Normal,
                )),
                Local::from_local_number(Number::make_f64(isolate, end_timestamp - start_timestamp)),
                READ_ONLY,
            )
            .check();
        Ptr::to(&mut info.get_return_value()).set_local(performance_entry);
    }

    pub unsafe fn performance_measure_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::performance_measure(Ptr::new(p0))
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC2848: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC2851: rt::Global<isize> = rt::Global::new(0);

impl Shell {
    /// performance.measureMemory() implements JavaScript Memory API proposal.
    /// See https://github.com/ulan/javascript-agent-memory/blob/master/explainer.md.
    pub unsafe fn performance_measure_memory(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let mut mode = MeasureMemoryMode::Summary;
        let isolate = info.get_isolate();
        let context = isolate.get_current_context();
        if info.length() >= 1 && info.index(0).is_object() {
            let object = info.index(0).as_();
            let value = try_get_value(isolate, context, object, c"detailed".p()).from_maybe(Local::<Value>::new());
            if value.base.is_empty() {
                // Exception was thrown and scheduled, so return from the callback.
                return;
            }
            if value.is_boolean() && value.boolean_value(isolate) {
                mode = MeasureMemoryMode::Detailed;
            }
        }
        let promise_resolver = Ptr::to(&mut PromiseResolver::make(context)).to_local_checked();
        isolate.measure_memory(
            MeasureMemoryDelegate::default(isolate, context, promise_resolver, mode),
            MeasureMemoryExecution::Eager,
        );
        Ptr::to(&mut info.get_return_value()).set_local(promise_resolver.get_promise());
    }

    pub unsafe fn performance_measure_memory_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::performance_measure_memory(Ptr::new(p0))
    }

    /// Stub for differential fuzzing.
    pub unsafe fn performance_stub(info: Ptr<FunctionCallbackInfo<Value>>) {
        Ptr::to(&mut info.get_return_value()).set_local(undefined(info.get_isolate()));
    }

    pub unsafe fn performance_stub_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::performance_stub(Ptr::new(p0))
    }

    /// Realm.current() returns the index of the currently active realm.
    pub unsafe fn realm_current(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let data = PerIsolateData::get(isolate);
        let index = data.realm_find(isolate.get_entered_or_microtask_context());
        if index == -1 {
            return;
        }
        Ptr::to(&mut info.get_return_value()).set_i32(index);
    }

    pub unsafe fn realm_current_plain(p0: *const FunctionCallbackInfo<Value>) { Self::realm_current(Ptr::new(p0)) }

    /// Realm.owner(o) returns the index of the realm that created o.
    pub unsafe fn realm_owner(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let data = PerIsolateData::get(isolate);
        if info.length() < 1 || !info.index(0).is_object() {
            throw_error::<17, 17>(isolate, Ptr::new(rt::literal(b"Invalid argument\0")));
            return;
        }
        let object = Ptr::to(&mut info.index(0).to_object(isolate.get_current_context())).to_local_checked();
        let i_object = Utils::open_direct_handle_object(object.deref());
        if is_js_global_proxy_heap_object(i_object.deref().base)
            && cast::<JSGlobalProxy, JSReceiver, _, DirectHandle<JSGlobalProxy>>(i_object).is_detached()
        {
            return;
        }
        let mut creation_context = Local::<Context>::new();
        if !object.get_creation_context_with_isolate(isolate).to_local(creation_context.p()) {
            throw_error::<37, 37>(isolate, Ptr::new(rt::literal(b"object doesn't have creation context\0")));
            return;
        }
        let index = data.realm_find(creation_context);
        if index == -1 {
            return;
        }
        Ptr::to(&mut info.get_return_value()).set_i32(index);
    }

    pub unsafe fn realm_owner_plain(p0: *const FunctionCallbackInfo<Value>) { Self::realm_owner(Ptr::new(p0)) }

    pub unsafe fn validate_realm_index(isolate: Ptr<Isolate>, data: Ptr<PerIsolateData>, index: i32) -> bool {
        if index >= 0
            && (index as usize) < data.realms.size()
            && !data.realms.index_mut(index as usize).context.is_empty()
        {
            return true;
        }
        throw_error::<20, 20>(isolate, Ptr::new(rt::literal(b"Invalid realm index\0")));
        false
    }

    pub unsafe fn validate_restricted_realm_index(
        isolate: Ptr<Isolate>,
        data: Ptr<PerIsolateData>,
        index: i32,
    ) -> bool {
        if index == PerIsolateData::MAIN_REALM_INDEX
            || index == data.realm_current
            || index == data.realm_switch
            || !eq_wrap_iter(
                find_ptr_wrap_iter_4(data.realm_stack.begin_mut(), data.realm_stack.end_mut(), index),
                data.realm_stack.end_mut(),
            )
        {
            // We cannot dispose or navigate away from the main realm, the current
            // realm, the realm we are currently switching to, or any realm on the
            // stack.
            throw_error::<20, 20>(isolate, Ptr::new(rt::literal(b"Invalid realm index\0")));
            return false;
        }
        Self::validate_realm_index(isolate, data, index)
    }

    /// Realm.global(i) returns the global object of realm i.
    /// (Note that properties of global objects cannot be read/written cross-realm.)
    pub unsafe fn realm_global(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let data = PerIsolateData::get(isolate);
        let index = data.realm_index_or_throw(info, 0);
        if index == -1 {
            return;
        }
        let global =
            Local::make_persistent_base(isolate, data.realms.index_mut(index as usize).context.base.p()).global();
        // Sanity check that v8::Context::Global() returned global proxy.
        check!(
            is_js_global_proxy_heap_object(Utils::open_direct_handle_object(global.deref()).deref().base),
            c"IsJSGlobalProxy(*Utils::OpenDirectHandle(*global))"
        );
        Ptr::to(&mut info.get_return_value()).set_local(global);
    }

    pub unsafe fn realm_global_plain(p0: *const FunctionCallbackInfo<Value>) { Self::realm_global(Ptr::new(p0)) }

    pub unsafe fn create_realm(
        info: Ptr<FunctionCallbackInfo<Value>>,
        mut index: i32,
        global_object: MaybeLocal<Value>,
        create_own_microtask_queue: bool,
    ) -> MaybeLocal<Context> {
        rt::dcheck!(validate_callback_info_value(info));
        let global_handle_label = c"d8::realm".p();
        let mut isolate = info.get_isolate();
        if isolate.is_execution_terminating() {
            return MaybeLocal::new();
        }
        rt::object!(try_catch = TryCatch::construct(isolate));
        let data = PerIsolateData::get(isolate);
        let global_template = Self::get_or_create_global_template(isolate);
        let mut microtask_queue: Ptr<v8_microtask_queue::MicrotaskQueue> = Ptr::null();
        if create_own_microtask_queue {
            microtask_queue = v8_microtask_queue::MicrotaskQueue::make(isolate, MicrotasksPolicy::Auto);
        }
        let mut context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            global_object,
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            microtask_queue,
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        if context.base.is_empty() {
            return MaybeLocal::new();
        }
        rt::dcheck!(!try_catch.has_caught());
        Ptr::to(&mut rt::scoped(initialize_module_embedder_data(context)).0);
        if index < 0 {
            index = data.realms.size() as i32;
            data.realms.emplace_back_ref_ref_2::<Ptr<Isolate>, Local<Context>>(isolate.p(), context.p());
        } else {
            data.realms.index_mut(index as usize).context.reset_with_isolate(isolate, context.p());
        }
        data.realms.index_mut(index as usize).context.annotate_strong_retainer(global_handle_label);
        Ptr::to(&mut info.get_return_value()).set_i32(index);
        MaybeLocal::from_local(context)
    }

    pub unsafe fn dispose_realm(info: Ptr<FunctionCallbackInfo<Value>>, index: i32) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let data = PerIsolateData::get(isolate);
        let context = data.realms.index_mut(index as usize).context.get(isolate);
        data.realms.index_mut(index as usize).context.reset();
        context.detach_global();
        // context_disposed_notification expects the disposed context to be entered.
        rt::object!(scope = ContextScope::construct(context));
        isolate.context_disposed_notification_context_dependants(ContextDependants::SomeDependants);
    }

    /// Realm.create() creates a new realm with a distinct security token
    /// and returns its index.
    pub unsafe fn realm_create(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        // Explicitly check for stack overflows. This method can call into JS
        // code via extensions, and will consume significant stack space before that,
        // so that stack check might come too late.
        let i_isolate = info.get_isolate().cast::<isolate::Isolate>();
        if StackLimitCheck::new(i_isolate).has_overflowed() {
            i_isolate.stack_overflow();
            return;
        }
        let mut create_own_microtask_queue = false;
        if info.length() > 0 && info.index(0).is_object() {
            let realm_options = info.index(0).as_();
            let context = info.get_isolate().get_current_context();
            let mut value = Local::<Value>::new();
            rt::object!(try_catch = TryCatch::construct(info.get_isolate()));
            try_catch.set_verbose(true);
            if realm_options
                .get(
                    context,
                    Local::from_local(String::new_from_utf8_literal_with_type::<27, 27>(
                        info.get_isolate(),
                        Ptr::new(rt::literal(b"create_own_microtask_queue\0")),
                        NewStringType::Normal,
                    )),
                )
                .to_local(value.p())
            {
                create_own_microtask_queue = value.boolean_value(info.get_isolate());
            }
        }
        Self::create_realm(info, -1, MaybeLocal::new(), create_own_microtask_queue);
    }

    pub unsafe fn realm_create_plain(p0: *const FunctionCallbackInfo<Value>) { Self::realm_create(Ptr::new(p0)) }

    /// Realm.createAllowCrossRealmAccess() creates a new realm with the same
    /// security token as the current realm.
    pub unsafe fn realm_create_allow_cross_realm_access(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        // Explicitly check for stack overflows. This method can call into JS
        // code via extensions, and will consume significant stack space before that,
        // so that stack check might come too late.
        let i_isolate = info.get_isolate().cast::<isolate::Isolate>();
        if StackLimitCheck::new(i_isolate).has_overflowed() {
            i_isolate.stack_overflow();
            return;
        }
        let mut context = Local::<Context>::new();
        if Self::create_realm(info, -1, MaybeLocal::new(), false).to_local(context.p()) {
            context.set_security_token(info.get_isolate().get_entered_or_microtask_context().get_security_token());
        }
    }

    pub unsafe fn realm_create_allow_cross_realm_access_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::realm_create_allow_cross_realm_access(Ptr::new(p0))
    }

    /// Realm.navigate(i) creates a new realm with a distinct security token
    /// in place of realm i. The old context is disposed.
    pub unsafe fn realm_navigate(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let data = PerIsolateData::get(isolate);
        let index = data.realm_index_or_throw(info, 0);
        if index == -1 {
            return;
        }
        // We cannot navigate away from the main realm, the current realm, or the
        // realm we are currently switching to.
        if !Self::validate_restricted_realm_index(isolate, data, index) {
            return;
        }
        let context = Local::make_persistent_base(isolate, data.realms.index_mut(index as usize).context.base.p());
        let global = Local::<Value>::from_local_object(context.global());
        check!(!global.base.is_empty(), c"!global.IsEmpty()");
        Self::dispose_realm(info, index);
        Self::create_realm(info, index, MaybeLocal::from_local(global), false);
    }

    pub unsafe fn realm_navigate_plain(p0: *const FunctionCallbackInfo<Value>) { Self::realm_navigate(Ptr::new(p0)) }

    /// Realm.navigateSameOrigin(i) creates a new realm with the same security token
    /// in place of realm i. The old realm's context is left around in detached
    /// state.
    pub unsafe fn realm_navigate_same_origin(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let data = PerIsolateData::get(isolate);
        let index = data.realm_index_or_throw(info, 0);
        if index == -1 {
            return;
        }
        // We cannot navigate away from the main realm, the current realm, or the
        // realm we are currently switching to.
        if !Self::validate_restricted_realm_index(isolate, data, index) {
            return;
        }
        let context = Local::make_persistent_base(isolate, data.realms.index_mut(index as usize).context.base.p());
        let global = Local::<Value>::from_local_object(context.global());
        context.detach_global();
        check!(!global.base.is_empty(), c"!global.IsEmpty()");
        let old_security_token = context.get_security_token();
        let mut new_context = Local::<Context>::new();
        if Self::create_realm(info, index, MaybeLocal::from_local(global), false).to_local(new_context.p()) {
            new_context.set_security_token(old_security_token);
        }
    }

    pub unsafe fn realm_navigate_same_origin_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::realm_navigate_same_origin(Ptr::new(p0))
    }

    /// Realm.detachGlobal(i) detaches the global objects of realm i from realm i.
    pub unsafe fn realm_detach_global(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let data = PerIsolateData::get(isolate);
        let index = data.realm_index_or_throw(info, 0);
        if index == -1 {
            return;
        }
        // We cannot detach the global object of the main realm, the current realm, or
        // the realm we are currently switching to.
        if !Self::validate_restricted_realm_index(isolate, data, index) {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        let realm = Local::make_persistent_base(isolate, data.realms.index_mut(index as usize).context.base.p());
        realm.detach_global();
    }

    pub unsafe fn realm_detach_global_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::realm_detach_global(Ptr::new(p0))
    }

    /// Realm.dispose(i) disposes the reference to the realm i.
    pub unsafe fn realm_dispose(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let data = PerIsolateData::get(isolate);
        let index = data.realm_index_or_throw(info, 0);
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

    pub unsafe fn realm_dispose_plain(p0: *const FunctionCallbackInfo<Value>) { Self::realm_dispose(Ptr::new(p0)) }

    /// Realm.switch(i) switches to the realm i for consecutive interactive inputs.
    pub unsafe fn realm_switch(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let data = PerIsolateData::get(isolate);
        let index = data.realm_index_or_throw(info, 0);
        if index == -1 {
            return;
        }
        data.m().realm_switch = index;
    }

    pub unsafe fn realm_switch_plain(p0: *const FunctionCallbackInfo<Value>) { Self::realm_switch(Ptr::new(p0)) }

    /// Realm.eval(i, s) evaluates s in realm i and returns the result.
    pub unsafe fn realm_eval(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let data = PerIsolateData::get(isolate);
        let index = data.realm_index_or_throw(info, 0);
        if index == -1 {
            return;
        }
        if info.length() < 2 {
            throw_error::<17, 17>(isolate, Ptr::new(rt::literal(b"Invalid argument\0")));
            return;
        }
        let mut source = Local::<String>::new();
        if !Self::read_source(info, 1, ShellCodeType::String).to_local(source.p()) {
            if isolate.cast::<isolate::Isolate>().has_exception() {
                return;
            }
            if !Self::validate_realm_index(isolate, data, index) {
                return;
            }
            throw_error::<17, 17>(isolate, Ptr::new(rt::literal(b"Invalid argument\0")));
            return;
        }
        let origin = create_script_origin(
            isolate,
            String::new_from_utf8_literal_with_type::<5, 5>(
                isolate,
                Ptr::new(rt::literal(b"(d8)\0")),
                NewStringType::Normal,
            ),
            ScriptType::Classic,
        );
        if isolate.is_execution_terminating() {
            return;
        }
        if !Self::validate_realm_index(isolate, data, index) {
            return;
        }
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(source, origin.p(), Ptr::null(), Ptr::null())
        );
        let mut script = Local::<UnboundScript>::new();
        if !ScriptCompiler::compile_unbound_script(
            isolate,
            script_source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        )
        .to_local(script.p())
        {
            return;
        }
        let mut result = Local::<Value>::new();
        {
            rt::object!(realm_scope = ExplicitRealmScope::construct(data, index));
            if !script.bind_to_current_context().run(realm_scope.context()).to_local(result.p()) {
                return;
            }
        }
        Ptr::to(&mut info.get_return_value()).set_local(result);
    }

    pub unsafe fn realm_eval_plain(p0: *const FunctionCallbackInfo<Value>) { Self::realm_eval(Ptr::new(p0)) }

    pub unsafe fn realm_shared_get_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::realm_shared_get(rt::same_bytes(p0), Ptr::new(p1))
    }

    /// Realm.shared is an accessor for a single shared value across realms.
    pub unsafe fn realm_shared_get(property: Local<v8_primitive::Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value_property_callback_info(info));
        let isolate = info.get_isolate();
        let data = PerIsolateData::get(isolate);
        if data.realm_shared.is_empty() {
            return;
        }
        Ptr::to(&mut info.get_return_value()).set(data.realm_shared.p());
    }

    pub unsafe fn realm_shared_set_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::realm_shared_set(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn realm_shared_set(
        property: Local<v8_primitive::Name>,
        value: Local<Value>,
        info: Ptr<PropertyCallbackInfo<Boolean>>,
    ) {
        rt::dcheck!(validate_callback_info_boolean(info));
        let isolate = info.get_isolate();
        let data = PerIsolateData::get(isolate);
        data.realm_shared.reset_with_isolate(isolate, value.p());
    }

    pub unsafe fn log_get_and_stop(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let i_isolate = isolate.cast::<isolate::Isolate>();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(string, file_name = i_isolate.v8_file_logger().file_name());
        if !LogFile::is_logging_to_temporary_file(Ptr::to(&mut rt::scoped(string::new_copy(file_name)).0)) {
            throw_error::<50, 50>(
                isolate,
                Ptr::new(rt::literal(b"Only capturing from temporary files is supported.\0")),
            );
            return;
        }
        if !i_isolate.v8_file_logger().is_logging() {
            throw_error::<21, 21>(isolate, Ptr::new(rt::literal(b"Logging not enabled.\0")));
            return;
        }
        rt::scoped!(string, raw_log = string::new());
        let log_file = i_isolate.v8_file_logger().tear_down_and_get_log_file();
        if log_file.is_null() {
            throw_error::<25, 25>(isolate, Ptr::new(rt::literal(b"Log file does not exist.\0")));
            return;
        }
        let mut exists = false;
        {
            rt::object!(string, t = read_file_io_file(log_file, exists.p(), true));
            raw_log.assign_move(t);
        }
        fclose(log_file);
        if !exists {
            throw_error::<25, 25>(isolate, Ptr::new(rt::literal(b"Unable to read log file.\0")));
            return;
        }
        let result =
            Ptr::to(&mut String::new_from_utf8(isolate, raw_log.c_str(), NewStringType::Normal, raw_log.size() as i32))
                .to_local_checked();
        Ptr::to(&mut info.get_return_value()).set_local(result);
    }

    pub unsafe fn log_get_and_stop_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::log_get_and_stop(Ptr::new(p0))
    }

    pub unsafe fn test_verify_source_positions(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        // Check if the argument is a valid function.
        if info.length() != 1 {
            throw_error::<38, 38>(isolate, Ptr::new(rt::literal(b"Expected function as single argument.\0")));
            return;
        }
        let arg_handle = Utils::open_handle_data(info.index(0).deref().cast());
        if !is_heap_object(arg_handle.deref_object())
            || !is_js_function_or_bound_function_or_wrapped_function_heap_object(
                cast::<HeapObject, objects::Object, _, Handle_2<HeapObject>>(arg_handle).deref_heap_object(),
            )
        {
            throw_error::<38, 38>(isolate, Ptr::new(rt::literal(b"Expected function as single argument.\0")));
            return;
        }
        let i_isolate = isolate.cast::<isolate::Isolate>();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut callable = cast::<
            JSFunctionOrBoundFunctionOrWrappedFunction,
            objects::Object,
            _,
            Handle_2<JSFunctionOrBoundFunctionOrWrappedFunction>,
        >(arg_handle);
        while is_js_bound_function_heap_object(callable.deref().base)
            || is_js_wrapped_function_heap_object(callable.deref().base)
        {
            let target: TaggedUnion<JSCallable> = if is_js_bound_function_heap_object(callable.deref().base) {
                cast::<JSBoundFunction, JSFunctionOrBoundFunctionOrWrappedFunction, _, Handle_2<JSBoundFunction>>(
                    callable,
                )
                .bound_target_function()
            } else {
                cast::<JSWrappedFunction, JSFunctionOrBoundFunctionOrWrappedFunction, _, Handle_2<JSWrappedFunction>>(
                    callable,
                )
                .wrapped_target_function()
            };
            if !is_js_function_or_bound_function_or_wrapped_function_heap_object(target.base) {
                throw_error::<29, 29>(isolate, Ptr::new(rt::literal(b"Expected function as target.\0")));
                return;
            }
            callable = handle::<_, Handle_2<JSFunctionOrBoundFunctionOrWrappedFunction>>(
                cast::<
                    JSFunctionOrBoundFunctionOrWrappedFunction,
                    JSCallable,
                    _,
                    Tagged<JSFunctionOrBoundFunctionOrWrappedFunction>,
                >(target),
                i_isolate,
            );
        }
        let function = <DirectHandle<JSFunction>>::from_handle(cast::<
            JSFunction,
            JSFunctionOrBoundFunctionOrWrappedFunction,
            _,
            Handle_2<JSFunction>,
        >(callable));
        if !function.shared().has_bytecode_array() {
            throw_error::<40, 40>(isolate, Ptr::new(rt::literal(b"Function has no BytecodeArray attached.\0")));
            return;
        }
        let bytecodes =
            handle::<_, Handle_2<BytecodeArray>>(function.shared().get_bytecode_array_isolate(i_isolate), i_isolate);
        rt::object!(bytecode_iterator = BytecodeArrayIterator::construct(bytecodes, 0));
        let has_baseline = function.shared().has_baseline_code();
        let mut bytecode_offsets = Handle_2::<TrustedByteArray>::new();
        rt::scoped!(unique_ptr<BytecodeOffsetIterator, default_delete<BytecodeOffsetIterator>>, offset_iterator = unique_ptr::<BytecodeOffsetIterator, default_delete<BytecodeOffsetIterator>>::new());
        if has_baseline {
            bytecode_offsets = handle::<_, Handle_2<TrustedByteArray>>(
                function.shared().get_code(i_isolate).bytecode_offset_table(),
                i_isolate,
            );
            offset_iterator.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique_bytecode_offset_iterator(bytecode_offsets, bytecodes)).0,
            ));
            // A freshly initiated BytecodeOffsetIterator points to the prologue.
            // DCHECK_EQ(offset_iterator->current_pc_start_offset(), 0);
            // DCHECK_EQ(offset_iterator->current_bytecode_offset(), i::FUNCTION_ENTRY_BYTECODE_OFFSET);
            offset_iterator.advance();
        }
        while !bytecode_iterator.done() {
            if has_baseline {
                if offset_iterator.current_bytecode_offset() != bytecode_iterator.current_offset() {
                    throw_error::<35, 35>(isolate, Ptr::new(rt::literal(b"Baseline bytecode offset mismatch.\0")));
                    return;
                }
                // Check that we map every address to this bytecode correctly.
                // The start address is exclusive and the end address inclusive.
                let mut pc = offset_iterator.current_pc_start_offset().wrapping_add(1);
                while pc <= offset_iterator.current_pc_end_offset() {
                    {
                        rt::object!(pc_lookup = BytecodeOffsetIterator::construct(bytecode_offsets, bytecodes));
                        pc_lookup.advance_to_pc_offset(pc);
                        if pc_lookup.current_bytecode_offset() != bytecode_iterator.current_offset() {
                            throw_error::<49, 49>(
                                isolate,
                                Ptr::new(rt::literal(b"Baseline bytecode offset mismatch for PC lookup.\0")),
                            );
                            return;
                        }
                    }
                    pc = pc.wrapping_add(1);
                }
            }
            bytecode_iterator.advance();
            if has_baseline && !bytecode_iterator.done() {
                if offset_iterator.done() {
                    throw_error::<48, 48>(
                        isolate,
                        Ptr::new(rt::literal(b"Missing bytecode(s) in baseline offset mapping.\0")),
                    );
                    return;
                }
                offset_iterator.advance();
            }
        }
        if has_baseline && !offset_iterator.done() {
            throw_error::<43, 43>(isolate, Ptr::new(rt::literal(b"Excess offsets in baseline offset mapping.\0")));
        }
    }

    pub unsafe fn test_verify_source_positions_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::test_verify_source_positions(Ptr::new(p0))
    }

    pub unsafe fn install_conditional_features(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        isolate.install_conditional_features(isolate.get_current_context());
    }

    pub unsafe fn install_conditional_features_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::install_conditional_features(Ptr::new(p0))
    }

    /// async_hooks.createHook() registers functions to be called for different
    /// lifetime events of each async operation.
    pub unsafe fn async_hooks_create_hook(info: Ptr<FunctionCallbackInfo<Value>>) {
        let wrap = PerIsolateData::get(info.get_isolate()).get_async_hooks().create_hook(info);
        Ptr::to(&mut info.get_return_value()).set_local(wrap);
    }

    pub unsafe fn async_hooks_create_hook_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::async_hooks_create_hook(Ptr::new(p0))
    }

    /// async_hooks.executionAsyncId() returns the asyncId of the current execution
    /// context.
    pub unsafe fn async_hooks_execution_async_id(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        Ptr::to(&mut info.get_return_value()).set_local(Number::make_f64(
            isolate,
            PerIsolateData::get(isolate).get_async_hooks().get_execution_async_id(),
        ));
    }

    pub unsafe fn async_hooks_execution_async_id_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::async_hooks_execution_async_id(Ptr::new(p0))
    }

    pub unsafe fn async_hooks_trigger_async_id(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        Ptr::to(&mut info.get_return_value()).set_local(Number::make_f64(
            isolate,
            PerIsolateData::get(isolate).get_async_hooks().get_trigger_async_id(),
        ));
    }

    pub unsafe fn async_hooks_trigger_async_id_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::async_hooks_trigger_async_id(Ptr::new(p0))
    }
}

pub static DUMMY_DELEGATE: rt::Global<DebugDelegate> =
    rt::Global::new(DebugDelegate { vptr: Ptr::new(rt::table!(DEBUG_DELEGATE_VTABLE)) });

impl Shell {
    pub unsafe fn enable_debugger(info: Ptr<FunctionCallbackInfo<Value>>) {
        set_debug_delegate(info.get_isolate(), DUMMY_DELEGATE.p());
    }

    pub unsafe fn enable_debugger_plain(p0: *const FunctionCallbackInfo<Value>) { Self::enable_debugger(Ptr::new(p0)) }

    pub unsafe fn disable_debugger(info: Ptr<FunctionCallbackInfo<Value>>) {
        set_debug_delegate(info.get_isolate(), Ptr::null());
    }

    pub unsafe fn disable_debugger_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::disable_debugger(Ptr::new(p0))
    }

    pub unsafe fn set_promise_hooks(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            // Setting promise hooks dynamically has unexpected timing side-effects
            // with certain promise optimizations. We might not get all callbacks for
            // previously scheduled Promises or optimized code-paths that skip Promise
            // creation.
            throw_error::<71, 71>(
                isolate,
                Ptr::new(rt::literal(b"d8.promise.setHooks is disabled with --correctness-fuzzer-suppressions\0")),
            );
            return;
        }
        throw_error::<97, 97>(
            isolate,
            Ptr::new(rt::literal(
                b"d8.promise.setHooks is disabled due to missing build flag v8_enabale_javascript_in_promise_hooks\0",
            )),
        );
    }

    pub unsafe fn set_promise_hooks_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::set_promise_hooks(Ptr::new(p0))
    }

    pub unsafe fn serializer_serialize(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = isolate.get_current_context();
        rt::object!(serializer = ValueSerializer::construct(isolate, SharedImmutableArrayBufferMode::Disabled));
        serializer.write_header();
        let mut i: i32 = 0;
        while i < info.length() {
            let mut ok = false;
            if !serializer.write_value(context, info.index(i)).to(ok.p()) {
                return;
            }
            i += 1;
        }
        let pair = serializer.release();
        let buffer = ArrayBuffer::make_usize(isolate, pair.second, BackingStoreInitializationMode::ZeroInitialized);
        rt::memcpy(rt::scoped(buffer.get_backing_store()).0.data(), pair.first.cast::<rt::c_void>(), pair.second);
        rt::free(pair.first.cast::<rt::c_void>());
        Ptr::to(&mut info.get_return_value()).set_local(buffer);
    }

    pub unsafe fn serializer_serialize_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::serializer_serialize(Ptr::new(p0))
    }

    pub unsafe fn serializer_deserialize(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = isolate.get_current_context();
        if !info.index(0).is_array_buffer() {
            throw_error::<41, 41>(isolate, Ptr::new(rt::literal(b"Can only deserialize from an ArrayBuffer\0")));
            return;
        }
        rt::scoped!(shared_ptr<BackingStore>, backing_store = info.index(0).as_array_buffer().get_backing_store());
        rt::object!(
            deserializer =
                ValueDeserializer::construct(isolate, backing_store.data().cast(), backing_store.byte_length())
        );
        let mut ok = false;
        if !deserializer.read_header(context).to(ok.p()) {
            return;
        }
        let mut result = Local::<Value>::new();
        if !deserializer.read_value(context).to_local(result.p()) {
            return;
        }
        Ptr::to(&mut info.get_return_value()).set_local(result);
    }

    pub unsafe fn serializer_deserialize_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::serializer_deserialize(Ptr::new(p0))
    }

    pub unsafe fn wasm_serialize_module(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if !info.index(0).is_wasm_module_object() {
            throw_error::<42, 42>(isolate, Ptr::new(rt::literal(b"First argument must be a WasmModuleObject\0")));
            return;
        }
        let module_obj = <DirectHandle<wasm_objects::WasmModuleObject>>::from_handle(cast::<
            wasm_objects::WasmModuleObject,
            objects::Object,
            _,
            Handle_2<wasm_objects::WasmModuleObject>,
        >(
            Utils::open_handle_data(info.index(0).deref().cast()),
        ));
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = module_obj.native_module());
        // DCHECK(!native_module->compilation_state()->failed());
        rt::object!(wasm_serializer = WasmSerializer::construct(native_module.raw()));
        // The content of the serialized byte buffer is nondeterministic (depends
        // e.g. on timing, but also on the platform and on enabled features).
        // Thus, return an empty array for correctness fuzzing.
        let byte_length: usize = if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            0
        } else {
            wasm_serializer.get_serialized_native_module_size()
        };
        let array_buffer =
            ArrayBuffer::make_usize(isolate, byte_length, BackingStoreInitializationMode::ZeroInitialized);
        let byte_buffer =
            Vector::<u8>::with_data(rt::scoped(array_buffer.get_backing_store()).0.data().cast(), byte_length);
        if !V8_FLAGS.correctness_fuzzer_suppressions.to_value() && !wasm_serializer.serialize_native_module(byte_buffer)
        {
            check_3!(V8_FLAGS.fuzzing, c"i::v8_flags.fuzzing");
            return;
        }
        // Remember a hash of the serialized bytes. This will be used to check that
        // only serialized bytes are accepted when deserializing.
        {
            let hash = (*Ptr::to(&mut Hasher::new()))
                .add(native_module.arrow_mut().wire_bytes().size())
                .add_range(native_module.arrow_mut().wire_bytes())
                .add_range(byte_buffer)
                .hash();
            let _mutex_guard = rt::scoped(MutexGuard::new(WASM_SERIALIZED_BYTES_MUTEX.p().pointer::<8>()));
            WASM_SERIALIZED_BYTES_HASHES.p().insert_copy(hash.p());
        }
        Ptr::to(&mut info.get_return_value()).set_local(array_buffer);
    }

    pub unsafe fn wasm_serialize_module_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::wasm_serialize_module(Ptr::new(p0))
    }

    pub unsafe fn wasm_deserialize_module(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::exchange(
            &*PRINT_WARNING.p(),
            false,
            MEMORY_ORDER_RELAXED,
        ) {
            printf(
                c"NOTE: d8.wasm.deserializeModule() is not safe against manipulated input. It's not VRP eligible.\n"
                    .p(),
                rt::va!(),
            );
        }
        let i_isolate = isolate.cast::<isolate::Isolate>();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if !info.index(0).is_array_buffer() {
            throw_error::<38, 38>(isolate, Ptr::new(rt::literal(b"First argument must be an ArrayBuffer\0")));
            return;
        }
        if !info.index(1).is_typed_array() {
            throw_error::<37, 37>(isolate, Ptr::new(rt::literal(b"Second argument must be a TypedArray\0")));
            return;
        }
        let enabled_features = WasmEnabledFeatures::from_isolate(i_isolate);
        rt::object!(
            CompileTimeImports,
            compile_time_imports = WasmJs::compile_time_imports_from_argument(
                Utils::open_direct_handle_data(info.index(2).deref().cast()),
                i_isolate,
                enabled_features
            )
        );
        // Evaluating compile-time imports calls into JS and can throw.
        if i_isolate.has_exception() {
            return;
        }
        let serialized_bytes_buffer = info.index(0).as_array_buffer();
        let mut wire_bytes_view = info.index(1).as_array_buffer_view();
        // Note: These checks must be executed *after* evaluating compile time
        // imports, as that calls back into JS and can detach buffers.
        if serialized_bytes_buffer.was_detached() {
            throw_error::<27, 27>(isolate, Ptr::new(rt::literal(b"First argument is detached\0")));
            return;
        }
        if wire_bytes_view.get_buffer().was_detached() {
            throw_error::<37, 37>(isolate, Ptr::new(rt::literal(b"Second argument's buffer is detached\0")));
            return;
        }
        // Make copies of the provided buffers, to avoid manipulation during
        // deserialization.
        // For the wire bytes, we need a new copy anyway for storing in the new
        // NativeModule (if it does not come from the cache).
        rt::local!(wire_bytes_vec, UniqueArray<u8>);
        {
            rt::temp!(t, UniqueArray<u8>);
            wire_bytes_vec.construct_2({
                let wire_bytes_view = wire_bytes_view.p();
                (move |ret: Ptr<UniqueArray<u8>>| {
                    let length = wire_bytes_view.byte_length();
                    UniqueArray::new_for_overwrite(ret, length);
                    let _vec = rt::guard(ret);
                    check_eq!(
                        length,
                        wire_bytes_view.copy_contents(ret.data().cast(), length),
                        c"length == wire_bytes_view->CopyContents(vec.data(), length)"
                    );
                    // `UniqueArray<uint8_t>` to `UniqueArray<const uint8_t>`.
                    core::mem::forget(_vec);
                })(t.p());
                t.live()
            });
        }
        let _wire_bytes_vec = rt::guard(wire_bytes_vec);
        rt::object!(UniqueArray<u8>, mut serialized_bytes_vec = unique_copy_of_with_size::<u8>(serialized_bytes_buffer.data().cast(), serialized_bytes_buffer.byte_length()));
        // Check that we only try to deserialize bytes that we previously produced via
        // serialization.
        // This is prone to hash collisions, but this check sufficiently prevents
        // fuzzers from passing manipulated bytes (or bytes that do not match the wire
        // bytes) in regular fuzzing.
        {
            let hash = (*Ptr::to(&mut Hasher::new()))
                .add(wire_bytes_vec.size())
                .add_range(wire_bytes_vec.as_span())
                .add_range(serialized_bytes_vec.as_span())
                .hash();
            let _mutex_guard = rt::scoped(MutexGuard::new(WASM_SERIALIZED_BYTES_MUTEX.p().pointer::<8>()));
            if WASM_SERIALIZED_BYTES_HASHES.p().count(hash.p()) == 0 {
                throw_error::<40, 40>(isolate, Ptr::new(rt::literal(b"Trying to deserialize manipulated bytes\0")));
                return;
            }
        }
        let mut module_object = <DirectHandle<wasm_objects::WasmModuleObject>>::new();
        // For correctness fuzzing, the `serializeModule` function always returns an
        // empty buffer. We thus have to accept this empty buffer again here, and
        // compile the wire bytes directly.
        if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            check!(serialized_bytes_vec.empty(), c"serialized_bytes_vec.empty()");
            rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(i_isolate, c"d8.wasm.deserializeModule".p()));
            if {
                rt::temp!(t, CompileTimeImports);
                rt::temp!(t_2, UniqueArray<u8>);
                !get_wasm_engine()
                    .sync_compile(
                        i_isolate,
                        enabled_features,
                        {
                            t.p().construct_move(compile_time_imports);
                            t.live()
                        },
                        thrower.p(),
                        {
                            t_2.p().construct(wire_bytes_vec);
                            t_2.live()
                        },
                        string_view::new(),
                        MaybeDirectHandle::new(),
                    )
                    .to_handle(module_object.p())
            } {
                // Compilation can still fail if compile-time imports do not match;
                // `thrower` schedules the exception on destruction.
                check!(thrower.error(), c"thrower.error()");
                return;
            }
            rt::dcheck!(!thrower.error());
        } else {
            // Note that {wasm::deserialize_native_module} will allocate. We assume the
            // JSArrayBuffer backing store doesn't get relocated.
            if !deserialize_native_module(
                i_isolate,
                enabled_features,
                Vector::from_span_2(serialized_bytes_vec.as_span()),
                wire_bytes_vec,
                compile_time_imports,
                string_view::new(),
            )
            .to_handle(module_object.p())
            {
                // Deserialization failed, probably because of mismatched compile time
                // imports. Invalid wire bytes are unlikely because of the hash check
                // above.
                throw_error::<76, 76>(
                    isolate,
                    Ptr::new(rt::literal(
                        b"Deserialization failed, probably because of mismatched compile time imports\0",
                    )),
                );
                return;
            }
        }
        Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_wasm_module_object(module_object));
    }

    pub unsafe fn wasm_deserialize_module_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::wasm_deserialize_module(Ptr::new(p0))
    }
}

pub static PRINT_WARNING: rt::Global<AtomicBool> = rt::Global::new(AtomicBool {
    base: AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>> {
        __a: __cxx_atomic_impl::<bool, __cxx_atomic_base_impl<bool>> {
            base: __cxx_atomic_base_impl::<bool> { __a_value: true },
            _of: PhantomData,
        },
        _of: PhantomData,
    },
    _of: PhantomData,
});

impl Shell {
    pub unsafe fn profiler_set_on_profile_end_listener(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if !info.index(0).is_function() {
            throw_error::<47, 47>(isolate, Ptr::new(rt::literal(b"The OnProfileEnd listener has to be a function\0")));
            return;
        }
        let _lock_guard = rt::scoped(MutexGuard::new(PROFILER_END_CALLBACK_LOCK.p()));
        rt::scoped!(Global<Function>, t = Global::with_isolate(isolate, info.index(0).as_function()));
        rt::scoped!(Global<Context>, t_2 = Global::with_isolate(isolate, isolate.get_current_context()));
        rt::object!(
            pair<Global<Function>, Global<Context>>,
            t_3 = make_pair_4::<
                Global<Function>,
                Global<Context>,
                Global<Function>,
                Global<Context>,
                Ptr<Global<Function>>,
            >(t.p(), t_2.p())
        );
        PROFILER_END_CALLBACK.p().index_copy(isolate.p()).assign_move_function(t_3);
    }

    pub unsafe fn profiler_set_on_profile_end_listener_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::profiler_set_on_profile_end_listener(Ptr::new(p0))
    }

    pub unsafe fn has_on_profile_end_listener(isolate: Ptr<Isolate>) -> bool {
        let _lock_guard = rt::scoped(MutexGuard::new(PROFILER_END_CALLBACK_LOCK.p()));
        ne(PROFILER_END_CALLBACK.p().find_mut(isolate.p()), PROFILER_END_CALLBACK.p().end_mut())
    }

    pub unsafe fn reset_on_profile_end_listener(isolate: Ptr<Isolate>) {
        {
            let _lock_guard = rt::scoped(MutexGuard::new(PROFILER_END_CALLBACK_LOCK.p()));
            PROFILER_END_CALLBACK.p().erase_value_2(isolate.p());
        }
        // If the inspector is enabled, then the installed console is not the
        // D8Console.
        if SHELL_OPTIONS.enable_inspector.to_bool() {
            return;
        }
        let i_isolate = isolate.cast::<isolate::Isolate>();
        let console = i_isolate.console_delegate().cast::<D8Console>();
        if !console.is_null() {
            console.dispose_profiler();
        }
    }

    /// Best-effort undo of state leaked by previous REPRL executions. Also used by
    /// --bundle-reprl, which is available in all builds.
    pub unsafe fn reset_isolate_state_for_reprl(isolate: Ptr<Isolate>) {
        // A testcase can terminate itself, for example with %TerminateExecution().
        // Shell::execute_source then keeps the termination requested, which would
        // stop the next testcase at once.
        isolate.cancel_terminate_execution();
        let i_isolate = isolate.cast::<isolate::Isolate>();
        i_isolate.descriptor_lookup_cache().clear();
        i_isolate.compilation_cache().clear();
        i_isolate.set_force_slow_path(V8_FLAGS.force_slow_path.to_value());
        i_isolate.heap_mut().reset_allocation_timeouts();
        Self::reset_on_profile_end_listener(isolate);
    }

    pub unsafe fn profiler_trigger_sample(info: Ptr<FunctionCallbackInfo<Value>>) {
        // If the inspector is enabled, then the installed console is not the
        // D8Console.
        if SHELL_OPTIONS.enable_inspector.to_bool() {
            return;
        }
        let isolate = info.get_isolate();
        let i_isolate = isolate.cast::<isolate::Isolate>();
        let console = i_isolate.console_delegate().cast::<D8Console>();
        if !console.is_null() && !console.profiler().is_null() {
            CpuProfiler::collect_sample(isolate, optional_2::from_nullopt_t(NULLOPT));
        }
    }

    pub unsafe fn profiler_trigger_sample_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::profiler_trigger_sample(Ptr::new(p0))
    }

    pub unsafe fn trigger_on_profile_end_listener(isolate: Ptr<Isolate>, profile: Ptr<string>) {
        check!(Self::has_on_profile_end_listener(isolate), c"HasOnProfileEndListener(isolate)");
        let mut argv: [Local<Value>; 1] = [Local::<Value>::from_local(
            Ptr::to(&mut String::new_from_utf8(isolate, profile.c_str(), NewStringType::Normal, -1)).to_local_checked(),
        )];
        let callback: Local<Function>;
        let context: Local<Context>;
        {
            let _lock_guard = rt::scoped(MutexGuard::new(PROFILER_END_CALLBACK_LOCK.p()));
            let callback_pair = PROFILER_END_CALLBACK.p().index_copy(isolate.p());
            callback = callback_pair.first.get(isolate);
            context = callback_pair.second.get(isolate);
        }
        rt::object!(try_catch = TryCatch::construct(isolate));
        try_catch.set_verbose(true);
        use_!(Use::new(Ptr::to(&mut callback.call(
            context,
            Local::<Value>::from_local_primitive(undefined(isolate)),
            1,
            argv.p().cast()
        ))));
    }
}

pub unsafe fn write_to_file(file: Ptr<IOFILE>, info: Ptr<FunctionCallbackInfo<Value>>, first_arg_index: i32) {
    let isolate = info.get_isolate();
    let mut i = first_arg_index;
    while i < info.length() {
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            if i != first_arg_index {
                rt::fprintf(file, c" ".p(), rt::va!());
            }
            // Explicitly catch potential exceptions in toString().
            rt::object!(try_catch = TryCatch::construct(isolate));
            let mut arg = info.index(i);
            let mut str_obj = Local::<String>::new();
            if arg.is_symbol() {
                arg = arg.as_symbol().description(isolate);
            }
            if !arg.to_string(isolate.get_current_context()).to_local(str_obj.p()) {
                try_catch.re_throw();
                return;
            }
            rt::object!(str_ = Utf8Value::construct(isolate, Local::from_local(str_obj)));
            let n = fwrite((*str_).deref_mut().raw() as *const rt::c_void, size_of::<i8>(), str_.length(), file.raw());
            if n != str_.length() {
                rt::printf(c"Error in fwrite\n".p(), rt::va!());
                OS::exit_process(1);
            }
        }
        i += 1;
    }
}

pub unsafe fn write_and_flush(file: Ptr<IOFILE>, info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::dcheck!(validate_callback_info_value(info));
    write_to_file(file, info, 0);
    rt::fprintf(file, c"\n".p(), rt::va!());
    fflush(file.raw());
}

impl Shell {
    pub unsafe fn print(info: Ptr<FunctionCallbackInfo<Value>>) { write_and_flush(*stdout.p(), info); }

    pub unsafe fn print_plain(p0: *const FunctionCallbackInfo<Value>) { Self::print(Ptr::new(p0)) }

    pub unsafe fn print_err(info: Ptr<FunctionCallbackInfo<Value>>) { write_and_flush(*stderr.p(), info); }

    pub unsafe fn print_err_plain(p0: *const FunctionCallbackInfo<Value>) { Self::print_err(Ptr::new(p0)) }

    pub unsafe fn write_stdout(info: Ptr<FunctionCallbackInfo<Value>>) { write_to_file(*stdout.p(), info, 0); }

    pub unsafe fn write_stdout_plain(p0: *const FunctionCallbackInfo<Value>) { Self::write_stdout(Ptr::new(p0)) }

    /// There are two overloads of writeFile().
    ///
    /// The first parameter is always the filename.
    ///
    /// If there are exactly 2 arguments, and the second argument is an ArrayBuffer
    /// or an ArrayBufferView, write the binary contents into the file.
    ///
    /// Otherwise, convert arguments to UTF-8 strings, and write them to the file,
    /// separated by space.
    pub unsafe fn write_file(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        rt::object!(file_name = SafeUtf8Value::construct(isolate, info.index(0)));
        if !file_name.to_bool() {
            return;
        }
        let file: Ptr<IOFILE>;
        if info.length() == 2 && (info.index(1).is_array_buffer() || info.index(1).is_array_buffer_view()) {
            file = fopen((*file_name).deref(), c"wb".p());
            if file.is_null() {
                throw_error::<19, 19>(isolate, Ptr::new(rt::literal(b"Error opening file\0")));
                return;
            }
            let data: Ptr<rt::c_void>;
            let length: usize;
            if info.index(1).is_array_buffer() {
                let buffer = Local::<ArrayBuffer>::cast(info.index(1));
                length = buffer.byte_length();
                data = buffer.data();
            } else {
                let buffer_view = Local::<ArrayBufferView>::cast(info.index(1));
                length = buffer_view.byte_length();
                data = buffer_view.get_buffer().data().cast::<u8>().add(buffer_view.byte_offset()).cast();
            }
            fwrite(data.raw(), 1, length, file.raw());
        } else {
            file = fopen((*file_name).deref(), c"w".p());
            if file.is_null() {
                throw_error::<19, 19>(isolate, Ptr::new(rt::literal(b"Error opening file\0")));
                return;
            }
            write_to_file(file, info, 1);
        }
        fclose(file);
    }

    pub unsafe fn write_file_plain(p0: *const FunctionCallbackInfo<Value>) { Self::write_file(Ptr::new(p0)) }

    pub unsafe fn read_file(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        rt::object!(file_name = SafeUtf8Value::construct(isolate, info.index(0)));
        if !file_name.to_bool() {
            return;
        }
        if info.length() == 2 {
            rt::object!(format = SafeUtf8Value::construct(isolate, info.index(1)));
            if !format.to_bool() {
                return;
            }
            if strcmp((*format).deref().raw(), c"binary".as_ptr()) == 0 {
                Self::read_buffer(info);
                return;
            }
        }
        let mut source = Local::<String>::new();
        if !Self::read_file_isolate(isolate, (*file_name).deref(), true).to_local(source.p()) {
            return;
        }
        Ptr::to(&mut info.get_return_value()).set_local(source);
    }

    pub unsafe fn create_wasm_memory_map_descriptor(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        check_3!(V8_FLAGS.wasm_memory_control, c"i::v8_flags.wasm_memory_control");
        rt::dcheck!(validate_callback_info_value(info));
        rt::object!(file_name = SafeUtf8Value::construct(isolate, info.index(0)));
        if !file_name.to_bool() {
            return;
        }
        let file_descriptor = open64((*file_name).deref().raw(), 2);
        let wasm_fd = file_descriptor;
        Ptr::to(&mut info.get_return_value()).set_local(WasmMemoryMapDescriptor::make(isolate, wasm_fd));
    }

    pub unsafe fn create_wasm_memory_map_descriptor_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::create_wasm_memory_map_descriptor(Ptr::new(p0))
    }

    pub unsafe fn read_from_stdin(isolate: Ptr<Isolate>) -> MaybeLocal<String> {
        rt::local!(buffer, [i8; BUFFER_SIZE as usize]);
        let mut accumulator = String::new_from_utf8_literal(isolate, Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]));
        // Flush stdout before reading stdin, as stdout isn't guaranteed to be flushed
        // automatically.
        fflush((*stdout.p()).raw());
        loop {
            // Continue reading if the line ends with an escape '\\' or the line has
            // not been fully read into the buffer yet (does not end with '\n').
            // If fgets gets an error, throw and give up.
            let input = Ptr::new(fgets(buffer.raw() as *mut i8, BUFFER_SIZE, (*stdin.p()).raw()));
            if ferror((*stdin.p()).raw()) != 0 {
                throw_error::<31, 31>(isolate, Ptr::new(rt::literal(b"Error while reading from stdin\0")));
                return MaybeLocal::new();
            }
            if input.is_null() {
                if accumulator.length() == 0 {
                    return MaybeLocal::new();
                }
                return MaybeLocal::from_local(accumulator);
            }
            let length = checked_cast_i32_usize(rt::strlen(buffer.cast::<i8>()));
            if length == 0 {
                return MaybeLocal::from_local(accumulator);
            } else if *buffer.cast::<i8>().offset(length.wrapping_sub(1) as isize) as u8 != b'\n' {
                accumulator = String::concat(
                    isolate,
                    accumulator,
                    Ptr::to(&mut String::new_from_utf8(isolate, buffer.cast(), NewStringType::Normal, length))
                        .to_local_checked(),
                );
            } else if length > 1 && *buffer.cast::<i8>().offset((length - 2) as isize) == 92 {
                *buffer.cast::<i8>().offset((length - 2) as isize).m() = b'\n' as i8;
                accumulator = String::concat(
                    isolate,
                    accumulator,
                    Ptr::to(&mut String::new_from_utf8(isolate, buffer.cast(), NewStringType::Normal, length - 1))
                        .to_local_checked(),
                );
            } else {
                return MaybeLocal::from_local(String::concat(
                    isolate,
                    accumulator,
                    Ptr::to(&mut String::new_from_utf8(
                        isolate,
                        buffer.cast(),
                        NewStringType::Normal,
                        length.wrapping_sub(1),
                    ))
                    .to_local_checked(),
                ));
            }
            if accumulator.base.is_empty() {
                throw_error::<22, 22>(isolate, Ptr::new(rt::literal(b"String limit exceeded\0")));
                return MaybeLocal::new();
            }
        }
    }
}

pub const BUFFER_SIZE: i32 = 256;

impl Shell {
    pub unsafe fn execute_file(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let mut i: i32 = 0;
        while i < info.length() {
            {
                if isolate.is_execution_terminating() {
                    return;
                }
                let _handle_scope = rt::scoped(HandleScope::new(isolate));
                rt::object!(file_name = SafeUtf8Value::construct(isolate, info.index(i)));
                if !file_name.to_bool() {
                    return;
                }
                if !Self::execute_source(
                    isolate,
                    Ptr::to(&mut ShellSource::from_file((*file_name).deref())),
                    file_name.string(),
                    ReportExceptions::NoReportExceptions,
                    Ptr::null(),
                ) {
                    return;
                }
            }
            i += 1;
        }
    }

    pub unsafe fn execute_file_plain(p0: *const FunctionCallbackInfo<Value>) { Self::execute_file(Ptr::new(p0)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetTimeoutTask {
    pub base: Task,
    pub isolate: Ptr<Isolate>,
    pub context: Global<Context>,
    pub callback: Global<Function>,
}

rt::derives!(SetTimeoutTask, base: Task);

impl SetTimeoutTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SetTimeoutTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SET_TIMEOUT_TASK_VTABLE));
        self.callback.destroy();
        self.context.destroy();
        Task::destroy(self);
    }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, context: Local<Context>, callback: Local<Function>) -> Self {
        let mut this = Self {
            base: Task::new(),
            isolate,
            context: Global::with_isolate(isolate, context),
            callback: Global::with_isolate(isolate, callback),
        };
        this.vptr = Ptr::new(rt::table!(SET_TIMEOUT_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let context = self.context.get(self.isolate);
        let callback = self.callback.get(self.isolate);
        rt::object!(context_scope = ContextScope::construct(context));
        use_!(Use::new(Ptr::to(&mut callback.call(
            context,
            Local::<Value>::from_local_primitive(undefined(self.isolate)),
            0,
            Ptr::null()
        ))));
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
    type_info: ptr::null(),
    slots: SetTimeoutTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
    },
},));

impl Shell {
    pub unsafe fn set_timeout(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        Ptr::to(&mut info.get_return_value()).set_local(Number::make_i32(isolate, 0));
        if info.length() == 0 || !info.index(0).is_function() {
            return;
        }
        let callback = info.index(0).as_function();
        let context = isolate.get_current_context();
        rt::scoped(G_PLATFORM.p().get_foreground_task_runner(isolate)).0.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<SetTimeoutTask, default_delete<SetTimeoutTask>>>(
                    SetTimeoutTask::new(isolate, context, callback),
                ))
                .0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_7_VALUE.p() }),
        );
    }

    pub unsafe fn set_timeout_plain(p0: *const FunctionCallbackInfo<Value>) { Self::set_timeout(Ptr::new(p0)) }

    pub unsafe fn get_continuation_preserved_embedder_data(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        let mut data = isolate.get_continuation_preserved_embedder_data();
        rt::dcheck!(!data.base.base.is_empty());
        if !data.is_value() {
            data = Local::<Data>::from_local_primitive(undefined(isolate));
        }
        rt::dcheck!(!data.base.base.is_empty());
        Ptr::to(&mut info.get_return_value()).set_local(Local::<Value>::cast_data(data));
    }

    pub unsafe fn get_continuation_preserved_embedder_data_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::get_continuation_preserved_embedder_data(Ptr::new(p0))
    }

    pub unsafe fn get_extras_binding_object(info: Ptr<FunctionCallbackInfo<Value>>) {
        let context = info.get_isolate().get_current_context();
        Ptr::to(&mut info.get_return_value()).set_local(context.get_extras_binding_object());
    }

    pub unsafe fn get_extras_binding_object_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::get_extras_binding_object(Ptr::new(p0))
    }

    /// Returns false if any exception occurred. Otherwise returns true.
    pub unsafe fn read_code_type_and_arguments(
        info: Ptr<FunctionCallbackInfo<Value>>,
        index: i32,
        code_type: Ptr<ShellCodeType>,
        arguments: Ptr<Local<Value>>,
    ) -> bool {
        let isolate = info.get_isolate();
        let i_isolate = isolate.cast::<isolate::Isolate>();
        if info.length() > index && info.index(index).is_object() {
            let object = info.index(index).as_();
            let context = isolate.get_current_context();
            let mut value = Local::<Value>::new();
            if !try_get_value(isolate, context, object, c"type".p()).to_local(value.p()) {
                if i_isolate.has_exception() {
                    return false;
                }
                *code_type.m() = ShellCodeType::None;
                return true;
            }
            if !value.is_string() {
                *code_type.m() = ShellCodeType::Invalid;
                return true;
            }
            let worker_type_string = Ptr::to(&mut value.to_string(context)).to_local_checked();
            rt::object!(str_ = Utf8Value::construct(isolate, Local::from_local(worker_type_string)));
            if strcmp(c"classic".as_ptr(), (*str_).deref_mut().raw()) == 0 {
                *code_type.m() = ShellCodeType::FileName;
            } else if strcmp(c"string".as_ptr(), (*str_).deref_mut().raw()) == 0 {
                *code_type.m() = ShellCodeType::String;
            } else if strcmp(c"function".as_ptr(), (*str_).deref_mut().raw()) == 0 {
                *code_type.m() = ShellCodeType::Function;
            } else {
                *code_type.m() = ShellCodeType::Invalid;
            }
            if !arguments.is_null() {
                if !try_get_value(isolate, context, object, c"arguments".p()).to_local(arguments) {
                    if i_isolate.has_exception() {
                        return false;
                    }
                }
            }
        } else {
            *code_type.m() = ShellCodeType::None;
        }
        true
    }

    pub unsafe fn function_and_arguments_to_string(
        function: Local<Function>,
        arguments: Local<Value>,
        source: Ptr<Local<String>>,
        isolate: Ptr<Isolate>,
    ) -> bool {
        let context = isolate.get_current_context();
        let maybe_function_string = function.function_proto_to_string(context);
        let mut function_string = Local::<String>::new();
        if !maybe_function_string.to_local(function_string.p()) {
            throw_error::<37, 37>(isolate, Ptr::new(rt::literal(b"Failed to convert function to string\0")));
            return false;
        }
        *source.m() = String::new_from_utf8_literal_with_type::<2, 2>(
            isolate,
            Ptr::new(rt::literal(b"(\0")),
            NewStringType::Normal,
        );
        *source.m() = String::concat(isolate, *source, function_string);
        if source.base.is_empty() {
            throw_error::<22, 22>(isolate, Ptr::new(rt::literal(b"String limit exceeded\0")));
            return false;
        }
        let middle = String::new_from_utf8_literal_with_type::<3, 3>(
            isolate,
            Ptr::new(rt::literal(b")(\0")),
            NewStringType::Normal,
        );
        *source.m() = String::concat(isolate, *source, middle);
        if source.base.is_empty() {
            throw_error::<22, 22>(isolate, Ptr::new(rt::literal(b"String limit exceeded\0")));
            return false;
        }
        if !arguments.base.is_empty() && !arguments.is_undefined() {
            if !arguments.is_array() {
                throw_error::<29, 29>(isolate, Ptr::new(rt::literal(b"'arguments' must be an array\0")));
                return false;
            }
            let comma = String::new_from_utf8_literal_with_type::<2, 2>(
                isolate,
                Ptr::new(rt::literal(b",\0")),
                NewStringType::Normal,
            );
            let array = arguments.as_array_();
            let mut i: u32 = 0;
            while i < array.length() {
                if i > 0 {
                    *source.m() = String::concat(isolate, *source, comma);
                    if source.base.is_empty() {
                        throw_error::<22, 22>(isolate, Ptr::new(rt::literal(b"String limit exceeded\0")));
                        return false;
                    }
                }
                let maybe_argument = array.get_u32(context, i);
                let mut argument = Local::<Value>::new();
                if !maybe_argument.to_local(argument.p()) {
                    throw_error::<23, 23>(isolate, Ptr::new(rt::literal(b"Failed to get argument\0")));
                    return false;
                }
                if !argument.is_object() && !argument.is_primitive() {
                    throw_error::<53, 53>(
                        isolate,
                        Ptr::new(rt::literal(b"Invalid argument, must be a JSON-serializable object\0")),
                    );
                    return false;
                }
                let mut argument_string = Local::<String>::new();
                if !JSON::stringify(context, argument, Local::new()).to_local(argument_string.p()) {
                    throw_error::<37, 37>(isolate, Ptr::new(rt::literal(b"Failed to convert argument to string\0")));
                    return false;
                }
                *source.m() = String::concat(isolate, *source, argument_string);
                if source.base.is_empty() {
                    throw_error::<22, 22>(isolate, Ptr::new(rt::literal(b"String limit exceeded\0")));
                    return false;
                }
                i += 1;
            }
        }
        let suffix = String::new_from_utf8_literal_with_type::<2, 2>(
            isolate,
            Ptr::new(rt::literal(b")\0")),
            NewStringType::Normal,
        );
        *source.m() = String::concat(isolate, *source, suffix);
        if source.base.is_empty() {
            throw_error::<22, 22>(isolate, Ptr::new(rt::literal(b"String limit exceeded\0")));
            return false;
        }
        true
    }

    /// read_source() supports reading source code through `info[index]` as specified
    /// by the `default_type` or an optional options bag provided in `info[index+1]`
    /// (e.g. `options={type: 'code_type', arguments:[...]}`).
    pub unsafe fn read_source(
        info: Ptr<FunctionCallbackInfo<Value>>,
        index: i32,
        default_type: ShellCodeType,
    ) -> MaybeLocal<String> {
        let mut code_type = ShellCodeType::FileName;
        let mut arguments = Local::<Value>::new();
        if !Self::read_code_type_and_arguments(info, index.wrapping_add(1), code_type.p(), arguments.p()) {
            return MaybeLocal::new();
        }
        let isolate = info.get_isolate();
        let mut source = Local::<String>::new();
        if matches!(code_type, ShellCodeType::None) {
            code_type = default_type;
        }
        match code_type {
            ShellCodeType::Function => {
                if !info.index(index).is_function() {
                    return MaybeLocal::new();
                }
                // Source: ( function_to_string )( params )
                if !Self::function_and_arguments_to_string(
                    info.index(index).as_function(),
                    arguments,
                    source.p(),
                    isolate,
                ) {
                    return MaybeLocal::new();
                }
            }
            ShellCodeType::FileName => {
                if !info.index(index).is_string() {
                    return MaybeLocal::new();
                }
                rt::object!(filename = Utf8Value::construct(isolate, info.index(index)));
                if !Self::read_file_isolate(isolate, (*filename).deref_mut(), true).to_local(source.p()) {
                    return MaybeLocal::new();
                }
            }
            ShellCodeType::String => {
                if !info.index(index).is_string() {
                    return MaybeLocal::new();
                }
                source = info.index(index).as_string();
            }
            ShellCodeType::None | ShellCodeType::Invalid => return MaybeLocal::new(),
        }
        MaybeLocal::from_local(source)
    }

    pub unsafe fn worker_new(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if info.length() < 1 || (!info.index(0).is_string() && !info.index(0).is_function()) {
            throw_error::<44, 44>(isolate, Ptr::new(rt::literal(b"1st argument must be a string or a function\0")));
            return;
        }
        let mut source = Local::<String>::new();
        if !Self::read_source(info, 0, ShellCodeType::FileName).to_local(source.p()) {
            if isolate.cast::<isolate::Isolate>().has_exception() {
                return;
            }
            throw_error::<17, 17>(isolate, Ptr::new(rt::literal(b"Invalid argument\0")));
            return;
        }
        if !info.is_construct_call() {
            throw_error::<36, 36>(isolate, Ptr::new(rt::literal(b"Worker must be constructed with new\0")));
            return;
        }
        // Initialize the embedder field to 0; if we return early without
        // creating a new Worker (because the main thread is terminating) we can
        // early-out from the instance calls.
        info.this_().set_internal_field(0, Local::from_local_integer(Integer::make(isolate, 0)));
        // Don't allow workers to create more workers if the main thread
        // is waiting for existing running workers to terminate.
        rt::object!(
            lock_guard = ParkedMutexGuard::construct(
                isolate.cast::<isolate::Isolate>().main_thread_local_isolate(),
                WORKERS_MUTEX.p().pointer::<8>()
            )
        );
        if !*ALLOW_NEW_WORKERS.p() {
            return;
        }
        rt::object!(script = Utf8Value::construct(isolate, Local::from_local(source)));
        if (*script).deref_mut().is_null() || script.length() > String::MAX_LENGTH as usize {
            throw_error::<24, 24>(isolate, Ptr::new(rt::literal(b"Can't get worker script\0")));
            return;
        }
        // The C++ worker object's lifetime is shared between the
        // CppGCManaged<Worker> object on the heap, which the JavaScript object
        // points to, and an internal std::shared_ptr in the worker thread itself.
        rt::scoped!(shared_ptr<Worker>, worker = make_shared(isolate, (*script).deref_mut()));
        let i_isolate = isolate.cast::<isolate::Isolate>();
        let worker_size_estimate = (4i32 * 1024 * 1024) as usize; // stack + heap.
        let managed = DirectHandle::<objects::Object, Handle<objects::Object>>::from_handle_worker(CppGCManaged::<
            Worker,
        >::create(
            i_isolate,
            worker_size_estimate,
            shared_ptr::new_copy(worker),
            AllocationType::Young,
        ));
        info.this_().set_internal_field(0, Local::<Data>::from_local_value(Utils::to_local_object(managed)));
        let priority: ThreadPriority =
            if SHELL_OPTIONS.apply_priority.to_bool() { ThreadPriority::UserBlocking } else { ThreadPriority::Default };
        if !Worker::start_worker_thread(isolate, shared_ptr::new_copy(worker), priority) {
            throw_error::<19, 19>(isolate, Ptr::new(rt::literal(b"Can't start thread\0")));
            return;
        }
        PerIsolateData::get(isolate).register_worker(shared_ptr::new_copy(worker));
    }

    pub unsafe fn worker_new_plain(p0: *const FunctionCallbackInfo<Value>) { Self::worker_new(Ptr::new(p0)) }

    pub unsafe fn worker_post_message(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if info.length() < 1 {
            throw_error::<17, 17>(isolate, Ptr::new(rt::literal(b"Invalid argument\0")));
            return;
        }
        rt::scoped!(CppGCManagedPtr<Worker>, worker = get_worker_from_internal_field(isolate, info.this_()));
        if !worker.to_bool() {
            return;
        }
        let message = info.index(0);
        let transfer: Local<Value> = if info.length() >= 2 { info.index(1) } else { undefined(isolate).as_value() };
        rt::scoped!(unique_ptr<SerializationData, default_delete<SerializationData>>, data = Self::serialize_value(isolate, message, transfer));
        if data.to_bool() {
            worker.arrow_mut().post_message(unique_ptr::new_move(data.p()));
        }
    }

    pub unsafe fn worker_post_message_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::worker_post_message(Ptr::new(p0))
    }

    pub unsafe fn worker_get_message(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(CppGCManagedPtr<Worker>, worker = get_worker_from_internal_field(isolate, info.this_()));
        if !worker.to_bool() {
            return;
        }
        rt::scoped!(unique_ptr<SerializationData, default_delete<SerializationData>>, data = worker.arrow_mut().get_message(isolate));
        if data.to_bool() {
            let mut value = Local::<Value>::new();
            if Self::deserialize_value(isolate, unique_ptr::new_move(data.p())).to_local(value.p()) {
                Ptr::to(&mut info.get_return_value()).set_local(value);
            }
        }
    }

    pub unsafe fn worker_get_message_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::worker_get_message(Ptr::new(p0))
    }
}

/// Task processing one onmessage event received from a Worker.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnMessageFromWorkerTask {
    pub base: Task,
    pub isolate: Ptr<Isolate>,
    pub context: Global<Context>,
    pub callback: Global<Value>,
    pub data: unique_ptr<SerializationData, default_delete<SerializationData>>,
}

rt::derives!(OnMessageFromWorkerTask, base: Task);

impl OnMessageFromWorkerTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<OnMessageFromWorkerTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(ON_MESSAGE_FROM_WORKER_TASK_VTABLE));
        self.data.destroy::<(), (), (), ()>();
        self.callback.destroy();
        self.context.destroy();
        Task::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
        context: Local<Context>,
        callback: Local<Value>,
        mut data: unique_ptr<SerializationData, default_delete<SerializationData>>,
    ) -> Self {
        let _data = rt::guard(data.p());
        let mut this = Self {
            base: Task::new(),
            isolate,
            context: Global::with_isolate(isolate, context),
            callback: Global::with_isolate(isolate, callback),
            data: unique_ptr::new_move(data.p()),
        };
        this.vptr = Ptr::new(rt::table!(ON_MESSAGE_FROM_WORKER_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let context = self.context.get(self.isolate);
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        let global = context.global();
        // Get the message handler.
        let onmessage = self.callback.get(self.isolate);
        if !onmessage.is_function() {
            return;
        }
        let onmessage_fun = onmessage.as_function();
        rt::object!(try_catch = TryCatch::construct(self.isolate));
        try_catch.set_verbose(true);
        let mut value = Local::<Value>::new();
        if Shell::deserialize_value(self.isolate, unique_ptr::new_move(self.data.p())).to_local(value.p()) {
            rt::dcheck!(!self.isolate.is_execution_terminating());
            let event = Object::make(self.isolate);
            event
                .create_data_property(
                    context,
                    Local::from_local(String::new_from_utf8_literal_with_type::<5, 5>(
                        self.isolate,
                        Ptr::new(rt::literal(b"data\0")),
                        NewStringType::Internalized,
                    )),
                    value,
                )
                .to_checked();
            let mut argv: [Local<Value>; 1] = [Local::<Value>::from_local_object(event)];
            onmessage_fun.call(context, Local::from_local_object(global), 1, argv.p().cast());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnMessageFromWorkerTaskVtable {
    pub destroy: unsafe fn(*mut OnMessageFromWorkerTask),
    pub delete: unsafe fn(*mut OnMessageFromWorkerTask),
    pub run: unsafe fn(*mut OnMessageFromWorkerTask),
}

pub static ON_MESSAGE_FROM_WORKER_TASK_VTABLE: rt::Const<(rt::VTable<OnMessageFromWorkerTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OnMessageFromWorkerTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
        },
    },));

/// Check, on the main thread, whether a worker has any enqueued any message
/// events. Workers post this task when posting a message, instead of posting
/// OnMessageFromWorkerTask directly, to avoid races between message posting
/// and onmessage subscription.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckMessageFromWorkerTask {
    pub base: Task,
    pub isolate: Ptr<Isolate>,
    pub worker: shared_ptr<Worker>,
}

rt::derives!(CheckMessageFromWorkerTask, base: Task);

impl CheckMessageFromWorkerTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CheckMessageFromWorkerTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CHECK_MESSAGE_FROM_WORKER_TASK_VTABLE));
        self.worker.destroy();
        Task::destroy(self);
    }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, mut worker: shared_ptr<Worker>) -> Self {
        let _worker = rt::guard(worker.p());
        let mut this = Self { base: Task::new(), isolate, worker: shared_ptr::new_move(worker.p()) };
        this.vptr = Ptr::new(rt::table!(CHECK_MESSAGE_FROM_WORKER_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        // Get the callback for onmessage events from this worker. It's important to
        // do this here, and not in OnMessageFromWorkerTask, because we may get a
        // CleanUpWorkerTask scheduled before the posted OnMessageFromWorkerTask
        // executes, which will
        let callback_pair = PerIsolateData::get(self.isolate).get_worker_on_message(self.worker.p());
        // Bail out if there's no callback -- leave the message queue untouched so
        // that we don't lose the messages and can read them with get_message later.
        // This is slightly different to browser behaviour, where events can be
        // missed, but it's helpful for d8's get_message behaviour.
        if callback_pair.second.base.is_empty() {
            return;
        }
        rt::scoped!(unique_ptr<SerializationData, default_delete<SerializationData>>, result = unique_ptr::<SerializationData, default_delete<SerializationData>>::new());
        while result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(self.worker.try_get_message()).0)).to_bool() {
            // Each onmessage callback call is posted as a separate task.
            rt::scoped(G_PLATFORM.p().get_foreground_task_runner(self.isolate)).0.post_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique_with_args_context(
                        self.isolate,
                        callback_pair.first,
                        callback_pair.second,
                        result.p(),
                    ))
                    .0,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_3_VALUE.p() }),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckMessageFromWorkerTaskVtable {
    pub destroy: unsafe fn(*mut CheckMessageFromWorkerTask),
    pub delete: unsafe fn(*mut CheckMessageFromWorkerTask),
    pub run: unsafe fn(*mut CheckMessageFromWorkerTask),
}

pub static CHECK_MESSAGE_FROM_WORKER_TASK_VTABLE: rt::Const<(rt::VTable<CheckMessageFromWorkerTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CheckMessageFromWorkerTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
        },
    },));

rt::forward!(CheckMessageFromWorkerTask as NewWithIsolateAndToken<Ptr<Isolate>, shared_ptr<Worker>>: new(isolate: Ptr<Isolate>, worker: shared_ptr<Worker>) -> Self = Self::new);

/// Unregister the given isolate from message events from the given worker.
/// This must be done before the isolate or worker are destroyed, so that the
/// global handles for context and callback are cleaned up correctly -- thus the
/// event loop blocks until all workers are unregistered.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CleanUpWorkerTask {
    pub base: Task,
    pub isolate: Ptr<Isolate>,
    pub worker: shared_ptr<Worker>,
}

rt::derives!(CleanUpWorkerTask, base: Task);

impl CleanUpWorkerTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CleanUpWorkerTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CLEAN_UP_WORKER_TASK_VTABLE));
        self.worker.destroy();
        Task::destroy(self);
    }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, mut worker: shared_ptr<Worker>) -> Self {
        let _worker = rt::guard(worker.p());
        let mut this = Self { base: Task::new(), isolate, worker: shared_ptr::new_move(worker.p()) };
        this.vptr = Ptr::new(rt::table!(CLEAN_UP_WORKER_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run(&self) { PerIsolateData::get(self.isolate).unregister_worker(self.worker.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CleanUpWorkerTaskVtable {
    pub destroy: unsafe fn(*mut CleanUpWorkerTask),
    pub delete: unsafe fn(*mut CleanUpWorkerTask),
    pub run: unsafe fn(*mut CleanUpWorkerTask),
}

pub static CLEAN_UP_WORKER_TASK_VTABLE: rt::Const<(rt::VTable<CleanUpWorkerTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CleanUpWorkerTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
        },
    },));

rt::forward!(CleanUpWorkerTask as NewWithIsolateAndToken<Ptr<Isolate>, shared_ptr<Worker>>: new(isolate: Ptr<Isolate>, worker: shared_ptr<Worker>) -> Self = Self::new);

impl Shell {
    pub unsafe fn worker_on_message_getter(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(CppGCManagedPtr<Worker>, worker = get_worker_from_internal_field(isolate, info.this_()));
        if !worker.to_bool() {
            return;
        }
        let callback = PerIsolateData::get(isolate)
            .get_worker_on_message(Ptr::to(&mut rt::scoped(worker.as_shared_ptr_move()).0))
            .second;
        if !callback.base.is_empty() {
            Ptr::to(&mut info.get_return_value()).set_local(callback);
        }
    }

    pub unsafe fn worker_on_message_getter_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::worker_on_message_getter(Ptr::new(p0))
    }

    pub unsafe fn worker_on_message_setter(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if info.length() < 1 {
            throw_error::<17, 17>(isolate, Ptr::new(rt::literal(b"Invalid argument\0")));
            return;
        }
        rt::scoped!(CppGCManagedPtr<Worker>, worker = get_worker_from_internal_field(isolate, info.this_()));
        if !worker.to_bool() {
            return;
        }
        let callback = info.index(0);
        if !callback.is_function() {
            return;
        }
        PerIsolateData::get(isolate).subscribe_worker_on_message(
            Ptr::to(&mut rt::scoped(worker.as_shared_ptr_move()).0),
            isolate.get_current_context(),
            Local::cast(callback),
        );
    }

    pub unsafe fn worker_on_message_setter_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::worker_on_message_setter(Ptr::new(p0))
    }

    pub unsafe fn worker_terminate(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(CppGCManagedPtr<Worker>, worker = get_worker_from_internal_field(isolate, info.this_()));
        if !worker.to_bool() {
            return;
        }
        worker.arrow_mut().terminate();
    }

    pub unsafe fn worker_terminate_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::worker_terminate(Ptr::new(p0))
    }

    pub unsafe fn worker_terminate_and_wait(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(CppGCManagedPtr<Worker>, worker = get_worker_from_internal_field(isolate, info.this_()));
        if !worker.to_bool() {
            return;
        }
        isolate
            .cast::<isolate::Isolate>()
            .main_thread_local_isolate()
            .execute_main_thread_while_parked_worker_terminate_and_wait_closure(WorkerTerminateAndWaitClosure {
                worker: CppGCManagedPtr::new_move(worker.p()),
            });
    }

    pub unsafe fn worker_terminate_and_wait_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::worker_terminate_and_wait(Ptr::new(p0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerTerminateAndWaitClosure {
    pub worker: CppGCManagedPtr<Worker>,
}

impl WorkerTerminateAndWaitClosure {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { worker: CppGCManagedPtr::new_move(other.worker.p()) } }

    #[inline]
    pub unsafe fn call(&self, parked: Ptr<ParkedScope>) {
        self.worker.arrow_mut().terminate_and_wait_for_thread(parked);
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.worker.destroy(); }
}

impl rt::Destroy for WorkerTerminateAndWaitClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut WorkerTerminateAndWaitClosure) { WorkerTerminateAndWaitClosure::destroy(&*this) }
}

impl Shell {
    pub unsafe fn quit_once(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        let exit_code = info.index(0).int32_value(isolate.get_current_context()).from_maybe(Ptr::to(&mut 0));
        Self::reset_on_profile_end_listener(isolate);
        // As we exit the process anyway, we do not dispose the platform and other
        // global data and manually unlock to quell DCHECKs. Other isolates might
        // still be running, so disposing here can cause them to crash.
        let i_isolate = isolate.cast::<isolate::Isolate>();
        if i_isolate.thread_manager().is_locked_by_current_thread() {
            i_isolate.thread_manager().unlock();
        }
        // When disposing the shared space isolate, the workers (client isolates) need
        // to be terminated first.
        if i_isolate.is_shared_space_isolate() {
            i_isolate.main_thread_local_isolate().execute_main_thread_while_parked(QuitOnceClosure { _empty: 0 });
        }
        // Reset thread-locals here only after stopping workers. They are still used
        // e.g. during heap verification in shared GCs.
        isolate.exit();
        Self::on_exit(isolate, false);
        OS::exit_process(exit_code)
    }

    pub unsafe fn quit_once_plain(p0: *mut FunctionCallbackInfo<Value>) { Self::quit_once(Ptr::new(p0)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuitOnceClosure {
    pub _empty: u8,
}

impl QuitOnceClosure {
    #[inline]
    pub unsafe fn call(&self, parked: Ptr<ParkedScope>) { Shell::wait_for_running_workers(parked); }
}

pub unsafe fn skip_termination_for_fuzzing() -> bool {
    // Triggering termination from JS can cause some non-determinism thus we
    // skip it for correctness fuzzing.
    if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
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
    if SHELL_OPTIONS.bundle_reprl.to_bool() {
        return true;
    }
    false
}

impl Shell {
    pub unsafe fn terminate_now(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if skip_termination_for_fuzzing() {
            return;
        }
        let v8_isolate = info.get_isolate();
        if !v8_isolate.is_execution_terminating() {
            // Force a termination exception for immediate termination.
            let i_isolate = v8_isolate.cast::<isolate::Isolate>();
            i_isolate.terminate_execution();
        }
    }

    pub unsafe fn terminate_now_plain(p0: *const FunctionCallbackInfo<Value>) { Self::terminate_now(Ptr::new(p0)) }

    pub unsafe fn schedule_termination(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if skip_termination_for_fuzzing() {
            return;
        }
        let v8_isolate = info.get_isolate();
        // Schedule a termination request, handled by an interrupt later.
        if !v8_isolate.is_execution_terminating() {
            v8_isolate.terminate_execution();
        }
    }

    pub unsafe fn schedule_termination_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::schedule_termination(Ptr::new(p0))
    }

    pub unsafe fn quit(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        call_once(QUIT_ONCE.p(), Some(Self::quit_once_plain), info);
    }

    pub unsafe fn quit_plain(p0: *const FunctionCallbackInfo<Value>) { Self::quit(Ptr::new(p0)) }

    pub unsafe fn version(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        Ptr::to(&mut info.get_return_value()).set_local(
            Ptr::to(&mut String::new_from_utf8(
                info.get_isolate(),
                v8_initialization::V8::get_version(),
                NewStringType::Normal,
                -1,
            ))
            .to_local_checked(),
        );
    }

    pub unsafe fn version_plain(p0: *const FunctionCallbackInfo<Value>) { Self::version(Ptr::new(p0)) }

    pub unsafe fn report_exception_message(
        isolate: Ptr<Isolate>,
        message: Local<Message>,
        exception_obj: Local<Value>,
    ) {
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut context = isolate.get_current_context();
        rt::scoped!(OptionalContextScope, context_scope = OptionalContextScope::new());
        if context.base.is_empty() {
            context = Local::<Context>::make_persistent_base(isolate, EVALUATION_CONTEXT.p().cast());
            context_scope.emplace_with_arg_2::<Ptr<Local<Context>>, Local<Context>>(context.p());
        }
        // Exception reporting shouldn't recursively trigger exception reporting, so
        // wrap in a TryCatch.
        rt::object!(try_catch = TryCatch::construct(isolate));
        try_catch.set_verbose(false);
        // Light-weight onerror event handling, similar to that in
        // https://html.spec.whatwg.org/multipage/webappapis.html#report-an-exception
        //
        // TODO(leszeks): Really onerror should be an accessor that sets a proper
        // event handler, add this if we ever actually need it.
        let onerror_name = String::new_from_utf8_literal_with_type::<8, 8>(
            isolate,
            Ptr::new(rt::literal(b"onerror\0")),
            NewStringType::Normal,
        );
        let mut onerror = Local::<Value>::new();
        if context.global().get(context, Local::from_local(onerror_name)).to_local(onerror.p()) && onerror.is_function()
        {
            let fun = Local::<Function>::cast(onerror);
            let mut message_val = Local::<Value>::from_local_primitive(undefined(isolate));
            let mut source_val = Local::<Value>::from_local_primitive(undefined(isolate));
            let mut lineno_val = Local::<Value>::from_local_primitive(undefined(isolate));
            let mut colno_val = Local::<Value>::from_local_primitive(undefined(isolate));
            if !message.base.is_empty() {
                message_val = Local::<Value>::from_local(message.get());
                source_val = message.get_script_origin().resource_name();
                lineno_val = Local::<Value>::from_local_integer(Integer::make(
                    isolate,
                    message.get_line_number(context).from_maybe(Ptr::to(&mut 0)),
                ));
                colno_val = Local::<Value>::from_local_integer(Integer::make(
                    isolate,
                    message.get_start_column_with_context(context).from_maybe(Ptr::to(&mut 0)).wrapping_add(1),
                ));
            }
            let mut args: [Local<Value>; 5] = [message_val, source_val, lineno_val, colno_val, exception_obj];
            let mut result = Local::<Value>::new();
            if fun.call(context, Local::from_local_object(context.global()), 5, args.p().cast()).to_local(result.p()) {
                if result.is_true() {
                    return;
                }
            }
        }
        if isolate.is_execution_terminating() {
            return;
        }
        // Converts a V8 value to a C string.
        let to_c_string = |value: Ptr<Utf8Value>| {
            if !(*value).deref().is_null() { (*value).deref() } else { c"<string conversion failed>".p() }
        };
        // Stringify the exception explicitly. Constructing the Utf8Value below would
        // do this implicitly, but exception_obj may carry a user toString that
        // terminates execution (or throws); doing it here lets us bail before
        // re-entering V8 for the message conversions further down.
        let mut exception_str = Local::<String>::new();
        if !exception_obj.to_string(context).to_local(exception_str.p()) {
            return;
        }
        rt::object!(exception = Utf8Value::construct(isolate, Local::from_local(exception_str)));
        let exception_string: Ptr<i8> = to_c_string(exception);
        if message.base.is_empty() {
            // V8 didn't provide any extra information about this error; just
            // print the exception.
            rt::printf(c"%s\n".p(), rt::va!(exception_string));
        } else if message.get_script_origin().options().is_wasm() {
            // Print wasm-function[(function index)]:(offset): (message).
            let function_index = message.get_wasm_function_index();
            let offset = Ptr::to(&mut message.get_start_column_with_context(context)).from_just_move();
            rt::printf(c"wasm-function[%d]:0x%x: %s\n".p(), rt::va!(function_index, offset, exception_string));
        } else {
            // Print (filename):(line number): (message).
            rt::object!(filename = Utf8Value::construct(isolate, message.get_script_origin().resource_name()));
            let filename_string: Ptr<i8> = to_c_string(filename);
            let linenum = message.get_line_number(context).from_maybe(Ptr::to(&mut -1));
            rt::printf(c"%s:%i: %s\n".p(), rt::va!(filename_string, linenum, exception_string));
            let mut sourceline = Local::<String>::new();
            if message.get_source_line(context).to_local(sourceline.p()) {
                // Print line of source code.
                rt::object!(sourcelinevalue = Utf8Value::construct(isolate, Local::from_local(sourceline)));
                let sourceline_string: Ptr<i8> = to_c_string(sourcelinevalue);
                rt::printf(c"%s\n".p(), rt::va!(sourceline_string));
                // Print wavy underline (GetUnderline is deprecated).
                let start = Ptr::to(&mut message.get_start_column_with_context(context)).from_just_move();
                for _ in 0..start {
                    rt::printf(c" ".p(), rt::va!());
                }
                let end = Ptr::to(&mut message.get_end_column_with_context(context)).from_just_move();
                for _ in start..end {
                    rt::printf(c"^".p(), rt::va!());
                }
                rt::printf(c"\n".p(), rt::va!());
            }
        }
        let mut stack_trace_string = Local::<Value>::new();
        if TryCatch::stack_trace_with_exception(context, exception_obj).to_local(stack_trace_string.p())
            && stack_trace_string.is_string()
        {
            rt::object!(stack_trace = Utf8Value::construct(isolate, Local::from_local(stack_trace_string.as_string())));
            rt::printf(c"%s\n".p(), rt::va!(to_c_string(stack_trace)));
        }
        rt::printf(c"\n".p(), rt::va!());
    }

    pub unsafe fn report_exception(isolate: Ptr<Isolate>, try_catch: Ptr<TryCatch>) {
        if isolate.is_execution_terminating() {
            rt::printf(c"Got Execution Termination Exception\n".p(), rt::va!());
        } else {
            Self::report_exception_message(isolate, try_catch.message(), try_catch.exception());
        }
    }
}

impl Counter {
    pub unsafe fn bind(&self, name: Ptr<i8>, is_histogram: bool) {
        OS::str_n_cpy(self.name.p().cast(), Self::MAX_NAME_SIZE as usize, name, Self::MAX_NAME_SIZE as usize);
        // Explicitly null-terminate, in case {name} is longer than {MAX_NAME_SIZE}.
        self.m().name[(Self::MAX_NAME_SIZE - 1) as usize] = 0;
        self.m().is_histogram = is_histogram;
    }

    pub unsafe fn add_sample(&self, sample: i32) {
        self.count.fetch_add(1, MEMORY_ORDER_RELAXED);
        self.sample_total.fetch_add(sample, MEMORY_ORDER_RELAXED);
    }
}

impl CounterCollection {
    pub unsafe fn construct(&self) {
        rt::construct_array(self.counters.p().cast::<Counter>(), rt::len(self.counters.p()), |e_1| {
            *e_1.m() = Counter::new()
        });
        self.m().magic_number = 0xDEADFACE;
        self.m().max_counters = Self::MAX_COUNTERS;
        self.m().max_name_size = Counter::MAX_NAME_SIZE as u32;
        self.m().counters_in_use = 0;
    }

    pub unsafe fn get_next_counter(&self) -> Ptr<Counter> {
        if self.counters_in_use == Self::MAX_COUNTERS {
            return Ptr::null();
        }
        let v = self.counters_in_use;
        self.m().counters_in_use = v.wrapping_add(1);
        self.counters.p().cast::<Counter>().offset(v as isize)
    }
}

impl Shell {
    pub unsafe fn map_counters(isolate: Ptr<Isolate>, name: Ptr<i8>) {
        *COUNTERS_FILE.p().m() =
            MemoryMappedFile::create(name, size_of::<CounterCollection>(), LOCAL_COUNTERS.p().cast());
        let memory: Ptr<rt::c_void> = if (*COUNTERS_FILE.p()).is_null() {
            Ptr::null()
        } else {
            (*COUNTERS_FILE.p()).cast::<PosixMemoryMappedFile>().memory()
        };
        if memory.is_null() {
            rt::printf(c"Could not map counters file %s\n".p(), rt::va!(name));
            OS::exit_process(1);
        }
        *SHELL_COUNTERS.p().m() = memory.cast();
    }

    pub unsafe fn get_counter(name: Ptr<i8>, is_histogram: bool) -> Ptr<Counter> {
        let mut counter: Ptr<Counter> = Ptr::null();
        {
            let _mutex_guard = rt::scoped(MutexGuard::new(COUNTER_MUTEX.p()));
            let map_entry = (*COUNTER_MAP.p())
                .find_mut(Ptr::to(&mut rt::scoped(string::with_value(name, rt::zeroed!(allocator<i8>))).0));
            if !eq(map_entry, (*COUNTER_MAP.p()).end_mut()) {
                counter = map_entry.second;
            }
        }
        if counter.is_null() {
            let _mutex_guard = rt::scoped(MutexGuard::new(COUNTER_MUTEX.p()));
            counter = *(*COUNTER_MAP.p())
                .index(Ptr::to(&mut rt::scoped(string::with_value(name, rt::zeroed!(allocator<i8>))).0));
            if counter.is_null() {
                counter = (*SHELL_COUNTERS.p()).get_next_counter();
                if counter.is_null() {
                    // Too many counters.
                    return Ptr::null();
                }
                *(*COUNTER_MAP.p())
                    .index(Ptr::to(&mut rt::scoped(string::with_value(name, rt::zeroed!(allocator<i8>))).0))
                    .m() = counter;
                counter.bind(name, is_histogram);
            }
        }
        rt::dcheck!(is_histogram == counter.is_histogram());
        counter
    }

    pub unsafe fn lookup_counter(name: Ptr<i8>) -> Ptr<i32> {
        let counter = Self::get_counter(name, false);
        if !counter.is_null() { counter.ptr() } else { Ptr::null() }
    }

    pub unsafe fn lookup_counter_plain(p0: *const i8) -> *mut i32 { Self::lookup_counter(Ptr::new(p0)).raw() }

    pub unsafe fn create_histogram(name: Ptr<i8>, min: i32, max: i32, buckets: usize) -> Ptr<rt::c_void> {
        Self::get_counter(name, true).cast()
    }

    pub unsafe fn create_histogram_plain(p0: *const i8, p1: i32, p2: i32, p3: usize) -> *mut rt::c_void {
        Self::create_histogram(Ptr::new(p0), p1, p2, p3).raw()
    }

    pub unsafe fn add_histogram_sample(histogram: Ptr<rt::c_void>, sample: i32) {
        let counter = histogram.cast::<Counter>();
        counter.add_sample(sample);
    }

    pub unsafe fn add_histogram_sample_plain(p0: *mut rt::c_void, p1: i32) {
        Self::add_histogram_sample(Ptr::new(p0), p1)
    }

    /// Turn a value into a human-readable string.
    pub unsafe fn stringify(isolate: Ptr<Isolate>, value: Local<Value>) -> Local<String> {
        let context = Local::<Context>::make_persistent_base(isolate, EVALUATION_CONTEXT.p().cast());
        if STRINGIFY_FUNCTION.p().is_empty() {
            let source = Ptr::to(&mut String::new_from_utf8(isolate, *STRINGIFY_SOURCE.p(), NewStringType::Normal, -1))
                .to_local_checked();
            let name = String::new_from_utf8_literal_with_type::<13, 13>(
                isolate,
                Ptr::new(rt::literal(b"d8-stringify\0")),
                NewStringType::Normal,
            );
            rt::local!(
                origin = ScriptOrigin::construct(
                    Local::from_local(name),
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
            let script = Ptr::to(&mut Script::compile(context, source, origin)).to_local_checked();
            STRINGIFY_FUNCTION.p().reset_with_isolate(
                isolate,
                Ptr::to(&mut Ptr::to(&mut script.run(context)).to_local_checked().as_function()),
            );
        }
        let fun = Local::<Function>::make_persistent_base(isolate, STRINGIFY_FUNCTION.p().cast());
        let mut argv: [Local<Value>; 1] = [value];
        rt::object!(try_catch = TryCatch::construct(isolate));
        let result = fun.call(context, Local::from_local_primitive(undefined(isolate)), 1, argv.p().cast());
        if result.is_empty() {
            return String::empty(isolate);
        }
        result.to_local_checked().as_string()
    }

    pub unsafe fn node_type_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        Ptr::to(&mut info.get_return_value()).set_local(Number::make_i32(isolate, 1));
    }

    pub unsafe fn node_type_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::node_type_callback(Ptr::new(p0))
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
    isolate: Ptr<Isolate>,
    instance_type: JSApiInstanceType,
) -> Local<FunctionTemplate> {
    FunctionTemplate::make(
        isolate,
        None,
        Local::<Data>::from_local_value(Local::new()),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        instance_type as u16,
        0,
        0,
    )
}

impl Shell {
    pub unsafe fn create_event_target_template(isolate: Ptr<Isolate>) -> Local<FunctionTemplate> {
        let event_target = new_dom_function_template(isolate, JSApiInstanceType::EventTarget);
        event_target
    }

    pub unsafe fn create_node_templates(
        isolate: Ptr<Isolate>,
        event_target: Local<FunctionTemplate>,
    ) -> Local<FunctionTemplate> {
        let node = new_dom_function_template(isolate, JSApiInstanceType::Node);
        node.inherit(event_target);
        let data = PerIsolateData::get(isolate);
        data.set_dom_node_ctor(node);
        let proto_template = node.prototype_template();
        let signature = Signature::make(isolate, node);
        let node_type = FunctionTemplate::make(
            isolate,
            Some(Self::node_type_callback_plain),
            Local::<Data>::from_local_value(Local::new()),
            signature,
            0,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            JSApiInstanceType::GenericApiObject as u16,
            JSApiInstanceType::Element as u16,
            JSApiInstanceType::HTMLDivElement as u16,
        );
        node_type.set_accept_any_receiver(false);
        proto_template.set_accessor_property(
            Local::from_local(String::new_from_utf8_literal_with_type::<9, 9>(
                isolate,
                Ptr::new(rt::literal(b"nodeType\0")),
                NewStringType::Normal,
            )),
            node_type,
            Local::new(),
            NONE,
        );
        let element = new_dom_function_template(isolate, JSApiInstanceType::Element);
        element.inherit(node);
        let html_element = new_dom_function_template(isolate, JSApiInstanceType::HTMLElement);
        html_element.inherit(element);
        let div_element = new_dom_function_template(isolate, JSApiInstanceType::HTMLDivElement);
        div_element.inherit(html_element);
        div_element
    }

    /// Note: the result is cached per isolate (see get_or_create_global_template), so
    /// it must not depend on the context or on state that changes after startup.
    pub unsafe fn create_global_template(isolate: Ptr<Isolate>) -> Local<ObjectTemplate> {
        let global_template = ObjectTemplate::make(isolate, Local::new());
        global_template.set(
            Local::from_local_symbol(Symbol::get_to_string_tag(isolate)),
            Local::from_local(String::new_from_utf8_literal_with_type::<7, 7>(
                isolate,
                Ptr::new(rt::literal(b"global\0")),
                NewStringType::Normal,
            )),
            NONE,
        );
        global_template.set_isolate(isolate, c"onerror".p(), Local::from_local_primitive(null(isolate)), NONE);
        let version_func_template = FunctionTemplate::make(
            isolate,
            Some(Self::version_plain),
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
        version_func_template.set_accept_any_receiver(false);
        global_template.set_isolate(
            isolate,
            c"version".p(),
            Local::<Data>::from_local_function_template(version_func_template),
            NONE,
        );
        global_template.set_isolate(
            isolate,
            c"print".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::print_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        global_template.set_isolate(
            isolate,
            c"printErr".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::print_err_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        global_template.set_isolate(
            isolate,
            c"write".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::write_stdout_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if !V8_FLAGS.fuzzing.to_value() {
            global_template.set_isolate(
                isolate,
                c"writeFile".p(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::write_file_plain),
                    Local::new(),
                    Local::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    Ptr::null(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
        }
        global_template.set_isolate(
            isolate,
            c"read".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::read_file_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        global_template.set_isolate(
            isolate,
            c"readbuffer".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::read_buffer_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        global_template.set_isolate(
            isolate,
            c"readline".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::read_line_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        global_template.set_isolate(
            isolate,
            c"load".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::execute_file_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        global_template.set_isolate(
            isolate,
            c"setTimeout".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_timeout_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        // Some Emscripten-generated code tries to call 'quit', which in turn would
        // call C's exit(). This would lead to memory leaks, because there is no way
        // we can terminate cleanly then, so we need a way to hide 'quit'.
        if !SHELL_OPTIONS.omit_quit.to_bool() {
            global_template.set_isolate(
                isolate,
                c"quit".p(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::quit_plain),
                    Local::new(),
                    Local::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    Ptr::null(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
        }
        global_template.set_isolate(
            isolate,
            c"Realm".p(),
            Local::from_local_object_template(Self::create_realm_template(isolate)),
            NONE,
        );
        global_template.set_isolate(
            isolate,
            c"performance".p(),
            Local::from_local_object_template(Self::create_performance_template(isolate)),
            NONE,
        );
        global_template.set_isolate(
            isolate,
            c"Worker".p(),
            Local::<Data>::from_local_function_template(Self::create_worker_template(isolate)),
            NONE,
        );
        // Prevent fuzzers from creating side effects.
        if !V8_FLAGS.fuzzing.to_value() {
            global_template.set_isolate(
                isolate,
                c"os".p(),
                Local::from_local_object_template(Self::create_os_template(isolate)),
                NONE,
            );
        }
        global_template.set_isolate(
            isolate,
            c"d8".p(),
            Local::from_local_object_template(Self::create_d8_template(isolate)),
            NONE,
        );
        if V8_FLAGS.expose_async_hooks.to_value() {
            global_template.set_isolate(
                isolate,
                c"async_hooks".p(),
                Local::from_local_object_template(Self::create_async_hook_template(isolate)),
                NONE,
            );
        }
        global_template
    }

    pub unsafe fn get_or_create_global_template(isolate: Ptr<Isolate>) -> Local<ObjectTemplate> {
        // Creating the global template is fairly expensive compared to the rest of
        // the context setup, e.g. in REPRL mode, which creates a new context for
        // every script. None of the templates depend on the context, so all contexts
        // of an isolate (including realms) share one global template. In particular,
        // all d8.dom objects of an isolate are instances of the same templates (see
        // set_dom_node_ctor), no matter in which context they were created.
        let data = PerIsolateData::get(isolate);
        if data.global_template.is_empty() {
            data.global_template.reset_with_isolate(isolate, Ptr::to(&mut Self::create_global_template(isolate)));
        }
        data.global_template.get(isolate)
    }

    /// os.chdir(dir) changes directory to the given directory.  Throws an
    /// exception/ on error.
    pub unsafe fn change_directory_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        if info.length() != 1 {
            throw_error::<27, 27>(isolate, Ptr::new(rt::literal(b"chdir() takes one argument\0")));
            return;
        }
        rt::object!(directory = SafeUtf8Value::construct(isolate, info.index(0)));
        if !directory.to_bool() {
            return;
        }
        if !Self::change_working_directory(
            Ptr::to(&mut rt::scoped(string::with_value((*directory).deref(), rt::zeroed!(allocator<i8>))).0),
            /* print_error= */ false,
        ) {
            throw_error::<39, 39>(isolate, Ptr::new(rt::literal(b"os.chdir(): Failed to change directory\0")));
        }
    }

    pub unsafe fn change_directory_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::change_directory_callback(Ptr::new(p0))
    }

    pub unsafe fn create_os_template(isolate: Ptr<Isolate>) -> Local<ObjectTemplate> {
        let os_template = ObjectTemplate::make(isolate, Local::new());
        Self::add_os_methods(isolate, os_template);
        os_template.set_isolate(
            isolate,
            c"chdir".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::change_directory_callback_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        os_template.set_isolate(
            isolate,
            c"name".p(),
            Local::from_local(String::new_from_utf8_literal_with_type::<6, 6>(
                isolate,
                Ptr::new(rt::literal(b"linux\0")),
                NewStringType::Normal,
            )),
            READ_ONLY,
        );
        os_template.set_isolate(
            isolate,
            c"d8Path".p(),
            Local::from_local(
                Ptr::to(&mut String::new_from_utf8(
                    isolate,
                    SHELL_OPTIONS.d8_path.to_value(),
                    NewStringType::Normal,
                    -1,
                ))
                .to_local_checked(),
            ),
            READ_ONLY,
        );
        os_template
    }

    pub unsafe fn create_worker_template(isolate: Ptr<Isolate>) -> Local<FunctionTemplate> {
        let worker_fun_template = FunctionTemplate::make(
            isolate,
            Some(Self::worker_new_plain),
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
        let worker_signature = Signature::make(isolate, worker_fun_template);
        worker_fun_template.set_class_name(String::new_from_utf8_literal_with_type::<7, 7>(
            isolate,
            Ptr::new(rt::literal(b"Worker\0")),
            NewStringType::Normal,
        ));
        worker_fun_template.read_only_prototype();
        worker_fun_template.prototype_template().set_isolate(
            isolate,
            c"terminate".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::worker_terminate_plain),
                Local::<Data>::from_local_value(Local::new()),
                worker_signature,
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        worker_fun_template.prototype_template().set_isolate(
            isolate,
            c"terminateAndWait".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::worker_terminate_and_wait_plain),
                Local::<Data>::from_local_value(Local::new()),
                worker_signature,
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        worker_fun_template.prototype_template().set_isolate(
            isolate,
            c"postMessage".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::worker_post_message_plain),
                Local::<Data>::from_local_value(Local::new()),
                worker_signature,
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        worker_fun_template.prototype_template().set_isolate(
            isolate,
            c"getMessage".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::worker_get_message_plain),
                Local::<Data>::from_local_value(Local::new()),
                worker_signature,
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        worker_fun_template.prototype_template().set_accessor_property(
            Local::from_local(
                Ptr::to(&mut String::new_from_utf8(isolate, c"onmessage".p(), NewStringType::Internalized, -1))
                    .to_local_checked(),
            ),
            FunctionTemplate::make(
                isolate,
                Some(Self::worker_on_message_getter_plain),
                Local::<Data>::from_local_value(Local::new()),
                worker_signature,
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            ),
            FunctionTemplate::make(
                isolate,
                Some(Self::worker_on_message_setter_plain),
                Local::<Data>::from_local_value(Local::new()),
                worker_signature,
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            ),
            NONE,
        );
        worker_fun_template.instance_template().set_internal_field_count(1);
        worker_fun_template
    }

    pub unsafe fn create_async_hook_template(isolate: Ptr<Isolate>) -> Local<ObjectTemplate> {
        let async_hooks_templ = ObjectTemplate::make(isolate, Local::new());
        async_hooks_templ.set_isolate(
            isolate,
            c"createHook".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::async_hooks_create_hook_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        async_hooks_templ.set_isolate(
            isolate,
            c"executionAsyncId".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::async_hooks_execution_async_id_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        async_hooks_templ.set_isolate(
            isolate,
            c"triggerAsyncId".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::async_hooks_trigger_async_id_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        async_hooks_templ
    }

    pub unsafe fn create_performance_template(isolate: Ptr<Isolate>) -> Local<ObjectTemplate> {
        let performance_template = ObjectTemplate::make(isolate, Local::new());
        if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            // Stubs for differential fuzzing.
            performance_template.set_isolate(
                isolate,
                c"now".p(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::performance_stub_plain),
                    Local::new(),
                    Local::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    Ptr::null(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
            performance_template.set_isolate(
                isolate,
                c"mark".p(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::performance_stub_plain),
                    Local::new(),
                    Local::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    Ptr::null(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
            performance_template.set_isolate(
                isolate,
                c"measure".p(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::performance_stub_plain),
                    Local::new(),
                    Local::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    Ptr::null(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
            performance_template.set_isolate(
                isolate,
                c"measureMemory".p(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::performance_stub_plain),
                    Local::new(),
                    Local::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    Ptr::null(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
        } else {
            performance_template.set_isolate(
                isolate,
                c"now".p(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::performance_now_plain),
                    Local::new(),
                    Local::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    Ptr::null(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
            performance_template.set_isolate(
                isolate,
                c"mark".p(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::performance_mark_plain),
                    Local::new(),
                    Local::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    Ptr::null(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
            performance_template.set_isolate(
                isolate,
                c"measure".p(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::performance_measure_plain),
                    Local::new(),
                    Local::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    Ptr::null(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
            performance_template.set_isolate(
                isolate,
                c"measureMemory".p(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::performance_measure_memory_plain),
                    Local::new(),
                    Local::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    Ptr::null(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
        }
        performance_template
    }

    pub unsafe fn create_realm_template(isolate: Ptr<Isolate>) -> Local<ObjectTemplate> {
        let realm_template = ObjectTemplate::make(isolate, Local::new());
        realm_template.set_isolate(
            isolate,
            c"current".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::realm_current_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        realm_template.set_isolate(
            isolate,
            c"owner".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::realm_owner_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        realm_template.set_isolate(
            isolate,
            c"global".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::realm_global_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        realm_template.set_isolate(
            isolate,
            c"create".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::realm_create_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        realm_template.set_isolate(
            isolate,
            c"createAllowCrossRealmAccess".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::realm_create_allow_cross_realm_access_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        realm_template.set_isolate(
            isolate,
            c"navigate".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::realm_navigate_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        realm_template.set_isolate(
            isolate,
            c"navigateSameOrigin".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::realm_navigate_same_origin_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        realm_template.set_isolate(
            isolate,
            c"detachGlobal".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::realm_detach_global_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        realm_template.set_isolate(
            isolate,
            c"dispose".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::realm_dispose_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        realm_template.set_isolate(
            isolate,
            c"switch".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::realm_switch_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        realm_template.set_isolate(
            isolate,
            c"eval".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::realm_eval_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        realm_template.set_native_data_property(
            Local::from_local(String::new_from_utf8_literal_with_type::<7, 7>(
                isolate,
                Ptr::new(rt::literal(b"shared\0")),
                NewStringType::Normal,
            )),
            Some(Self::realm_shared_get_plain),
            Some(Self::realm_shared_set_plain),
            Local::new(),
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
pub unsafe fn return_lazy_template_function(info: Ptr<PropertyCallbackInfo<Value>>, templ: Local<FunctionTemplate>) {
    let isolate = info.get_isolate();
    // The holder is an instance of an ObjectTemplate, so it always has a
    // creation context.
    let context = info.holder().get_creation_context_checked_with_isolate(isolate);
    let mut function = Local::<Function>::new();
    if templ.get_function(context).to_local(function.p()) {
        Ptr::to(&mut info.get_return_value()).set_local(function);
    }
}

impl Shell {
    pub unsafe fn get_or_create_test_fast_c_api_template(isolate: Ptr<Isolate>) -> Local<FunctionTemplate> {
        // create_test_fast_c_api_template registers the template as the test API object
        // constructor, which is_fast_c_api_object() checks against. Creating it only
        // once per isolate makes that check consistent for all contexts.
        let mut templ = PerIsolateData::get(isolate).get_test_api_object_ctor();
        if templ.base.is_empty() {
            templ = Self::create_test_fast_c_api_template(isolate);
        }
        templ
    }

    pub unsafe fn get_or_create_leaf_interface_type_template(isolate: Ptr<Isolate>) -> Local<FunctionTemplate> {
        let data = PerIsolateData::get(isolate);
        if data.leaf_interface_type_template.is_empty() {
            data.leaf_interface_type_template
                .reset_with_isolate(isolate, Ptr::to(&mut Self::create_leaf_interface_type_template(isolate)));
        }
        data.leaf_interface_type_template.get(isolate)
    }

    pub unsafe fn create_d8_template(isolate: Ptr<Isolate>) -> Local<ObjectTemplate> {
        let d8_template = ObjectTemplate::make(isolate, Local::new());
        let file_template = ObjectTemplate::make(isolate, Local::new());
        file_template.set_isolate(
            isolate,
            c"read".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::read_file_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        file_template.set_isolate(
            isolate,
            c"execute".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::execute_file_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        file_template.set_isolate(
            isolate,
            c"exists".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::file_exists_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if V8_FLAGS.wasm_memory_control.to_value() {
            file_template.set_isolate(
                isolate,
                c"create_wasm_memory_map_descriptor".p(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::create_wasm_memory_map_descriptor_plain),
                    Local::new(),
                    Local::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    Ptr::null(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
        }
        d8_template.set_isolate(isolate, c"file".p(), Local::from_local_object_template(file_template), NONE);
        let log_template = ObjectTemplate::make(isolate, Local::new());
        log_template.set_isolate(
            isolate,
            c"getAndStop".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::log_get_and_stop_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        d8_template.set_isolate(isolate, c"log".p(), Local::from_local_object_template(log_template), NONE);
        let dom_template = ObjectTemplate::make(isolate, Local::new());
        let event_target = Self::create_event_target_template(isolate);
        dom_template.set_isolate(
            isolate,
            c"EventTarget".p(),
            Local::<Data>::from_local_function_template(event_target),
            NONE,
        );
        dom_template.set_isolate(
            isolate,
            c"Div".p(),
            Local::<Data>::from_local_function_template(Self::create_node_templates(isolate, event_target)),
            NONE,
        );
        d8_template.set_isolate(isolate, c"dom".p(), Local::from_local_object_template(dom_template), NONE);
        let test_template = ObjectTemplate::make(isolate, Local::new());
        // For different runs of correctness fuzzing the bytecode of a function
        // might get flushed, resulting in spurious errors.
        if !V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            test_template.set_isolate(
                isolate,
                c"verifySourcePositions".p(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::test_verify_source_positions_plain),
                    Local::new(),
                    Local::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    Ptr::null(),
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
        if SHELL_OPTIONS.expose_fast_api.to_bool()
            && V8_FLAGS.turbo_fast_api_calls.to_value()
            && !V8_FLAGS.correctness_fuzzer_suppressions.to_value()
        {
            // Instantiating these templates is fairly expensive compared to the rest
            // of the context setup, and most scripts do not use them, so they are
            // only instantiated on first access.
            test_template.set_lazy_data_property(
                Local::from_local(String::new_from_utf8_literal_with_type::<9, 9>(
                    isolate,
                    Ptr::new(rt::literal(b"FastCAPI\0")),
                    NewStringType::Normal,
                )),
                Some(|property: usize, info: *const PropertyCallbackInfo<Value>| {
                    rt::same_bytes::<_, Local<v8_primitive::Name>>(property);
                    let info = Ptr::new(info);
                    return_lazy_template_function(
                        info,
                        Self::get_or_create_test_fast_c_api_template(info.get_isolate()),
                    );
                }),
                Local::new(),
                NONE,
                SideEffectType::HasSideEffect,
                SideEffectType::HasSideEffect,
            );
            test_template.set_lazy_data_property(
                Local::from_local(String::new_from_utf8_literal_with_type::<18, 18>(
                    isolate,
                    Ptr::new(rt::literal(b"LeafInterfaceType\0")),
                    NewStringType::Normal,
                )),
                Some(|property: usize, info: *const PropertyCallbackInfo<Value>| {
                    rt::same_bytes::<_, Local<v8_primitive::Name>>(property);
                    let info = Ptr::new(info);
                    return_lazy_template_function(
                        info,
                        Self::get_or_create_leaf_interface_type_template(info.get_isolate()),
                    );
                }),
                Local::new(),
                NONE,
                SideEffectType::HasSideEffect,
                SideEffectType::HasSideEffect,
            );
        }
        // Allows testing code paths that are triggered when Origin Trials are
        // added in the browser.
        test_template.set_isolate(
            isolate,
            c"installConditionalFeatures".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::install_conditional_features_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        test_template.set_isolate(
            isolate,
            c"createInterceptorObject".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::create_interceptor_object_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        test_template.set_isolate(
            isolate,
            c"createAccessCheckedObject".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::create_access_checked_object_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        test_template.set_isolate(
            isolate,
            c"createAccessCheckedInterceptorObject".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::create_access_checked_interceptor_object_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        test_template.set_isolate(
            isolate,
            c"setAccessPolicy".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_access_policy_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        d8_template.set_isolate(isolate, c"test".p(), Local::from_local_object_template(test_template), NONE);
        let promise_template = ObjectTemplate::make(isolate, Local::new());
        promise_template.set_isolate(
            isolate,
            c"setHooks".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_promise_hooks_plain),
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
                4,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        d8_template.set_isolate(isolate, c"promise".p(), Local::from_local_object_template(promise_template), NONE);
        let debugger_template = ObjectTemplate::make(isolate, Local::new());
        debugger_template.set_isolate(
            isolate,
            c"enable".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::enable_debugger_plain),
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        debugger_template.set_isolate(
            isolate,
            c"disable".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::disable_debugger_plain),
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        d8_template.set_isolate(isolate, c"debugger".p(), Local::from_local_object_template(debugger_template), NONE);
        let serializer_template = ObjectTemplate::make(isolate, Local::new());
        serializer_template.set_isolate(
            isolate,
            c"serialize".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::serializer_serialize_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        serializer_template.set_isolate(
            isolate,
            c"deserialize".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::serializer_deserialize_plain),
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
                1,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        d8_template.set_isolate(
            isolate,
            c"serializer".p(),
            Local::from_local_object_template(serializer_template),
            NONE,
        );
        let wasm_template = ObjectTemplate::make(isolate, Local::new());
        wasm_template.set_isolate(
            isolate,
            c"serializeModule".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::wasm_serialize_module_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        wasm_template.set_isolate(
            isolate,
            c"deserializeModule".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::wasm_deserialize_module_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        d8_template.set_isolate(isolate, c"wasm".p(), Local::from_local_object_template(wasm_template), NONE);
        let profiler_template = ObjectTemplate::make(isolate, Local::new());
        profiler_template.set_isolate(
            isolate,
            c"setOnProfileEndListener".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::profiler_set_on_profile_end_listener_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        profiler_template.set_isolate(
            isolate,
            c"triggerSample".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::profiler_trigger_sample_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        d8_template.set_isolate(isolate, c"profiler".p(), Local::from_local_object_template(profiler_template), NONE);
        let constants_template = ObjectTemplate::make(isolate, Local::new());
        if !V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            // Don't expose these constants in differential-fuzzing builds as they
            // differ with lower-limits mode.
            constants_template.set(
                Local::from_local(String::new_from_utf8_literal_with_type::<22, 22>(
                    isolate,
                    Ptr::new(rt::literal(b"maxFixedArrayCapacity\0")),
                    NewStringType::Internalized,
                )),
                Local::from_local_number(Number::make_u32(isolate, MAX_FIXED_ARRAY_CAPACITY)),
                NONE,
            );
            constants_template.set(
                Local::from_local(String::new_from_utf8_literal_with_type::<19, 19>(
                    isolate,
                    Ptr::new(rt::literal(b"maxFastArrayLength\0")),
                    NewStringType::Internalized,
                )),
                Local::from_local_number(Number::make_u32(isolate, JSArray::MAX_FAST_ARRAY_LENGTH)),
                NONE,
            );
        }
        d8_template.set_isolate(isolate, c"constants".p(), Local::from_local_object_template(constants_template), NONE);
        d8_template.set_isolate(
            isolate,
            c"getContinuationPreservedEmbedderDataViaAPIForTesting".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::get_continuation_preserved_embedder_data_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        d8_template.set_isolate(
            isolate,
            c"terminateNow".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::terminate_now_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        d8_template.set_isolate(
            isolate,
            c"terminate".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::schedule_termination_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        d8_template.set_isolate(
            isolate,
            c"getExtrasBindingObject".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::get_extras_binding_object_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if !SHELL_OPTIONS.omit_quit.to_bool() {
            d8_template.set_isolate(
                isolate,
                c"quit".p(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::quit_plain),
                    Local::new(),
                    Local::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    Ptr::null(),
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

pub unsafe fn print_message_callback(message: Local<Message>, error: Local<Value>) {
    let isolate = Isolate::get_current();
    match message.error_level() as MessageErrorLevel {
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
    let to_c_string = |value: Ptr<Utf8Value>| {
        if !(*value).deref().is_null() { (*value).deref() } else { c"<string conversion failed>".p() }
    };
    rt::object!(msg = Utf8Value::construct(isolate, Local::from_local(message.get())));
    let msg_string: Ptr<i8> = to_c_string(msg);
    // Print (filename):(line number): (message).
    rt::object!(filename = Utf8Value::construct(isolate, message.get_script_origin().resource_name()));
    let filename_string: Ptr<i8> = to_c_string(filename);
    let maybeline = message.get_line_number(isolate.get_current_context());
    let linenum: i32 = if maybeline.is_just() { maybeline.from_just() } else { -1 };
    rt::printf(c"%s:%i: %s\n".p(), rt::va!(filename_string, linenum, msg_string));
}

pub unsafe fn print_message_callback_plain(p0: usize, p1: usize) {
    print_message_callback(rt::same_bytes(p0), rt::same_bytes(p1))
}

impl Shell {
    pub unsafe fn promise_reject_callback(data: PromiseRejectMessage) {
        if SHELL_OPTIONS.ignore_unhandled_promises.to_bool() {
            return;
        }
        let promise = data.get_promise();
        let isolate = Isolate::get_current();
        let isolate_data = PerIsolateData::get(isolate);
        if matches!(data.get_event(), PromiseRejectEvent::PromiseHandlerAddedAfterReject) {
            isolate_data.remove_unhandled_promise(promise);
            return;
        }
        let i_isolate = isolate.cast::<isolate::Isolate>();
        let capture_exceptions = i_isolate.get_capture_stack_trace_for_uncaught_exceptions();
        isolate.set_capture_stack_trace_for_uncaught_exceptions(true, 10, StackTrace::OVERVIEW);
        let mut exception = data.get_value();
        let mut message = Local::<Message>::new();
        // Assume that all objects are stack-traces.
        if exception.is_object() {
            message = Exception::create_message(isolate, exception);
        }
        if !exception.is_native_error() && (message.base.is_empty() || message.get_stack_trace().base.is_empty()) {
            // If there is no real Error object, manually create a stack trace.
            exception = Exception::error(
                String::new_from_utf8_literal_with_type::<19, 19>(
                    isolate,
                    Ptr::new(rt::literal(b"Unhandled Promise.\0")),
                    NewStringType::Normal,
                ),
                Local::new(),
            );
            message = Exception::create_message(isolate, exception);
        }
        isolate.set_capture_stack_trace_for_uncaught_exceptions(capture_exceptions, 10, StackTrace::OVERVIEW);
        isolate_data.add_unhandled_promise(promise, message, exception);
    }

    pub unsafe fn initialize_main_thread_counters(isolate: Ptr<Isolate>) {
        {
            let _mutex_guard = rt::scoped(MutexGuard::new(COUNTER_MUTEX.p()));
            (*COUNTER_MAP.p()).clear();
        }
        if *V8_FLAGS.map_counters.to_value().add(0) != 0 {
            Self::map_counters(isolate, V8_FLAGS.map_counters.to_value());
        }
        Self::initialize_default_counters(isolate);
    }

    pub unsafe fn initialize_default_counters(v8_isolate: Ptr<Isolate>) {
        if !SHELL_OPTIONS.dump_counters.to_bool() && !SHELL_OPTIONS.dump_counters_nvp.to_bool() {
            return;
        }
        let i_isolate = v8_isolate.cast::<isolate::Isolate>();
        let counters = i_isolate.counters();
        // Force-initialize common counters that are used in our benchmarks
        // and thus should always be printed if --dump-counters is used.
        counters.deopts().get();
        counters.maps_created().get();
    }

    pub unsafe fn initialize(isolate: Ptr<Isolate>, console: Ptr<D8Console>, is_on_main_thread: bool) {
        if !SHELL_OPTIONS.can_block.to_bool() {
            isolate.set_allow_atomics_wait(false);
        }
        isolate.set_promise_reject_callback(Some(Self::promise_reject_callback));
        isolate.set_wasm_async_resolve_promise_callback(Some(d8_wasm_async_resolve_promise_callback_plain));
        if is_on_main_thread {
            Self::initialize_main_thread_counters(isolate);
        }
        // Disable default message reporting.
        isolate.add_message_listener_with_error_level(
            Some(print_message_callback_plain),
            Isolate::MESSAGE_ERROR as i32
                | Isolate::MESSAGE_WARNING as i32
                | Isolate::MESSAGE_INFO as i32
                | Isolate::MESSAGE_DEBUG as i32
                | Isolate::MESSAGE_LOG as i32,
            Local::new(),
        );
        isolate.set_host_import_module_dynamically_callback(Some(Self::host_import_module_dynamically_plain));
        isolate.set_host_import_module_with_phase_dynamically_callback(Some(
            Self::host_import_module_with_phase_dynamically_plain,
        ));
        isolate.set_host_initialize_import_meta_object_callback(Some(Self::host_initialize_import_meta_object_plain));
        isolate.set_host_create_shadow_realm_context_callback(Some(Self::host_create_shadow_realm_context_plain));
        set_console_delegate(isolate, console.cast());
    }

    pub unsafe fn wasm_load_source_map_callback(isolate: Ptr<Isolate>, path: Ptr<i8>) -> Local<String> {
        let result = Self::read_file_isolate(isolate, path, false);
        if result.is_empty() {
            rt::fprintf(*stderr.p(), c"Error loading Wasm source map file '%s'\n".p(), rt::va!(path));
            return Local::new();
        }
        result.to_local_checked()
    }

    pub unsafe fn wasm_load_source_map_callback_plain(p0: *mut Isolate, p1: *const i8) -> Local<String> {
        Self::wasm_load_source_map_callback(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn create_evaluation_context(isolate: Ptr<Isolate>) -> MaybeLocal<Context> {
        // This needs to be a critical section since this is not thread-safe
        rt::object!(
            lock_guard = ParkedMutexGuard::construct(
                isolate.cast::<isolate::Isolate>().main_thread_local_isolate(),
                CONTEXT_MUTEX.p().pointer::<8>()
            )
        );
        // Initialize the global objects
        let global_template = Self::get_or_create_global_template(isolate);
        rt::object!(handle_scope = EscapableHandleScope::construct(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        if context.base.is_empty() {
            rt::dcheck!(isolate.is_execution_terminating());
            return MaybeLocal::new();
        }
        if V8_FLAGS.perf_prof_annotate_wasm.to_value() || V8_FLAGS.vtune_prof_annotate_wasm.to_value() {
            isolate.set_wasm_load_source_map_callback(Some(Self::wasm_load_source_map_callback_plain));
        }
        Ptr::to(&mut rt::scoped(initialize_module_embedder_data(context)).0);
        rt::object!(scope = ContextScope::construct(context));
        if SHELL_OPTIONS.include_arguments.to_bool() {
            let args = SHELL_OPTIONS.p().arguments.p();
            let size = args.size() as i32;
            let array = Array::make(isolate, size);
            for i in 0..size {
                let arg =
                    Ptr::to(&mut String::new_from_utf8(isolate, *args.index(i as usize), NewStringType::Normal, -1))
                        .to_local_checked();
                let index = Number::make_i32(isolate, i);
                Ptr::to(&mut array.set(context, Local::from_local_number(index), Local::from_local(arg)))
                    .from_just_move();
            }
            let name = String::new_from_utf8_literal_with_type::<10, 10>(
                isolate,
                Ptr::new(rt::literal(b"arguments\0")),
                NewStringType::Internalized,
            );
            Ptr::to(&mut context.global().set(context, Local::from_local(name), Local::from_local_array(array)))
                .from_just_move();
        }
        // setup console global.
        let name = String::new_from_utf8_literal_with_type::<8, 8>(
            isolate,
            Ptr::new(rt::literal(b"console\0")),
            NewStringType::Internalized,
        );
        let console =
            Ptr::to(&mut context.get_extras_binding_object().get(context, Local::from_local(name))).to_local_checked();
        Ptr::to(&mut context.global().set(context, Local::from_local(name), console)).from_just_move();
        MaybeLocal::from_local(handle_scope.escape(context))
    }
}

pub unsafe fn line_from_offset(script: Local<debug_interface::Script>, offset: i32) -> i32 {
    let location = script.get_source_location(offset);
    location.get_line_number()
}

pub unsafe fn write_lcov_data_for_range(
    lines: Ptr<vector<u32, allocator<u32>>>,
    start_line: i32,
    end_line: i32,
    count: u32,
) {
    // Ensure space in the array.
    lines.resize_with_value((end_line.wrapping_add(1) as usize).max(lines.size()), Ptr::to(&mut 0));
    // Boundary lines could be shared between two functions with different
    // invocation counts. Take the maximum.
    *lines.index_mut(start_line as usize).m() = (*lines.index_mut(start_line as usize)).max(count);
    *lines.index_mut(end_line as usize).m() = (*lines.index_mut(end_line as usize)).max(count);
    // Invocation counts for non-boundary lines are overwritten.
    for k in start_line.wrapping_add(1)..end_line {
        *lines.index_mut(k as usize).m() = count;
    }
}

pub unsafe fn write_lcov_data_for_named_range(
    sink: Ptr<ostream>,
    lines: Ptr<vector<u32, allocator<u32>>>,
    name: Ptr<string>,
    start_line: i32,
    end_line: i32,
    count: u32,
) {
    write_lcov_data_for_range(lines, start_line, end_line, count);
    print_string(print_str(print_str(sink, c"FN:".p()).shl_i32(start_line.wrapping_add(1)), c",".p()), name)
        .shl(Some(endl_plain));
    print_string(print_str(print_str(sink, c"FNDA:".p()).shl_u32(count), c",".p()), name).shl(Some(endl_plain));
}

pub unsafe fn write_wasm_lcov_data(isolate: Ptr<Isolate>, file: Ptr<i8>) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(Coverage, coverage = Coverage::collect_wasm_data(isolate));
    let max_path: usize = 4096;
    rt::local!(normalized_js_lcov_file, string);
    {
        rt::scoped!(string, t = string::with_value(file, rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = get_working_directory());
        normalize_path(normalized_js_lcov_file, t.p(), t_2);
    }
    let _normalized_js_lcov_file = rt::guard(normalized_js_lcov_file);
    rt::object!(string, folder_path = dir_name(normalized_js_lcov_file));
    let mut wasm_lcov_file = rt::room!(string);
    {
        rt::object!(string, t = remove_extension(normalized_js_lcov_file));
        add_string(wasm_lcov_file.p(), t, c"-wasm.lcov".p());
    }
    let _wasm_lcov_file = rt::guard(wasm_lcov_file.p());
    if wasm_lcov_file.length() >= max_path {
        rt::fprintf(
            *stderr.p(),
            c"Invalid wasm-lcov filename '%s', the path is too long.\n".p(),
            rt::va!(wasm_lcov_file.c_str()),
        );
        return;
    }
    rt::object!(sink = ofstream::construct_with_c_str(wasm_lcov_file.c_str(), ios_base::APP));
    let mut i_script: usize = 0;
    while i_script < coverage.script_count() {
        {
            rt::scoped!(CoverageScriptData, script_data = coverage.get_script_data(i_script));
            let script = script_data.get_script();
            let wasm_script = Utils::open_direct_handle_script_2(script.deref());
            rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = wasm_script.wasm_native_module());
            let wasm_module = native_module.arrow_mut().module();
            let max_disasm_file_name_size: i32 = 33;
            rt::local!(disasm_file_name, [i8; 33]);
            rt::snprintf(
                disasm_file_name.cast::<i8>(),
                max_disasm_file_name_size as usize,
                c"wasm-%zu.disasm".p(),
                rt::va!(i_script),
            );
            let mut disasm_file_path = rt::room!(string);
            {
                rt::object!(string, t = add_string_copy(folder_path, c"/".p()));
                add_string(disasm_file_path.p(), t, disasm_file_name.cast());
            }
            let _disasm_file_path = rt::guard(disasm_file_path.p());
            if disasm_file_path.length() >= max_path {
                rt::fprintf(
                    *stderr.p(),
                    c"Invalid wasm disassembly filename '%s', the path is too long.\n".p(),
                    rt::va!(disasm_file_path.c_str()),
                );
                return;
            }
            rt::object!(disasm_file = ofstream::construct_with_c_str(disasm_file_path.c_str(), ios_base::OUT));
            rt::scoped!(vector<i32, allocator<i32>>, function_body_offsets = vector::<i32, allocator<i32>>::new());
            rt::object!(bytecode_disasm_offsets = MapU32U32::construct());
            let lines_count = native_module.arrow_mut().disassemble_for_lcov(
                disasm_file.cast(),
                function_body_offsets.p(),
                bytecode_disasm_offsets,
            );
            rt::scoped!(vector<u32, allocator<u32>>, lines = vector::<u32, allocator<u32>>::new());
            lines.resize(lines_count as usize);
            print_str(sink.cast(), c"SF:".p());
            print_string(sink.cast(), disasm_file_path.p()).shl(Some(endl_plain));
            rt::dcheck!(script_data.function_count() == wasm_module.num_declared_functions as usize);
            let mut declared_function_index: usize = 0;
            while declared_function_index < wasm_module.num_declared_functions as usize {
                {
                    rt::scoped!(
                        CoverageFunctionData,
                        function_data = script_data.get_function_data(declared_function_index)
                    );
                    let function = wasm_module
                        .functions
                        .index(wasm_module.num_imported_functions as usize + declared_function_index);
                    // Write function stats.
                    {
                        // {function_body_offsets} contains 2 * num_defined_functions entries,
                        // for each not imported function it contains the bytecode offset of the
                        // first instruction in the function, followed by the end offset.
                        let start_line = *bytecode_disasm_offsets.index_4(Ptr::to(&mut function.code.offset())) as i32;
                        let first_instruction_offset =
                            *function_body_offsets.index_mut(declared_function_index * 2) as u32;
                        let first_instruction_line =
                            *bytecode_disasm_offsets.index_copy_2(first_instruction_offset.p()) as i32;
                        let block_count: u32 = if function_data.block_count() == 0 {
                            0
                        } else {
                            rt::scoped(function_data.get_block_data(0)).0.count()
                        };
                        let mut function_name = Local::<String>::new();
                        rt::object!(name_stream = stringstream::construct());
                        if function_data.name().to_local(function_name.p()) {
                            rt::temp!(t, string);
                            print_string(name_stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                                to_stl_string(t.p(), isolate, function_name);
                                t.live()
                            });
                        } else {
                            print_str(
                                print_str(
                                    name_stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                    c"<".p(),
                                )
                                .shl_i32(start_line),
                                c">".p(),
                            );
                        }
                        // Function header.
                        rt::object!(string, t = name_stream.str());
                        write_lcov_data_for_named_range(
                            sink.cast(),
                            lines.p(),
                            t,
                            start_line,
                            first_instruction_line,
                            block_count,
                        );
                    }
                    // Process inner blocks.
                    let mut i_block: usize = 0;
                    while i_block < function_data.block_count() {
                        {
                            rt::scoped!(CoverageBlockData, block_data = function_data.get_block_data(i_block));
                            let start_offset = block_data.start_offset().wrapping_add(function.code.offset() as i32);
                            let mut it = bytecode_disasm_offsets
                                .upper_bound_mut::<TreeNodeU32U32>(Ptr::to(&mut (start_offset as u32)));
                            // DCHECK_NE(it, bytecode_disasm_offsets.begin());
                            let start_line = it.dec().arrow().second as i32;
                            let end_offset = block_data.end_offset().wrapping_add(function.code.offset() as i32);
                            it = bytecode_disasm_offsets
                                .upper_bound_mut::<TreeNodeU32U32>(Ptr::to(&mut (end_offset as u32)));
                            // DCHECK_NE(it, bytecode_disasm_offsets.begin());
                            let end_line = it.dec().arrow().second as i32;
                            write_lcov_data_for_range(lines.p(), start_line, end_line, block_data.count());
                        }
                        i_block += 1;
                    }
                }
                declared_function_index += 1;
            }
            // Write per-line coverage. LCOV uses 1-based line numbers.
            let mut j: usize = 0;
            while j < lines.size() {
                print_str(print_str(sink.cast(), c"DA:".p()).shl_usize(j + 1), c",".p())
                    .shl_u32(*lines.index_mut(j))
                    .shl(Some(endl_plain));
                j += 1;
            }
            print_str(sink.cast(), c"end_of_record".p()).shl(Some(endl_plain));
        }
        i_script += 1;
    }
    rt::printf(c"Wrote WebAssembly LCOV data to %s\n".p(), rt::va!(wasm_lcov_file.c_str()));
}

impl Shell {
    /// Append LCOV coverage data to file.
    /// Write coverage data in LCOV format. See man page for geninfo(1).
    pub unsafe fn write_lcov_data(isolate: Ptr<Isolate>, file: Ptr<i8>) {
        if file.is_null() {
            return;
        }
        if V8_FLAGS.wasm_code_coverage.to_value() {
            write_wasm_lcov_data(isolate, file);
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(Coverage, coverage = Coverage::collect_precise(isolate));
        rt::object!(sink = ofstream::construct_with_c_str(file, ios_base::APP));
        let mut i: usize = 0;
        while i < coverage.script_count() {
            'next: {
                rt::scoped!(CoverageScriptData, script_data = coverage.get_script_data(i));
                let script = script_data.get_script();
                // Skip unnamed scripts.
                let mut name = Local::<String>::new();
                if !script.name().to_local(name.p()) {
                    break 'next;
                }
                rt::object!(string, file_name = to_stl_string(isolate, name));
                // Skip scripts not backed by a file.
                if {
                    rt::object!(t = ifstream::construct_with_value_string(file_name, ios_base::IN));
                    !rt::virtual_base::<ifstream, ios>(t, -3).good()
                } {
                    break 'next;
                }
                print_str(sink.cast(), c"SF:".p());
                {
                    rt::object!(string, t = get_working_directory());
                    rt::object!(string, t_2 = normalize_path(file_name, t));
                    print_string(sink.cast(), t_2).shl(Some(endl_plain));
                }
                rt::scoped!(vector<u32, allocator<u32>>, lines = vector::<u32, allocator<u32>>::new());
                let mut j: usize = 0;
                while j < script_data.function_count() {
                    {
                        rt::scoped!(CoverageFunctionData, function_data = script_data.get_function_data(j));
                        // Write function stats.
                        {
                            let start = script.get_source_location(function_data.start_offset());
                            let end = script.get_source_location(function_data.end_offset());
                            let start_line = start.get_line_number();
                            let end_line = end.get_line_number();
                            let count = function_data.count();
                            let mut function_name = Local::<String>::new();
                            rt::object!(name_stream = stringstream::construct());
                            if function_data.name().to_local(function_name.p()) {
                                rt::temp!(t, string);
                                print_string(name_stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                                    to_stl_string(t.p(), isolate, function_name);
                                    t.live()
                                });
                            } else {
                                print_str(
                                    print_str(
                                        name_stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                        c"<".p(),
                                    )
                                    .shl_i32(start_line.wrapping_add(1)),
                                    c"-".p(),
                                );
                                print_str(
                                    name_stream
                                        .cast::<u8>()
                                        .add(offset_of!(stringstream, vptr_16))
                                        .cast::<ostream>()
                                        .shl_i32(start.get_column_number()),
                                    c">".p(),
                                );
                            }
                            rt::object!(string, t = name_stream.str());
                            write_lcov_data_for_named_range(sink.cast(), lines.p(), t, start_line, end_line, count);
                        }
                        // Process inner blocks.
                        let mut k: usize = 0;
                        while k < function_data.block_count() {
                            {
                                rt::scoped!(CoverageBlockData, block_data = function_data.get_block_data(k));
                                let start_line = line_from_offset(script, block_data.start_offset());
                                let end_line = line_from_offset(script, block_data.end_offset().wrapping_sub(1));
                                let count = block_data.count();
                                write_lcov_data_for_range(lines.p(), start_line, end_line, count);
                            }
                            k += 1;
                        }
                    }
                    j += 1;
                }
                // Write per-line coverage. LCOV uses 1-based line numbers.
                let mut j: usize = 0;
                while j < lines.size() {
                    print_str(print_str(sink.cast(), c"DA:".p()).shl_usize(j + 1), c",".p())
                        .shl_u32(*lines.index_mut(j))
                        .shl(Some(endl_plain));
                    j += 1;
                }
                print_str(sink.cast(), c"end_of_record".p()).shl(Some(endl_plain));
            }
            i += 1;
        }
    }

    pub unsafe fn on_exit(isolate: Ptr<Isolate>, dispose: bool) {
        notify_isolate_shutdown(*G_DEFAULT_PLATFORM.p(), isolate);
        let worker = Worker::get_current_worker();
        if !worker.is_null() {
            // When invoking `quit` on a worker isolate, the worker needs to reach
            // State::Terminated before invoking Isolate::Dispose. This is because the
            // main thread tries to terminate all workers at the end, which can happen
            // concurrently to Isolate::Dispose.
            worker.enter_terminated_state();
        }
        if dispose {
            isolate.dispose();
        } else {
            // Normally, Dispose() prints counters. Benchmarks expect counters to be
            // printed on process exit, so do so manually if not disposing.
            isolate.dump_and_reset_stats();
        }
        // Simulate errors before disposing V8, as that resets flags (via
        // FlagList::ResetAllFlags()), but error simulation reads the random seed.
        if SHELL_OPTIONS.simulate_errors.to_bool() && Self::is_valid_fuzz_script() {
            // Simulate several errors detectable by fuzzers behind a flag if the
            // minimum file size for fuzzing was executed.
            FuzzerMonitor::simulate_errors();
        }
        if dispose {
            v8_initialization::V8::dispose();
            v8_initialization::V8::dispose_platform();
        }
        if SHELL_OPTIONS.dump_counters.to_bool() || SHELL_OPTIONS.dump_counters_nvp.to_bool() {
            Self::dump_counters();
        }
        if SHELL_OPTIONS.dump_system_memory_stats.to_bool() {
            let peak_memory_usage = OS::get_peak_memory_usage_kb();
            print_str(cout.p(), c"System peak memory usage (kb): ".p())
                .shl_i32(peak_memory_usage)
                .shl(Some(endl_plain));
            // TODO(jdapena): call rusage platform independent call, and extract peak
            // memory usage to print it
        }
        // Only delete the counters if we are done executing; after calling `quit`,
        // other isolates might still be running and accessing that memory. This is a
        // memory leak, which is OK in this case.
        if dispose {
            let p = *COUNTERS_FILE.p();
            if !p.is_null() {
                p.delete();
            }
            let p_2 = *COUNTER_MAP.p();
            if !p_2.is_null() {
                p_2.destroy();
                rt::operator_delete(p_2.cast::<rt::c_void>());
            }
        }
    }

    pub unsafe fn dump_counters() {
        let _mutex_guard = rt::scoped(MutexGuard::new(COUNTER_MUTEX.p()));
        rt::scoped!(
            VectorStringPairCounter,
            counters = VectorStringPairCounter::with_first_first_2(
                (*COUNTER_MAP.p()).begin_mut(),
                (*COUNTER_MAP.p()).end_mut()
            )
        );
        sort::<_, Ptr<pair<string, Ptr<Counter>>>, _, __unwrap_iter_impl<__wrap_iter<Ptr<pair<string, Ptr<Counter>>>>>>(
            counters.begin_mut(),
            counters.end_mut(),
        );
        if SHELL_OPTIONS.dump_counters_nvp.to_bool() {
            // Dump counters as name-value pairs.
            for pair in rt::each(counters.begin_mut().__i, counters.end_mut().__i) {
                rt::scoped!(string, key = string::new_copy(pair.first.p()));
                let counter = pair.second;
                if counter.is_histogram() {
                    print_str(
                        print_str(print_string(print_str(cout.p(), c"\"c:".p()), key.p()), c"\"=".p())
                            .shl_i32(counter.count()),
                        c"\n".p(),
                    );
                    print_str(
                        print_str(print_string(print_str(cout.p(), c"\"t:".p()), key.p()), c"\"=".p())
                            .shl_i32(counter.sample_total()),
                        c"\n".p(),
                    );
                } else {
                    print_str(
                        print_str(print_string(print_str(cout.p(), c"\"".p()), key.p()), c"\"=".p())
                            .shl_i32(counter.count()),
                        c"\n".p(),
                    );
                }
            }
            return;
        }
        // Dump counters in formatted boxes.
        let name_box_size: i32 = 64;
        let value_box_size: i32 = 13;
        print_str(
            print_string(
                print_str(
                    print_string(
                        cout.p(),
                        Ptr::to(
                            &mut rt::scoped(string::with_n(
                                name_box_size as usize,
                                b'-' as i8,
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    ),
                    c"+".p(),
                ),
                Ptr::to(
                    &mut rt::scoped(string::with_n((13i32 - 1) as usize, b'-' as i8, rt::zeroed!(allocator<i8>))).0,
                ),
            ),
            c"\n".p(),
        );
        print_str(
            print_string(
                print_str(
                    print_string(
                        print_str(cout.p(), c"Name".p()),
                        Ptr::to(
                            &mut rt::scoped(string::with_n(
                                (64i32 - 4) as usize,
                                b' ' as i8,
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    ),
                    c"| Value".p(),
                ),
                Ptr::to(
                    &mut rt::scoped(string::with_n((13i32 - 7) as usize, b' ' as i8, rt::zeroed!(allocator<i8>))).0,
                ),
            ),
            c"\n".p(),
        );
        print_str(
            print_string(
                print_str(
                    print_string(
                        cout.p(),
                        Ptr::to(
                            &mut rt::scoped(string::with_n(
                                name_box_size as usize,
                                b'-' as i8,
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    ),
                    c"+".p(),
                ),
                Ptr::to(
                    &mut rt::scoped(string::with_n((13i32 - 1) as usize, b'-' as i8, rt::zeroed!(allocator<i8>))).0,
                ),
            ),
            c"\n".p(),
        );
        for pair in rt::each(counters.begin_mut().__i, counters.end_mut().__i) {
            rt::scoped!(string, key = string::new_copy(pair.first.p()));
            let counter = pair.second;
            if counter.is_histogram() {
                print_str(
                    print___iom_t6(
                        print_string(
                            print___iom_t6(print_str(cout.p(), c"c:".p()), setw(64 - 2)).shl_2(Some(left_plain)),
                            key.p(),
                        ),
                        setw(value_box_size),
                    )
                    .shl_2(Some(right_plain))
                    .shl_i32(counter.count()),
                    c"\n".p(),
                );
                print_str(
                    print___iom_t6(
                        print_string(
                            print___iom_t6(print_str(cout.p(), c"t:".p()), setw(64 - 2)).shl_2(Some(left_plain)),
                            key.p(),
                        ),
                        setw(value_box_size),
                    )
                    .shl_2(Some(right_plain))
                    .shl_i32(counter.sample_total()),
                    c"\n".p(),
                );
            } else {
                print_str(
                    print___iom_t6(
                        print_string(print___iom_t6(cout.p(), setw(name_box_size)).shl_2(Some(left_plain)), key.p()),
                        setw(value_box_size),
                    )
                    .shl_2(Some(right_plain))
                    .shl_i32(counter.count()),
                    c"\n".p(),
                );
            }
        }
    }
}

pub unsafe fn dummy(arg: Ptr<i8>) {}

pub unsafe fn dummy_plain(p0: *mut i8) { dummy(Ptr::new(p0)) }

impl FuzzerMonitor {
    #[inline(never)]
    pub unsafe fn simulate_errors() {
        // Initialize a fresh RNG to not interfere with JS execution.
        rt::scoped!(unique_ptr<RandomNumberGenerator, default_delete<RandomNumberGenerator>>, rng = unique_ptr::<RandomNumberGenerator, default_delete<RandomNumberGenerator>>::new());
        let seed = V8_FLAGS.random_seed.to_value() as isize;
        if seed != 0 {
            rng.assign_move_unique_ptr_move(Ptr::to(&mut rt::scoped(make_unique_isize(seed)).0));
        } else {
            rng.assign_move_unique_ptr_move(Ptr::to(&mut rt::scoped(memory::make_unique()).0));
        }
        let p = rng.next_double();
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
        let func: Option<unsafe fn()> = rt::bit_cast(Some(dummy_plain as unsafe fn(*mut i8)));
        rt::known(func)();
    }

    #[inline(never)]
    pub unsafe fn d_check() {
        // Caught in debug builds.
        // DCHECK(kSimulatedDcheckError);
    }

    #[inline(never)]
    pub unsafe fn fatal() {
        // Caught in all build types.
        fatal!(c"Fake error.")
    }

    #[inline(never)]
    pub unsafe fn observable_difference() {
        // Observable difference caught by differential fuzzing.
        rt::printf(c"___fake_difference___\n".p(), rt::va!());
    }

    #[inline(never)]
    pub unsafe fn undefined_behavior() {
        // Caught by UBSAN.
    }

    #[inline(never)]
    pub unsafe fn use_after_free() {
        let storage = rt::operator_new(size_of::<VectorBool>()).cast::<VectorBool>();
        storage.construct(3);
        if !storage.is_null() {
            storage.destroy();
            rt::operator_delete(storage.cast::<rt::c_void>());
        }
        use_!(Use::new(Ptr::to(&mut storage.at(1))));
    }

    #[inline(never)]
    pub unsafe fn use_of_uninitialized_value() {
        // Use-of-uninitialized-value caught by MSAN.

        let uninitialized = rt::room!([i32; 1]);
    }
}

impl Shell {
    pub unsafe fn read_chars(ret: Ptr<optional<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>>, name: Ptr<i8>) {
        if SHELL_OPTIONS.read_from_tcp_port.to_value() >= 0 {
            Self::read_chars_from_tcp_port(ret, name);
            return;
        }
        let file = OS::f_open(name, c"rb".p());
        if file.is_null() {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
            return;
        }
        fseek(file.raw(), 0, 2);
        let size = ftell(file.raw()) as usize;
        rewind(file.raw());
        rt::object!(mut chars = UniqueArray::<i8>::new_for_overwrite(size));
        let mut i: usize = 0;
        while i < size {
            i = i.wrapping_add(fread(chars.index(i).raw() as *mut rt::c_void, 1, size.wrapping_sub(i), file.raw()));
            if ferror(file.raw()) != 0 {
                fclose(file);
                *ret.m() = optional::from_nullopt_t(NULLOPT);
                return;
            }
        }
        fclose(file);
        ret.construct_from_value(chars.p());
    }

    pub unsafe fn read_lines(isolate: Ptr<Isolate>, name: Ptr<i8>) -> MaybeLocal<PrimitiveArray> {
        rt::object!(optional<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>, data = Self::read_chars(name));
        if !data.to_bool() {
            return MaybeLocal::new();
        }
        // TODO(C++23): Replace with std::ispanstream once Clang supports it.
        rt::object!(
            stream = stringstream::construct_with_string(
                Ptr::to(
                    &mut rt::scoped(string::with_value_and_n(
                        data.arrow_mut_2().data(),
                        data.arrow_mut_2().size(),
                        rt::zeroed!(allocator<i8>)
                    ))
                    .0
                ),
                ios_base::OUT | ios_base::IN
            )
        );
        rt::scoped!(string, line = string::new());
        rt::scoped!(vector<string, allocator<string>>, lines = vector::<string, allocator<string>>::new());
        while rt::virtual_base::<istream, ios>(getline_with_dlm(stream.cast(), line.p(), b'\n' as i8), -3).to_bool() {
            lines.emplace_back_with_arg::<Ptr<string>, _>(line.p());
        }
        // Create a Local<PrimitiveArray> off the read lines.
        let size = checked_cast_i32_usize(lines.size());
        let exports = PrimitiveArray::make(isolate, size);
        for i in 0..size {
            let maybe_str = String::new_from_utf8(
                isolate,
                lines.index_mut(i as usize).c_str(),
                NewStringType::Normal,
                lines.index_mut(i as usize).length() as i32,
            );
            let mut str_ = Local::<String>::new();
            if !maybe_str.to_local(str_.p()) {
                return MaybeLocal::new();
            }
            exports.set(isolate, i, Local::from_local(str_));
        }
        MaybeLocal::from_local(exports)
    }

    pub unsafe fn read_buffer(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        rt::object!(filename = SafeUtf8Value::construct(isolate, info.index(0)));
        if !filename.to_bool() {
            return;
        }
        rt::object!(
            optional<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>,
            data = Self::read_chars((*filename).deref())
        );
        if !data.to_bool() {
            rt::object!(error_msg = ostringstream::construct());
            print_str(
                print_str(
                    print_string_view(
                        print_str(error_msg.cast(), c"Error reading file \"".p()),
                        string_view::with_value((*filename).deref(), filename.length().min(50)),
                    ),
                    if filename.length() > 50 { c"[...]".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
                ),
                c"\"".p(),
            );
            {
                rt::object!(string, t = error_msg.str());
                throw_error_string_view(isolate, t.to_basic_string_view());
            }
            return;
        }
        let buffer = ArrayBuffer::make_usize(
            isolate,
            data.arrow_mut_2().size(),
            BackingStoreInitializationMode::ZeroInitialized,
        );
        mem_copy(
            rt::scoped(buffer.get_backing_store()).0.data(),
            data.arrow_mut_2().data().cast(),
            data.arrow_mut_2().size(),
        );
        Ptr::to(&mut info.get_return_value()).set_local(buffer);
    }

    pub unsafe fn read_line(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let mut input = Local::<String>::new();
        if !Self::read_from_stdin(info.get_isolate()).to_local(input.p()) {
            // In case of an error or EOF, the empty handle will set the default return
            // value.
            check!(input.base.is_empty(), c"input.IsEmpty()");
        }
        Ptr::to(&mut info.get_return_value()).set_local(input);
    }

    /// Reads a file into a memory blob.
    pub unsafe fn read_file_data(
        isolate: Ptr<Isolate>,
        name: Ptr<i8>,
        should_throw: bool,
    ) -> unique_ptr<MemoryMappedFile, default_delete<MemoryMappedFile>> {
        rt::scoped!(unique_ptr<MemoryMappedFile, default_delete<MemoryMappedFile>>, file = unique_ptr::<MemoryMappedFile, default_delete<MemoryMappedFile>>::with_ptr(MemoryMappedFile::open(name, FileMode::ReadOnly)));
        if !file.to_bool() {
            if should_throw {
                rt::object!(oss = ostringstream::construct());
                print_string_view(print_str(oss.cast(), c"Error loading file: ".p()), truncate_for_error_str(name));
                throw_error_string_view(isolate, oss.view());
            }
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        unique_ptr::new_move(file.p())
    }

    /// Reads a file into a v8 string.
    pub unsafe fn read_file_isolate(isolate: Ptr<Isolate>, name: Ptr<i8>, should_throw: bool) -> MaybeLocal<String> {
        rt::scoped!(unique_ptr<MemoryMappedFile, default_delete<MemoryMappedFile>>, file = Self::read_file_data(isolate, name, should_throw));
        if !file.to_bool() {
            return MaybeLocal::new();
        }
        let full_file_size = file.arrow().cast::<PosixMemoryMappedFile>().size();
        if full_file_size > String::MAX_LENGTH as usize {
            fatal!(c"Input file too large (%zu bytes)".p(), full_file_size);
        }
        const { assert!(String::MAX_LENGTH <= MAX_INT) };
        let size = full_file_size as i32;
        let chars = file.arrow().cast::<PosixMemoryMappedFile>().memory().cast::<i8>();
        create_string_from_external_data(isolate, string_view::with_value(chars, size as usize))
    }

    /// Returns std::nullopt if the file cannot be read.
    /// Reads a file into a std::string.
    pub unsafe fn read_file_to_string(ret: Ptr<OptionalStringBasicString>, name: Ptr<i8>) {
        rt::scoped!(unique_ptr<MemoryMappedFile, default_delete<MemoryMappedFile>>, file = unique_ptr::<MemoryMappedFile, default_delete<MemoryMappedFile>>::with_ptr(MemoryMappedFile::open(name, FileMode::ReadOnly)));
        if !file.to_bool() {
            *ret.m() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
            return;
        }
        if file.arrow().cast::<PosixMemoryMappedFile>().size() == 0 {
            *ret.m() = { OptionalStringBasicString::from_value(Ptr::to(&mut rt::scoped(string::new()).0)) };
            return;
        }
        *ret.m() = {
            OptionalStringBasicString::from_value(Ptr::to(
                &mut rt::scoped(string::with_value_and_n(
                    file.arrow().cast::<PosixMemoryMappedFile>().memory().cast(),
                    file.arrow().cast::<PosixMemoryMappedFile>().size(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ))
        };
    }

    pub unsafe fn write_chars(name: Ptr<i8>, buffer: Ptr<u8>, buffer_size: usize) {
        let file = fopen(name, c"w".p());
        if file.is_null() {
            return;
        }
        fwrite(buffer.raw() as *const rt::c_void, 1, buffer_size, file.raw());
        fclose(file);
    }

    pub unsafe fn run_shell(isolate: Ptr<Isolate>) {
        rt::scoped!(Global<Context>, context = Global::<Context>::new());
        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            context.reset_with_isolate(
                isolate,
                Ptr::to(&mut Local::<Context>::make_persistent_base(isolate, EVALUATION_CONTEXT.p().cast())),
            );
        }
        rt::object!(realm_scope = RealmScope::construct(isolate, context.p()));
        rt::printf(c"V8 version %s\n".p(), rt::va!(v8_initialization::V8::get_version()));
        loop {
            rt::scoped!(Global<Value>, global_result = Global::<Value>::new());
            let mut success: bool;
            {
                let _scope = rt::scoped(HandleScope::new(isolate));
                rt::object!(context_scope = ContextScope::construct(context.get(isolate)));
                rt::printf(c"d8> ".p(), rt::va!());
                let mut input = Local::<String>::new();
                if !Self::read_from_stdin(isolate).to_local(input.p()) {
                    break;
                }
                let name = String::new_from_utf8_literal_with_type::<5, 5>(
                    isolate,
                    Ptr::new(rt::literal(b"(d8)\0")),
                    NewStringType::Normal,
                );
                success = Self::execute_source(
                    isolate,
                    Ptr::to(&mut ShellSource::from_string(input)),
                    name,
                    ReportExceptions::ReportExceptions,
                    global_result.p(),
                );
                check_eq!(success, !global_result.is_empty(), c"success == !global_result.IsEmpty()");
            }
            if !Self::finish_executing(isolate, context.p()) {
                success = false;
            }
            if success {
                let _scope = rt::scoped(HandleScope::new(isolate));
                rt::object!(context_scope = ContextScope::construct(context.get(isolate)));
                let result = global_result.get(isolate);
                if SHELL_OPTIONS.test_shell {
                    if !result.is_undefined() {
                        // If all went well and the result wasn't undefined then print
                        // the returned value.
                        rt::object!(str_ = Utf8Value::construct(isolate, result));
                        fwrite(
                            (*str_).deref_mut().raw() as *const rt::c_void,
                            size_of::<i8>(),
                            str_.length(),
                            (*stdout.p()).raw(),
                        );
                        rt::printf(c"\n".p(), rt::va!());
                    }
                } else {
                    rt::object!(
                        str_ = Utf8Value::construct(isolate, Local::from_local(Self::stringify(isolate, result)))
                    );
                    fwrite(
                        (*str_).deref_mut().raw() as *const rt::c_void,
                        size_of::<i8>(),
                        str_.length(),
                        (*stdout.p()).raw(),
                    );
                    rt::printf(c"\n".p(), rt::va!());
                }
            }
        }
        rt::printf(c"\n".p(), rt::va!());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorFrontend {
    pub base: V8InspectorChannel,
    pub isolate: Ptr<Isolate>,
    pub context: Global<Context>,
}

rt::derives!(InspectorFrontend, base: V8InspectorChannel);

impl InspectorFrontend {
    #[inline]
    pub unsafe fn construct(&self, context: Local<Context>) {
        *self.p().cast::<V8InspectorChannel>().m() = V8InspectorChannel::new();
        self.m().vptr = Ptr::new(rt::table!(INSPECTOR_FRONTEND_VTABLE));
        self.m().context = Global::<Context>::new();
        self.m().isolate = Isolate::get_current();
        self.context.reset_with_isolate(self.isolate, context.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.context.destroy();
        V8InspectorChannel::destroy(self);
    }

    #[inline]
    pub unsafe fn send_response(
        &self,
        call_id: i32,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(message.p());
        self.send(Ptr::to(&mut message.string()));
    }

    #[inline]
    pub unsafe fn send_notification(&self, mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>) {
        let _message = rt::guard(message.p());
        self.send(Ptr::to(&mut message.string()));
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(&self) {}

    #[inline]
    pub unsafe fn send(&self, string: Ptr<StringView>) {
        rt::object!(allow_script = AllowJavascriptExecutionScope::construct(self.isolate));
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        let context = self.context.get(self.isolate);
        rt::object!(context_scope = ContextScope::construct(context));
        if string.length() > String::MAX_LENGTH as usize {
            rt::fprintf(*stderr.p(), c"Response from inspector exceeds max string length.\n".p(), rt::va!());
            return;
        }
        let length = string.length() as i32;
        let message = Ptr::to(&mut if string.is8_bit() {
            String::new_from_one_byte(self.isolate, string.characters8(), NewStringType::Normal, length)
        } else {
            String::new_from_two_byte(self.isolate, string.characters16(), NewStringType::Normal, length)
        })
        .to_local_checked();
        let callback_name = String::new_from_utf8_literal_with_type::<8, 8>(
            self.isolate,
            Ptr::new(rt::literal(b"receive\0")),
            NewStringType::Internalized,
        );
        rt::object!(try_catch = TryCatch::construct(self.isolate));
        let mut callback = Local::<Value>::new();
        if !context.global().get(context, Local::from_local(callback_name)).to_local(callback.p()) {
            return;
        }
        if callback.is_function() {
            let i_isolate = self.isolate.cast::<isolate::Isolate>();
            let i_callback = Utils::open_direct_handle_data(callback.deref().cast());
            let i_receiver = DirectHandle::<objects::Object, Handle<objects::Object>>::from_handle_undefined(
                i_isolate.factory().undefined_value(),
            );
            let mut i_args: [DirectHandle<objects::Object, Handle<objects::Object>>; 1] =
                [DirectHandle::<objects::Object, Handle<objects::Object>>::from_direct_handle(
                    Utils::open_direct_handle_string(message.deref()),
                )];
            let mut maybe_exception = MaybeDirectHandle::<objects::Object>::new();
            IGNORE_STATIC.p().assign(Ptr::to(&mut Execution::try_call(
                i_isolate,
                i_callback,
                i_receiver,
                vector_of_2(i_args.p()).to_vector(),
                MessageHandling::KeepPending,
                maybe_exception.p(),
            )));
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
        type_info: ptr::null(),
        slots: InspectorFrontendVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            send_response: |p0, p1, p2| unsafe { (*p0).send_response(p1, rt::same_bytes(p2)) },
            send_notification: |p0, p1| unsafe { (*p0).send_notification(rt::same_bytes(p1)) },
            flush_protocol_notifications: |p0| unsafe { (*p0).flush_protocol_notifications() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorClient {
    pub base: V8InspectorClient,
    pub channel: unique_ptr<V8InspectorChannel, default_delete<V8InspectorChannel>>,
    pub inspector: unique_ptr<V8Inspector, default_delete<V8Inspector>>,
    pub session: unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>,
    pub is_paused: bool,
    pub context: Global<Context>,
    pub isolate: Ptr<Isolate>,
}

rt::derives!(InspectorClient, base: V8InspectorClient);

impl InspectorClient {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, global_context: Ptr<Global<Context>>, connect: bool) {
        *self.p().cast::<V8InspectorClient>().m() = V8InspectorClient::new();
        self.m().vptr = Ptr::new(rt::table!(INSPECTOR_CLIENT_VTABLE));
        self.m().channel = unique_ptr::<V8InspectorChannel, default_delete<V8InspectorChannel>>::new();
        self.m().inspector = unique_ptr::<V8Inspector, default_delete<V8Inspector>>::new();
        self.m().session = unique_ptr::<V8InspectorSession, default_delete<V8InspectorSession>>::new();
        self.m().is_paused = false;
        self.m().context = Global::<Context>::new();
        self.m().isolate = Ptr::null();
        if !connect {
            return;
        }
        self.m().isolate = isolate;
        let context = global_context.get(isolate);
        self.channel.reset::<(), (), (), ()>(
            ({
                let p = rt::operator_new(size_of::<InspectorFrontend>()).cast::<InspectorFrontend>();
                p.construct(context);
                p
            })
            .cast(),
        );
        self.inspector
            .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(V8Inspector::create(self.isolate, self.p().cast())).0));
        self.session.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(self.inspector.arrow().cast::<V8InspectorImpl>().connect(
                1,
                self.channel.get(),
                StringView::new(),
                ClientTrustLevel::FullyTrusted,
                SessionPauseState::NotWaitingForDebugger,
            ))
            .0,
        ));
        context.set_aligned_pointer_in_embedder_data_void(
            INSPECTOR_CLIENT_INDEX as i32,
            self.p().cast(),
            INSPECTOR_CLIENT_TAG,
        );
        self.inspector.arrow().cast::<V8InspectorImpl>().context_created(Ptr::to(&mut V8ContextInfo::new(
            context,
            Self::CONTEXT_GROUP_ID,
            StringView::new(),
        )));
        let function = Local::<Value>::from_local_function(
            Ptr::to(
                &mut FunctionTemplate::make(
                    self.isolate,
                    Some(Self::send_inspector_message_plain),
                    Local::new(),
                    Local::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    Ptr::null(),
                    0,
                    0,
                    0,
                )
                .get_function(context),
            )
            .to_local_checked(),
        );
        let function_name = String::new_from_utf8_literal_with_type::<5, 5>(
            self.isolate,
            Ptr::new(rt::literal(b"send\0")),
            NewStringType::Internalized,
        );
        check!(
            Ptr::to(&mut context.global().set(context, Local::from_local(function_name), function)).from_just_move(),
            c"context->Global()->Set(context, function_name, function).FromJust()"
        );
        self.context.reset_with_isolate_persistent_base(self.isolate, global_context.cast());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(INSPECTOR_CLIENT_VTABLE));
        'body: {
            // The InspectorClient is stack-allocated in run_main_isolate(). Async tasks
            // (e.g. WebAssembly compilation) may outlive that frame and later invoke
            // `send()` in the old context. Clear the raw pointer we stashed in the
            // context's embedder data so those calls fail safely instead of touching
            // dead stack memory.
            if self.isolate.is_null() {
                break 'body;
            }
            let _scope = rt::scoped(HandleScope::new(self.isolate));
            let context = self.context.get(self.isolate);
            context.set_aligned_pointer_in_embedder_data_v2_void(
                INSPECTOR_CLIENT_INDEX as i32,
                Ptr::null(),
                INSPECTOR_CLIENT_TAG,
            );
        }
        self.context.destroy();
        self.session.destroy::<(), (), (), ()>();
        self.inspector.destroy::<(), (), (), ()>();
        self.channel.destroy::<(), (), (), ()>();
        V8InspectorClient::destroy(self);
    }

    #[inline]
    pub unsafe fn run_message_loop_on_pause(&self, context_group_id: i32) {
        rt::object!(allow_script = AllowJavascriptExecutionScope::construct(self.isolate));
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        rt::object!(try_catch = TryCatch::construct(self.isolate));
        let callback_name = String::new_from_utf8_literal_with_type::<23, 23>(
            self.isolate,
            Ptr::new(rt::literal(b"handleInspectorMessage\0")),
            NewStringType::Internalized,
        );
        let context = self.context.get(self.isolate);
        let mut callback = Local::<Value>::new();
        if !context.global().get(context, Local::from_local(callback_name)).to_local(callback.p()) {
            return;
        }
        if !callback.is_function() {
            return;
        }
        // Running the message loop below may trigger the execution of a stackless
        // GC. We need to override the embedder stack state, to force scanning the
        // stack, if this happens.
        let heap = self.isolate.cast::<isolate::Isolate>().heap_mut();
        rt::object!(
            stack_scanning_scope = EmbedderStackStateScope::construct(
                heap,
                EmbedderStackStateOrigin::ExplicitInvocation,
                EmbedderStackState::MayContainHeapPointers
            )
        );
        try_catch.set_verbose(true);
        self.m().is_paused = true;
        while self.is_paused {
            use_2!(Use::new(Ptr::to(&mut callback.as_function().call(
                context,
                Local::<Value>::from_local_primitive(undefined(self.isolate)),
                0,
                Ptr::null()
            ))));
            if try_catch.has_caught() {
                self.m().is_paused = false;
            }
        }
    }

    #[inline]
    pub unsafe fn quit_message_loop_on_pause(&self) { self.m().is_paused = false; }

    #[inline]
    pub unsafe fn get_session(context: Local<Context>) -> Ptr<V8InspectorSession> {
        let inspector_client = context
            .get_aligned_pointer_from_embedder_data(INSPECTOR_CLIENT_INDEX as i32, INSPECTOR_CLIENT_TAG)
            .cast::<Self>();
        if !inspector_client.is_null() { inspector_client.session.get() } else { Ptr::null() }
    }

    #[inline]
    // DCHECK(isolate);
    // DCHECK_EQ(CONTEXT_GROUP_ID, group_id);
    pub unsafe fn ensure_default_context_in_group(&self, group_id: i32) -> Local<Context> {
        self.context.get(self.isolate)
    }

    #[inline]
    pub unsafe fn send_inspector_message(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = isolate.get_current_context();
        Ptr::to(&mut info.get_return_value()).set_local(undefined(isolate));
        let mut message = Local::<String>::new();
        if !info.index(0).to_string(context).to_local(message.p()) {
            return;
        }
        let session = Self::get_session(context);
        if session.is_null() {
            return;
        }
        let length = message.length() as u32;
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[u16; 0]>, u16>,
            buffer = UniquePtrArray::<DefaultDeleteArray<[u16; 0]>, u16>::with_ptr(
                rt::operator_new_array(rt::array_size::<u16>(length as usize, 0)).cast()
            )
        );
        message.write(isolate, 0, length, buffer.get(), WriteFlags::NONE as i32);
        let message_view = StringView::with_characters_u16(buffer.get(), length as usize);
        {
            rt::object!(seal_handle_scope = SealHandleScope::construct(isolate));
            session.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(message_view, StringView::new());
        }
        Ptr::to(&mut info.get_return_value()).set_local(true_(isolate));
    }

    pub unsafe fn send_inspector_message_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::send_inspector_message(Ptr::new(p0))
    }

    pub const CONTEXT_GROUP_ID: i32 = 1;
}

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
    pub deep_serialize: unsafe fn(
        *mut InspectorClient,
        usize,
        i32,
        usize,
    ) -> unique_ptr<DeepSerializationResult, default_delete<DeepSerializationResult>>,
    pub value_subtype: unsafe fn(*mut InspectorClient, usize) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    pub description_for_value_subtype:
        unsafe fn(*mut InspectorClient, usize, usize) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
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
    pub resource_name_to_url:
        unsafe fn(*mut InspectorClient, *const StringView) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    pub generate_unique_id: unsafe fn(*mut InspectorClient) -> isize,
    pub dispatch_error: unsafe fn(*mut InspectorClient, usize, usize, usize),
}

impl rt::Destroy for InspectorClient {
    #[inline(always)]
    unsafe fn destroy(this: *mut InspectorClient) { InspectorClient::destroy(&*this) }
}

pub static INSPECTOR_CLIENT_VTABLE: rt::Const<(rt::VTable<InspectorClientVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InspectorClientVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_message_loop_on_pause: |p0, p1| unsafe { (*p0).run_message_loop_on_pause(p1) },
        run_message_loop_on_instrumentation_pause: |p0, p1| unsafe {
            Ptr::new(p0 as *mut V8InspectorClient).run_message_loop_on_instrumentation_pause(p1)
        },
        quit_message_loop_on_pause: |p0| unsafe { (*p0).quit_message_loop_on_pause() },
        run_if_waiting_for_debugger: |p0, p1| unsafe {
            Ptr::new(p0 as *mut V8InspectorClient).run_if_waiting_for_debugger(p1)
        },
        mute_metrics: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).mute_metrics(p1) },
        unmute_metrics: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).unmute_metrics(p1) },
        begin_user_gesture: |p0| unsafe { Ptr::new(p0 as *mut V8InspectorClient).begin_user_gesture() },
        end_user_gesture: |p0| unsafe { Ptr::new(p0 as *mut V8InspectorClient).end_user_gesture() },
        deep_serialize: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut V8InspectorClient).deep_serialize(rt::same_bytes(p1), p2, rt::same_bytes(p3))
        },
        value_subtype: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).value_subtype(rt::same_bytes(p1)) },
        description_for_value_subtype: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut V8InspectorClient).description_for_value_subtype(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        is_inspectable_heap_object: |p0, p1| unsafe {
            Ptr::new(p0 as *mut V8InspectorClient).is_inspectable_heap_object(rt::same_bytes(p1))
        },
        ensure_default_context_in_group: |p0, p1| unsafe { (*p0).ensure_default_context_in_group(p1) },
        begin_ensure_all_contexts_in_group: |p0, p1| unsafe {
            Ptr::new(p0 as *mut V8InspectorClient).begin_ensure_all_contexts_in_group(p1)
        },
        end_ensure_all_contexts_in_group: |p0, p1| unsafe {
            Ptr::new(p0 as *mut V8InspectorClient).end_ensure_all_contexts_in_group(p1)
        },
        install_additional_command_line_api: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut V8InspectorClient)
                .install_additional_command_line_api(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        console_api_message: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
            Ptr::new(p0 as *mut V8InspectorClient).console_api_message(
                p1,
                p2,
                Ptr::new(p3),
                Ptr::new(p4),
                p5,
                p6,
                Ptr::new(p7),
            )
        },
        console_api_message_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
            Ptr::new(p0 as *mut V8InspectorClient).console_api_message_i32(
                p1,
                p2,
                p3,
                Ptr::new(p4),
                Ptr::new(p5),
                p6,
                p7,
                Ptr::new(p8),
            )
        },
        memory_info: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut V8InspectorClient).memory_info(Ptr::new(p1), rt::same_bytes(p2))
        },
        console_time: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut V8InspectorClient).console_time(Ptr::new(p1), rt::same_bytes(p2))
        },
        console_time_end: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut V8InspectorClient).console_time_end(Ptr::new(p1), rt::same_bytes(p2))
        },
        console_time_stamp: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut V8InspectorClient).console_time_stamp(Ptr::new(p1), rt::same_bytes(p2))
        },
        console_time_stamp_with_args: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut V8InspectorClient).console_time_stamp_with_args(
                Ptr::new(p1),
                rt::same_bytes(p2),
                Ptr::new(p3),
            )
        },
        console_clear: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).console_clear(p1) },
        current_time_ms: |p0| unsafe { Ptr::new(p0 as *mut V8InspectorClient).current_time_ms() },
        start_repeating_timer: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut V8InspectorClient).start_repeating_timer(p1, p2, Ptr::new(p3))
        },
        cancel_timer: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).cancel_timer(Ptr::new(p1)) },
        can_execute_scripts: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).can_execute_scripts(p1) },
        max_async_call_stack_depth_changed: |p0, p1| unsafe {
            Ptr::new(p0 as *mut V8InspectorClient).max_async_call_stack_depth_changed(p1)
        },
        resource_name_to_url: |p0, p1| unsafe {
            Ptr::new(p0 as *mut V8InspectorClient).resource_name_to_url(Ptr::new(p1))
        },
        generate_unique_id: |p0| unsafe { Ptr::new(p0 as *mut V8InspectorClient).generate_unique_id() },
        dispatch_error: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut V8InspectorClient).dispatch_error(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
    },
},));

impl SourceGroup {
    pub unsafe fn destroy(&self) {
        if !self.thread.is_null() {
            self.thread.delete();
        }
        self.m().thread = Ptr::null();
        self.done_semaphore.destroy();
        self.next_semaphore.destroy();
    }
}

pub unsafe fn ends_with(input: Ptr<i8>, suffix: Ptr<i8>) -> bool {
    let input_length: usize = rt::strlen(input);
    let suffix_length: usize = rt::strlen(suffix);
    if suffix_length <= input_length {
        return strcmp(input.add(input_length).offset((suffix_length as isize).wrapping_neg()).raw(), suffix.raw())
            == 0;
    }
    false
}

pub unsafe fn add_bundle_module(isolate: Ptr<Isolate>, name: Ptr<string>, content: Ptr<string>) -> bool {
    {
        rt::object!(
            lock_guard = ParkedMutexGuard::construct(
                isolate.cast::<isolate::Isolate>().main_thread_local_isolate(),
                BUNDLE_MODULE_FILES_MUTEX.p().pointer::<8>()
            )
        );
        if BUNDLE_MODULE_FILES.p().emplace_string(name, content).second {
            return true;
        }
    }
    print_str(print_string(print_str(cout.p(), c"Error: Duplicate bundle module: ".p()), name), c"\n".p());
    false
}

pub static BUNDLE_MARKER_PREFIX: rt::Const<[i8; 14]> = rt::Const::new(rt::chars(b"// JS_BUNDLE_"));

pub static BUNDLE_SCRIPT_MARKER: rt::Const<[i8; 20]> = rt::Const::new(rt::chars(b"// JS_BUNDLE_SCRIPT"));

/// One part of a bundle: the marker line (without the line break) and the
/// content up to the next marker.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BundlePart {
    pub header: string,
    pub content: string,
}

impl BundlePart {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { header: string::new_move(other.header.p()), content: string::new_move(other.content.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.content.destroy();
        self.header.destroy();
    }
}

rt::forward!(BundlePart as NewWithZone<Ptr<BundlePart>, false, (), (), (), false>: new(other: Ptr<BundlePart>) -> Self = Self::new_move);

impl rt::Destroy for BundlePart {
    #[inline(always)]
    unsafe fn destroy(this: *mut BundlePart) { BundlePart::destroy(&*this) }
}

/// Splits a bundle into its parts. Returns false if the content is not a bundle.
pub unsafe fn split_bundle(content: Ptr<string>, parts: Ptr<vector<BundlePart, allocator<BundlePart>>>) -> bool {
    // Find the first // JS_BUNDLE_ comment. It's either
    // "// JS_BUNDLE_SCRIPT", "// JS_BUNDLE_MODULE:filename.mjs", or "//
    // JS_BUNDLE_MODULE_ENTRYPOINT". Then find either the end of the file, or the
    // next // JS_BUNDLE_ comment. Between those locations, we have our file (or
    // module).
    rt::scoped!(
        string,
        marker_prefix = string::with_value(BUNDLE_MARKER_PREFIX.p().cast(), rt::zeroed!(allocator<i8>))
    );
    let mut pos: usize = 0;
    // Skip whitespace and comments before the first marker.
    while pos < content.length() {
        if isspace(*content.index(pos) as i32) != 0 {
            pos += 1;
            continue;
        }
        if pos.wrapping_add(2) <= content.length() && *content.index(pos) as u8 == b'/' {
            if *content.index(pos.wrapping_add(1)) as u8 == b'/' {
                // Check if it's a marker.
                if content.compare_usize(pos, marker_prefix.length(), marker_prefix.p()) == 0 {
                    break;
                }
                // Skip single line comment.
                pos = content.find_2(b'\n' as i8, pos);
                if pos == usize::MAX {
                    return false;
                }
                pos = pos.wrapping_add(1);
                continue;
            } else if *content.index(pos.wrapping_add(1)) as u8 == b'*' {
                // Skip multi-line comment.
                pos = content.find_str(c"*/".p(), pos.wrapping_add(2));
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
    if pos >= content.length() {
        return false;
    }
    while pos < content.length() {
        // We expect a marker at pos.
        if content.compare_usize(pos, marker_prefix.length(), marker_prefix.p()) != 0 {
            break;
        }
        let nl_pos = content.find_2(b'\n' as i8, pos);
        rt::scoped!(string, header = string::new());
        if nl_pos == usize::MAX {
            {
                rt::object!(string, t = content.substr(pos, usize::MAX));
                header.assign_move(t);
            }
            pos = content.length();
        } else {
            {
                rt::object!(string, t = content.substr(pos, nl_pos.wrapping_sub(pos)));
                header.assign_move(t);
            }
            if !header.empty() && *header.back_mut() == 13 {
                header.pop_back();
            }
            pos = nl_pos.wrapping_add(1);
        }
        // Find the next marker.
        let next_marker = content.find(marker_prefix.p(), pos);
        let part_end: usize = if next_marker == usize::MAX { content.length() } else { next_marker };
        {
            rt::temp!(t, BundlePart);
            parts.push_back_move_2({
                let v = t.p();
                v.m().header = string::new_move(header.p());
                content.substr(v.content.p(), pos, part_end.wrapping_sub(pos));
                t.live()
            });
        }
        pos = part_end;
    }
    true
}

pub unsafe fn try_execute_bundle(
    isolate: Ptr<Isolate>,
    content: Ptr<string>,
    file_name: Local<String>,
    out_success: Ptr<bool>,
) -> bool {
    // We first gather all scripts and modules, and then execute the scripts and
    // the module entrypoints in order.
    rt::scoped!(vector<BundlePart, allocator<BundlePart>>, parts = vector::<BundlePart, allocator<BundlePart>>::new());
    if !split_bundle(content, parts.p()) {
        return false;
    }
    rt::scoped!(
        string,
        script_marker = string::with_value(BUNDLE_SCRIPT_MARKER.p().cast(), rt::zeroed!(allocator<i8>))
    );
    rt::scoped!(
        string,
        module_marker_prefix = string::with_value(c"// JS_BUNDLE_MODULE:".p(), rt::zeroed!(allocator<i8>))
    );
    rt::scoped!(
        string,
        entrypoint_marker_prefix =
            string::with_value(c"// JS_BUNDLE_MODULE_ENTRYPOINT".p(), rt::zeroed!(allocator<i8>))
    );
    rt::scoped!(vector<ExecutionItem, allocator<ExecutionItem>>, execution_order = vector::<ExecutionItem, allocator<ExecutionItem>>::new());
    for part in rt::each(parts.begin_mut().__i, parts.end_mut().__i) {
        let header = part.header.p();
        let part_content = part.content.p();
        if crate::lib::string::eq(header, script_marker.p()) {
            execution_order.push_back_move_2(Ptr::to(
                &mut rt::scoped(ExecutionItem {
                    type_: ExecutionItemType::Script,
                    content_or_name: string::new_copy(part_content),
                })
                .0,
            ));
        } else if header.starts_with(module_marker_prefix.to_basic_string_view()) {
            rt::object!(string, mut m_name = header.substr(module_marker_prefix.length(), usize::MAX));
            rt::local!(normalized_name, string);
            {
                rt::object!(string, t = get_working_directory());
                normalize_module_specifier(normalized_name, m_name.p(), t);
            }
            let _normalized_name = rt::guard(normalized_name);
            if !add_bundle_module(isolate, normalized_name, part_content) {
                *out_success.m() = false;
                return true;
            }
        } else if header.starts_with(entrypoint_marker_prefix.to_basic_string_view()) {
            rt::scoped!(string, m_name = string::new());
            if header.length() > entrypoint_marker_prefix.length()
                && *header.index(entrypoint_marker_prefix.length()) as u8 == b':'
            {
                rt::object!(string, t = header.substr(entrypoint_marker_prefix.length().wrapping_add(1), usize::MAX));
                m_name.assign_move(t);
            } else {
                let v = *BUNDLE_ANON_MODULE_COUNTER.p();
                *BUNDLE_ANON_MODULE_COUNTER.p().m() = v.wrapping_add(1);
                rt::temp!(t, string);
                to_string(t.p().raw(), v);
                rt::object!(string, t_2 = add_str(c"entrypoint_".p(), t.live()));
                rt::object!(string, t_3 = add_string(t_2, c".mjs".p()));
                m_name.assign_move(t_3);
            }
            rt::local!(normalized_name, string);
            {
                rt::object!(string, t = get_working_directory());
                normalize_module_specifier(normalized_name, m_name.p(), t);
            }
            let _normalized_name = rt::guard(normalized_name);
            if !add_bundle_module(isolate, normalized_name, part_content) {
                *out_success.m() = false;
                return true;
            }
            execution_order.push_back_move_2(Ptr::to(
                &mut rt::scoped(ExecutionItem {
                    type_: ExecutionItemType::ModuleEntrypoint,
                    content_or_name: string::new_copy(normalized_name),
                })
                .0,
            ));
        } else {
            print_str(print_string(print_str(cout.p(), c"Warning: Unknown bundle marker: ".p()), header), c"\n".p());
        }
    }
    // Second pass: Execution
    for item in rt::each(execution_order.begin_mut().__i, execution_order.end_mut().__i) {
        Shell::set_script_executed();
        if matches!(item.type_, ExecutionItemType::Script) {
            let source =
                Ptr::to(&mut String::new_from_utf8(isolate, item.content_or_name.c_str(), NewStringType::Normal, -1))
                    .to_local_checked();
            if !Shell::execute_source(
                isolate,
                Ptr::to(&mut ShellSource::from_string(source)),
                file_name,
                ReportExceptions::ReportExceptions,
                Ptr::null(),
            ) {
                *out_success.m() = false;
            }
        } else if matches!(item.type_, ExecutionItemType::ModuleEntrypoint) {
            if !Shell::execute_module(isolate, item.content_or_name.c_str()) {
                *out_success.m() = false;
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
    pub content_or_name: string,
}

impl ExecutionItem {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { type_: other.type_, content_or_name: string::new_move(other.content_or_name.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.content_or_name.destroy(); }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExecutionItemType {
    Script,
    ModuleEntrypoint,
}

impl rt::Destroy for ExecutionItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExecutionItem) { ExecutionItem::destroy(&*this) }
}

rt::forward!(ExecutionItem as NewWithZone<Ptr<ExecutionItem>, false, (), (), (), false>: new(other: Ptr<ExecutionItem>) -> Self = Self::new_move);

impl SourceGroup {
    /// For --bundle-reprl: reads the script parts of the bundle file of this
    /// group. Returns false and prints an error if the group does not have
    /// exactly one bundle file with only script parts.
    pub unsafe fn read_bundle_reprl_scripts(&self, scripts: Ptr<vector<string, allocator<string>>>) -> bool {
        let mut file_name: Ptr<i8> = Ptr::null();
        let mut i = self.begin_offset;
        while i < self.end_offset {
            'next: {
                let arg = *self.argv.offset(i as isize);
                if arg.is_null() {
                    break 'next;
                }
                if strcmp(arg.raw(), c"-e".as_ptr()) == 0
                    || strcmp(arg.raw(), c"--module".as_ptr()) == 0
                    || strcmp(arg.raw(), c"--json".as_ptr()) == 0
                {
                    rt::printf(c"Error: --bundle-reprl does not support %s\n".p(), rt::va!(arg));
                    return false;
                }
                // Ignore other options. They have been parsed already.
                if *arg.add(0) as u8 == b'-' {
                    break 'next;
                }
                if !file_name.is_null() {
                    rt::printf(c"Error: --bundle-reprl needs exactly one bundle file\n".p(), rt::va!());
                    return false;
                }
                file_name = arg;
            }
            i += 1;
        }
        if file_name.is_null() {
            rt::printf(c"Error: --bundle-reprl needs exactly one bundle file\n".p(), rt::va!());
            return false;
        }
        rt::object!(OptionalStringBasicString, content = Shell::read_file_to_string(file_name));
        if !content.to_bool() {
            rt::printf(c"Error reading '%s'\n".p(), rt::va!(file_name));
            return false;
        }
        rt::scoped!(vector<BundlePart, allocator<BundlePart>>, parts = vector::<BundlePart, allocator<BundlePart>>::new());
        if !split_bundle((*content).deref_mut(), parts.p()) {
            rt::printf(c"Error: '%s' is not a bundle\n".p(), rt::va!(file_name));
            return false;
        }
        for part in rt::each(parts.begin_mut().__i, parts.end_mut().__i) {
            if !eq_str(part.header.p(), BUNDLE_SCRIPT_MARKER.p().cast()) {
                rt::printf(
                    c"Error: --bundle-reprl supports only %s parts, not: %s\n".p(),
                    rt::va!(BUNDLE_SCRIPT_MARKER.p().cast::<i8>(), part.header.c_str()),
                );
                return false;
            }
            scripts.push_back(part.content.p());
        }
        true
    }

    /// Returns true on success, false if an uncaught exception was thrown.
    pub unsafe fn execute(&self, isolate: Ptr<Isolate>) -> bool {
        let mut success = true;
        let mut i = self.begin_offset;
        'outer: while i < self.end_offset {
            'next: {
                let mut arg = *self.argv.offset(i as isize);
                if arg.is_null() {
                    break 'next;
                }
                // When we hit -C, switch to the new CWD and stay there
                if i == SHELL_OPTIONS.post_filtering_cwd_index {
                    {
                        rt::object!(string, t = SHELL_OPTIONS.cwd.to_string());
                        Shell::change_working_directory(t, true);
                    }
                    break 'next;
                }
                if strcmp(arg.raw(), c"-e".as_ptr()) == 0 && i.wrapping_add(1) < self.end_offset {
                    // Execute argument given to -e option directly.
                    let _handle_scope = rt::scoped(HandleScope::new(isolate));
                    let file_name = String::new_from_utf8_literal_with_type::<8, 8>(
                        isolate,
                        Ptr::new(rt::literal(b"unnamed\0")),
                        NewStringType::Normal,
                    );
                    let mut source = Ptr::to(&mut String::new_from_utf8(
                        isolate,
                        *self.argv.offset(i.wrapping_add(1) as isize),
                        NewStringType::Normal,
                        -1,
                    ))
                    .to_local_checked();
                    Shell::set_script_executed();
                    if !Shell::execute_source(
                        isolate,
                        Ptr::to(&mut ShellSource::from_string(source)),
                        file_name,
                        ReportExceptions::ReportExceptions,
                        Ptr::null(),
                    ) {
                        success = false;
                        break 'outer;
                    }
                    i = i.wrapping_add(1);
                    break 'next;
                } else if ends_with(arg, c".mjs".p()) {
                    Shell::set_script_executed();
                    if !Shell::execute_module(isolate, arg) {
                        success = false;
                        break 'outer;
                    }
                    break 'next;
                } else if strcmp(arg.raw(), c"--module".as_ptr()) == 0 && i.wrapping_add(1) < self.end_offset {
                    // Treat the next file as a module.
                    i = i.wrapping_add(1);
                    arg = *self.argv.offset(i as isize);
                    Shell::set_script_executed();
                    if !Shell::execute_module(isolate, arg) {
                        success = false;
                        break 'outer;
                    }
                    break 'next;
                } else if strcmp(arg.raw(), c"--json".as_ptr()) == 0 && i.wrapping_add(1) < self.end_offset {
                    // Treat the next file as a JSON file.
                    i = i.wrapping_add(1);
                    arg = *self.argv.offset(i as isize);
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
                let file_name =
                    Ptr::to(&mut String::new_from_utf8(isolate, arg, NewStringType::Normal, -1)).to_local_checked();
                if SHELL_OPTIONS.bundle.to_bool() {
                    let mut source = Local::<String>::new();
                    if !Shell::read_file_isolate(isolate, arg, true).to_local(source.p()) {
                        rt::printf(c"Error reading '%s'\n".p(), rt::va!(arg));
                        OS::exit_process(1);
                    }
                    Shell::set_script_executed();
                    Shell::update_script_size(source.length());
                    let mut handled_as_bundle = false;
                    rt::object!(utf8 = Utf8Value::construct(isolate, Local::from_local(source)));
                    rt::scoped!(
                        string,
                        content =
                            string::with_value_and_n((*utf8).deref_mut(), utf8.length(), rt::zeroed!(allocator<i8>))
                    );
                    if try_execute_bundle(isolate, content.p(), file_name, success.p()) {
                        handled_as_bundle = true;
                        if !success {
                            break 'outer;
                        }
                    }
                    if !handled_as_bundle
                        && !Shell::execute_source(
                            isolate,
                            Ptr::to(&mut ShellSource::from_string(source)),
                            file_name,
                            ReportExceptions::ReportExceptions,
                            Ptr::null(),
                        )
                    {
                        success = false;
                        break 'outer;
                    }
                } else {
                    Shell::set_script_executed();
                    if !Shell::execute_source(
                        isolate,
                        Ptr::to(&mut ShellSource::from_file(arg)),
                        file_name,
                        ReportExceptions::ReportExceptions,
                        Ptr::null(),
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
    pub unsafe fn construct(&self, group: Ptr<SourceGroup>) {
        Thread::construct(self, Ptr::to(&mut get_thread_options(c"IsolateThread".p())));
        self.m().vptr = Ptr::new(rt::table!(SOURCE_GROUP_ISOLATE_THREAD_VTABLE));
        self.m().group = group;
    }
}

impl SourceGroup {
    pub unsafe fn execute_in_thread(&self) {
        rt::object!(CreateParams, create_params = get_default_isolate_create_params());
        let mut isolate = Isolate::make(create_params);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
            let console = make_garbage_collected_4::<D8Console, _, _>(
                isolate.get_cpp_heap().get_allocation_handle(),
                isolate.p(),
            );
            Shell::initialize(isolate, console, false);
            rt::object!(data = PerIsolateData::construct(isolate));
            let mut i: i32 = 0;
            while i < SHELL_OPTIONS.stress_runs.to_value() {
                self.next_semaphore
                    .parked_wait_local_isolate(isolate.cast::<isolate::Isolate>().main_thread_local_isolate());
                if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&self.terminate) {
                    break;
                }
                {
                    rt::scoped!(Global<Context>, global_context = Global::<Context>::new());
                    let _scope = rt::scoped(HandleScope::new(isolate));
                    let mut context = Local::<Context>::new();
                    if !Shell::create_evaluation_context(isolate).to_local(context.p()) {
                        rt::dcheck!(isolate.is_execution_terminating());
                        break;
                    }
                    global_context.reset_with_isolate(isolate, context.p());
                    rt::object!(realm_scope = RealmScope::construct(isolate, global_context.p()));
                    rt::object!(
                        inspector_client = InspectorClient::construct(
                            isolate,
                            global_context.p(),
                            SHELL_OPTIONS.enable_inspector.to_bool()
                        )
                    );
                    // We cannot use a Context::Scope here, as it keeps a local handle to
                    // the context and SourceGroup::execute may execute a non-nestable
                    // task, e.g. a stackless GC.
                    global_context.get(isolate).enter();
                    self.execute(isolate);
                    global_context.get(isolate).exit();
                    Shell::finish_executing(isolate, global_context.p());
                }
                Shell::collect_garbage(isolate);
                self.done_semaphore.signal();
                i += 1;
            }
            Shell::reset_on_profile_end_listener(isolate);
        }
        notify_isolate_shutdown(*G_DEFAULT_PLATFORM.p(), isolate);
        isolate.dispose();
    }

    pub unsafe fn start_execute_in_thread(&self) {
        if self.thread.is_null() {
            let p = rt::operator_new(size_of::<SourceGroupIsolateThread>()).cast::<SourceGroupIsolateThread>();
            p.construct(self.p());
            self.m().thread = p.cast();
            check!(self.thread.start(), c"thread_->Start()");
        }
        self.next_semaphore.signal();
    }

    pub unsafe fn wait_for_thread(&self, parked: Ptr<ParkedScope>) {
        if self.thread.is_null() {
            return;
        }
        self.done_semaphore.parked_wait(parked);
    }

    pub unsafe fn join_thread(&self, parked: Ptr<ParkedScope>) {
        if self.thread.is_null() {
            return;
        }
        self.terminate.assign(true);
        self.next_semaphore.signal();
        self.thread.join();
        if !self.thread.is_null() {
            self.thread.delete();
        }
        self.m().thread = Ptr::null();
    }
}

impl SerializationDataQueue {
    pub unsafe fn enqueue(&self, mut data: unique_ptr<SerializationData, default_delete<SerializationData>>) {
        let _data = rt::guard(data.p());
        let _lock_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.data.push_back(data.p());
    }

    pub unsafe fn dequeue(
        &self,
        out_data: Ptr<unique_ptr<SerializationData, default_delete<SerializationData>>>,
    ) -> bool {
        out_data.reset::<(), (), (), ()>(Ptr::null());
        let _lock_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.data.empty() {
            return false;
        }
        out_data.assign_move::<(), (), ()>(self.data.index_mut(0));
        self.data.erase(__wrap_iter::from_ptr(self.data.begin_mut()));
        true
    }

    pub unsafe fn is_empty(&self) -> bool {
        let _lock_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.data.empty()
    }

    pub unsafe fn clear(&self) {
        let _lock_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.data.clear_2();
    }
}

impl Worker {
    pub unsafe fn construct(&self, parent_isolate: Ptr<Isolate>, script: Ptr<i8>) {
        *self.p().cast::<enable_shared_from_this<Self>>().m() = enable_shared_from_this::new();
        self.out_semaphore.construct(0);
        self.out_queue.construct();
        self.m().thread = Ptr::null();
        self.m().script = str_dup(script);
        self.m().state = AtomicWorkerState::new();
        self.m().is_joined = false;
        self.started_semaphore.construct(0);
        self.m().task_runner = <shared_ptr<TaskRunner>>::new();
        self.worker_mutex.construct();
        self.m().isolate = Ptr::null();
        self.m().parent_isolate = parent_isolate;
        self.m().parent_task_runner = G_PLATFORM.p().get_foreground_task_runner(parent_isolate);
        self.m().context = Global::<Context>::new();
        AtomicBaseFalse::<WorkerState, __cxx_atomic_base_impl<WorkerState>>::store(
            &self.state,
            WorkerState::Ready,
            MEMORY_ORDER_SEQ_CST,
        );
    }

    pub unsafe fn destroy(&self) {
        check!(
            matches!(
                AtomicBaseFalse::<WorkerState, __cxx_atomic_base_impl<WorkerState>>::load(
                    &self.state,
                    MEMORY_ORDER_SEQ_CST
                ),
                WorkerState::Terminated
            ),
            c"state_.load() == State::kTerminated"
        );
        rt::dcheck!(self.isolate.is_null());
        if !self.thread.is_null() {
            self.thread.delete();
        }
        self.m().thread = Ptr::null();
        if !self.script.is_null() {
            rt::operator_delete_array(self.script.cast::<rt::c_void>());
        }
        self.m().script = Ptr::null();
        self.context.destroy();
        self.parent_task_runner.destroy();
        self.worker_mutex.destroy();
        self.task_runner.destroy();
        self.started_semaphore.destroy();
        self.out_queue.destroy();
        self.out_semaphore.destroy();
        enable_shared_from_this::<Self>::destroy(self);
    }

    pub unsafe fn is_running(&self) -> bool {
        matches!(
            AtomicBaseFalse::<WorkerState, __cxx_atomic_base_impl<WorkerState>>::load(
                &self.state,
                MEMORY_ORDER_SEQ_CST
            ),
            WorkerState::Running
        )
    }

    /// Start running the given worker in another thread.
    pub unsafe fn start_worker_thread(
        requester: Ptr<Isolate>,
        mut worker: shared_ptr<Self>,
        priority: ThreadPriority,
    ) -> bool {
        let _worker = rt::guard(worker.p());
        let mut expected = WorkerState::Ready;
        check!(
            AtomicBaseFalse::<WorkerState, __cxx_atomic_base_impl<WorkerState>>::compare_exchange_strong(
                &worker.state,
                expected.p(),
                WorkerState::PrepareRunning,
                MEMORY_ORDER_SEQ_CST
            ),
            c"worker->state_.compare_exchange_strong(expected, State::kPrepareRunning)"
        );
        let thread = rt::operator_new(size_of::<WorkerThread>()).cast::<WorkerThread>();
        thread.construct(shared_ptr::new_copy(worker), priority);
        worker.m().thread = thread.base.base.p();
        if !thread.start() {
            // If starting the thread fails, we must clean up the thread object and
            // clear worker->thread. Otherwise, the strong reference cycle (Worker <->
            // WorkerThread) prevents the Worker shared_ptr from being freed, leaking
            // script and the Worker instance.
            // If starting succeeds, this cycle is resolved in WorkerThread::Run().
            worker.m().thread = Ptr::null();
            AtomicBaseFalse::<WorkerState, __cxx_atomic_base_impl<WorkerState>>::store(
                &worker.state,
                WorkerState::Terminated,
                MEMORY_ORDER_SEQ_CST,
            );
            if !thread.is_null() {
                thread.delete();
            }
            return false;
        }
        // Wait until the worker is ready to receive messages.
        worker
            .started_semaphore
            .parked_wait_local_isolate(requester.cast::<isolate::Isolate>().main_thread_local_isolate());
        Shell::add_running_worker(shared_ptr::new_move(worker.p()));
        true
    }
}

impl WorkerThread {
    pub unsafe fn run(&self) {
        // Prevent a lifetime cycle from Worker -> WorkerThread -> Worker.
        // We must clear the worker field of the thread, but we keep the
        // worker alive via a stack root until the thread finishes execution
        // and removes itself from the running set. Thereafter the only
        // remaining reference can be from a JavaScript object via a Managed.
        rt::scoped!(shared_ptr<Worker>, worker = shared_ptr::new_move(self.worker.p()));
        self.worker.assign_move(Ptr::to(&mut rt::scoped(<shared_ptr<Worker>>::from_ptrrtcvoid(Ptr::null())).0));
        worker.execute_in_thread();
        // Hand over our reference, so that it is dropped while holding the
        // workers_mutex (see Shell::remove_running_worker). The Worker (and
        // therefore this WorkerThread) may be deleted by this call, so `this` must
        // not be accessed afterwards.
        Shell::remove_running_worker(shared_ptr::new_move(worker.p()));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessMessageTask {
    pub base: CancelableTask,
    pub worker: shared_ptr<Worker>,
    pub data: unique_ptr<SerializationData, default_delete<SerializationData>>,
}

rt::derives!(ProcessMessageTask, base: CancelableTask);

impl ProcessMessageTask {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PROCESS_MESSAGE_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(PROCESS_MESSAGE_TASK_VTABLE, 1));
        self.data.destroy::<(), (), (), ()>();
        self.worker.destroy();
        CancelableTask::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        task_manager: Ptr<CancelableTaskManager>,
        mut worker: shared_ptr<Worker>,
        mut data: unique_ptr<SerializationData, default_delete<SerializationData>>,
    ) {
        let _worker = rt::guard(worker.p());
        let _data = rt::guard(data.p());
        CancelableTask::construct_from_cancelable_task_manager(self, task_manager);
        self.m().vptr = Ptr::new(rt::table!(PROCESS_MESSAGE_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(PROCESS_MESSAGE_TASK_VTABLE, 1));
        self.m().worker = shared_ptr::new_copy(worker);
        self.m().data = unique_ptr::new_move(data.p());
    }

    #[inline]
    pub unsafe fn run_internal(&self) { self.worker.process_message(unique_ptr::new_move(self.data.p())); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessMessageTaskVtable {
    pub destroy: unsafe fn(*mut ProcessMessageTask),
    pub delete: unsafe fn(*mut ProcessMessageTask),
    pub run: unsafe fn(*mut ProcessMessageTask),
    pub run_internal: unsafe fn(*mut ProcessMessageTask),
}

pub static PROCESS_MESSAGE_TASK_VTABLE: rt::Const<(rt::VTable<ProcessMessageTaskVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: ProcessMessageTaskVtable {
                destroy: |p0| unsafe { (*p0).destroy() },
                delete: |p0| unsafe {
                    (*p0).destroy();
                    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
                },
                run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
                run_internal: |p0| unsafe { (*p0).run_internal() },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(ProcessMessageTask, base.base_task) as isize),
            type_info: ptr::null(),
            slots: TaskVtable {
                destroy: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(ProcessMessageTask, base.base_task))
                        .cast::<ProcessMessageTask>()
                        .destroy()
                },
                delete: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(ProcessMessageTask, base.base_task))
                        .cast::<ProcessMessageTask>()
                        .destroy();
                    rt::operator_delete(
                        Ptr::new(p0 as *mut u8)
                            .sub(offset_of!(ProcessMessageTask, base.base_task))
                            .cast::<rt::c_void>(),
                    );
                },
                run: |p0| unsafe {
                    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
                },
            },
        },
    ));

impl Worker {
    /// Post a message to the worker. The worker will take ownership of the
    /// SerializationData. This function should only be called by the thread that
    /// created the Worker.
    pub unsafe fn post_message(&self, mut data: unique_ptr<SerializationData, default_delete<SerializationData>>) {
        let _data = rt::guard(data.p());
        let _lock_guard = rt::scoped(MutexGuard::new(self.worker_mutex.p()));
        if !self.is_running() {
            return;
        }
        let p = rt::operator_new(size_of::<ProcessMessageTask>()).cast::<ProcessMessageTask>();
        p.construct(self.task_manager, self.shared_from_this(), unique_ptr::new_move(data.p()));
        rt::scoped!(unique_ptr<Task, default_delete<Task>>, task = unique_ptr::<Task, default_delete<Task>>::with_ptr(p.base_task.p()));
        self.task_runner.post_non_nestable_task(
            unique_ptr::new_move(task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_5_VALUE.p() }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateTask {
    pub base: CancelableTask,
    pub worker: shared_ptr<Worker>,
}

rt::derives!(TerminateTask, base: CancelableTask);

impl TerminateTask {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TERMINATE_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(TERMINATE_TASK_VTABLE, 1));
        self.worker.destroy();
        CancelableTask::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, task_manager: Ptr<CancelableTaskManager>, mut worker: shared_ptr<Worker>) {
        let _worker = rt::guard(worker.p());
        CancelableTask::construct_from_cancelable_task_manager(self, task_manager);
        self.m().vptr = Ptr::new(rt::table!(TERMINATE_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(TERMINATE_TASK_VTABLE, 1));
        self.m().worker = shared_ptr::new_copy(worker);
    }

    #[inline]
    pub unsafe fn run_internal(&self) {
        let mut expected = WorkerState::Terminating;
        check!(
            AtomicBaseFalse::<WorkerState, __cxx_atomic_base_impl<WorkerState>>::compare_exchange_strong(
                &self.worker.state,
                expected.p(),
                WorkerState::Terminated,
                MEMORY_ORDER_SEQ_CST
            ),
            c"worker_->state_.compare_exchange_strong(expected, Worker::State::kTerminated)"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateTaskVtable {
    pub destroy: unsafe fn(*mut TerminateTask),
    pub delete: unsafe fn(*mut TerminateTask),
    pub run: unsafe fn(*mut TerminateTask),
    pub run_internal: unsafe fn(*mut TerminateTask),
}

pub static TERMINATE_TASK_VTABLE: rt::Const<(rt::VTable<TerminateTaskVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: TerminateTaskVtable {
                destroy: |p0| unsafe { (*p0).destroy() },
                delete: |p0| unsafe {
                    (*p0).destroy();
                    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
                },
                run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
                run_internal: |p0| unsafe { (*p0).run_internal() },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(TerminateTask, base.base_task) as isize),
            type_info: ptr::null(),
            slots: TaskVtable {
                destroy: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(TerminateTask, base.base_task))
                        .cast::<TerminateTask>()
                        .destroy()
                },
                delete: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(TerminateTask, base.base_task))
                        .cast::<TerminateTask>()
                        .destroy();
                    rt::operator_delete(
                        Ptr::new(p0 as *mut u8).sub(offset_of!(TerminateTask, base.base_task)).cast::<rt::c_void>(),
                    );
                },
                run: |p0| unsafe {
                    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
                },
            },
        },
    ));

impl Worker {
    /// Synchronously retrieve messages from the worker's outgoing message queue.
    /// If there is no message in the queue, block until a message is available.
    /// If there are no messages in the queue and the worker is no longer running,
    /// return nullptr.
    /// This function should only be called by the thread that created the Worker.
    pub unsafe fn get_message(
        &self,
        requester: Ptr<Isolate>,
    ) -> unique_ptr<SerializationData, default_delete<SerializationData>> {
        let mut result = unique_ptr::<SerializationData, default_delete<SerializationData>>::new();
        let _result = rt::guard(result.p());
        while !self.out_queue.dequeue(result.p()) {
            // If the worker is no longer running, and there are no messages in the
            // queue, don't expect any more messages from it.
            if !self.is_running() {
                // Do try to read one more message from the queue though, in case a
                // message was posted between the previous Dequeue and the is_running()
                // check.
                self.out_queue.dequeue(result.p());
                break;
            }
            self.out_semaphore
                .parked_wait_local_isolate(requester.cast::<isolate::Isolate>().main_thread_local_isolate());
        }
        core::mem::forget(_result);
        result
    }

    /// Synchronously retrieve messages from the worker's outgoing message queue.
    /// If there is no message in the queue, or the worker is no longer running,
    /// return nullptr.
    /// This function should only be called by the thread that created the Worker.
    pub unsafe fn try_get_message(&self) -> unique_ptr<SerializationData, default_delete<SerializationData>> {
        rt::scoped!(unique_ptr<SerializationData, default_delete<SerializationData>>, result = unique_ptr::<SerializationData, default_delete<SerializationData>>::new());
        if !self.out_queue.dequeue(result.p()) {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        unique_ptr::new_move(result.p())
    }

    /// Terminate and join the thread.
    /// This function can be called by any thread.
    pub unsafe fn terminate_and_wait_for_thread(&self, parked: Ptr<ParkedScope>) {
        self.terminate();
        {
            let _lock_guard = rt::scoped(MutexGuard::new(self.worker_mutex.p()));
            // Prevent double-joining.
            if self.is_joined {
                return;
            }
            self.m().is_joined = true;
        }
        self.thread.join();
    }

    /// Terminate the worker's event loop. Messages from the worker that have been
    /// queued can still be read via get_message().
    /// This function can be called by any thread.
    pub unsafe fn terminate(&self) {
        let _lock_guard = rt::scoped(MutexGuard::new(self.worker_mutex.p()));
        let mut expected = WorkerState::Running;
        if !AtomicBaseFalse::<WorkerState, __cxx_atomic_base_impl<WorkerState>>::compare_exchange_strong(
            &self.state,
            expected.p(),
            WorkerState::Terminating,
            MEMORY_ORDER_SEQ_CST,
        ) {
            return;
        }
        let p = rt::operator_new(size_of::<TerminateTask>()).cast::<TerminateTask>();
        p.construct(self.task_manager, self.shared_from_this());
        rt::scoped!(unique_ptr<Task, default_delete<Task>>, task = unique_ptr::<Task, default_delete<Task>>::with_ptr(p.base_task.p()));
        self.task_runner.post_task(
            unique_ptr::new_move(task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_6_VALUE.p() }),
        );
        // Also schedule an interrupt in case the worker is running code and never
        // returning to the event queue. Since we checked the state before, and we are
        // holding the {worker_mutex}, it's safe to access the isolate.
        self.isolate.terminate_execution();
    }

    /// Enters State::Terminated for the Worker and resets the task runner.
    pub unsafe fn enter_terminated_state(&self) {
        let _lock_guard = rt::scoped(MutexGuard::new(self.worker_mutex.p()));
        AtomicBaseFalse::<WorkerState, __cxx_atomic_base_impl<WorkerState>>::store(
            &self.state,
            WorkerState::Terminated,
            MEMORY_ORDER_SEQ_CST,
        );
        check!(!self.is_running(), c"!is_running()");
        self.task_runner.reset();
        self.m().task_manager = Ptr::null();
    }

    pub unsafe fn process_message(&self, mut data: unique_ptr<SerializationData, default_delete<SerializationData>>) {
        let _data = rt::guard(data.p());
        if !self.is_running() {
            return;
        }
        rt::dcheck!(!self.isolate.is_null());
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let context = self.context.get(self.isolate);
        rt::object!(context_scope = ContextScope::construct(context));
        let global = context.global();
        // Get the message handler.
        let maybe_onmessage = global.get(
            context,
            Local::from_local(String::new_from_utf8_literal_with_type::<10, 10>(
                self.isolate,
                Ptr::new(rt::literal(b"onmessage\0")),
                NewStringType::Internalized,
            )),
        );
        let mut onmessage = Local::<Value>::new();
        if !maybe_onmessage.to_local(onmessage.p()) || !onmessage.is_function() {
            return;
        }
        let onmessage_fun = onmessage.as_function();
        rt::object!(try_catch = TryCatch::construct(self.isolate));
        try_catch.set_verbose(true);
        let mut value = Local::<Value>::new();
        if Shell::deserialize_value(self.isolate, unique_ptr::new_move(data.p())).to_local(value.p()) {
            rt::dcheck!(!self.isolate.is_execution_terminating());
            let event = Object::make(self.isolate);
            event
                .create_data_property(
                    context,
                    Local::from_local(String::new_from_utf8_literal_with_type::<5, 5>(
                        self.isolate,
                        Ptr::new(rt::literal(b"data\0")),
                        NewStringType::Internalized,
                    )),
                    value,
                )
                .to_checked();
            let mut argv: [Local<Value>; 1] = [Local::<Value>::from_local_object(event)];
            onmessage_fun.call(context, Local::from_local_object(global), 1, argv.p().cast());
        }
        if self.isolate.is_execution_terminating() {
            // Re-schedule an interrupt in case the worker is going to run more code
            // and never return to the event queue.
            self.isolate.terminate_execution();
        }
    }

    pub unsafe fn process_messages(&self) {
        let i_isolate = self.isolate.cast::<isolate::Isolate>();
        rt::object!(saved_context = SaveAndSwitchContext::construct(i_isolate, Tagged::new()));
        rt::object!(shs = SealHandleScope::construct(self.isolate));
        rt::object!(try_catch = TryCatch::construct(self.isolate));
        try_catch.set_verbose(true);
        while self.is_running()
            && pump_message_loop(*G_DEFAULT_PLATFORM.p(), self.isolate, MessageLoopBehavior::WaitForWork)
        {
            if try_catch.has_caught() {
                return;
            }
            if self.is_running() {
                MicrotasksScope::perform_checkpoint(self.isolate);
            }
        }
    }

    pub unsafe fn set_current_worker(worker: Ptr<Self>) {
        check_null!(*CURRENT_WORKER.p(), c"(current_worker_) == nullptr");
        *CURRENT_WORKER.p().m() = worker;
    }
}

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const WORKER_TAG: u16 = 8;

impl Worker {
    /// Returns the Worker instance for this thread.
    pub unsafe fn get_current_worker() -> Ptr<Self> { *CURRENT_WORKER.p() }

    pub unsafe fn execute_in_thread(&self) {
        rt::object!(CreateParams, create_params = get_default_isolate_create_params());
        self.m().isolate = Isolate::make(create_params);
        // Make the Worker instance available to the whole thread.
        Self::set_current_worker(self.p());
        self.task_runner.assign_move(Ptr::to(
            &mut rt::scoped((*G_DEFAULT_PLATFORM.p()).get_foreground_task_runner(self.isolate)).0,
        ));
        self.m().task_manager = self.isolate.cast::<isolate::Isolate>().cancelable_task_manager();
        let mut expected = WorkerState::PrepareRunning;
        check!(
            AtomicBaseFalse::<WorkerState, __cxx_atomic_base_impl<WorkerState>>::compare_exchange_strong(
                &self.state,
                expected.p(),
                WorkerState::Running,
                MEMORY_ORDER_SEQ_CST
            ),
            c"state_.compare_exchange_strong(expected, State::kRunning)"
        );
        // The Worker is now ready to receive messages.
        self.started_semaphore.signal();
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate));
            let console = make_garbage_collected_4::<D8Console, _, _>(
                self.isolate.get_cpp_heap().get_allocation_handle(),
                self.isolate.p(),
            );
            Shell::initialize(self.isolate, console, false);
            rt::object!(data = PerIsolateData::construct(self.isolate));
            check!(self.context.is_empty(), c"context_.IsEmpty()");
            {
                let _scope = rt::scoped(HandleScope::new(self.isolate));
                let mut context = Local::<Context>::new();
                if Shell::create_evaluation_context(self.isolate).to_local(context.p()) {
                    self.context.reset_with_isolate(self.isolate, context.p());
                    check!(!self.context.is_empty(), c"!context_.IsEmpty()");
                }
            }
            if !self.context.is_empty() {
                {
                    rt::object!(realm_scope = RealmScope::construct(self.isolate, self.context.p()));
                    let mut success: bool = {
                        let _scope = rt::scoped(HandleScope::new(self.isolate));
                        let mut context = self.context.get(self.isolate);
                        rt::object!(context_scope = ContextScope::construct(context));
                        let global = context.global();
                        let this_value = Local::<Value>::from_local_external(External::make(
                            self.isolate,
                            self.p().cast(),
                            WORKER_TAG,
                        ));
                        let postmessage_fun_template = FunctionTemplate::make(
                            self.isolate,
                            Some(Self::post_message_out_plain),
                            Local::<Data>::from_local_value(this_value),
                            Local::new(),
                            0,
                            ConstructorBehavior::Allow,
                            SideEffectType::HasSideEffect,
                            Ptr::null(),
                            0,
                            0,
                            0,
                        );
                        let mut postmessage_fun = Local::<Function>::new();
                        if postmessage_fun_template.get_function(context).to_local(postmessage_fun.p()) {
                            Ptr::to(&mut global.set(
                                context,
                                Local::from_local(String::new_from_utf8_literal_with_type::<12, 12>(
                                    self.isolate,
                                    Ptr::new(rt::literal(b"postMessage\0")),
                                    NewStringType::Internalized,
                                )),
                                Local::from_local_function(postmessage_fun),
                            ))
                            .from_just_move();
                        }
                        let close_fun_template = FunctionTemplate::make(
                            self.isolate,
                            Some(Self::close_plain),
                            Local::<Data>::from_local_value(this_value),
                            Local::new(),
                            0,
                            ConstructorBehavior::Allow,
                            SideEffectType::HasSideEffect,
                            Ptr::null(),
                            0,
                            0,
                            0,
                        );
                        let mut close_fun = Local::<Function>::new();
                        if close_fun_template.get_function(context).to_local(close_fun.p()) {
                            Ptr::to(&mut global.set(
                                context,
                                Local::from_local(String::new_from_utf8_literal_with_type::<6, 6>(
                                    self.isolate,
                                    Ptr::new(rt::literal(b"close\0")),
                                    NewStringType::Internalized,
                                )),
                                Local::from_local_function(close_fun),
                            ))
                            .from_just_move();
                        }
                        let import_scripts_fun_template = FunctionTemplate::make(
                            self.isolate,
                            Some(Self::import_scripts_plain),
                            Local::<Data>::from_local_value(this_value),
                            Local::new(),
                            0,
                            ConstructorBehavior::Allow,
                            SideEffectType::HasSideEffect,
                            Ptr::null(),
                            0,
                            0,
                            0,
                        );
                        let mut import_scripts_fun = Local::<Function>::new();
                        if import_scripts_fun_template.get_function(context).to_local(import_scripts_fun.p()) {
                            Ptr::to(&mut global.set(
                                context,
                                Local::from_local(String::new_from_utf8_literal_with_type::<14, 14>(
                                    self.isolate,
                                    Ptr::new(rt::literal(b"importScripts\0")),
                                    NewStringType::Internalized,
                                )),
                                Local::from_local_function(import_scripts_fun),
                            ))
                            .from_just_move();
                        }
                        // First run the script
                        let file_name = String::new_from_utf8_literal_with_type::<8, 8>(
                            self.isolate,
                            Ptr::new(rt::literal(b"unnamed\0")),
                            NewStringType::Normal,
                        );
                        let source =
                            Ptr::to(&mut String::new_from_utf8(self.isolate, self.script, NewStringType::Normal, -1))
                                .to_local_checked();
                        Shell::execute_source(
                            self.isolate,
                            Ptr::to(&mut ShellSource::from_string(source)),
                            file_name,
                            ReportExceptions::ReportExceptions,
                            Ptr::null(),
                        )
                    };
                    if !Shell::finish_executing(self.isolate, self.context.p()) {
                        success = false;
                    }
                    if success {
                        let handler_present: bool = {
                            let _scope = rt::scoped(HandleScope::new(self.isolate));
                            let mut context = self.context.get(self.isolate);
                            rt::object!(context_scope = ContextScope::construct(context));
                            let global = context.global();
                            // Check that there's a message handler
                            let maybe_onmessage = global.get(
                                context,
                                Local::from_local(String::new_from_utf8_literal_with_type::<10, 10>(
                                    self.isolate,
                                    Ptr::new(rt::literal(b"onmessage\0")),
                                    NewStringType::Internalized,
                                )),
                            );
                            let mut onmessage = Local::<Value>::new();
                            maybe_onmessage.to_local(onmessage.p()) && onmessage.is_function()
                        };
                        if handler_present {
                            // Now wait for messages.
                            self.process_messages();
                        }
                    }
                }
                Shell::collect_garbage(self.isolate);
            }
            self.enter_terminated_state();
            Shell::reset_on_profile_end_listener(self.isolate);
            self.context.reset();
            notify_isolate_shutdown(*G_DEFAULT_PLATFORM.p(), self.isolate);
        }
        self.isolate.dispose();
        self.m().isolate = Ptr::null();
        // Post nullptr to wake the thread waiting on get_message() if there is one.
        self.out_queue.enqueue(unique_ptr::from_ptrrtcvoid(Ptr::null()));
        self.out_semaphore.signal();
        // Also post an cleanup task to the parent isolate, so that it sees that this
        // worker is terminated and can clean it up in a thread-safe way.
        rt::temp!(t, shared_ptr<Self>);
        rt::temp!(t_2, unique_ptr<CleanUpWorkerTask, default_delete<CleanUpWorkerTask>>);
        self.parent_task_runner.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr::<CleanUpWorkerTask>({
                let p = self.parent_isolate.p();
                *t.p().m() = self.shared_from_this();
                let a = t.live();
                *t_2.p().m() = make_unique_with_args_ref::<_, _, _, shared_ptr<Self>>(*p, a);
                t_2.live()
            }),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2_VALUE.p() }),
        );
    }

    pub unsafe fn post_message_out(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if info.length() < 1 {
            throw_error::<17, 17>(isolate, Ptr::new(rt::literal(b"Invalid argument\0")));
            return;
        }
        let message = info.index(0);
        let transfer: Local<Value> = if info.length() >= 2 { info.index(1) } else { undefined(isolate).as_value() };
        rt::scoped!(unique_ptr<SerializationData, default_delete<SerializationData>>, data = Shell::serialize_value(isolate, message, transfer));
        if data.to_bool() {
            // DCHECK(info.DataV2().As<Value>()->is_external());
            let this_value = info.data_v2().as_external();
            let worker = this_value.value(WORKER_TAG).cast::<Self>();
            worker.out_queue.enqueue(unique_ptr::new_move(data.p()));
            worker.out_semaphore.signal();
            rt::temp!(t, shared_ptr<Self>);
            rt::temp!(t_2, unique_ptr<CheckMessageFromWorkerTask, default_delete<CheckMessageFromWorkerTask>>);
            worker.parent_task_runner.post_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr::<CheckMessageFromWorkerTask>({
                    let p = worker.parent_isolate.p();
                    *t.p().m() = worker.shared_from_this();
                    let a = t.live();
                    *t_2.p().m() = make_unique_with_args_ref::<_, _, _, shared_ptr<Self>>(*p, a);
                    t_2.live()
                }),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_4_VALUE.p() }),
            );
        }
    }

    pub unsafe fn import_scripts(info: Ptr<FunctionCallbackInfo<Value>>) { Shell::execute_file(info); }

    pub unsafe fn close(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        // DCHECK(info.DataV2().As<Value>()->is_external());
        let this_value = info.data_v2().as_external();
        let worker = this_value.value(WORKER_TAG).cast::<Self>();
        worker.terminate();
    }
}

/// Match `arg` against `flag`, normalizing '_' to '-' and accepting both '-'
/// and '--' for long flags (as well as "--nofoo" for "--no-foo"), matching
/// FlagList::set_flags_from_command_line. Returns a pointer to the remainder of
/// `arg` after the matched flag name, or nullptr on mismatch.
pub unsafe fn match_flag_prefix(mut arg: Ptr<i8>, mut flag: Ptr<i8>) -> Ptr<i8> {
    if arg.is_null() || *arg.add(0) as u8 != b'-' {
        return Ptr::null();
    }
    rt::dcheck!(b'-' == *flag.add(0) as u8);
    flag = flag.add(1);
    arg = arg.add(1);
    let normalize_char = |ch: i8| if ch as u8 == b'_' { b'-' as i8 } else { ch };
    if *flag as u8 == b'-' {
        flag = flag.add(1);
        // The "--" end-of-options separator requires a second '-'.
        if *flag == 0 {
            return if *arg as u8 == b'-' { arg.add(1) } else { Ptr::null() };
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
            if normalize_char(*arg) as u8 == b'-' {
                arg = arg.add(1);
            }
        }
    }
    rt::dcheck!(0 != *flag);
    // Match the remaining characters, normalizing '_' in `arg` to '-'.
    while *flag != 0 {
        rt::dcheck!(b'_' != *flag as u8);
        if normalize_char(*arg) != *flag {
            return Ptr::null();
        }
        flag = flag.add(1);
        arg = arg.add(1);
    }
    arg
}

pub unsafe fn flag_matches(flag: Ptr<i8>, arg: Ptr<Ptr<i8>>, keep_flag: KeepFlag) -> bool {
    let rest = match_flag_prefix(*arg, flag);
    if !rest.is_null() && *rest == 0 {
        if !*keep_flag.to_ref() {
            *arg.m() = Ptr::null();
        }
        return true;
    }
    false
}

pub unsafe fn flag_with_arg_matches(
    flag: Ptr<i8>,
    flag_value: Ptr<Ptr<i8>>,
    argc: i32,
    argv: Ptr<Ptr<i8>>,
    i: Ptr<i32>,
    keep_flag: KeepFlag,
) -> bool {
    let rest = match_flag_prefix(*argv.offset(*i as isize), flag);
    if !rest.is_null() {
        // Match against --flag=value
        if *rest as u8 == b'=' {
            *flag_value.m() = rest.add(1);
            if !*keep_flag.to_ref() {
                *argv.offset(*i as isize).m() = Ptr::null();
            }
            return true;
        }
        // Match against --flag value
        if *rest == 0 {
            check_lt!(*i, argc.wrapping_sub(1), c"*i < argc - 1");
            if !*keep_flag.to_ref() {
                *argv.offset(*i as isize).m() = Ptr::null();
            }
            *i.m() = (*i).wrapping_add(1);
            *flag_value.m() = *argv.offset(*i as isize);
            if !*keep_flag.to_ref() {
                *argv.offset(*i as isize).m() = Ptr::null();
            }
            return true;
        }
    }
    *flag_value.m() = Ptr::null();
    false
}

pub unsafe fn report_flag_warning(format: Ptr<i8>, va_: rt::Varargs) {
    OS::print_error(c"Warning: ".p(), rt::va!());
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(args.p().cast::<rt::VaList>(), va_);
    OS::v_print_error(format, args.p().cast());
    OS::print_error(c"\n".p(), rt::va!());
}

impl Shell {
    pub unsafe fn set_options(mut argc: i32, argv: Ptr<Ptr<i8>>) -> bool {
        V8_FLAGS.flag_processing_mode.overwrite(c"abort-on-error".p());
        SHELL_OPTIONS.d8_path.assign(*argv.add(0));
        let mut disallow_unsafe_flags = false;
        let mut disallow_developer_only_features = false;
        let mut flag_processing_mode_explicitly_set = false;
        let mut i: i32 = 0;
        'outer: while i < argc {
            'next: {
                let mut flag_value: Ptr<i8> = Ptr::null();
                if flag_matches(c"--".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    i = i.wrapping_add(1);
                    while i < argc {
                        SHELL_OPTIONS.arguments.push_back_copy(*argv.offset(i as isize));
                        *argv.offset(i as isize).m() = Ptr::null();
                        i = i.wrapping_add(1);
                    }
                    break 'outer;
                } else if flag_matches(c"--no-arguments".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.include_arguments.assign(false);
                } else if flag_matches(c"--simulate-errors".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.simulate_errors.assign(true);
                } else if flag_with_arg_matches(
                    c"--flag-processing-mode".p(),
                    flag_value.p(),
                    argc,
                    argv,
                    i.p(),
                    KeepFlag::new(true),
                ) {
                    if !flag_processing_mode_explicitly_set {
                        flag_processing_mode_explicitly_set = true;
                        if strcmp(flag_value.raw(), c"exit-on-error".as_ptr()) == 0 {
                            *CHECK_D8_FLAG_CONTRADICTIONS.p().m() = true;
                            *EXIT_ON_FLAG_CONTRADICTIONS.p().m() = true;
                        } else if strcmp(flag_value.raw(), c"ignore-contradictions".as_ptr()) == 0 {
                            *CHECK_D8_FLAG_CONTRADICTIONS.p().m() = false;
                            *EXIT_ON_FLAG_CONTRADICTIONS.p().m() = false;
                        } else if strcmp(flag_value.raw(), c"abort-on-error".as_ptr()) == 0 {
                            *CHECK_D8_FLAG_CONTRADICTIONS.p().m() = true;
                            *EXIT_ON_FLAG_CONTRADICTIONS.p().m() = false;
                        }
                    }
                    // LINT.IfChange(FuzzingImplications)
                } else if flag_matches(c"--fuzzing".p(), argv.offset(i as isize), KeepFlag::new(true))
                    || flag_matches(c"--sandbox-fuzzing".p(), argv.offset(i as isize), KeepFlag::new(true))
                    || flag_matches(c"--sandbox-trap-fuzzing".p(), argv.offset(i as isize), KeepFlag::new(true))
                    || flag_matches(
                        c"--allow-natives-for-differential-fuzzing".p(),
                        argv.offset(i as isize),
                        KeepFlag::new(true),
                    )
                {
                    // Match --fuzzing and all V8 flags that imply --fuzzing. V8 flag
                    // implications are only processed later in V8::Initialize(), so we need
                    // to manually mirror those implications (including --fuzzing implying
                    // --disallow-unsafe-flags) here for d8 option processing.
                    V8_FLAGS.fuzzing.set(true);
                    disallow_unsafe_flags = true;
                    if !flag_processing_mode_explicitly_set {
                        *CHECK_D8_FLAG_CONTRADICTIONS.p().m() = false;
                    }
                    // LINT.ThenChange(/src/flags/flag-definitions.h:FuzzingImplications)
                } else if flag_matches(c"--run-as-security-poc".p(), argv.offset(i as isize), KeepFlag::new(true))
                    || flag_matches(c"--run-as-sandbox-security-poc".p(), argv.offset(i as isize), KeepFlag::new(true))
                {
                    // Setting the security poc flag automatically also sets the flag
                    // processing mode. We cannot use a regular implication on V8 flags here
                    // as we want to prevent --fuzzing or other --flag-processing-mode to
                    // override any behavior here.
                    flag_processing_mode_explicitly_set = true;
                    *CHECK_D8_FLAG_CONTRADICTIONS.p().m() = true;
                    *EXIT_ON_FLAG_CONTRADICTIONS.p().m() = true;
                    // Flag implications are only processed much later, so we need to manually
                    // establish this link here.
                    disallow_unsafe_flags = true;
                    disallow_developer_only_features = true;
                    V8_FLAGS.flag_processing_mode.set(c"exit-on-error".p());
                    // We require `--run-as-security-poc`or `--run-as-sandbox-security-poc` as
                    // first parameter to set the flag processing modes properly. The
                    // configuration then consistently bails out with exit(-1) for flag
                    // contradictions.
                    if i != 1 {
                        report_flag_error(c"Flag '%s' must be the first parameter.".p(), *argv.offset(i as isize));
                    }
                } else if flag_matches(c"--disallow-unsafe-flags".p(), argv.offset(i as isize), KeepFlag::new(true)) {
                    disallow_unsafe_flags = true;
                } else if flag_matches(
                    c"--disallow-developer-only-features".p(),
                    argv.offset(i as isize),
                    KeepFlag::new(true),
                ) {
                    disallow_developer_only_features = true;
                } else if flag_matches(c"--version".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    rt::printf(c"V8 version %s\n".p(), rt::va!(v8_initialization::V8::get_version()));
                    OS::exit_process(0);
                } else if flag_matches(c"--shell".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.interactive_shell.assign(true);
                } else if flag_matches(c"--test".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.p().m().test_shell = true;
                } else if flag_matches(c"--no-test".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.p().m().test_shell = false;
                } else if flag_matches(c"--send-idle-notification".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.send_idle_notification.assign(true);
                } else if flag_matches(c"--invoke-weak-callbacks".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.invoke_weak_callbacks.assign(true);
                    // TODO(v8:3351): Invoking weak callbacks does not always collect all
                    // available garbage.
                    SHELL_OPTIONS.send_idle_notification.assign(true);
                } else if flag_matches(c"--omit-quit".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.omit_quit.assign(true);
                } else if flag_matches(
                    c"--no-wait-for-background-tasks".p(),
                    argv.offset(i as isize),
                    KeepFlag::new(false),
                ) {
                    // TODO(herhut) Remove this flag once wasm compilation is fully
                    // isolate-independent.
                    SHELL_OPTIONS.wait_for_background_tasks.assign(false);
                } else if flag_matches(c"-f".p(), argv.offset(i as isize), KeepFlag::new(true)) {
                    // Ignore any -f flags for compatibility with other stand-alone
                    // JavaScript engines.
                    break 'next;
                } else if flag_with_arg_matches(c"-C".p(), flag_value.p(), argc, argv, i.p(), KeepFlag::new(true)) {
                    if SHELL_OPTIONS.cwd.was_specified() {
                        fatal!(c"Only one -C option is allowed.");
                    }
                    SHELL_OPTIONS.cwd.assign_string(Ptr::to(
                        &mut rt::scoped(string::with_value(flag_value, rt::zeroed!(allocator<i8>))).0,
                    ));
                    if flag_value == *argv.offset(i as isize) {
                        // Clear the separate path arg to simplify late -C checks.
                        *argv.offset(i as isize).m() = Ptr::null();
                    }
                } else if flag_matches(
                    c"--ignore-unhandled-promises".p(),
                    argv.offset(i as isize),
                    KeepFlag::new(false),
                ) {
                    SHELL_OPTIONS.ignore_unhandled_promises.assign(true);
                } else if flag_matches(c"--throws".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.expected_to_throw.assign(true);
                } else if flag_matches(c"--no-fail".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.no_fail.assign(true);
                } else if flag_matches(c"--dump-counters".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.dump_counters.assign(true);
                } else if flag_matches(c"--dump-counters-nvp".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.dump_counters_nvp.assign(true);
                } else if flag_matches(c"--dump-system-memory-stats".p(), argv.offset(i as isize), KeepFlag::new(false))
                {
                    SHELL_OPTIONS.dump_system_memory_stats.assign(true);
                } else if flag_with_arg_matches(
                    c"--icu-data-file".p(),
                    flag_value.p(),
                    argc,
                    argv,
                    i.p(),
                    KeepFlag::new(false),
                ) {
                    SHELL_OPTIONS.icu_data_file.assign(flag_value);
                } else if flag_with_arg_matches(
                    c"--icu-locale".p(),
                    flag_value.p(),
                    argc,
                    argv,
                    i.p(),
                    KeepFlag::new(false),
                ) {
                    SHELL_OPTIONS.icu_locale.assign(flag_value);
                } else if flag_with_arg_matches(
                    c"--snapshot-blob".p(),
                    flag_value.p(),
                    argc,
                    argv,
                    i.p(),
                    KeepFlag::new(false),
                ) {
                    SHELL_OPTIONS.snapshot_blob.assign(flag_value);
                } else if flag_matches(c"--cache".p(), argv.offset(i as isize), KeepFlag::new(false))
                    || flag_with_arg_matches(c"--cache".p(), flag_value.p(), argc, argv, i.p(), KeepFlag::new(false))
                {
                    if flag_value.is_null() || strcmp(flag_value.raw(), c"code".as_ptr()) == 0 {
                        SHELL_OPTIONS.compile_options.assign(ScriptCompiler::NO_COMPILE_OPTIONS);
                        SHELL_OPTIONS.code_cache_options.assign(CodeCacheOptions::ProduceCache);
                    } else if strcmp(flag_value.raw(), c"none".as_ptr()) == 0 {
                        SHELL_OPTIONS.compile_options.assign(ScriptCompiler::NO_COMPILE_OPTIONS);
                        SHELL_OPTIONS.code_cache_options.assign(CodeCacheOptions::NoProduceCache);
                    } else if strcmp(flag_value.raw(), c"after-execute".as_ptr()) == 0 {
                        SHELL_OPTIONS.compile_options.assign(ScriptCompiler::NO_COMPILE_OPTIONS);
                        SHELL_OPTIONS.code_cache_options.assign(CodeCacheOptions::ProduceCacheAfterExecute);
                    } else if strcmp(flag_value.raw(), c"full-code-cache".as_ptr()) == 0 {
                        SHELL_OPTIONS.compile_options.assign(ScriptCompiler::EAGER_COMPILE);
                        SHELL_OPTIONS.code_cache_options.assign(CodeCacheOptions::ProduceCache);
                    } else {
                        rt::fprintf(*stderr.p(), c"Unknown option to --cache.\n".p(), rt::va!());
                        return false;
                    }
                } else if flag_matches(c"--streaming-compile".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.streaming_compile.assign(true);
                } else if flag_matches(c"--no-streaming-compile".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.streaming_compile.assign(false);
                } else if flag_matches(c"--enable-tracing".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.trace_enabled.assign(true);
                } else if flag_with_arg_matches(
                    c"--trace-path".p(),
                    flag_value.p(),
                    argc,
                    argv,
                    i.p(),
                    KeepFlag::new(false),
                ) {
                    SHELL_OPTIONS.trace_path.assign(flag_value);
                } else if flag_with_arg_matches(
                    c"--trace-config".p(),
                    flag_value.p(),
                    argc,
                    argv,
                    i.p(),
                    KeepFlag::new(false),
                ) {
                    SHELL_OPTIONS.trace_config.assign(flag_value);
                } else if flag_matches(c"--enable-inspector".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    rt::fprintf(*stderr.p(), c"Warning: --enable-inspector is deprecated (see http://crbug.com/573042262).\nPlease use inspector tests (test/inspector/) instead.\n".p(), rt::va!());
                    SHELL_OPTIONS.enable_inspector.assign(true);
                } else if flag_with_arg_matches(c"--lcov".p(), flag_value.p(), argc, argv, i.p(), KeepFlag::new(false))
                {
                    SHELL_OPTIONS.lcov_file.assign(flag_value);
                } else if flag_matches(
                    c"--scope-linux-perf-to-mark-measure".p(),
                    argv.offset(i as isize),
                    KeepFlag::new(false),
                ) {
                    SHELL_OPTIONS.scope_linux_perf_to_mark_measure.assign(true);
                } else if flag_with_arg_matches(
                    c"--perf-ctl-fd".p(),
                    flag_value.p(),
                    argc,
                    argv,
                    i.p(),
                    KeepFlag::new(false),
                ) {
                    SHELL_OPTIONS.perf_ctl_fd.assign(atoi(flag_value.raw()));
                } else if flag_with_arg_matches(
                    c"--perf-ack-fd".p(),
                    flag_value.p(),
                    argc,
                    argv,
                    i.p(),
                    KeepFlag::new(false),
                ) {
                    SHELL_OPTIONS.perf_ack_fd.assign(atoi(flag_value.raw()));
                } else if flag_matches(
                    c"--disable-in-process-stack-traces".p(),
                    argv.offset(i as isize),
                    KeepFlag::new(false),
                ) {
                    SHELL_OPTIONS.disable_in_process_stack_traces.assign(true);
                } else if flag_with_arg_matches(
                    c"--read-from-tcp-port".p(),
                    flag_value.p(),
                    argc,
                    argv,
                    i.p(),
                    KeepFlag::new(false),
                ) {
                    SHELL_OPTIONS.read_from_tcp_port.assign(atoi(flag_value.raw()));
                } else if flag_matches(c"--enable-os-system".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.enable_os_system.assign(true);
                } else if flag_matches(c"--no-apply-priority".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.apply_priority.assign(false);
                } else if flag_with_arg_matches(
                    c"--thread-pool-size".p(),
                    flag_value.p(),
                    argc,
                    argv,
                    i.p(),
                    KeepFlag::new(false),
                ) {
                    let requested_size = atoi(flag_value.raw());
                    let clamped_size: i32 = rt::clamp(requested_size, 0i32, 16i32);
                    if clamped_size != requested_size {
                        report_flag_warning(
                            c"clamping --thread-pool-size from %d to %d".p(),
                            rt::va!(requested_size, clamped_size),
                        );
                    }
                    SHELL_OPTIONS.thread_pool_size.assign(clamped_size);
                } else if flag_matches(c"--no-can-block".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.can_block.assign(false);
                } else if flag_matches(c"--stress-delay-tasks".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    // Delay execution of tasks by 0-100ms randomly (based on --random-seed).
                    SHELL_OPTIONS.stress_delay_tasks.assign(true);
                } else if flag_matches(c"--cpu-profiler".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.cpu_profiler.assign(true);
                } else if flag_matches(c"--cpu-profiler-print".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.cpu_profiler.assign(true);
                    SHELL_OPTIONS.cpu_profiler_print.assign(true);
                } else if flag_matches(c"--stress-deserialize".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.stress_deserialize.assign(true);
                } else if flag_matches(c"--compile-only".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.compile_only.assign(true);
                } else if flag_with_arg_matches(
                    c"--repeat-compile".p(),
                    flag_value.p(),
                    argc,
                    argv,
                    i.p(),
                    KeepFlag::new(false),
                ) {
                    SHELL_OPTIONS.repeat_compile.assign(atoi(flag_value.raw()));
                } else if flag_with_arg_matches(
                    c"--max-serializer-memory".p(),
                    flag_value.p(),
                    argc,
                    argv,
                    i.p(),
                    KeepFlag::new(false),
                ) {
                    // Value is expressed in MB.
                    SHELL_OPTIONS.max_serializer_memory.assign(atoi(flag_value.raw()).wrapping_mul(MB) as usize);
                } else if flag_matches(c"--bundle".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.bundle.assign(true);
                } else if flag_matches(c"--bundle-reprl".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.bundle_reprl.assign(true);
                } else if flag_matches(
                    c"--no-fuzzy-module-file-extensions".p(),
                    argv.offset(i as isize),
                    KeepFlag::new(false),
                ) {
                    rt::dcheck!(SHELL_OPTIONS.fuzzy_module_file_extensions.to_bool());
                    SHELL_OPTIONS.fuzzy_module_file_extensions.assign(false);
                } else if flag_matches(c"--wasm-trap-handler".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.wasm_trap_handler.assign(true);
                } else if flag_matches(c"--no-wasm-trap-handler".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.wasm_trap_handler.assign(false);
                } else if flag_matches(c"--expose-fast-api".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.expose_fast_api.assign(true);
                } else if flag_matches(c"--dispose-at-exit".p(), argv.offset(i as isize), KeepFlag::new(false)) {
                    SHELL_OPTIONS.dispose_at_exit.assign(true);
                }
            }
            i = i.wrapping_add(1);
        }
        rt::dcheck!(SHELL_OPTIONS.num_isolates != 0);
        let usage = c"Synopsis:\n  shell [options] [--shell] [<file>...]\n  d8 [options] [-e <string>] [--shell] [--module|] <file>...]\n\n  -e        execute a string in V8\n  --shell   run an interactive JavaScript shell\n  --module  execute a file as a JavaScript module\n  --version print V8 version and exit\n  -C        set the current working directory before executing subsequent files\n".p();
        V8_FLAGS.is_standalone_d8_shell.set(true);
        let argc_with_v8_flags = argc;
        FlagList::set_flags_from_command_line(argc.p(), argv, true, HelpOptions::new(ExitBehavior::Exit, usage));
        if argc != argc_with_v8_flags {
            SHELL_OPTIONS.dispose_at_exit.overwrite(true);
        }
        FlagList::resolve_contradictions_when_fuzzing();
        let handle_unsafe_d8_flag = ShellSetOptionsClosure { disallow_unsafe_flags: disallow_unsafe_flags.p() };
        // The flags below represent known unsafe configurations. They are blocked by
        // --disallow-unsafe-flags or marked as test_only_unsafe to mitigate spurious
        // reports due to invalid flag combinations/values. To prevent AI agents
        // and/or fuzzers from using a new unsafe flag, add it to the list below.
        handle_unsafe_d8_flag.call(SHELL_OPTIONS.p().trace_enabled.p());
        handle_unsafe_d8_flag.call(SHELL_OPTIONS.p().trace_config.p());
        handle_unsafe_d8_flag.call(SHELL_OPTIONS.p().trace_path.p());
        // Inspector security bugs must be shown through the embedder (i.e. Chrome,
        // or content_shell).
        handle_unsafe_d8_flag.call(SHELL_OPTIONS.p().enable_inspector.p());
        handle_unsafe_d8_flag.call(SHELL_OPTIONS.p().lcov_file.p());
        handle_unsafe_d8_flag.call(SHELL_OPTIONS.p().enable_os_system.p());
        handle_unsafe_d8_flag.call(SHELL_OPTIONS.p().snapshot_blob.p());
        handle_unsafe_d8_flag.call(SHELL_OPTIONS.p().icu_data_file.p());
        handle_unsafe_d8_flag.call(SHELL_OPTIONS.p().perf_ctl_fd.p());
        handle_unsafe_d8_flag.call(SHELL_OPTIONS.p().perf_ack_fd.p());
        handle_unsafe_d8_flag.call(SHELL_OPTIONS.p().scope_linux_perf_to_mark_measure.p());
        let handle_developer_only_d8_flag =
            ShellSetOptionsClosure_2 { disallow_developer_only_features: disallow_developer_only_features.p() };
        // Handle d8-only developer-only flags.
        handle_developer_only_d8_flag.call(SHELL_OPTIONS.p().dump_counters.p());
        handle_developer_only_d8_flag.call(SHELL_OPTIONS.p().dump_counters_nvp.p());
        handle_developer_only_d8_flag.call(SHELL_OPTIONS.p().dump_system_memory_stats.p());
        handle_developer_only_d8_flag.call(SHELL_OPTIONS.p().simulate_errors.p());
        if SHELL_OPTIONS.scope_linux_perf_to_mark_measure.to_bool() {
            if SHELL_OPTIONS.perf_ctl_fd.to_value() == -1 || SHELL_OPTIONS.perf_ack_fd.to_value() == -1 {
                rt::fprintf(
                    *stderr.p(),
                    c"Flag --scope-linux-perf-to-mark-measure requires both --perf-ctl-fd and --perf-ack-fd\n".p(),
                    rt::va!(),
                );
                return false;
            }
            if !send_perf_control_command(c"disable".p()) {
                rt::fprintf(*stderr.p(), c"Failed to initially disable perf control\n".p(), rt::va!());
                return false;
            }
        }
        if SHELL_OPTIONS.compile_only.to_bool()
            && matches!(SHELL_OPTIONS.code_cache_options.to_value(), CodeCacheOptions::ProduceCacheAfterExecute)
        {
            rt::fprintf(*stderr.p(), c"Flag --compile-only is incompatible with --cache=after-execute:\n  --compile-only: Only parse and compile; do not execute.\n  --cache=after-execute: Execute first, then serialize and cache the post-execution state.\n".p(), rt::va!());
            return false;
        }
        if V8_FLAGS.stress_snapshot.to_value()
            && SHELL_OPTIONS.expose_fast_api.to_bool()
            && *CHECK_D8_FLAG_CONTRADICTIONS.p()
        {
            fatal!(c"Flag --expose-fast-api is incompatible with --stress-snapshot.");
        }
        if SHELL_OPTIONS.trace_enabled.to_bool() && V8_FLAGS.predictable.to_value() {
            if *CHECK_D8_FLAG_CONTRADICTIONS.p() {
                fatal!(c"Flag --enable-tracing is incompatible with --predictable.");
            } else {
                report_flag_warning(c"disabling flag --enable-tracing due to conflicting flags".p(), rt::va!());
                SHELL_OPTIONS.trace_enabled.assign(false);
            }
        }
        // Set up isolated source groups.
        SHELL_OPTIONS.p().m().num_isolates = 1;
        let mut i: i32 = 1;
        while i < argc {
            if !(*argv.offset(i as isize)).is_null()
                && strcmp((*argv.offset(i as isize)).raw(), c"--isolate".as_ptr()) == 0
            {
                let p = SHELL_OPTIONS.p().num_isolates.p();
                *p.m() = (*p).wrapping_add(1);
            }
            i += 1;
        }
        if SHELL_OPTIONS.bundle_reprl.to_bool() && SHELL_OPTIONS.num_isolates > 1 {
            rt::printf(c"Error: --bundle-reprl does not support --isolate\n".p(), rt::va!());
            return false;
        }
        SHELL_OPTIONS.isolate_sources.assign({
            let n = SHELL_OPTIONS.num_isolates as usize;
            let p = rt::start_array::<SourceGroup, _>(
                rt::operator_new_array(rt::array_size::<SourceGroup>(n, rt::array_cookie::<SourceGroup>())),
                n,
            );
            rt::construct_array(p, n, |e_4| e_4.construct());
            p
        });
        *G_NUM_ISOLATES_FOR_TESTING.p().m() = SHELL_OPTIONS.num_isolates;
        let mut current = SHELL_OPTIONS.isolate_sources.to_value();
        current.begin(argv, 1);
        let mut i: i32 = 1;
        while i < argc {
            let str_ = *argv.offset(i as isize);
            if strcmp(str_.raw(), c"-C".as_ptr()) == 0 || strncmp(str_.raw(), c"-C=".as_ptr(), 3) == 0 {
                SHELL_OPTIONS.p().m().post_filtering_cwd_index = i;
            } else if strcmp(str_.raw(), c"--isolate".as_ptr()) == 0 {
                current.end(i);
                current = current.add(1);
                current.begin(argv, i + 1);
            } else if strcmp(str_.raw(), c"--module".as_ptr()) == 0 || strcmp(str_.raw(), c"--json".as_ptr()) == 0 {
                // Pass on to SourceGroup, which understands these options.
            } else if strncmp(str_.raw(), c"--".as_ptr(), 2) == 0 {
                if !V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
                    report_flag_warning(c"unknown flag %s.\nTry --help for options".p(), rt::va!(str_));
                }
            } else if strcmp(str_.raw(), c"-e".as_ptr()) == 0 && i + 1 < argc {
                Self::set_script_executed();
            } else if strncmp(str_.raw(), c"-".as_ptr(), 1) != 0 {
                // Not a flag, so it must be a script to execute.
                Self::set_script_executed();
            }
            i += 1;
        }
        current.end(argc);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellSetOptionsClosure {
    pub disallow_unsafe_flags: Ptr<bool>,
}

impl ShellSetOptionsClosure {
    #[inline]
    pub unsafe fn call<T: Copy, const N: bool>(&self, flag: Ptr<DisallowReassignment<T, N>>)
    where
        DisallowReassignment<T, N>: WasSpecified + Name,
    {
        if !<DisallowReassignment<T, N> as WasSpecified>::was_specified(&flag) {
            return;
        }
        if *self.disallow_unsafe_flags {
            if *CHECK_D8_FLAG_CONTRADICTIONS.p() {
                report_flag_error(
                    c"Command-line provided flag --%s is prohibited by --disallow-unsafe-flags".p(),
                    <DisallowReassignment<T, N> as Name>::name(&flag),
                );
            } else {
                report_flag_warning(
                    c"resetting d8 flag --%s due to --disallow-unsafe-flags".p(),
                    rt::va!(<DisallowReassignment<T, N> as Name>::name(&flag)),
                );
                flag.reset();
            }
        } else {
            V8_FLAGS.test_only_unsafe.set(true);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellSetOptionsClosure_2 {
    pub disallow_developer_only_features: Ptr<bool>,
}

impl ShellSetOptionsClosure_2 {
    #[inline]
    pub unsafe fn call(&self, flag: Ptr<DisallowReassignment<bool, true>>) {
        if !flag.was_specified() {
            return;
        }
        if *self.disallow_developer_only_features {
            if *CHECK_D8_FLAG_CONTRADICTIONS.p() {
                report_flag_error(
                    c"Command-line provided flag --%s is prohibited by --disallow-developer-only-features".p(),
                    flag.name(),
                );
            } else {
                report_flag_warning(
                    c"resetting d8 flag --%s due to --disallow-developer-only-features".p(),
                    rt::va!(flag.name()),
                );
                flag.reset();
            }
        } else {
            V8_FLAGS.developer_only_features.set(true);
        }
    }
}

pub trait WasSpecified: Sized {
    unsafe fn was_specified(&self) -> bool;
}

pub trait Name: Sized {
    unsafe fn name(&self) -> Ptr<i8>;
}

pub unsafe fn wait_for_all_worker_and_isolate_threads(isolate: Ptr<Isolate>) {
    let i_isolate = isolate.cast::<isolate::Isolate>();
    i_isolate
        .main_thread_local_heap()
        .execute_main_thread_while_parked(WaitForAllWorkerAndIsolateThreadsClosure { _empty: 0 });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WaitForAllWorkerAndIsolateThreadsClosure {
    pub _empty: u8,
}

impl WaitForAllWorkerAndIsolateThreadsClosure {
    #[inline]
    pub unsafe fn call(&self, parked: Ptr<ParkedScope>) {
        let mut i: i32 = 1;
        while i < SHELL_OPTIONS.num_isolates {
            if !SHELL_OPTIONS.bundle.to_bool() {
                SHELL_OPTIONS.isolate_sources.to_value().offset(i as isize).wait_for_thread(parked);
            }
            i += 1;
        }
        Shell::wait_for_running_workers(parked);
    }
}

pub unsafe fn join_all_worker_and_isolate_threads(isolate: Ptr<Isolate>) {
    let i_isolate = isolate.cast::<isolate::Isolate>();
    i_isolate
        .main_thread_local_heap()
        .execute_main_thread_while_parked(JoinAllWorkerAndIsolateThreadsClosure { _empty: 0 });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JoinAllWorkerAndIsolateThreadsClosure {
    pub _empty: u8,
}

impl JoinAllWorkerAndIsolateThreadsClosure {
    #[inline]
    pub unsafe fn call(&self, parked: Ptr<ParkedScope>) {
        let mut i: i32 = 1;
        while i < SHELL_OPTIONS.num_isolates {
            if !SHELL_OPTIONS.bundle.to_bool() {
                SHELL_OPTIONS.isolate_sources.to_value().offset(i as isize).join_thread(parked);
            }
            i += 1;
        }
        Shell::wait_for_running_workers(parked);
    }
}

impl Shell {
    /// With `reprl_script`, runs that script instead of the source group of the
    /// main isolate (--bundle-reprl).
    pub unsafe fn run_main(isolate: Ptr<Isolate>, last_run: bool, reprl_script: optional_3<string_view>) -> i32 {
        let i_isolate = isolate.cast::<isolate::Isolate>();
        let mut i: i32 = 1;
        while i < SHELL_OPTIONS.num_isolates {
            if !SHELL_OPTIONS.bundle.to_bool() {
                SHELL_OPTIONS.isolate_sources.to_value().offset(i as isize).start_execute_in_thread();
            }
            i += 1;
        }
        // The Context object, created inside run_main_isolate, is used after the method
        // returns in some situations:
        let keep_context_alive = last_run && (Self::use_interactive_shell() || V8_FLAGS.stress_snapshot.to_value());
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
                    i_isolate.main_thread_local_isolate(),
                    BUNDLE_MODULE_FILES_MUTEX.p().pointer::<8>()
                )
            );
            BUNDLE_MODULE_FILES.p().clear();
        }
        *BUNDLE_ANON_MODULE_COUNTER.p().m() = 0;
        // Other threads have terminated, we can now run the artificial
        // serialize-deserialize pass (which destructively mutates heap state).
        if success && last_run && V8_FLAGS.stress_snapshot.to_value() {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let context = Local::<Context>::make_persistent_base(isolate, EVALUATION_CONTEXT.p().cast());
            let i_context = <DirectHandle<contexts::Context>>::from_direct_handle_native_context(
                Utils::open_direct_handle_context(context.deref()),
            );
            // Stop concurrent compiles before mutating the heap.
            if i_isolate.concurrent_recompilation_enabled() {
                i_isolate.optimizing_compile_dispatcher().start_tear_down();
                i_isolate.optimizing_compile_dispatcher().finish_tear_down();
            }
            if i_isolate.maglev_concurrent_dispatcher().is_enabled() {
                i_isolate.maglev_concurrent_dispatcher().await_compile_jobs();
            }
            // TODO(jgruber,v8:10500): Don't deoptimize once we support serialization
            // of optimized code.
            Deoptimizer::deoptimize_all(i_isolate);
            // Trigger GC to better align with production code. Also needed by
            // clear_reconstructable_data_for_serialization to not look into dead objects.
            i_isolate.heap_mut().collect_all_available_garbage(GarbageCollectionReason::SnapshotCreator);
            Snapshot::clear_reconstructable_data_for_serialization(i_isolate, CLEAR_RECOMPILABLE_DATA);
            Snapshot::serialize_deserialize_and_verify_for_testing(i_isolate, i_context);
        }
        if UNHANDLED_PROMISE_REJECTIONS.p().load(MEMORY_ORDER_SEQ_CST) > 0 {
            rt::printf(
                c"%i pending unhandled Promise rejection(s) detected.\n".p(),
                rt::va!(UNHANDLED_PROMISE_REJECTIONS.p().load(MEMORY_ORDER_SEQ_CST)),
            );
            success = false;
            // run_main may be executed multiple times, e.g. in REPRL mode, so we have to
            // reset this counter.
            UNHANDLED_PROMISE_REJECTIONS.p().store(0, MEMORY_ORDER_SEQ_CST);
        }
        // In order to finish successfully, success must be != expected_to_throw.
        if SHELL_OPTIONS.no_fail.to_bool() {
            return 0;
        }
        // Fuzzers aren't expected to use --throws, but may pick it up from testcases.
        // In that case, just ignore the flag.
        if V8_FLAGS.fuzzing.to_value() && SHELL_OPTIONS.expected_to_throw.to_bool() {
            return 0;
        }
        if success == SHELL_OPTIONS.expected_to_throw.to_bool() { 1 } else { 0 }
    }
}

pub const CLEAR_RECOMPILABLE_DATA: bool = true;

impl Shell {
    /// Runs each script part of a bundle in the same way as the REPRL loop of a
    /// fuzzer runs one testcase: reset the isolate state, then run the part in a new
    /// context. Thus a crash that occurs only after the earlier testcases of a REPRL
    /// session can be reproduced from one file. Returns the result of the last part.
    pub unsafe fn run_bundle_reprl(isolate: Ptr<Isolate>) -> i32 {
        rt::scoped!(vector<string, allocator<string>>, scripts = vector::<string, allocator<string>>::new());
        let read_ok = SHELL_OPTIONS.isolate_sources.to_value().add(0).read_bundle_reprl_scripts(scripts.p());
        // Do not start the interactive shell, also when the bundle cannot be read.
        Self::set_script_executed();
        if !read_ok {
            return 1;
        }
        let mut result: i32 = 0;
        for script in rt::each(scripts.begin_mut().__i, scripts.end_mut().__i) {
            Self::reset_isolate_state_for_reprl(isolate);
            result = Self::run_main(
                isolate,
                /* last_run= */ true,
                optional_3::<string_view>::from_value_string(script),
            );
        }
        result
    }

    /// Runs one script part of a --bundle-reprl bundle in the same way as the REPRL
    /// branch of SourceGroup::execute runs one testcase.
    pub unsafe fn execute_reprl_script(isolate: Ptr<Isolate>, script: string_view) -> bool {
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if script.size() > String::MAX_LENGTH as usize {
            rt::printf(c"Error: bundle part too large (%zu bytes)\n".p(), rt::va!(script.size()));
            return false;
        }
        let file_name = String::new_from_utf8_literal_with_type::<12, 12>(
            isolate,
            Ptr::new(rt::literal(b"fuzzcode.js\0")),
            NewStringType::Normal,
        );
        let source =
            Ptr::to(&mut String::new_from_utf8(isolate, script.data(), NewStringType::Normal, script.size() as i32))
                .to_local_checked();
        Self::set_script_executed();
        Self::execute_source(
            isolate,
            Ptr::to(&mut ShellSource::from_string(source)),
            file_name,
            ReportExceptions::ReportExceptions,
            Ptr::null(),
        )
    }

    pub unsafe fn run_main_isolate(
        isolate: Ptr<Isolate>,
        keep_context_alive: bool,
        reprl_script: optional_3<string_view>,
    ) -> bool {
        if !SHELL_OPTIONS.lcov_file.to_value().is_null() {
            Coverage::select_mode(isolate, CoverageMode::BlockCount);
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(Global<Context>, global_context = Global::<Context>::new());
        let mut context = Local::<Context>::new();
        if !Self::create_evaluation_context(isolate).to_local(context.p()) {
            rt::dcheck!(isolate.is_execution_terminating());
            // We must not exit early here in REPRL mode as that would cause the next
            // testcase sent by Fuzzilli to be skipped, which will desynchronize the
            // communication between d8 and Fuzzilli, leading to a crash.
            rt::dcheck!(!*FUZZILLI_REPRL.p());
            return true;
        }
        global_context.reset_with_isolate(isolate, context.p());
        if keep_context_alive {
            EVALUATION_CONTEXT.p().reset_with_isolate(isolate, context.p());
        }
        rt::object!(realm_scope = RealmScope::construct(isolate, global_context.p()));
        rt::object!(
            inspector_client =
                InspectorClient::construct(isolate, global_context.p(), SHELL_OPTIONS.enable_inspector.to_bool())
        );
        let mut success = true;
        // We cannot use a Context::Scope here, as it keeps a local handle to the
        // context and SourceGroup::execute may execute a non-nestable task, e.g. a
        // stackless GC.
        global_context.get(isolate).enter();
        if reprl_script.base.has_value_2() {
            if !Self::execute_reprl_script(isolate, *reprl_script.deref_mut()) {
                success = false;
            }
        } else if !SHELL_OPTIONS.isolate_sources.to_value().add(0).execute(isolate) {
            success = false;
        }
        global_context.get(isolate).exit();
        if !Self::finish_executing(isolate, global_context.p()) {
            success = false;
        }
        Self::write_lcov_data(isolate, SHELL_OPTIONS.lcov_file.to_value());
        success
    }

    pub unsafe fn collect_garbage(isolate: Ptr<Isolate>) {
        if SHELL_OPTIONS.send_idle_notification.to_bool() {
            isolate.context_disposed_notification_context_dependants(ContextDependants::SomeDependants);
        }
        if SHELL_OPTIONS.invoke_weak_callbacks.to_bool() {
            // By sending a low memory notifications, we will try hard to collect all
            // garbage and will therefore also invoke all weak callbacks of actually
            // unreachable persistent handles.
            isolate.low_memory_notification();
        }
    }
}

/// Concurrent compilation doesn't post a task when a job finishes; instead it
/// requests an interrupt which finalizes the job the next time JavaScript runs.
/// Since we might not run any JavaScript any more, wait for the jobs and install
/// their code explicitly. Returns true if any job was finalized.
pub unsafe fn finalize_background_compilation_jobs(i_isolate: Ptr<isolate::Isolate>) -> bool {
    i_isolate.wait_for_concurrent_optimization_jobs();
    // Note that we must not handle the interrupts instead: we're not running
    // JavaScript and there's no current context, which the handlers of the other
    // interrupts (e.g. the API interrupt the inspector uses for pausing) rely on.
    let stack_guard = i_isolate.stack_guard();
    let mut has_finished_jobs = false;
    if stack_guard.check_install_code() {
        stack_guard.clear_install_code();
        i_isolate.optimizing_compile_dispatcher().install_optimized_functions();
        has_finished_jobs = true;
    }
    if stack_guard.check_install_maglev_code() {
        stack_guard.clear_install_maglev_code();
        i_isolate.maglev_concurrent_dispatcher().finalize_finished_jobs();
        has_finished_jobs = true;
    }
    has_finished_jobs
}

pub unsafe fn process_messages(
    isolate: Ptr<Isolate>,
    behavior: Ptr<function_3<u8>>,
    wait_for_background_tasks: bool,
) -> bool {
    // TODO(marja): now we need to pass the MessageLoopBehavior and
    // wait_for_background_tasks separately - can they be merged?

    let i_isolate = isolate.cast::<isolate::Isolate>();
    rt::object!(saved_context = SaveAndSwitchContext::construct(i_isolate, Tagged::new()));
    rt::object!(shs = SealHandleScope::construct(isolate));
    if isolate.is_execution_terminating() {
        return true;
    }
    rt::object!(try_catch = TryCatch::construct(isolate));
    try_catch.set_verbose(true);
    let mut exit_with_success = true;
    loop {
        let mut ran_a_task = pump_message_loop(*G_DEFAULT_PLATFORM.p(), isolate, behavior.call_fn());
        if isolate.is_execution_terminating() {
            return exit_with_success;
        }
        if try_catch.has_caught() {
            exit_with_success = false;
            try_catch.reset();
        }
        if ran_a_task {
            MicrotasksScope::perform_checkpoint(isolate);
        }
        if isolate.is_execution_terminating() {
            return exit_with_success;
        }
        // In predictable mode we push all background tasks into the foreground
        // task queue of the {PROCESS_GLOBAL_PREDICTABLE_PLATFORM_WORKER_TASK_QUEUE}
        // isolate. We execute all background tasks after running one foreground
        // task.
        if V8_FLAGS.predictable.to_value() {
            rt::object!(inner_try_catch = TryCatch::construct(isolate));
            inner_try_catch.set_verbose(true);
            while pump_message_loop(
                *G_DEFAULT_PLATFORM.p(),
                *PROCESS_GLOBAL_PREDICTABLE_PLATFORM_WORKER_TASK_QUEUE.p(),
                MessageLoopBehavior::DoNotWait,
            ) {
                ran_a_task = true;
                if inner_try_catch.has_caught() {
                    return false;
                }
                if isolate.is_execution_terminating() {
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
            if isolate.is_execution_terminating() {
                return exit_with_success;
            }
            rt::dcheck!(!try_catch.has_caught());
        }
    }
    if (*G_DEFAULT_PLATFORM.p()).dyn_idle_tasks_enabled(isolate) {
        run_idle_tasks(*G_DEFAULT_PLATFORM.p(), isolate, 50.0 / TimeConstants::MILLISECONDS_PER_SECOND as f64);
        if try_catch.has_caught() {
            return false;
        }
        if isolate.is_execution_terminating() {
            return exit_with_success;
        }
    }
    exit_with_success
}

impl Shell {
    pub unsafe fn complete_message_loop(isolate: Ptr<Isolate>) -> bool {
        let get_waiting_behaviour = move || -> MessageLoopBehavior {
            if SHELL_OPTIONS.wait_for_background_tasks.to_bool() && isolate.has_pending_background_tasks() {
                return MessageLoopBehavior::WaitForWork;
            }
            if PerIsolateData::get(isolate).has_running_subscribed_workers() {
                return MessageLoopBehavior::WaitForWork;
            }
            MessageLoopBehavior::DoNotWait
        };
        if V8_FLAGS.predictable.to_value() {
            let ran_tasks = process_messages(
                isolate,
                Ptr::to(&mut rt::scoped::<function_3<u8>>(rt::function!(|| MessageLoopBehavior::DoNotWait)).0),
                false,
            );
            if matches!(get_waiting_behaviour(), MessageLoopBehavior::WaitForWork) {
                fatal!(
                    c"There is outstanding work after executing all tasks in predictable mode -- this would deadlock."
                );
            }
            return ran_tasks;
        }
        process_messages(
            isolate,
            Ptr::to(&mut rt::scoped::<function_3<u8>>(rt::function!(get_waiting_behaviour())).0),
            SHELL_OPTIONS.wait_for_background_tasks.to_bool(),
        )
    }

    pub unsafe fn finish_executing(isolate: Ptr<Isolate>, context: Ptr<Global<Context>>) -> bool {
        if !Self::complete_message_loop(isolate) {
            return false;
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        // We cannot use a Context::Scope here, as it keeps a local handle to the
        // context and handle_unhandled_promise_rejections may execute a non-nestable
        // task, e.g. a stackless GC.
        context.get(isolate).enter();
        let result = Self::handle_unhandled_promise_rejections(isolate);
        context.get(isolate).exit();
        result
    }

    pub unsafe fn empty_message_queues(isolate: Ptr<Isolate>) -> bool {
        process_messages(
            isolate,
            Ptr::to(&mut rt::scoped::<function_3<u8>>(rt::function!(|| MessageLoopBehavior::DoNotWait)).0),
            false,
        )
    }

    pub unsafe fn handle_unhandled_promise_rejections(isolate: Ptr<Isolate>) -> bool {
        if SHELL_OPTIONS.ignore_unhandled_promises.to_bool() {
            return true;
        }
        let data = PerIsolateData::get(isolate);
        let count = data.handle_unhandled_promise_rejections();
        UNHANDLED_PROMISE_REJECTIONS.p().store(
            UNHANDLED_PROMISE_REJECTIONS.p().load(MEMORY_ORDER_SEQ_CST).wrapping_add(count),
            MEMORY_ORDER_SEQ_CST,
        );
        count == 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Serializer {
    pub base: ValueSerializerDelegate,
    /// This must come before ValueSerializer as it caches this value.
    pub isolate: Ptr<Isolate>,
    pub serializer: ValueSerializer,
    pub data: unique_ptr<SerializationData, default_delete<SerializationData>>,
    pub array_buffers: VectorArrayBuffer,
    pub shared_array_buffers: VectorSharedArrayBuffer,
    pub wasm_modules: VectorWasmModuleObjectGlobal,
    pub backing_stores: VectorBackingStore,
    pub current_memory_usage: usize,
}

rt::derives!(Serializer, base: ValueSerializerDelegate);

impl Serializer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SERIALIZER_VTABLE));
        self.backing_stores.destroy_2();
        self.wasm_modules.destroy_2();
        self.shared_array_buffers.destroy_2();
        self.array_buffers.destroy_2();
        self.data.destroy::<(), (), (), ()>();
        self.serializer.destroy();
        ValueSerializerDelegate::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        *self.p().cast::<ValueSerializerDelegate>().m() = ValueSerializerDelegate::new();
        self.m().vptr = Ptr::new(rt::table!(SERIALIZER_VTABLE));
        self.m().isolate = isolate;
        self.serializer.construct_with_delegate(isolate, self.p().cast(), SharedImmutableArrayBufferMode::Enabled);
        self.m().data = unique_ptr::<SerializationData, default_delete<SerializationData>>::new();
        self.m().array_buffers = VectorArrayBuffer::new();
        self.m().shared_array_buffers = VectorSharedArrayBuffer::new();
        self.m().wasm_modules = VectorWasmModuleObjectGlobal::new();
        self.m().backing_stores = VectorBackingStore::new();
        self.m().current_memory_usage = 0;
    }

    #[inline]
    pub unsafe fn write_value(
        &self,
        context: Local<Context>,
        value: Local<Value>,
        transfer: Local<Value>,
    ) -> Maybe<bool> {
        let mut ok = false;
        // DCHECK(!data);
        self.data.reset::<(), (), (), ()>(rt::new_at(
            rt::operator_new(size_of::<SerializationData>()).cast::<SerializationData>(),
            SerializationData::new(),
        ));
        if !self.prepare_transfer(context, transfer).to(ok.p()) {
            return nothing::<bool>();
        }
        self.serializer.write_header();
        if !self.serializer.write_value(context, value).to(ok.p()) {
            self.data.reset::<(), (), (), ()>(Ptr::null());
            return nothing::<bool>();
        }
        if !self.finalize_transfer().to(ok.p()) {
            return nothing::<bool>();
        }
        let pair = self.serializer.release();
        self.data.data.reset(pair.first);
        self.data.m().size = pair.second;
        {
            rt::object!(VectorBackingStore, t = self.serializer.release_shared_immutable_backing_stores());
            self.data.shared_immutable_backing_stores.assign_move_move(t);
        }
        just(true)
    }

    #[inline]
    pub unsafe fn release(&self) -> unique_ptr<SerializationData, default_delete<SerializationData>> {
        unique_ptr::new_move(self.data.p())
    }

    /// Implements ValueSerializer::Delegate.
    #[inline]
    pub unsafe fn throw_data_clone_error(&self, message: Local<String>) {
        throw_exception(self.isolate, Exception::error(message, Local::new()));
    }

    #[inline]
    pub unsafe fn get_shared_array_buffer_id(
        &self,
        isolate: Ptr<Isolate>,
        mut shared_array_buffer: Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        // DCHECK_NOT_NULL(data);
        for index in 0..self.shared_array_buffers.size() {
            if (*self.shared_array_buffers.index_mut(index)).eq_local(shared_array_buffer.p()) {
                return just(index as u32);
            }
        }
        let index = self.shared_array_buffers.size();
        self.shared_array_buffers.emplace_back_with_2_args_2(self.isolate.p(), shared_array_buffer.p());
        self.data.sab_backing_stores.push_back(Ptr::to(&mut rt::scoped(shared_array_buffer.get_backing_store()).0));
        just(index as u32)
    }

    #[inline]
    pub unsafe fn get_wasm_module_transfer_id(
        &self,
        isolate: Ptr<Isolate>,
        mut module: Local<WasmModuleObject>,
    ) -> Maybe<u32> {
        // DCHECK_NOT_NULL(data);
        for index in 0..self.wasm_modules.size() {
            if (*self.wasm_modules.index_mut(index)).eq_local(module.p()) {
                return just(index as u32);
            }
        }
        let index = self.wasm_modules.size();
        self.wasm_modules.emplace_back_with_2_args_2(self.isolate.p(), module.p());
        {
            rt::temp!(t, CompiledWasmModule);
            self.data.compiled_wasm_modules.push_back_move_2({
                module.get_compiled_module(t.p());
                t.live()
            });
        }
        just(index as u32)
    }

    #[inline]
    pub unsafe fn reallocate_buffer_memory(
        &self,
        old_buffer: Ptr<rt::c_void>,
        size: usize,
        actual_size: Ptr<usize>,
    ) -> Ptr<rt::c_void> {
        // Not accurate, because we don't take into account reallocated buffers,
        // but this is fine for testing.
        self.m().current_memory_usage = self.current_memory_usage.wrapping_add(size);
        if self.current_memory_usage > SHELL_OPTIONS.max_serializer_memory.to_value() {
            return Ptr::null();
        }
        let result = realloc(old_buffer, size);
        *actual_size.m() = if !result.is_null() { size } else { 0 };
        result
    }

    #[inline]
    pub unsafe fn free_buffer_memory(&self, buffer: Ptr<rt::c_void>) { free(buffer); }

    #[inline]
    pub unsafe fn adopt_shared_value_conveyor(
        &self,
        isolate: Ptr<Isolate>,
        conveyor: Ptr<SharedValueConveyor>,
    ) -> bool {
        self.data.shared_value_conveyor.emplace_with_arg::<SharedValueConveyor, SharedValueConveyor, ()>(conveyor);
        true
    }

    #[inline]
    pub unsafe fn prepare_transfer(&self, context: Local<Context>, transfer: Local<Value>) -> Maybe<bool> {
        if transfer.is_array() {
            let transfer_array = transfer.as_array_();
            let length = transfer_array.length();
            for i in 0..length {
                let mut element = Local::<Value>::new();
                if transfer_array.get_u32(context, i).to_local(element.p()) {
                    if !element.is_array_buffer() {
                        throw_error::<47, 47>(
                            self.isolate,
                            Ptr::new(rt::literal(b"Transfer array elements must be an ArrayBuffer\0")),
                        );
                        return nothing::<bool>();
                    }
                    let mut array_buffer = element.as_array_buffer();
                    if !eq_wrap_iter(
                        find_ptr_wrap_iter(
                            self.array_buffers.begin_mut(),
                            self.array_buffers.end_mut(),
                            array_buffer.p(),
                        ),
                        self.array_buffers.end_mut(),
                    ) {
                        throw_error::<56, 56>(
                            self.isolate,
                            Ptr::new(rt::literal(b"ArrayBuffer occurs in the transfer array more than once\0")),
                        );
                        return nothing::<bool>();
                    }
                    self.serializer.transfer_array_buffer(self.array_buffers.size() as u32, array_buffer);
                    self.array_buffers.emplace_back_with_2_args_2(self.isolate.p(), array_buffer.p());
                } else {
                    return nothing::<bool>();
                }
            }
            just(true)
        } else if transfer.is_undefined() {
            just(true)
        } else {
            throw_error::<44, 44>(
                self.isolate,
                Ptr::new(rt::literal(b"Transfer list must be an Array or undefined\0")),
            );
            nothing::<bool>()
        }
    }

    #[inline]
    pub unsafe fn finalize_transfer(&self) -> Maybe<bool> {
        for global_array_buffer in rt::each(self.array_buffers.begin_mut().__i, self.array_buffers.end_mut().__i) {
            let array_buffer = Local::<ArrayBuffer>::make_persistent_base(self.isolate, global_array_buffer.cast());
            if !array_buffer.is_detachable() {
                throw_error::<59, 59>(
                    self.isolate,
                    Ptr::new(rt::literal(b"ArrayBuffer is not detachable and could not be transferred\0")),
                );
                return nothing::<bool>();
            }
            rt::scoped!(shared_ptr<BackingStore>, backing_store = array_buffer.get_backing_store());
            self.data.backing_stores.push_back(backing_store.p());
            if array_buffer.detach_with_key(Local::new()).is_nothing() {
                return nothing::<bool>();
            }
        }
        just(true)
    }
}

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

impl rt::Destroy for Serializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Serializer) { Serializer::destroy(&*this) }
}

pub static SERIALIZER_VTABLE: rt::Const<(rt::VTable<SerializerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SerializerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        throw_data_clone_error: |p0, p1| unsafe { (*p0).throw_data_clone_error(rt::same_bytes(p1)) },
        has_custom_host_object: |p0, p1| unsafe {
            Ptr::new(p0 as *mut ValueSerializerDelegate).has_custom_host_object(Ptr::new(p1))
        },
        is_host_object: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ValueSerializerDelegate).is_host_object(Ptr::new(p1), rt::same_bytes(p2))
        },
        write_host_object: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ValueSerializerDelegate).write_host_object(Ptr::new(p1), rt::same_bytes(p2))
        },
        get_shared_array_buffer_id: |p0, p1, p2| unsafe {
            (*p0).get_shared_array_buffer_id(Ptr::new(p1), rt::same_bytes(p2))
        },
        get_wasm_module_transfer_id: |p0, p1, p2| unsafe {
            (*p0).get_wasm_module_transfer_id(Ptr::new(p1), rt::same_bytes(p2))
        },
        adopt_shared_value_conveyor: |p0, p1, p2| unsafe {
            (*p0).adopt_shared_value_conveyor(Ptr::new(p1), Ptr::new(p2))
        },
        reallocate_buffer_memory: |p0, p1, p2, p3| unsafe {
            (*p0).reallocate_buffer_memory(Ptr::new(p1), p2, Ptr::new(p3)).raw()
        },
        free_buffer_memory: |p0, p1| unsafe { (*p0).free_buffer_memory(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deserializer {
    pub base: ValueDeserializerDelegate,
    pub isolate: Ptr<Isolate>,
    pub deserializer: ValueDeserializer,
    pub data: unique_ptr<SerializationData, default_delete<SerializationData>>,
}

rt::derives!(Deserializer, base: ValueDeserializerDelegate);

impl Deserializer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DESERIALIZER_VTABLE));
        self.data.destroy::<(), (), (), ()>();
        self.deserializer.destroy();
        ValueDeserializerDelegate::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        mut data: unique_ptr<SerializationData, default_delete<SerializationData>>,
    ) {
        let _data = rt::guard(data.p());
        *self.p().cast::<ValueDeserializerDelegate>().m() = ValueDeserializerDelegate::new();
        self.m().vptr = Ptr::new(rt::table!(DESERIALIZER_VTABLE));
        self.m().isolate = isolate;
        self.deserializer.construct_with_delegate(isolate, data.data(), data.size(), self.p().cast());
        self.m().data = unique_ptr::new_move(data.p());
        self.deserializer.set_supports_legacy_wire_format(true);
        self.deserializer.set_shared_immutable_backing_stores(Ptr::to(
            &mut rt::scoped(VectorBackingStore::new_copy_vector_3(self.data.shared_immutable_backing_stores())).0,
        ));
    }

    #[inline]
    pub unsafe fn read_value(&self, context: Local<Context>) -> MaybeLocal<Value> {
        let mut read_header = false;
        if !self.deserializer.read_header(context).to(read_header.p()) {
            return MaybeLocal::new();
        }
        let mut index: u32 = 0;
        let range = self.data.backing_stores();
        for backing_store in rt::each(range.begin().__i, range.end().__i) {
            let array_buffer = ArrayBuffer::make(self.isolate, shared_ptr::new_copy(*backing_store));
            self.deserializer.transfer_array_buffer(index, array_buffer);
            index = index.wrapping_add(1);
        }
        self.deserializer.read_value(context)
    }

    #[inline]
    pub unsafe fn get_shared_array_buffer_from_id(
        &self,
        isolate: Ptr<Isolate>,
        clone_id: u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        // DCHECK_NOT_NULL(data);
        if (clone_id as usize) < self.data.sab_backing_stores().size() {
            return MaybeLocal::from_local(SharedArrayBuffer::make(
                self.isolate,
                shared_ptr::new_copy(*self.data.sab_backing_stores().at(clone_id as usize)),
            ));
        }
        MaybeLocal::new()
    }

    #[inline]
    pub unsafe fn get_wasm_module_from_id(
        &self,
        isolate: Ptr<Isolate>,
        transfer_id: u32,
    ) -> MaybeLocal<WasmModuleObject> {
        // DCHECK_NOT_NULL(data);
        if transfer_id as usize >= self.data.compiled_wasm_modules().size() {
            return MaybeLocal::new();
        }
        WasmModuleObject::from_compiled_module(self.isolate, self.data.compiled_wasm_modules().at(transfer_id as usize))
    }

    #[inline]
    pub unsafe fn get_shared_value_conveyor(&self, isolate: Ptr<Isolate>) -> Ptr<SharedValueConveyor> {
        // DCHECK_NOT_NULL(data);
        if self.data.shared_value_conveyor().to_bool() {
            return self.data.shared_value_conveyor().value();
        }
        Ptr::null()
    }
}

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

impl rt::Destroy for Deserializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Deserializer) { Deserializer::destroy(&*this) }
}

pub static DESERIALIZER_VTABLE: rt::Const<(rt::VTable<DeserializerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeserializerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        read_host_object: |p0, p1| unsafe {
            Ptr::new(p0 as *mut ValueDeserializerDelegate).read_host_object(Ptr::new(p1))
        },
        get_wasm_module_from_id: |p0, p1, p2| unsafe { (*p0).get_wasm_module_from_id(Ptr::new(p1), p2) },
        get_shared_array_buffer_from_id: |p0, p1, p2| unsafe {
            (*p0).get_shared_array_buffer_from_id(Ptr::new(p1), p2)
        },
        get_shared_value_conveyor: |p0, p1| unsafe {
            let p_ = (*p0).get_shared_value_conveyor(Ptr::new(p1));
            p_.raw() as *const SharedValueConveyor
        },
    },
},));

impl Shell {
    pub unsafe fn serialize_value(
        isolate: Ptr<Isolate>,
        value: Local<Value>,
        transfer: Local<Value>,
    ) -> unique_ptr<SerializationData, default_delete<SerializationData>> {
        let mut ok = false;
        let context = isolate.get_current_context();
        rt::object!(serializer = Serializer::construct(isolate));
        let mut data = unique_ptr::<SerializationData, default_delete<SerializationData>>::new();
        let _data = rt::guard(data.p());
        if serializer.write_value(context, value, transfer).to(ok.p()) {
            data.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(serializer.release()).0));
        }
        core::mem::forget(_data);
        data
    }

    pub unsafe fn deserialize_value(
        isolate: Ptr<Isolate>,
        mut data: unique_ptr<SerializationData, default_delete<SerializationData>>,
    ) -> MaybeLocal<Value> {
        let _data = rt::guard(data.p());
        let context = isolate.get_current_context();
        rt::object!(deserializer = Deserializer::construct(isolate, unique_ptr::new_move(data.p())));
        deserializer.read_value(context)
    }

    pub unsafe fn add_running_worker(mut worker: shared_ptr<Worker>) {
        let _worker = rt::guard(worker.p());
        WORKERS_MUTEX.p().pointer::<8>().assert_held(); // caller should hold the mutex.
        RUNNING_WORKERS.p().insert_copy_2(worker.p());
    }

    pub unsafe fn remove_running_worker(mut worker: shared_ptr<Worker>) {
        let _worker = rt::guard(worker.p());
        let _lock_guard = rt::scoped(MutexGuard::new(WORKERS_MUTEX.p().pointer::<8>()));
        RUNNING_WORKERS.p().erase_value(worker.p());
        // Drop the caller's reference while still holding the workers_mutex. If this
        // was the last reference, the Worker is destroyed here on the worker thread.
        // Doing this under the mutex ensures that the destruction (including freeing
        // any ArrayBuffer backing stores still held in its message queues) happens
        // before wait_for_running_workers() acquires the mutex on the main thread, and
        // therefore before V8 is disposed. Otherwise, the worker would no longer be
        // in running_workers, so the main thread would not join its thread, and the
        // destruction could race with V8::Dispose().
        worker.reset();
    }

    pub unsafe fn wait_for_running_workers(parked: Ptr<ParkedScope>) {
        // Make a copy of running_workers, because we don't want to call
        // Worker::terminate while holding the workers_mutex lock. Otherwise, if a
        // worker is about to create a new Worker, it would deadlock.
        rt::scoped!(UnorderedSetWorker, workers_copy = UnorderedSetWorker::new());
        {
            let _lock_guard = rt::scoped(MutexGuard::new(WORKERS_MUTEX.p().pointer::<8>()));
            *ALLOW_NEW_WORKERS.p().m() = false;
            workers_copy.swap(RUNNING_WORKERS.p());
        }
        let begin = workers_copy.begin_mut();
        let end = workers_copy.end_mut();
        while ne_hash_const_iterator(begin, end) {
            let worker = begin.deref();
            worker.terminate_and_wait_for_thread(parked);
            begin.inc();
        }
        // Now that all workers are terminated, we can re-enable Worker creation.
        let _lock_guard = rt::scoped(MutexGuard::new(WORKERS_MUTEX.p().pointer::<8>()));
        // DCHECK(running_workers.empty());
        *ALLOW_NEW_WORKERS.p().m() = true;
    }
}

pub unsafe fn d8_sigterm_handler_plain(p0: i32, p1: *mut siginfo_t, p2: *mut rt::c_void) {
    d8_sigterm_handler(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn d8_sigterm_handler(signal: i32, info: Ptr<siginfo_t>, context: Ptr<rt::c_void>) {
    // Dump stacktraces when terminating d8 instances with SIGTERM.
    // SIGKILL is not intercepted.
    if signal == 15 { fatal!(c"d8: Received SIGTERM signal (likely due to a TIMEOUT)\n") } else { unreachable!() }
}

pub unsafe fn d8_install_sigterm_handler() {
    check!(!V8_FLAGS.fuzzing.to_value(), c"!i::v8_flags.fuzzing");
    rt::local!(sa, sigaction);
    *sa.__sigaction_handler.sa_sigaction().m() =
        rt::c_callback(Some(d8_sigterm_handler_plain as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
    sigemptyset(sa.sa_mask.p().raw());
    sa.m().sa_flags = 0;
    if rt::sigaction(15i32, sa.raw() as *mut rt::c_void, ptr::null_mut::<rt::c_void>()) == -1 {
        fatal!(c"Could not install SIGTERM handler");
    }
}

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
    pub unsafe fn main(argc: i32, argv: Ptr<Ptr<i8>>) -> i32 {
        configure_partition_alloc_if_enabled();
        V8_FLAGS.sandbox_prohibit_insecure_mode.set(true);
        if !Self::set_options(argc, argv) {
            return 1;
        }
        if !V8_FLAGS.fuzzing.to_value() {
            d8_install_sigterm_handler();
        }
        if !v8_initialization::V8::initialize_icu_default_location(*argv.add(0), SHELL_OPTIONS.icu_data_file.to_value())
        {
            rt::fprintf(*stderr.p(), c"%s: Failed to initialize ICU\n".p(), rt::va!(*argv.add(0)));
            return 1;
        }
        if !SHELL_OPTIONS.icu_locale.to_value().is_null() {
            rt::local!(locale, Locale);
            construct_with_language(
                locale.raw(),
                SHELL_OPTIONS.icu_locale.to_value().raw(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
            );
            let _locale = rt::guard(locale);
            let mut error_code = U_ZERO_ERROR;
            set_default(locale.raw(), error_code.p().raw());
        }
        let in_process_stack_dumping: InProcessStackDumping = if SHELL_OPTIONS.disable_in_process_stack_traces.to_bool()
        {
            InProcessStackDumping::Disabled
        } else {
            InProcessStackDumping::Enabled
        };
        rt::object!(trace_file = ofstream::construct());
        rt::scoped!(unique_ptr<TracingController, default_delete<TracingController>>, tracing = unique_ptr::<TracingController, default_delete<TracingController>>::new());
        if SHELL_OPTIONS.trace_enabled.to_bool() && !V8_FLAGS.predictable.to_value() {
            tracing.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_tracing_controller()).0));
            if !SHELL_OPTIONS.enable_etw_stack_walking.to_bool() {
                // Default to protobuf format when Perfetto is used and without json
                // export.
                let trace_path: Ptr<i8> = if !SHELL_OPTIONS.trace_path.to_value().is_null() {
                    SHELL_OPTIONS.trace_path.to_value()
                } else {
                    c"v8_trace.json".p()
                };
                trace_file.open_str(trace_path, ios_base::OUT);
                if !rt::virtual_base::<ofstream, ios>(trace_file, -3).good() {
                    rt::printf(
                        c"Cannot open trace file '%s' for writing: %s.\n".p(),
                        rt::va!(trace_path, Ptr::new(strerror(*__errno_location()))),
                    );
                    return 1;
                }
            }
            let mut trace_buffer: Ptr<TraceBuffer> = Ptr::null();
            if trace_buffer.is_null() {
                trace_buffer = TraceBuffer::create_trace_buffer_ring_buffer(
                    TraceBuffer::RING_BUFFER_CHUNKS,
                    TraceWriter::create_json_trace_writer(trace_file.cast()),
                );
            }
            tracing.initialize(trace_buffer);
        }
        SandboxHardwareSupport::initialize_before_thread_creation();
        let tracing_controller = tracing.get();
        if V8_FLAGS.single_threaded.to_value() {
            G_PLATFORM.p().assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(new_single_threaded_default_platform(IdleTaskSupport::Enabled, in_process_stack_dumping, unique_ptr::<v8_platform::TracingController, default_delete<v8_platform::TracingController>>::from_unique_ptr(tracing.p()))).0));
        } else {
            G_PLATFORM.p().assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(new_default_platform(SHELL_OPTIONS.thread_pool_size.to_value(), IdleTaskSupport::Enabled, in_process_stack_dumping, unique_ptr::<v8_platform::TracingController, default_delete<v8_platform::TracingController>>::from_unique_ptr(tracing.p()), if SHELL_OPTIONS.apply_priority.to_bool() { PriorityMode::Apply } else { PriorityMode::DontApply })).0));
        }
        *G_DEFAULT_PLATFORM.p().m() = G_PLATFORM.p().get();
        if V8_FLAGS.predictable.to_value() {
            G_PLATFORM.p().assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_predictable_platform(unique_ptr::new_move(G_PLATFORM.p()))).0,
            ));
        }
        if SHELL_OPTIONS.stress_delay_tasks.to_bool() {
            let mut random_seed = V8_FLAGS.fuzzer_random_seed.to_value() as isize;
            if random_seed == 0 {
                random_seed = V8_FLAGS.random_seed.to_value() as isize;
            }
            // If random_seed is still 0 here, the {DelayedTasksPlatform} will choose a
            // random seed.
            G_PLATFORM.p().assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_delayed_tasks_platform(unique_ptr::new_move(G_PLATFORM.p()), random_seed)).0,
            ));
        }
        v8_initialization::V8::initialize_platform(G_PLATFORM.p().get());
        // Disable flag freezing if we are producing a code cache, because for that we
        // modify v8_flags.hash_seed (below).
        if !matches!(SHELL_OPTIONS.code_cache_options.to_value(), CodeCacheOptions::NoProduceCache) {
            V8_FLAGS.freeze_flags_after_init.set(false);
        }
        v8_initialization::V8::initialize();
        if !SHELL_OPTIONS.snapshot_blob.to_value().is_null() {
            v8_initialization::V8::initialize_external_startup_data_from_file(SHELL_OPTIONS.snapshot_blob.to_value());
        } else {
            v8_initialization::V8::initialize_external_startup_data(*argv.add(0));
        }
        v8_initialization::V8::set_in_sandbox_allocator(shared_ptr::from_shared_ptr(Ptr::to(
            &mut rt::scoped(make_shared_with_arg::<PAInSandboxAllocator, _, _>(Sandbox::current())).0,
        )));
        let mut result: i32 = 0;
        rt::object!(CreateParams, create_params = get_default_isolate_create_params());
        rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, default_allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_ptr(ArrayBufferAllocator::new_default_allocator()));
        let mut mock_arraybuffer_allocator = MockArrayBufferAllocator::new(default_allocator.get());
        let memory_limit =
            V8_FLAGS.mock_arraybuffer_allocator_limit.to_value().wrapping_mul(SHELL_OPTIONS.num_isolates as usize);
        let mut mock_arraybuffer_allocator_with_limit = MockArrayBufferAllocatorWithLimit::new(
            default_allocator.get(),
            if memory_limit >= V8_FLAGS.mock_arraybuffer_allocator_limit.to_value() {
                memory_limit
            } else {
                usize::MAX
            },
        );
        rt::object!(multi_mapped_mock_allocator = MultiMappedAllocator::construct(default_allocator.get()));
        if V8_FLAGS.mock_arraybuffer_allocator.to_value() {
            if memory_limit != 0 {
                *ARRAY_BUFFER_ALLOCATOR.p().m() = mock_arraybuffer_allocator_with_limit.base.base.p();
            } else {
                *ARRAY_BUFFER_ALLOCATOR.p().m() = mock_arraybuffer_allocator.p().cast();
            }
        } else if V8_FLAGS.multi_mapped_mock_allocator.to_value() {
            *ARRAY_BUFFER_ALLOCATOR.p().m() = multi_mapped_mock_allocator.cast();
        } else {
            *ARRAY_BUFFER_ALLOCATOR.p().m() = default_allocator.get();
        }
        create_params.m().array_buffer_allocator = *ARRAY_BUFFER_ALLOCATOR.p();
        *COUNTER_MAP.p().m() =
            rt::new_at(rt::operator_new(size_of::<CounterMap>()).cast::<CounterMap>(), CounterMap::new());
        if SHELL_OPTIONS.dump_counters.to_bool()
            || SHELL_OPTIONS.dump_counters_nvp.to_bool()
            || V8_FLAGS.trace_number_string_cache.to_value()
            || TracingFlags::is_gc_stats_enabled()
            || *V8_FLAGS.map_counters.to_value().add(0) != 0
        {
            create_params.m().counter_lookup_callback = Some(Self::lookup_counter_plain);
            create_params.m().create_histogram_callback = Some(Self::create_histogram_plain);
            create_params.m().add_histogram_sample_callback = Some(Self::add_histogram_sample_plain);
        }
        // TODO(429173713): currently we need to disable the trap handler if hardware
        // sandboxing is active and the kernel version is too old.
        if !hardware_sandboxing_disabled_or_supports_signal_delivery_in_sandbox() {
            rt::fprintf(*stderr.p(), c"Disabling Wasm trap handler as the kernel is too old\n".p(), rt::va!());
            SHELL_OPTIONS.wasm_trap_handler.assign(false);
        }
        if SHELL_OPTIONS.wasm_trap_handler.to_bool() {
            let use_default_trap_handler = true;
            if !v8_initialization::V8::enable_web_assembly_trap_handler(use_default_trap_handler) {
                fatal!(c"Could not register trap handler");
            }
        }
        if V8_FLAGS.experimental.to_value() {
            // This message is printed to stderr so that it is also visible in
            // Clusterfuzz reports.
            rt::fprintf(
                *stderr.p(),
                c"V8 is running with experimental features enabled. Stability and security will suffer.\n".p(),
                rt::va!(),
            );
        }
        if V8_FLAGS.test_only_unsafe.to_value() {
            rt::fprintf(*stderr.p(), c"V8 is running with an unsupported configuration. Important subsystems are mocked or disabled, or unsupported features / modes are enabled. Bugs reported under this configuration will be considered invalid.\n".p(), rt::va!());
        }
        if V8_FLAGS.developer_only_features.to_value() {
            rt::fprintf(
                *stderr.p(),
                c"V8 is running with developer-only features enabled. Stability and security will suffer.\n".p(),
                rt::va!(),
            );
        }
        let mut isolate = Isolate::make(create_params);
        {
            let _scope = rt::scoped(IsolateScope::new(isolate));
            let console = make_garbage_collected_4::<D8Console, _, _>(
                isolate.get_cpp_heap().get_allocation_handle(),
                isolate.p(),
            );
            Self::initialize(isolate, console, true);
            rt::object!(data = PerIsolateData::construct(isolate));
            if V8_FLAGS.sandbox_trap_fuzzing.to_value() {
                rt::printf(c"Trap-based sandbox fuzzing is not available on this platform.".p(), rt::va!());
                OS::exit_process(1);
            }
            // Fuzzilli REPRL = read-eval-print-loop
            loop {
                result = 0;
                if SHELL_OPTIONS.trace_enabled.to_bool() {
                    let trace_config: Ptr<TraceConfig>;
                    if !SHELL_OPTIONS.trace_config.to_value().is_null() {
                        rt::object!(
                            optional<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>,
                            trace_config_json_str = Self::read_chars(SHELL_OPTIONS.trace_config.to_value())
                        );
                        if !trace_config_json_str.to_bool() {
                            rt::printf(
                                c"Failed to read trace config from '%s'\n".p(),
                                rt::va!(SHELL_OPTIONS.trace_config.get()),
                            );
                            OS::exit_process(1);
                        }
                        trace_config = create_trace_config_from_json(
                            isolate,
                            Vector::from_span(trace_config_json_str.arrow_mut_2().as_span()),
                        );
                    } else {
                        trace_config = TraceConfig::create_default_trace_config();
                        if SHELL_OPTIONS.enable_system_instrumentation.to_bool() {
                            trace_config.add_included_category(c"disabled-by-default-v8.compile".p());
                        }
                    }
                    tracing_controller.start_tracing(trace_config);
                }
                let mut cpu_profiler = Ptr::<CpuProfiler>::null();
                if SHELL_OPTIONS.cpu_profiler.to_bool() {
                    cpu_profiler = CpuProfiler::make(
                        isolate,
                        CpuProfilingNamingMode::DebugNaming,
                        CpuProfilingLoggingMode::LazyLogging,
                    );
                    rt::temp!(t, CpuProfilingOptions);
                    cpu_profiler.start_profiling_cpu_profiling_options(
                        String::empty(isolate),
                        {
                            t.p().construct(
                                CpuProfilingMode::LeafNodeLineNumbers,
                                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                                0,
                                MaybeLocal::new(),
                                CpuProfileSource::Unspecified,
                            );
                            t.live()
                        },
                        unique_ptr::from_ptrrtcvoid(Ptr::null()),
                    );
                }
                if V8_FLAGS.stress_runs.to_value() > 0 {
                    SHELL_OPTIONS.stress_runs.assign(V8_FLAGS.stress_runs.to_value());
                    let mut i: i32 = 0;
                    while i < SHELL_OPTIONS.stress_runs.to_value() {
                        rt::printf(
                            c"============ Run %d/%d ============\n".p(),
                            rt::va!(i + 1, SHELL_OPTIONS.stress_runs.get()),
                        );
                        let is_last_run = i == SHELL_OPTIONS.stress_runs.to_value().wrapping_sub(1);
                        let this_result = Self::run_main(isolate, is_last_run, optional_3::from_nullopt_t(NULLOPT));
                        if this_result != 0 {
                            result = this_result;
                            if !is_last_run {
                                join_all_worker_and_isolate_threads(isolate);
                            }
                            break;
                        }
                        i += 1;
                    }
                } else if !matches!(SHELL_OPTIONS.code_cache_options.to_value(), CodeCacheOptions::NoProduceCache) {
                    // Park the main thread here in case the new isolate wants to perform
                    // a shared GC to prevent a deadlock.
                    isolate
                        .cast::<isolate::Isolate>()
                        .main_thread_local_isolate()
                        .execute_main_thread_while_parked(MainClosure { result: result.p() });
                    // Change the options to consume cache
                    // DCHECK(options.compile_options == v8::ScriptCompiler::EAGER_COMPILE || options.compile_options ==
                    //     v8::ScriptCompiler::NO_COMPILE_OPTIONS);
                    SHELL_OPTIONS.compile_options.overwrite(ScriptCompiler::CONSUME_CODE_CACHE);
                    SHELL_OPTIONS.code_cache_options.overwrite(CodeCacheOptions::NoProduceCache);
                    rt::printf(c"============ Run: Consume code cache ============\n".p(), rt::va!());
                    // Second run to consume the cache in current isolate
                    result = Self::run_main(isolate, /* last_run= */ true, optional_3::from_nullopt_t(NULLOPT));
                    SHELL_OPTIONS.compile_options.overwrite(ScriptCompiler::NO_COMPILE_OPTIONS);
                } else if SHELL_OPTIONS.bundle_reprl.to_bool() && !*FUZZILLI_REPRL.p() {
                    result = Self::run_bundle_reprl(isolate);
                } else {
                    result = Self::run_main(isolate, /* last_run= */ true, optional_3::from_nullopt_t(NULLOPT));
                }
                // Run interactive shell if explicitly requested or if no script has been
                // executed, but never on --test
                if Self::use_interactive_shell() {
                    Self::run_shell(isolate);
                }
                if SHELL_OPTIONS.cpu_profiler.to_bool() {
                    let profile = cpu_profiler.stop_profiling(String::empty(isolate));
                    if SHELL_OPTIONS.cpu_profiler_print.to_bool() {
                        let root = profile.get_top_down_root().cast::<ProfileNode>();
                        root.print(0);
                    }
                    profile.delete();
                    cpu_profiler.dispose();
                }
                if !*FUZZILLI_REPRL.p() {
                    break;
                }
            }
            // The process ends here, and the kernel takes back all of its memory at once,
            // faster than V8 returns it piece by piece. See also Shell::quit_once.
            if !SHELL_OPTIONS.dispose_at_exit.to_bool()
                && !SHELL_OPTIONS.trace_enabled.to_bool()
                && !SHELL_OPTIONS.send_idle_notification.to_bool()
                && !SHELL_OPTIONS.invoke_weak_callbacks.to_bool()
            {
                Self::reset_on_profile_end_listener(isolate);
                Self::on_exit(isolate, false);
                OS::exit_process(result);
            }
            // Shut down contexts and collect garbage.
            CACHED_CODE_MAP.p().clear();
            EVALUATION_CONTEXT.p().reset();
            STRINGIFY_FUNCTION.p().reset();
            Self::reset_on_profile_end_listener(isolate);
            Self::collect_garbage(isolate);
        }
        Self::on_exit(isolate, true);
        // Delete the platform explicitly here to write the tracing output to the
        // tracing file.
        if SHELL_OPTIONS.trace_enabled.to_bool() {
            tracing_controller.stop_tracing();
        }
        *G_DEFAULT_PLATFORM.p().m() = Ptr::null();
        G_PLATFORM.p().reset::<(), (), (), ()>(Ptr::null());
        *ARRAY_BUFFER_ALLOCATOR.p().m() = Ptr::null();
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainClosure {
    pub result: Ptr<i32>,
}

impl MainClosure {
    #[inline]
    pub unsafe fn call(&self) {
        rt::printf(c"============ Run: Produce code cache ============\n".p(), rt::va!());
        // First run to produce the cache
        rt::object!(CreateParams, create_params2 = get_default_isolate_create_params());
        // Use a different hash seed.
        V8_FLAGS.hash_seed.overwrite(V8_FLAGS.hash_seed.to_value() ^ 1337);
        let mut isolate2 = Isolate::make(create_params2);
        // Restore old hash seed.
        V8_FLAGS.hash_seed.overwrite(V8_FLAGS.hash_seed.to_value() ^ 1337);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate2));
            let console2 = make_garbage_collected_4::<D8Console, _, _>(
                isolate2.get_cpp_heap().get_allocation_handle(),
                isolate2.p(),
            );
            Shell::initialize(isolate2, console2, true);
            rt::object!(data2 = PerIsolateData::construct(isolate2));
            *self.result.m() =
                Shell::run_main(isolate2, /* last_run= */ false, optional_3::from_nullopt_t(NULLOPT));
            Shell::reset_on_profile_end_listener(isolate2);
        }
        // D8WasmAsyncResolvePromiseTask may be still in the runner at
        // this point. We need to terminate the task runners before the
        // Isolate to avoid retaining stray tasks with v8::Global pointing
        // into a reclaimed Isolate.
        notify_isolate_shutdown(*G_DEFAULT_PLATFORM.p(), isolate2);
        isolate2.dispose();
    }
}

pub unsafe fn main_(argc: i32, argv: Ptr<Ptr<i8>>) -> i32 { Shell::main(argc, argv) }
