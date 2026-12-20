// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/d8/d8.cc, src/d8/d8.h

use crate::builtin::__va_list_tag;
use crate::imports::{
    AdjustSlotSpanRing, Alloc_269, Alloc_271, EnableThreadCacheIfSupported, Init, InitConfigurablePool,
    SetLargestCachedSize, __errno_location, cout, ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr, ferror, fflush, fseek, ftell,
    fwrite, getcwd, init_PartitionOptions, mmap, mremap, munmap, open64_a3272, partition_alloc_ctor,
    partition_alloc_dtor, rewind, setDefault, sigemptyset, stderr, stdin, stdout, strcmp, strerror, strncmp, write,
};
use crate::include::cppgc::common::embedder_stack_state;
use crate::include::libplatform::libplatform::{
    InProcessStackDumping, MessageLoopBehavior, idle_task_support, in_process_stack_dumping, message_loop_behavior,
    priority_mode,
};
use crate::include::libplatform::v8_tracing::{TraceBuffer, TraceConfig, TraceWriter, TracingController};
use crate::include::v8_array_buffer::{
    ArrayBuffer, ArrayBufferBase, ArrayBufferView, ArrayBuffer_Allocator, ArrayBuffer_Allocator_vtable, BackingStore,
    SharedArrayBuffer, backing_store_initialization_mode,
};
use crate::include::v8_callbacks::{ModuleImportPhase, WasmAsyncSuccess, module_import_phase, wasm_async_success};
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_data::{Data, FixedArray};
use crate::include::v8_debug::StackTrace;
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_external::{External, kExternalPointerTypeTagDefault};
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{
    FunctionCallbackInfo_Value, PropertyCallbackInfo_Boolean, PropertyCallbackInfo_Value, ReturnValue_Value,
};
use crate::include::v8_inspector::{
    StringBuffer, StringBuffer_vtable, StringView, V8ContextInfo, V8Inspector, V8InspectorClient, V8InspectorSession,
    V8Inspector_Channel, V8StackTrace,
};
use crate::include::v8_internal::{MB, ManagedTypeId, ValueHelper, managed_type_id};
use crate::include::v8_isolate::{
    Isolate, Isolate_AllowJavascriptExecutionScope, Isolate_CreateParams, Isolate_MessageErrorLevel, Isolate_Scope,
    ResourceConstraints, context_dependants,
};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{
    EscapableHandleScope, HandleScope, LocalVector_Message, LocalVector_Module, LocalVector_Value, Local_Array,
    Local_ArrayBuffer, Local_ArrayBufferBase, Local_ArrayBufferView, Local_Context, Local_Data, Local_External,
    Local_FixedArray, Local_Function, Local_FunctionTemplate, Local_Message, Local_Module, Local_ModuleRequest,
    Local_Name, Local_Number, Local_Object, Local_ObjectTemplate, Local_Primitive, Local_PrimitiveArray, Local_Promise,
    Local_Resolver, Local_SharedArrayBuffer, Local_Signature, Local_String_, Local_Symbol, Local_UnboundScript,
    Local_Value, Local_WasmModuleObject, MaybeLocal_Context, MaybeLocal_Function, MaybeLocal_Module, MaybeLocal_Object,
    MaybeLocal_ObjectTemplate, MaybeLocal_Promise, MaybeLocal_Resolver, MaybeLocal_SharedArrayBuffer,
    MaybeLocal_String_, MaybeLocal_UnboundScript, MaybeLocal_Value, MaybeLocal_WasmModuleObject, SealHandleScope,
    v8_Local_Script_c65f6, v8_Local_Script_dacc5, v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_maybe::{Just_bool_148, Just_u32_148, Maybe_bool, Maybe_i32, Maybe_u32, Nothing_bool};
use crate::include::v8_message::{Message, ScriptOrigin, ScriptOriginOptions};
use crate::include::v8_microtask::microtasks_policy;
use crate::include::v8_microtask_queue::{MicrotaskQueue, MicrotasksScope};
use crate::include::v8_object::{None_, Object, ReadOnly, side_effect_type};
use crate::include::v8_persistent_handle::{
    Global_Context, Global_FixedArray, Global_Function, Global_FunctionTemplate, Global_Module, Global_Object,
    Global_ObjectTemplate, Global_Promise, Global_Resolver, Global_String_, Global_Value, PersistentBase_ArrayBuffer,
    PersistentBase_Context, PersistentBase_FixedArray, PersistentBase_Function, PersistentBase_FunctionTemplate,
    PersistentBase_Message, PersistentBase_Module, PersistentBase_Object, PersistentBase_ObjectTemplate,
    PersistentBase_Promise, PersistentBase_Resolver, PersistentBase_SharedArrayBuffer, PersistentBase_String_,
    PersistentBase_Value, PersistentBase_WasmModuleObject,
};
use crate::include::v8_platform::{
    Allocator, PageAllocator, Platform, Platform_vtable, Task, TaskRunner, Task_vtable, TracingController_vtable,
    VirtualAddressSpace, VirtualAddressSpace_vtable, page_permissions,
};
use crate::include::v8_primitive::{
    Integer, Name, Null, Number, PrimitiveArray, String_, String__ExternalOneByteStringResource, String__Utf8Value,
    String__WriteFlags, Symbol, True, Undefined, new_string_type,
};
use crate::include::v8_profiler::{
    CpuProfile, CpuProfiler, CpuProfilingOptions, cpu_profile_source, kDebugNaming, kLazyLogging, kLeafNodeLineNumbers,
};
use crate::include::v8_promise::{Promise, PromiseRejectMessage, Promise_Resolver, kPromiseHandlerAddedAfterReject};
use crate::include::v8_sandbox::SandboxHardwareSupport;
use crate::include::v8_script::{
    Module, ModuleRequest, Script, ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_CompileOptions,
    ScriptCompiler_ConsumeCodeCacheTask, ScriptCompiler_ExternalSourceStream, ScriptCompiler_ScriptStreamingTask,
    ScriptCompiler_Source, ScriptCompiler_StreamedSource, ScriptCompiler_StreamedSource_Encoding, ScriptType,
    UnboundScript, script_type,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_statistics::{
    MeasureMemoryDelegate, MeasureMemoryMode, measure_memory_execution, measure_memory_mode,
};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_typed_array::Uint8Array;
use crate::include::v8_value::Value;
use crate::include::v8_value_serializer::{
    SharedValueConveyor, ValueDeserializer, ValueDeserializer_Delegate, ValueSerializer, ValueSerializer_Delegate,
    value_serializer_shared_immutable_array_buffer_mode,
};
use crate::include::v8_wasm::{CompiledWasmModule, WasmMemoryMapDescriptor, WasmModuleObject};
use crate::lib::__atomic::atomic::{
    __atomic_base_bool_0, __atomic_base_i32_0, __atomic_base_i32_1, __atomic_base_usize_0, __atomic_base_usize_1,
    atomic_bool, atomic_i32, atomic_u8, atomic_usize,
};
use crate::lib::__atomic::memory_order::{memory_order_relaxed, memory_order_seq_cst};
use crate::lib::__atomic::support::__cxx_atomic_impl_bool;
use crate::lib::__atomic::support::c11::__cxx_atomic_base_impl_bool;
use crate::lib::__iterator::ostream_iterator::ostream_iterator_string;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::{
    __Cr_shared_ptr_Allocator_aebb4, __Cr_shared_ptr_BackingStore_e6e27, shared_ptr_TaskRunner,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{optional_i32, optional_string, optional_usize};
use crate::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tuple::ignore::{__ignore_type, ignore_};
use crate::lib::__vector::vector::vector_string;
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::ctype::isspace;
use crate::lib::fstream::{ifstream, ofstream};
use crate::lib::iomanip::setw;
use crate::lib::ios::{ios, ios_base, left, right};
use crate::lib::istream::{getline_i8_char_traits_i8_allocator_i8_i8, istream};
use crate::lib::source_location::source_location;
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::stdlib::atoi;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8_3740, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref, string,
};
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_ZERO_ERROR};
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_alloc::PartitionAllocator;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_alloc_constants::kMaxEmptySlotSpanRingSize;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_root::{PartitionOptions, PartitionRoot};
use crate::lib::third_party::partition_alloc::src::partition_alloc::shim::allocator_shim_default_dispatch_to_partition_alloc::{ConfigurePartitionsForTesting,
kDefaultPartitionIndex};
use crate::lib::third_party::partition_alloc::src::partition_alloc::thread_isolation::pkey::kInvalidPkey_;
use crate::lib::unordered_map::unordered_map_string_string;
use crate::lib::unordered_set::unordered_set_usize;
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::stdio2::{fgets, fread};
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::src::api::api::Utils;
use crate::src::base::atomicops::{Acquire_Load_isize, Relaxed_Load_i8, Release_Store_isize};
use crate::src::base::hashing::Hasher;
use crate::src::base::lazy_instance::LazyMutex;
use crate::src::base::logging::{CmpEQImpl_bool_bool, CmpEQImpl_usize_usize, CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::base::macros::{RoundUp_usize, Use};
use crate::src::base::memcopy::MemCopy;
use crate::src::base::numerics::safe_conversions::checked_cast_i32_CheckOnFailure_usize;
use crate::src::base::platform::memory::{Free, Realloc};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{
    OS, OS_MemoryMappedFile, OS_MemoryMappedFile_vtable, Thread, Thread_Options, Thread_Priority, Thread_vtable,
    os_memory_mapped_file_file_mode, thread_priority,
};
use crate::src::base::platform::platform_posix::PosixMemoryMappedFile;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::{TimeConstants, TimeDelta, TimeTicks, op_add_TimeTicks_ref};
use crate::src::base::platform::wrappers::{Fclose, Fopen};
use crate::src::base::strong_alias::ReportStatisticsMode;
use crate::src::base::sys_info::SysInfo;
use crate::src::base::unique_array::{UniqueArray_const_u8, UniqueArray_i8, UniqueArray_u8, UniqueCopyOf_u8};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{
    Vector_const_u8, Vector_i8, Vector_u8,
    base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69,
};
use crate::src::baseline::bytecode_offset_iterator::BytecodeOffsetIterator;
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::common::globals::{
    NOT_NATIVES_CODE, allocation_type, construct_language_mode, garbage_collection_reason, repl_mode,
};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher;
use crate::src::copies::base::logging::{
    CmpEQImpl_i32_isize, base_CmpEQImpl_Isolate_ptr_Isolate_ptr_Isolate_ptr_Isolate_ptr_424_fae69,
};
use crate::src::copies::lib::__algorithm::find::find___wrap_iter_i32_ptr_i32;
use crate::src::copies::lib::__algorithm::replace::replace___wrap_iter_i8_ptr_i8;
use crate::src::copies::lib::__iterator::wrap_iter::op_eq___wrap_iter_i32_ptr_ref;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Platform_41566, __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_TracingController_8df68,
    __Cr_unique_ptr_TracingController_f7ec3, __Cr_unique_ptr_u16_array_96984, make_unique_7823,
    make_unique_TracingController_0, make_unique_u16_array_0, make_unique_u8_array_0, unique_ptr_Allocator,
    unique_ptr_BytecodeOffsetIterator, unique_ptr_CachedData, unique_ptr_DeepSerializationResult,
    unique_ptr_DiscardedSamplesDelegate, unique_ptr_ExternalSourceStream, unique_ptr_MemoryMappedFile,
    unique_ptr_ScriptStreamingTask, unique_ptr_StringBuffer, unique_ptr_V8Inspector, unique_ptr_V8InspectorSession,
    unique_ptr_u8_array,
};
use crate::src::copies::lib::__optional::optional::{
    __optional_storage_base_string_view, optional_DisallowSandboxAccess, optional_ScriptOrigin, optional_string_view,
};
use crate::src::copies::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::src::copies::lib::__utility::pair::{get_0_e4f4, get_1_89fb, pair_cca7};
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_shared_ptr_BackingStore_3182a, vector_CompiledWasmModule, vector_Global_ArrayBuffer,
    vector_WasmFunction, vector_const_i8_ptr, vector_i32, vector_u32,
};
use crate::src::copies::lib::array::to_array_Local_String__1;
use crate::src::copies::lib::map::{__map_iterator_51cf, map_u32_u32};
use crate::src::copies::lib::span::{span_const_Local_String_, span_const_u8};
use crate::src::copies::lib::sstream::istringstream;
use crate::src::copies::lib::string::op_add_i8_char_traits_i8_allocator_i8;
use crate::src::d8::async_hooks_wrapper::AsyncHooks;
use crate::src::d8::copies::include::cppgc::allocation::MakeGarbageCollected_D8Console_Isolate_ptr_ref;
use crate::src::d8::copies::include::v8_local_handle::MaybeLocal_PrimitiveArray;
use crate::src::d8::copies::include::v8_persistent_handle::Global_Message;
use crate::src::d8::copies::lib::__algorithm::copy::copy_7d9c;
use crate::src::d8::copies::lib::__algorithm::find::find_bb27;
use crate::src::d8::copies::lib::__algorithm::sort::sort_5d3b;
use crate::src::d8::copies::lib::__atomic::atomic::{__atomic_base_State_0, atomic_State};
use crate::src::d8::copies::lib::__functional::function::function_fn;
use crate::src::d8::copies::lib::__functional::operations::equal_to_Global_Module;
use crate::src::d8::copies::lib::__hash_table::{
    __hash_const_iterator_07e7, __hash_const_iterator_9eb6, op_ne, op_ne___hash_const_iterator_9eb6_ref,
};
use crate::src::d8::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_073e, __wrap_iter_6365, __wrap_iter_9936, __wrap_iter_e6a0, op_eq, op_eq___wrap_iter_6365_ref,
    op_eq___wrap_iter_Global_ArrayBuffer_ptr_ref,
};
use crate::src::d8::copies::lib::__memory::shared_ptr::{
    enable_shared_from_this_Worker, make_shared_ModuleEmbedderData_Isolate_ptr_0,
    make_shared_Worker_Isolate_ptr_ref_i8_ptr_0, make_shared_ca0d, shared_ptr_Worker,
};
use crate::src::d8::copies::lib::__memory::unique_ptr::{
    make_unique_29ac, make_unique_30c3, make_unique_7533, make_unique_848e, make_unique_8d4f,
    make_unique_FileSourceStream_ce65, make_unique_RandomNumberGenerator_0, make_unique_SetTimeoutTask_8983,
    make_unique_bc28, unique_ptr_Channel, unique_ptr_CheckMessageFromWorkerTask, unique_ptr_CleanUpWorkerTask,
    unique_ptr_CompileSourceStream, unique_ptr_RandomNumberGenerator, unique_ptr_SerializationData,
    unique_ptr_u8_DataDeleter,
};
use crate::src::d8::copies::lib::__optional::optional::{
    __optional_storage_base_Utf8Value, optional_Scope, optional_SharedValueConveyor, optional_UniqueArray_i8,
    optional_Utf8Value,
};
use crate::src::d8::copies::lib::__utility::pair::{
    __Cr_make_pair_string_ref_ModuleType_ref_string_ref_ModuleType_ref_525_5b485,
    __Cr_make_pair_string_ref_ModuleType_ref_string_ref_ModuleType_ref_525_b2657, get_0_Global_String__Global_Module,
    get_1_Global_String__Global_Module, make_pair_34d3, make_pair_6762, make_pair_Global_Context_Global_Function,
    make_pair_Global_Function_Global_Context, make_pair_Global_Module_string_ref, make_pair_string_ref_ModuleType,
    pair_1397, pair_Global_Context_Global_Function, pair_Global_Function_Global_Context, pair_Global_Module_string,
    pair_Global_String__Global_Module, pair_Local_Context_Local_Function, pair_b632, pair_cfc1, pair_d90b,
    pair_string_ModuleType, pair_string_ScriptType,
};
use crate::src::d8::copies::lib::__vector::vector::{
    vector_3d68, vector_3df2, vector_85a0, vector_BundlePart, vector_ExecutionItem, vector_Global_SharedArrayBuffer,
    vector_Global_WasmModuleObject, vector_Realm, vector_pair_string_Counter_ptr, vector_unique_ptr_SerializationData,
};
use crate::src::d8::copies::lib::map::{
    __map_const_iterator_df52, __map_iterator_db7e, __map_iterator_f2ec, __map_iterator_fbf0, map_16a7, map_6c33,
    map_Isolate_ptr_32c4, map_c187, map_fd8b, op_eq___map_const_iterator_df52_ref, op_ne___map_iterator_db7e_ref,
    op_ne___map_iterator_f2ec_ref, op_ne___map_iterator_fbf0_ref,
};
use crate::src::d8::copies::lib::set::set_shared_ptr_Worker;
use crate::src::d8::copies::lib::source_location::{
    __Cr_source_location___impl_value_2ce2a, __Cr_source_location___impl_value_32313,
    __Cr_source_location___impl_value_6dea0, __Cr_source_location___impl_value_71178,
    __Cr_source_location___impl_value_7ca75, __Cr_source_location___impl_value_a0448,
    __Cr_source_location___impl_value_ad189,
};
use crate::src::d8::copies::lib::tuple::{
    get_0_Global_Promise_0ea1, get_1_Global_Promise_6b76, get_2_Global_Promise_8105, tuple_Global_Promise_67ea,
};
use crate::src::d8::copies::lib::unordered_map::{
    __hash_map_iterator_a77a, op_eq___hash_map_iterator_cef4_ref, op_eq___hash_map_iterator_e989_ref,
    op_eq___hash_map_iterator_fedd_ref, unordered_map_Global_Module_f4b6, unordered_map_string_Counter_ptr,
    unordered_map_string_f64, unordered_map_void_ptr_void_ptr,
};
use crate::src::d8::copies::lib::unordered_set::{unordered_set_DynamicImportData_ptr, unordered_set_shared_ptr_Worker};
use crate::src::d8::copies::src::base::hashing::hash_combine_i32_f64_f64;
use crate::src::d8::copies::src::base::logging::{CmpEQImpl_6425, CmpNEImpl_dcb7};
use crate::src::d8::copies::src::base::once::CallOnce_FunctionCallbackInfo_Value_ptr;
use crate::src::d8::copies::src::base::strong_alias::KeepFlag;
use crate::src::d8::copies::src::handles::handles::{DirectHandle_CppGCManaged_ModuleEmbedderData, handle_5d1e};
use crate::src::d8::copies::src::objects::casting::{
    Cast_14d4, Cast_28e4, Cast_7a25, Cast_JSBoundFunction_dbd9, Cast_JSFunction_da6d, Cast_JSGlobalProxy_2804,
    Cast_aea0, Cast_c63e,
};
use crate::src::d8::copies::src::objects::managed::{
    CppGCManaged_ModuleEmbedderData, CppGCManaged_ModuleEmbedderData_Ptr, CppGCManaged_Worker, CppGCManaged_Worker_Ptr,
};
use crate::src::d8::copies::src::tracing::trace_event::AddTraceEventWithTimestamp_f64_ref;
use crate::src::d8::d8_console::D8Console;
use crate::src::d8::d8_js::Shell_stringify_source_;
use crate::src::d8::d8_platforms::{
    MakeDelayedTasksPlatform, MakePredictablePlatform, kProcessGlobalPredictablePlatformWorkerTaskQueue,
};
use crate::src::debug::debug_interface::{
    Coverage, Coverage_BlockData, Coverage_FunctionData, Coverage_ScriptData, DebugDelegate, DebugDelegate_VTABLE,
    SetConsoleDelegate, SetDebugDelegate,
};
use crate::src::debug::interface_types::{ConsoleDelegate, Location, coverage_mode};
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::execution::{Execution, execution_message_handling};
use crate::src::execution::isolate::{SaveAndSwitchContext, StackLimitCheck};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::v8threads::ThreadManager;
use crate::src::execution::vm_state::VMState_2;
use crate::src::flags::flags::{
    FlagList, FlagList_HelpOptions, FlagValue_bool, FlagValue_const_i8_ptr, FlagValue_usize, v8_flags,
};
use crate::src::handles::handles::{
    DirectHandle_Context, DirectHandle_JSFunction, DirectHandle_Object, DirectHandle_Script,
    DirectHandle_WasmModuleObject, Handle_TrustedByteArray, handle_BytecodeArray, handle_TrustedByteArray,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_FixedArray, MaybeDirectHandle_Map, MaybeDirectHandle_Object, kNullMaybeHandle,
};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::{EmbedderStackStateScope, Heap, embedder_stack_state_origin};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::{ParkedMutexGuard, ParkedScope, ParkingSemaphore};
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::libplatform::default_platform::{
    NewDefaultPlatform, NewSingleThreadedDefaultPlatform, NotifyIsolateShutdown, PumpMessageLoop, RunIdleTasks,
};
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::log_file::LogFile;
use crate::src::logging::tracing_flags::TracingFlags;
use crate::src::maglev::maglev_concurrent_dispatcher::MaglevConcurrentDispatcher;
use crate::src::objects::casting::{
    Cast_FixedArray_Object_Tagged, Cast_HeapObject_Object_Handle, Cast_Script_HeapObject_Tagged,
    Cast_WasmModuleObject_Object_Handle,
};
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array_base::kMaxFixedArrayCapacity;
use crate::src::objects::heap_object::{
    IsJSBoundFunction_Tagged_HeapObject, IsJSFunctionOrBoundFunctionOrWrappedFunction_Tagged_HeapObject,
    IsJSGlobalProxy_Tagged_HeapObject, IsJSWrappedFunction_Tagged_HeapObject,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_function::{JSBoundFunction, JSFunction, JSWrappedFunction};
use crate::src::objects::js_objects::JSGlobalProxy;
use crate::src::objects::lookup_cache::DescriptorLookupCache;
use crate::src::objects::managed::CppGCManaged_NativeModule_Ptr;
use crate::src::objects::object_predicates::{IsHeapObject, IsSmi_Tagged_Object};
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_Context, Tagged_JSCallable};
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parsing::ParseProgram;
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::src::profiler::profile_generator::ProfileNode;
use crate::src::runtime::runtime::g_num_isolates_for_testing;
use crate::src::sandbox::hardware_support::HardwareSandboxingDisabledOrSupportsSignalDeliveryInSandbox;
use crate::src::sandbox::sandbox::Sandbox;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::snapshot::snapshot::Snapshot;
use crate::src::strings::owning_external_string_resource::OwningExternalOneByteStringResource;
use crate::src::tasks::cancelable_task::{CancelableTask, CancelableTaskManager};
use crate::src::tracing::trace_event::{
    AddTraceEventWithTimestamp, TraceEventHelper, TraceID, kEnabledForEventCallback_CategoryGroupEnabledFlags,
    kEnabledForRecording_CategoryGroupEnabledFlags, kNoId,
};
use crate::src::utils::allocation::{AllocatePageSize, StrDup};
use crate::src::utils::utils::{PrintF, ReadFile__IO_FILE_ptr};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_js::WasmJs;
use crate::src::wasm::wasm_module::WasmFunction;
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_serialization::{DeserializeNativeModule, WasmSerializer};
use crate::third_party::libc__::src::src::string::to_string_i32;

// Set on worker threads to the current Worker instance.
rt::thread_local! { pub static current_worker_: *mut Worker; }

pub const kInspectorClientTag: u16 = 1;

// Modules declared by all bundles executed in the current run. Worker threads
// read this map when importing modules, so accesses need to hold
// bundle_module_files_mutex.
pub static bundle_module_files_mutex: rt::Global<LazyMutex> = rt::Global::zeroed();

pub static bundle_module_files: rt::Global<unordered_map_string_string> = rt::Global::zeroed();

pub unsafe fn start_bundle_module_files() {
    *bundle_module_files.p() = unordered_map_string_string::new();
    rt::at_exit(bundle_module_files.p());
}

// Used for naming anonymous bundle entrypoints. Only accessed on the main
// thread.
pub static bundle_anon_module_counter: rt::Global<i32> = rt::Global::new(0);

pub static fuzzilli_reprl: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn GetDefaultIsolateCreateParams(ret: *mut Isolate_CreateParams) {
    Isolate_CreateParams::ctor(ret);
    let _create_params = rt::guard(ret);
    ResourceConstraints::ConfigureDefaults(
        &raw mut (*ret).constraints,
        SysInfo::AmountOfPhysicalMemory() as usize,
        SysInfo::AmountOfVirtualMemory() as usize,
    );
    (*ret).array_buffer_allocator = *Shell_array_buffer_allocator.p();
    _create_params.forget();
}

// ArrayBuffer allocator that never allocates over 10MB.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockArrayBufferAllocator {
    pub base: ArrayBuffer_Allocator,
    pub allocator_: *mut ArrayBuffer_Allocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockArrayBufferAllocator_vtable {
    pub destroy: unsafe fn(*mut MockArrayBufferAllocator),
    pub delete: unsafe fn(*mut MockArrayBufferAllocator),
    pub Allocate: unsafe fn(*mut MockArrayBufferAllocator, usize) -> *mut rt::c_void,
    pub AllocateUninitialized: unsafe fn(*mut MockArrayBufferAllocator, usize) -> *mut rt::c_void,
    pub Free: unsafe fn(*mut MockArrayBufferAllocator, *mut rt::c_void, usize),
    pub MaxAllocationSize: unsafe fn(*const MockArrayBufferAllocator) -> usize,
    pub GetPageAllocator: unsafe fn(*mut MockArrayBufferAllocator) -> *mut PageAllocator,
}

pub static MockArrayBufferAllocator_VTABLE: rt::Const<(rt::VTable<MockArrayBufferAllocator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockArrayBufferAllocator_vtable {
            destroy: MockArrayBufferAllocator::dtor,
            delete: |p0| unsafe {
                MockArrayBufferAllocator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Allocate: MockArrayBufferAllocator::Allocate,
            AllocateUninitialized: MockArrayBufferAllocator::AllocateUninitialized,
            Free: MockArrayBufferAllocator::Free,
            MaxAllocationSize: |p0| unsafe {
                ArrayBuffer_Allocator::MaxAllocationSize(p0 as *const ArrayBuffer_Allocator)
            },
            GetPageAllocator: MockArrayBufferAllocator::GetPageAllocator,
        },
    },));

impl MockArrayBufferAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuffer_Allocator::dtor(this as *mut ArrayBuffer_Allocator); }

    #[inline]
    pub unsafe fn new(allocator: *mut ArrayBuffer_Allocator) -> Self {
        let mut this = Self { base: ArrayBuffer_Allocator::new(), allocator_: allocator };
        this.base.vptr = &raw const MockArrayBufferAllocator_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, length: usize) -> *mut rt::c_void {
        ((**((*this).allocator_ as *const *const ArrayBuffer_Allocator_vtable)).Allocate)(
            (*this).allocator_,
            Self::Adjust(this, length),
        )
    }

    #[inline]
    pub unsafe fn AllocateUninitialized(this: *mut Self, length: usize) -> *mut rt::c_void {
        ((**((*this).allocator_ as *const *const ArrayBuffer_Allocator_vtable)).AllocateUninitialized)(
            (*this).allocator_,
            Self::Adjust(this, length),
        )
    }

    #[inline]
    pub unsafe fn Free(this: *mut Self, data: *mut rt::c_void, length: usize) {
        ((**((*this).allocator_ as *const *const ArrayBuffer_Allocator_vtable)).Free)(
            (*this).allocator_,
            data,
            Self::Adjust(this, length),
        );
    }

    #[inline]
    pub unsafe fn GetPageAllocator(this: *mut Self) -> *mut PageAllocator {
        ((**((*this).allocator_ as *const *const ArrayBuffer_Allocator_vtable)).GetPageAllocator)((*this).allocator_)
    }

    #[inline]
    pub unsafe fn Adjust(this: *mut Self, length: usize) -> usize {
        let kAllocationLimit = (10 * MB) as usize;
        if length > kAllocationLimit { AllocatePageSize() } else { length }
    }
}

// ArrayBuffer allocator that can be equipped with a limit to simulate system
// OOM.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockArrayBufferAllocatorWithLimit {
    pub base: MockArrayBufferAllocator,
    pub limit_: usize,
    pub space_left_: atomic_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockArrayBufferAllocatorWithLimit_vtable {
    pub destroy: unsafe fn(*mut MockArrayBufferAllocatorWithLimit),
    pub delete: unsafe fn(*mut MockArrayBufferAllocatorWithLimit),
    pub Allocate: unsafe fn(*mut MockArrayBufferAllocatorWithLimit, usize) -> *mut rt::c_void,
    pub AllocateUninitialized: unsafe fn(*mut MockArrayBufferAllocatorWithLimit, usize) -> *mut rt::c_void,
    pub Free: unsafe fn(*mut MockArrayBufferAllocatorWithLimit, *mut rt::c_void, usize),
    pub MaxAllocationSize: unsafe fn(*const MockArrayBufferAllocatorWithLimit) -> usize,
    pub GetPageAllocator: unsafe fn(*mut MockArrayBufferAllocatorWithLimit) -> *mut PageAllocator,
}

pub static MockArrayBufferAllocatorWithLimit_VTABLE: rt::Const<
    (rt::VTable<MockArrayBufferAllocatorWithLimit_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MockArrayBufferAllocatorWithLimit_vtable {
        destroy: MockArrayBufferAllocatorWithLimit::dtor,
        delete: |p0| unsafe {
            MockArrayBufferAllocatorWithLimit::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Allocate: MockArrayBufferAllocatorWithLimit::Allocate,
        AllocateUninitialized: MockArrayBufferAllocatorWithLimit::AllocateUninitialized,
        Free: MockArrayBufferAllocatorWithLimit::Free,
        MaxAllocationSize: MockArrayBufferAllocatorWithLimit::MaxAllocationSize,
        GetPageAllocator: |p0| unsafe {
            MockArrayBufferAllocator::GetPageAllocator(p0 as *mut MockArrayBufferAllocator)
        },
    },
},));

impl MockArrayBufferAllocatorWithLimit {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MockArrayBufferAllocator::dtor(this as *mut MockArrayBufferAllocator); }

    #[inline]
    pub unsafe fn new(allocator: *mut ArrayBuffer_Allocator, allocation_limit: usize) -> Self {
        let mut this = Self {
            base: MockArrayBufferAllocator::new(allocator),
            limit_: allocation_limit,
            space_left_: atomic_usize::new_usize(allocation_limit),
        };
        this.base.base.vptr = &raw const MockArrayBufferAllocatorWithLimit_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, length: usize) -> *mut rt::c_void {
        if length > __atomic_base_usize_0::to_usize(&raw const (*this).space_left_.base.base) {
            return std::ptr::null_mut::<rt::c_void>();
        }
        __atomic_base_usize_1::op_sub_assign(&raw mut (*this).space_left_.base, length);
        MockArrayBufferAllocator::Allocate(this as *mut MockArrayBufferAllocator, length)
    }

    #[inline]
    pub unsafe fn AllocateUninitialized(this: *mut Self, length: usize) -> *mut rt::c_void {
        if length > __atomic_base_usize_0::to_usize(&raw const (*this).space_left_.base.base) {
            return std::ptr::null_mut::<rt::c_void>();
        }
        __atomic_base_usize_1::op_sub_assign(&raw mut (*this).space_left_.base, length);
        MockArrayBufferAllocator::AllocateUninitialized(this as *mut MockArrayBufferAllocator, length)
    }

    #[inline]
    pub unsafe fn Free(this: *mut Self, data: *mut rt::c_void, length: usize) {
        __atomic_base_usize_1::op_add_assign(&raw mut (*this).space_left_.base, length);
        MockArrayBufferAllocator::Free(this as *mut MockArrayBufferAllocator, data, length);
    }

    #[inline]
    pub unsafe fn MaxAllocationSize(this: *const Self) -> usize { (*this).limit_ }
}

// This is a mock allocator variant that provides a huge virtual allocation
// backed by a small real allocation that is repeatedly mapped. If you create an
// array on memory allocated by this allocator, you will observe that elements
// will alias each other as if their indices were modulo-divided by the real
// allocation length.
// The purpose is to allow stability-testing of huge (typed) arrays without
// actually consuming huge amounts of physical memory.
// This is currently only available on Linux because it relies on {mremap}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiMappedAllocator {
    pub base: ArrayBuffer_Allocator,
    pub allocator_: *mut ArrayBuffer_Allocator,
    pub regions_: unordered_map_void_ptr_void_ptr,
    pub regions_mutex_: Mutex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiMappedAllocator_vtable {
    pub destroy: unsafe fn(*mut MultiMappedAllocator),
    pub delete: unsafe fn(*mut MultiMappedAllocator),
    pub Allocate: unsafe fn(*mut MultiMappedAllocator, usize) -> *mut rt::c_void,
    pub AllocateUninitialized: unsafe fn(*mut MultiMappedAllocator, usize) -> *mut rt::c_void,
    pub Free: unsafe fn(*mut MultiMappedAllocator, *mut rt::c_void, usize),
    pub MaxAllocationSize: unsafe fn(*const MultiMappedAllocator) -> usize,
    pub GetPageAllocator: unsafe fn(*mut MultiMappedAllocator) -> *mut PageAllocator,
}

impl rt::Destroy for MultiMappedAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiMappedAllocator) { MultiMappedAllocator::dtor(this) }
}

pub static MultiMappedAllocator_VTABLE: rt::Const<(rt::VTable<MultiMappedAllocator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MultiMappedAllocator_vtable {
            destroy: MultiMappedAllocator::dtor,
            delete: |p0| unsafe {
                MultiMappedAllocator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Allocate: MultiMappedAllocator::Allocate,
            AllocateUninitialized: MultiMappedAllocator::AllocateUninitialized,
            Free: MultiMappedAllocator::Free,
            MaxAllocationSize: |p0| unsafe {
                ArrayBuffer_Allocator::MaxAllocationSize(p0 as *const ArrayBuffer_Allocator)
            },
            GetPageAllocator: MultiMappedAllocator::GetPageAllocator,
        },
    },));

impl MultiMappedAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MultiMappedAllocator_VTABLE.0.0.slots as *const rt::Table;
        Mutex::dtor(&raw mut (*this).regions_mutex_);
        unordered_map_void_ptr_void_ptr::dtor(&raw mut (*this).regions_);
        ArrayBuffer_Allocator::dtor(this as *mut ArrayBuffer_Allocator);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocator: *mut ArrayBuffer_Allocator) {
        *(this as *mut ArrayBuffer_Allocator) = ArrayBuffer_Allocator::new();
        (*this).base.vptr = &raw const MultiMappedAllocator_VTABLE.0.0.slots as *const rt::Table;
        (*this).allocator_ = allocator;
        (*this).regions_ = unordered_map_void_ptr_void_ptr::new();
        Mutex::ctor(&raw mut (*this).regions_mutex_);
    }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, length: usize) -> *mut rt::c_void {
        if length < Self::kChunkSize {
            return ((**((*this).allocator_ as *const *const ArrayBuffer_Allocator_vtable)).Allocate)(
                (*this).allocator_,
                length,
            );
        }
        // We use mmap, which initializes pages to zero anyway.
        Self::AllocateUninitialized(this, length)
    }

    #[inline]
    pub unsafe fn AllocateUninitialized(this: *mut Self, length: usize) -> *mut rt::c_void {
        if length < Self::kChunkSize {
            return ((**((*this).allocator_ as *const *const ArrayBuffer_Allocator_vtable)).AllocateUninitialized)(
                (*this).allocator_,
                length,
            );
        }
        let rounded_length = RoundUp_usize(length, Self::kChunkSize as isize);
        let prot: i32 = 1 | 2;
        // We have to specify MAP_SHARED to make {mremap} below do what we want.
        let flags: i32 = 1 | 0x20;
        let real_alloc = mmap(std::ptr::null_mut::<rt::c_void>(), Self::kChunkSize, prot, flags, -1, 0);
        if real_alloc as usize as isize == -1 {
            // If we ran into some limit (physical or virtual memory, or number
            // of mappings, etc), return {nullptr}, which callers can handle.
            if *__errno_location() == 12 {
                return std::ptr::null_mut::<rt::c_void>();
            }
            V8_Fatal(
                c"mmap (real) failed with error %d: %s".as_ptr(),
                rt::va!(*__errno_location(), strerror(*__errno_location())),
            );
        }
        // The backing memory must be allocated inside the sandbox as it will be
        // used for array buffer contents.
        // Here we go into somewhat less-well-defined territory by using the
        // sandbox's virtual address space to essentially just reserve a number of
        // OS pages inside the sandbox, but then using mremap to replace these
        // pages directly afterwards. In practice, this works fine however.
        let vas = Sandbox::address_space(Sandbox::current());
        let in_sandbox_page_reservation: usize = ((**(vas as *const *const VirtualAddressSpace_vtable)).AllocatePages)(
            vas,
            VirtualAddressSpace::kNoHint,
            rounded_length,
            VirtualAddressSpace::allocation_granularity(vas),
            page_permissions::kNoAccess,
        );
        let virtual_alloc: *mut rt::c_void = if in_sandbox_page_reservation != 0 {
            in_sandbox_page_reservation as *mut rt::c_void
        } else {
            usize::MAX as *mut rt::c_void
        };
        if virtual_alloc as usize as isize == -1 {
            if *__errno_location() == 12 {
                // Undo earlier, successful mappings.
                munmap(real_alloc, Self::kChunkSize);
                return std::ptr::null_mut::<rt::c_void>();
            }
            V8_Fatal(
                c"mmap (virtual) failed with error %d: %s".as_ptr(),
                rt::va!(*__errno_location(), strerror(*__errno_location())),
            );
        }
        let virtual_base = virtual_alloc as usize;
        let virtual_end: usize = virtual_base.wrapping_add(rounded_length);
        let mut to_map = virtual_base;
        while to_map < virtual_end {
            // Specifying 0 as the "old size" causes the existing map entry to not
            // get deleted, which is important so that we can remap it again in the
            // next iteration of this loop.
            let result = mremap(real_alloc, 0, Self::kChunkSize, 1 | 2, to_map as *mut rt::c_void);
            if result as usize as isize == -1 {
                if *__errno_location() == 12 {
                    // Undo earlier, successful mappings.
                    munmap(real_alloc, Self::kChunkSize);
                    ((**(vas as *const *const VirtualAddressSpace_vtable)).FreePages)(
                        vas,
                        in_sandbox_page_reservation,
                        rounded_length,
                    );
                    return std::ptr::null_mut::<rt::c_void>();
                }
                V8_Fatal(
                    c"mremap failed with error %d: %s".as_ptr(),
                    rt::va!(*__errno_location(), strerror(*__errno_location())),
                );
            }
            to_map = to_map.wrapping_add(Self::kChunkSize);
        }
        let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).regions_mutex_));
        *unordered_map_void_ptr_void_ptr::op_index(&raw mut (*this).regions_, &raw const virtual_alloc) = real_alloc;
        virtual_alloc
    }

    #[inline]
    pub unsafe fn Free(this: *mut Self, data: *mut rt::c_void, length: usize) {
        if length < Self::kChunkSize {
            ((**((*this).allocator_ as *const *const ArrayBuffer_Allocator_vtable)).Free)(
                (*this).allocator_,
                data,
                length,
            );
            return;
        }
        let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).regions_mutex_));
        let real_alloc = *unordered_map_void_ptr_void_ptr::op_index(&raw mut (*this).regions_, &raw const data);
        munmap(real_alloc, Self::kChunkSize);
        let rounded_length = RoundUp_usize(length, Self::kChunkSize as isize);
        let vas = Sandbox::address_space(Sandbox::current());
        ((**(vas as *const *const VirtualAddressSpace_vtable)).FreePages)(vas, data as usize, rounded_length);
        unordered_map_void_ptr_void_ptr::erase(&raw mut (*this).regions_, &raw const data);
    }

    #[inline]
    pub unsafe fn GetPageAllocator(this: *mut Self) -> *mut PageAllocator {
        ((**((*this).allocator_ as *const *const ArrayBuffer_Allocator_vtable)).GetPageAllocator)((*this).allocator_)
    }

    // Aiming for a "Huge Page" (2M on Linux x64) to go easy on the TLB.
    pub const kChunkSize: usize = 2 * 1024 * 1024;
}

pub static g_default_platform: rt::Global<*mut Platform> = rt::Global::zeroed();

pub static g_platform: rt::Global<__Cr_unique_ptr_Platform_41566> = rt::Global::zeroed();

pub unsafe fn start_g_platform() { rt::at_exit(g_platform.p()); }

pub unsafe fn TryGetValue(
    isolate: *mut Isolate,
    context: Local_Context,
    object: Local_Object,
    property: *const i8,
) -> MaybeLocal_Value {
    let mut v8_str = String_::NewFromUtf8(isolate, property, new_string_type::kNormal, -1);
    if v8_str.IsEmpty() {
        return MaybeLocal_Value::new();
    }
    Object::Get_Local_Context_Local_Value(
        Local_Object::op_arrow(&raw const object),
        context,
        Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&raw mut v8_str)),
    )
}

pub unsafe fn GetWorkerFromInternalField(isolate: *mut Isolate, object: Local_Object) -> CppGCManaged_Worker_Ptr {
    if Object::InternalFieldCount(Local_Object::op_arrow(&raw const object)) != 1 {
        ThrowError_21(isolate, c"this is not a Worker".as_ptr() as *const [i8; 21]);
        return CppGCManaged_Worker_Ptr::new();
    }
    let handle = Utils::OpenDirectHandle_Data_ptr(
        Local_Data::op_deref(&Object::GetInternalField(Local_Object::op_arrow(&raw const object), 0)),
        false,
    );
    if IsSmi_Tagged_Object(handle.op_deref()) {
        ThrowError_53(isolate, c"Worker is defunct because main thread is terminating".as_ptr() as *const [i8; 53]);
        return CppGCManaged_Worker_Ptr::new();
    }
    let managed = Cast_28e4(handle, SourceLocation::CurrentIfDebug());
    CppGCManaged_Worker::ptr(managed.op_arrow().op_arrow().op_arrow())
}

pub unsafe fn GetThreadOptions(name: *const i8) -> Thread_Options {
    // On some systems (OSX 10.6) the stack size default is 0.5Mb or less
    // which is not enough to parse the big literal expressions used in tests.
    // The stack size should be at least StackGuard::kLimitSize + some
    // OS-specific padding for thread startup code.  2Mbytes seems to be enough.
    Thread_Options::new_i8_ptr_i32(name, 2 * MB)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PAInSandboxAllocator {
    pub base: Allocator,
    pub partition_: PartitionAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PAInSandboxAllocator_vtable {
    pub destroy: unsafe fn(*mut PAInSandboxAllocator),
    pub delete: unsafe fn(*mut PAInSandboxAllocator),
    pub Allocate: unsafe fn(*mut PAInSandboxAllocator, usize) -> *mut rt::c_void,
    pub AllocateUninitialized: unsafe fn(*mut PAInSandboxAllocator, usize) -> *mut rt::c_void,
    pub AllocateUninitializedOrCrash: unsafe fn(*mut PAInSandboxAllocator, usize) -> *mut rt::c_void,
    pub Free: unsafe fn(*mut PAInSandboxAllocator, *mut rt::c_void),
}

pub static PAInSandboxAllocator_VTABLE: rt::Const<(rt::VTable<PAInSandboxAllocator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PAInSandboxAllocator_vtable {
            destroy: PAInSandboxAllocator::dtor,
            delete: |p0| unsafe {
                PAInSandboxAllocator::dtor(p0);
                rt::operator_delete_aligned(p0 as *mut rt::c_void);
            },
            Allocate: PAInSandboxAllocator::Allocate,
            AllocateUninitialized: PAInSandboxAllocator::AllocateUninitialized,
            AllocateUninitializedOrCrash: PAInSandboxAllocator::AllocateUninitializedOrCrash,
            Free: PAInSandboxAllocator::Free,
        },
    },));

impl PAInSandboxAllocator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, sandbox: *mut Sandbox) {
        *(this as *mut Allocator) = Allocator::new();
        (*this).base.vptr = &raw const PAInSandboxAllocator_VTABLE.0.0.slots as *const rt::Table;
        partition_alloc_ctor(&raw mut (*this).partition_);
        let max_pool_size: usize = 17179869184;
        let min_pool_size: usize = 1073741824;
        let mut pool_size = max_pool_size;
        // Try to reserve the maximum size of the pool at first, then keep halving
        // the size on failure until it succeeds.
        let mut pool_base: usize = 0;
        while pool_base == 0 && pool_size >= min_pool_size {
            let this_1 = Sandbox::address_space(sandbox);
            pool_base = ((**(this_1 as *const *const VirtualAddressSpace_vtable)).AllocatePages)(
                this_1,
                VirtualAddressSpace::kNoHint,
                pool_size,
                pool_size,
                page_permissions::kNoAccess,
            );
            if pool_base == 0 {
                pool_size = pool_size / 2;
            }
        }
        rt::check!(pool_base != 0, V8_Fatal, c"pool_base");
        // Call PartitionAddressSpace::Init() first just to make sure metadata
        // region start is initialized and the configurable pool allocations do have
        // out-of-line metadata.
        Init();
        InitConfigurablePool(
            pool_base,
            pool_size,
            optional_i32::value_or_i32_ref(
                &mut {
                    let this_2 = Sandbox::address_space(sandbox);
                    ((**(this_2 as *const *const VirtualAddressSpace_vtable)).ActiveMemoryProtectionKey)(this_2)
                },
                kInvalidPkey_.p(),
            ),
        );
        rt::large!(opts, PartitionOptions);
        PartitionOptions::ctor(opts);
        (*opts).backup_ref_ptr = PartitionOptions::kDisabled;
        (*opts).use_configurable_pool = PartitionOptions::kAllowed;
        (*opts).allow_giga_allocations = PartitionOptions::kAllowed;
        {
            rt::large!(t_3, PartitionOptions);
            PartitionOptions::ctor_PartitionOptions_ref(t_3, opts);
            init_PartitionOptions(&raw mut (*this).partition_, t_3);
        }
        // Also adjust the limits for dirty bytes and slot span ring size in the
        // ArrayBuffer partition root assuming we are running foregrounded.
        let kForegroundMaxEmptySlotSpansDirtyBytesShift: i32 = 2;
        AdjustSlotSpanRing(
            PartitionAllocator::root(&raw mut (*this).partition_),
            kMaxEmptySlotSpanRingSize as i16,
            kForegroundMaxEmptySlotSpansDirtyBytesShift,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        partition_alloc_dtor(&raw mut (*this).partition_);
        Allocator::dtor(this as *mut Allocator);
    }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, size: usize) -> *mut rt::c_void { Self::AllocateInternal_3(this, size) }

    #[inline]
    pub unsafe fn AllocateUninitialized(this: *mut Self, size: usize) -> *mut rt::c_void {
        Self::AllocateInternal_1(this, size)
    }

    #[inline]
    pub unsafe fn AllocateUninitializedOrCrash(this: *mut Self, size: usize) -> *mut rt::c_void {
        let result = Self::AllocateUninitialized(this, size);
        if result.is_null() {
            V8::FatalProcessOutOfMemory(
                std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
                c"PAInSandboxAllocator::AllocateUninitializedOrCrash()".as_ptr(),
                V8_kNoOOMDetails.p(),
            );
        }
        result
    }

    #[inline]
    pub unsafe fn Free(this: *mut Self, ptr: *mut rt::c_void) {
        PartitionRoot::Free_1(PartitionAllocator::root(&raw mut (*this).partition_), ptr);
    }

    #[inline]
    pub unsafe fn AllocateInternal_3(this: *mut Self, length: usize) -> *mut rt::c_void {
        // The V8 sandbox requires all ArrayBuffer backing stores to be allocated
        // inside the sandbox address space. This isn't guaranteed if allocation
        // override hooks (which are e.g. used by GWP-ASan) are enabled or if a
        // memory tool (e.g. ASan) overrides malloc, so disable both.
        Alloc_271(PartitionAllocator::root(&raw mut (*this).partition_), length, c"PAInSandboxAllocator".as_ptr())
    }

    #[inline]
    pub unsafe fn AllocateInternal_1(this: *mut Self, length: usize) -> *mut rt::c_void {
        // The V8 sandbox requires all ArrayBuffer backing stores to be allocated
        // inside the sandbox address space. This isn't guaranteed if allocation
        // override hooks (which are e.g. used by GWP-ASan) are enabled or if a
        // memory tool (e.g. ASan) overrides malloc, so disable both.
        Alloc_269(PartitionAllocator::root(&raw mut (*this).partition_), length, c"PAInSandboxAllocator".as_ptr())
    }
}

pub static kIncludedCategoriesParam: rt::Const<[i8; 20]> = rt::Const::new(rt::chars(b"included_categories"));

pub static kTraceConfigParam: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"trace_config"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceConfigParser {
    pub _empty: u8,
}

impl TraceConfigParser {
    #[inline]
    pub unsafe fn FillTraceConfig(isolate: *mut Isolate, trace_config: *mut TraceConfig, json_str: Vector_i8) {
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        Self::FillTraceConfigImpl(isolate, context, trace_config, json_str);
        if TryCatch::HasCaught(&raw const try_catch) {
            rt::printf(c"Failed to parse trace config.\n\n".as_ptr(), rt::va!());
            Shell::ReportException(isolate, &raw const try_catch);
            OS::ExitProcess(1);
        }
    }

    #[inline]
    pub unsafe fn FillTraceConfigImpl(
        isolate: *mut Isolate,
        context: Local_Context,
        trace_config: *mut TraceConfig,
        json_str: Vector_i8,
    ) {
        if json_str.size() > String_::kMaxLength as usize {
            Isolate::ThrowError_25(isolate, c"Trace config is too big.".as_ptr() as *const [i8; 25]);
            return;
        }
        let length = checked_cast_i32_CheckOnFailure_usize(json_str.size());
        let source = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            json_str.data(),
            new_string_type::kNormal,
            length,
        ));
        let mut result = Local_Value::new();
        if !MaybeLocal_Value::ToLocal_Value(
            &JSON::Parse(context, source, optional_ScriptOrigin::new(nullopt)),
            &raw mut result,
        ) {
            return;
        }
        rt::check!(Value::IsObject(Local_Value::op_arrow(&raw const result)), V8_Fatal, c"result->IsObject()");
        let mut trace_config_object: Local_Object = result.As_Object();
        // Try reading 'trace_config' property from a full chrome trace config.
        // https://chromium.googlesource.com/chromium/src/+/master/docs/memory-infra/memory_infra_startup_tracing.md#the-advanced-way
        let mut maybe_trace_config_object = Local_Value::new();
        if MaybeLocal_Value::ToLocal_Value(
            &TryGetValue(isolate, context, trace_config_object, kTraceConfigParam.p() as *const i8),
            &raw mut maybe_trace_config_object,
        ) && Value::IsObject(Local_Value::op_arrow(&raw const maybe_trace_config_object))
        {
            trace_config_object = maybe_trace_config_object.As_Object();
        }
        Self::UpdateIncludedCategoriesList(isolate, context, trace_config_object, trace_config);
    }

    #[inline]
    pub unsafe fn UpdateIncludedCategoriesList(
        isolate: *mut Isolate,
        context: Local_Context,
        object: Local_Object,
        trace_config: *mut TraceConfig,
    ) -> i32 {
        let mut value = Local_Value::new();
        if !MaybeLocal_Value::ToLocal_Value(
            &TryGetValue(isolate, context, object, kIncludedCategoriesParam.p() as *const i8),
            &raw mut value,
        ) {
            return 0;
        }
        if Value::IsArray(Local_Value::op_arrow(&raw const value)) {
            let v8_array: Local_Array = value.As_Array();
            let mut i: i32 = 0;
            let length = Array::Length(Local_Array::op_arrow(&raw const v8_array)) as i32;
            while i < length {
                {
                    let mut v = Local_Value::new();
                    if !MaybeLocal_Value::ToLocal_Value(
                        &Object::Get(Local_Array::op_arrow(&raw const v8_array) as *mut Object, context, i as u32),
                        &raw mut v,
                    ) {
                        return 0;
                    }
                    let mut str_val = Local_String_::new();
                    if !MaybeLocal_String_::ToLocal_String_(
                        &Value::ToString(Local_Value::op_arrow(&raw const v), context),
                        &raw mut str_val,
                    ) {
                        return 0;
                    }
                    let mut str_ = rt::room!(String__Utf8Value);
                    String__Utf8Value::ctor(&raw mut str_, isolate, Local_Value::new_String_(str_val));
                    let _str = rt::guard(&raw mut str_);
                    TraceConfig::AddIncludedCategory(trace_config, String__Utf8Value::op_deref(&raw mut str_));
                }
                i = i.wrapping_add(1);
            }
            return Array::Length(Local_Array::op_arrow(&raw const v8_array)) as i32;
        }
        0
    }
}

pub unsafe fn CreateTraceConfigFromJSON(isolate: *mut Isolate, json_str: Vector_i8) -> *mut TraceConfig {
    let trace_config: *mut TraceConfig =
        rt::new_at(rt::operator_new(size_of::<TraceConfig>()) as *mut TraceConfig, TraceConfig::new());
    TraceConfigParser::FillTraceConfig(isolate, trace_config, json_str);
    trace_config
}

// static variables:
pub static Shell_counter_map_: rt::Global<*mut unordered_map_string_Counter_ptr> = rt::Global::zeroed();

pub static Shell_counter_mutex_: rt::Global<Mutex> = rt::Global::zeroed();

pub unsafe fn start_Shell_counter_mutex_() {
    Mutex::ctor(Shell_counter_mutex_.p());
    rt::at_exit(Shell_counter_mutex_.p());
}

pub static Shell_counters_file_: rt::Global<*mut OS_MemoryMappedFile> =
    rt::Global::new(std::ptr::null_mut::<OS_MemoryMappedFile>());

pub static Shell_local_counters_: rt::Global<CounterCollection> = rt::Global::zeroed();

pub unsafe fn start_Shell_local_counters_() { CounterCollection::ctor(Shell_local_counters_.p()); }

pub static Shell_counters_: rt::Global<*mut CounterCollection> = rt::Global::new(Shell_local_counters_.p());

pub static Shell_context_mutex_: rt::Global<LazyMutex> = rt::Global::zeroed();

pub unsafe fn start_Shell_context_mutex_() { *Shell_context_mutex_.p() = LazyMutex::new(); }

pub static Shell_kInitialTicks: rt::Late<TimeTicks> = rt::Late::zeroed();

pub unsafe fn start_Shell_kInitialTicks() { *Shell_kInitialTicks.start() = TimeTicks::Now(); }

pub static Shell_stringify_function_: rt::Global<Global_Function> = rt::Global::zeroed();

pub unsafe fn start_Shell_stringify_function_() { rt::at_exit(Shell_stringify_function_.p()); }

pub static Shell_profiler_end_callback_lock_: rt::Global<Mutex> = rt::Global::zeroed();

pub unsafe fn start_Shell_profiler_end_callback_lock_() {
    Mutex::ctor(Shell_profiler_end_callback_lock_.p());
    rt::at_exit(Shell_profiler_end_callback_lock_.p());
}

pub static Shell_profiler_end_callback_: rt::Global<map_Isolate_ptr_32c4> = rt::Global::zeroed();

pub unsafe fn start_Shell_profiler_end_callback_() {
    map_Isolate_ptr_32c4::ctor(Shell_profiler_end_callback_.p());
    rt::at_exit(Shell_profiler_end_callback_.p());
}

pub static Shell_workers_mutex_: rt::Global<LazyMutex> = rt::Global::zeroed();

pub unsafe fn start_Shell_workers_mutex_() { *Shell_workers_mutex_.p() = LazyMutex::new(); }

pub static Shell_allow_new_workers_: rt::Global<bool> = rt::Global::new(true);

pub static Shell_running_workers_: rt::Global<unordered_set_shared_ptr_Worker> = rt::Global::zeroed();

pub unsafe fn start_Shell_running_workers_() {
    *Shell_running_workers_.p() = unordered_set_shared_ptr_Worker::new();
    rt::at_exit(Shell_running_workers_.p());
}

pub static Shell_script_executed_: rt::Global<atomic_bool> = rt::Global::zeroed();

pub static Shell_valid_fuzz_script_: rt::Global<atomic_bool> = rt::Global::zeroed();

pub static Shell_cached_code_mutex_: rt::Global<LazyMutex> = rt::Global::zeroed();

pub unsafe fn start_Shell_cached_code_mutex_() { *Shell_cached_code_mutex_.p() = LazyMutex::new(); }

pub static Shell_cached_code_map_: rt::Global<map_6c33> = rt::Global::zeroed();

pub unsafe fn start_Shell_cached_code_map_() {
    map_6c33::ctor(Shell_cached_code_map_.p());
    rt::at_exit(Shell_cached_code_map_.p());
}

pub static Shell_unhandled_promise_rejections_: rt::Global<atomic_i32> = rt::Global::zeroed();

pub static Shell_fuzzilli_reprl_failed_: rt::Global<bool> = rt::Global::new(false);

pub static Shell_wasm_serialized_bytes_mutex_: rt::Global<LazyMutex> = rt::Global::zeroed();

pub unsafe fn start_Shell_wasm_serialized_bytes_mutex_() { *Shell_wasm_serialized_bytes_mutex_.p() = LazyMutex::new(); }

pub static Shell_wasm_serialized_bytes_hashes_: rt::Global<unordered_set_usize> = rt::Global::zeroed();

pub unsafe fn start_Shell_wasm_serialized_bytes_hashes_() {
    *Shell_wasm_serialized_bytes_hashes_.p() = unordered_set_usize::new();
    rt::at_exit(Shell_wasm_serialized_bytes_hashes_.p());
}

pub static Shell_evaluation_context_: rt::Global<Global_Context> = rt::Global::zeroed();

pub unsafe fn start_Shell_evaluation_context_() { rt::at_exit(Shell_evaluation_context_.p()); }

pub static Shell_array_buffer_allocator: rt::Global<*mut ArrayBuffer_Allocator> = rt::Global::zeroed();

pub static check_d8_flag_contradictions: rt::Global<bool> = rt::Global::new(true);

pub static exit_on_flag_contradictions: rt::Global<bool> = rt::Global::new(false);

pub static Shell_options: rt::Global<ShellOptions> = rt::Global::zeroed();

pub unsafe fn start_Shell_options() {
    ShellOptions::ctor(Shell_options.p());
    rt::at_exit(Shell_options.p());
}

pub static Shell_quit_once_: rt::Global<atomic_u8> = rt::Global::zeroed();

impl Shell {
    pub unsafe fn LookupCodeCache(
        isolate: *mut Isolate,
        source: Local_Value,
        mut type_: ScriptType,
    ) -> *mut ScriptCompiler_CachedData {
        let mut lock_guard = rt::room!(ParkedMutexGuard);
        ParkedMutexGuard::ctor_LocalIsolate_ptr(
            &raw mut lock_guard,
            crate::src::execution::isolate::Isolate::main_thread_local_isolate(
                isolate as *mut crate::src::execution::isolate::Isolate,
            ),
            LazyMutex::Pointer(Shell_cached_code_mutex_.p()),
        );
        let _lock_guard = rt::guard(&raw mut lock_guard);
        rt::check!(Value::IsString(Local_Value::op_arrow(&raw const source)), V8_Fatal, c"source->IsString()");
        let mut source_str = rt::room!(String__Utf8Value);
        String__Utf8Value::ctor(&raw mut source_str, isolate, source);
        let _source_str = rt::guard(&raw mut source_str);
        let mut key = rt::room!(pair_string_ScriptType);
        pair_string_ScriptType::ctor_i8_ptr_ScriptType_ref_0(
            &raw mut key,
            String__Utf8Value::op_deref(&raw mut source_str),
            &raw mut type_,
        );
        let _key = rt::guard(&raw mut key);
        let entry = map_6c33::find(Shell_cached_code_map_.p(), &raw const key);
        if op_ne___map_iterator_f2ec_ref(entry, map_6c33::end(Shell_cached_code_map_.p()))
            && (*__map_iterator_f2ec::op_arrow(&raw const entry)).second.to_bool()
        {
            let length = (*(*__map_iterator_f2ec::op_arrow(&raw const entry)).second.op_arrow()).length;
            let cache = rt::operator_new(rt::array_size::<u8>(length as usize, 0)) as *mut u8;
            rt::memcpy(
                cache as *mut rt::c_void,
                (*(*__map_iterator_f2ec::op_arrow(&raw const entry)).second.op_arrow()).data as *const rt::c_void,
                length as usize,
            );
            let cached_data: *mut ScriptCompiler_CachedData =
                rt::operator_new(size_of::<ScriptCompiler_CachedData>()) as *mut ScriptCompiler_CachedData;
            ScriptCompiler_CachedData::ctor(cached_data, cache, length, ScriptCompiler_CachedData::BufferOwned);
            return cached_data;
        }
        std::ptr::null_mut::<ScriptCompiler_CachedData>()
    }

    pub unsafe fn StoreInCodeCache(
        isolate: *mut Isolate,
        source: Local_Value,
        cache_data: *const ScriptCompiler_CachedData,
        mut type_: ScriptType,
    ) {
        let mut lock_guard = rt::room!(ParkedMutexGuard);
        ParkedMutexGuard::ctor_LocalIsolate_ptr(
            &raw mut lock_guard,
            crate::src::execution::isolate::Isolate::main_thread_local_isolate(
                isolate as *mut crate::src::execution::isolate::Isolate,
            ),
            LazyMutex::Pointer(Shell_cached_code_mutex_.p()),
        );
        let _lock_guard = rt::guard(&raw mut lock_guard);
        rt::check!(Value::IsString(Local_Value::op_arrow(&raw const source)), V8_Fatal, c"source->IsString()");
        if cache_data.is_null() {
            return;
        }
        let mut source_str = rt::room!(String__Utf8Value);
        String__Utf8Value::ctor(&raw mut source_str, isolate, source);
        let _source_str = rt::guard(&raw mut source_str);
        let length = (*cache_data).length;
        let cache = rt::operator_new(rt::array_size::<u8>(length as usize, 0)) as *mut u8;
        rt::memcpy(cache as *mut rt::c_void, (*cache_data).data as *const rt::c_void, length as usize);
        let mut key = rt::room!(pair_string_ScriptType);
        pair_string_ScriptType::ctor_i8_ptr_ScriptType_ref_0(
            &raw mut key,
            String__Utf8Value::op_deref(&raw mut source_str),
            &raw mut type_,
        );
        let _key = rt::guard(&raw mut key);
        {
            rt::temp!(t_4, unique_ptr_CachedData);
            let p_2 = rt::operator_new(size_of::<ScriptCompiler_CachedData>()) as *mut ScriptCompiler_CachedData;
            ScriptCompiler_CachedData::ctor(p_2, cache, length, ScriptCompiler_CachedData::BufferOwned);
            *t_4.p() = unique_ptr_CachedData::new_default_delete_CachedData_0_CachedData_ptr(p_2);
            let a_3 = t_4.live();
            unique_ptr_CachedData::op_assign(map_6c33::op_index(Shell_cached_code_map_.p(), &raw const key), a_3)
        };
    }
}

pub unsafe fn CreateStringFromExternalData(isolate: *mut Isolate, mut source: string_view) -> MaybeLocal_String_ {
    if source.__Cr_starts_with_string_view_const_5617b(*CreateStringFromExternalData_kUtf8Bom.p()) {
        string_view::__Cr_remove_prefix_usize_12681(&raw mut source, 3);
    }
    let size = source.__Cr_size_const_ed89c() as i32;
    if (*v8_flags.p()).use_external_strings.to_bool()
        && crate::src::objects::string::String_::IsAscii(source.__Cr_data_const_6cc5d(), size as u32)
    {
        let resource = rt::new_at(
            rt::operator_new(size_of::<OwningExternalOneByteStringResource>())
                as *mut OwningExternalOneByteStringResource,
            OwningExternalOneByteStringResource::new(source),
        ) as *mut String__ExternalOneByteStringResource;
        return String_::NewExternalOneByte(isolate, resource);
    }
    String_::NewFromUtf8(isolate, source.__Cr_data_const_6cc5d(), new_string_type::kNormal, size)
}

pub static CreateStringFromExternalData_kUtf8Bom: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"\xef\xbb\xbf".as_ptr(), __size_: 3 });

// Dummy external source stream which returns the whole source in one go.
// TODO(leszeks): Also test chunking the data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileSourceStream {
    pub base: ScriptCompiler_ExternalSourceStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileSourceStream_vtable {
    pub destroy: unsafe fn(*mut CompileSourceStream),
    pub delete: unsafe fn(*mut CompileSourceStream),
    pub GetMoreData: unsafe fn(*mut CompileSourceStream, *mut *const u8) -> usize,
    pub GetSourceString: unsafe fn(*mut CompileSourceStream, *mut Isolate) -> MaybeLocal_String_,
}

pub static CompileSourceStream_VTABLE: rt::Const<(rt::VTable<CompileSourceStream_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompileSourceStream_vtable {
            destroy: CompileSourceStream::dtor,
            delete: |p0| unsafe {
                CompileSourceStream::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetMoreData: |p0, p1| rt::pure_virtual(),
            GetSourceString: |p0, p1| rt::pure_virtual(),
        },
    },));

impl CompileSourceStream {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ScriptCompiler_ExternalSourceStream::new() };
        this.base.base.vptr = &raw const CompileSourceStream_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ScriptCompiler_ExternalSourceStream::dtor(this as *mut ScriptCompiler_ExternalSourceStream);
    }
}

// Dummy external source stream which returns the whole source in one go.
// TODO(leszeks): Also test chunking the data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummySourceStream {
    pub base: CompileSourceStream,
    pub source_: Local_String_,
    pub source_length_: u32,
    pub source_buffer_: __Cr_unique_ptr_u16_array_96984,
    pub done_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummySourceStream_vtable {
    pub destroy: unsafe fn(*mut DummySourceStream),
    pub delete: unsafe fn(*mut DummySourceStream),
    pub GetMoreData: unsafe fn(*mut DummySourceStream, *mut *const u8) -> usize,
    pub GetSourceString: unsafe fn(*mut DummySourceStream, *mut Isolate) -> MaybeLocal_String_,
}

pub static DummySourceStream_VTABLE: rt::Const<(rt::VTable<DummySourceStream_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DummySourceStream_vtable {
            destroy: DummySourceStream::dtor,
            delete: |p0| unsafe {
                DummySourceStream::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetMoreData: DummySourceStream::GetMoreData,
            GetSourceString: DummySourceStream::GetSourceString,
        },
    },));

impl DummySourceStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const DummySourceStream_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_u16_array_96984::dtor(&raw mut (*this).source_buffer_);
        CompileSourceStream::dtor(this as *mut CompileSourceStream);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, source: Local_String_) {
        *(this as *mut CompileSourceStream) = CompileSourceStream::new();
        *(this as *mut *const rt::Table) = &raw const DummySourceStream_VTABLE.0.0.slots as *const rt::Table;
        (*this).source_ = source;
        (*this).source_buffer_ = __Cr_unique_ptr_u16_array_96984::new_default_delete_u16_array_0();
        (*this).done_ = false;
        (*this).source_length_ = String_::Length(Local_String_::op_arrow(&raw const source)) as u32;
        __Cr_unique_ptr_u16_array_96984::op_assign(
            &raw mut (*this).source_buffer_,
            &mut rt::scoped(make_unique_u16_array_0((*this).source_length_ as usize)).0,
        );
        String_::Write(
            Local_String_::op_arrow(&raw const source),
            isolate,
            0,
            (*this).source_length_,
            (*this).source_buffer_.get(),
            String__WriteFlags::kNone as i32,
        );
    }

    #[inline]
    pub unsafe fn GetMoreData(this: *mut Self, src: *mut *const u8) -> usize {
        if (*this).done_ {
            return 0;
        }
        *src = __Cr_unique_ptr_u16_array_96984::release(&raw mut (*this).source_buffer_) as *const u8;
        (*this).done_ = true;
        (*this).source_length_.wrapping_mul(2) as usize
    }

    #[inline]
    pub unsafe fn GetSourceString(this: *mut Self, isolate: *mut Isolate) -> MaybeLocal_String_ {
        MaybeLocal_String_::new_String_((*this).source_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileSourceStream {
    pub base: CompileSourceStream,
    pub file_: *mut _IO_FILE,
    pub data_: string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileSourceStream_vtable {
    pub destroy: unsafe fn(*mut FileSourceStream),
    pub delete: unsafe fn(*mut FileSourceStream),
    pub GetMoreData: unsafe fn(*mut FileSourceStream, *mut *const u8) -> usize,
    pub GetSourceString: unsafe fn(*mut FileSourceStream, *mut Isolate) -> MaybeLocal_String_,
}

pub static FileSourceStream_VTABLE: rt::Const<(rt::VTable<FileSourceStream_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FileSourceStream_vtable {
        destroy: FileSourceStream::dtor,
        delete: |p0| unsafe {
            FileSourceStream::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetMoreData: FileSourceStream::GetMoreData,
        GetSourceString: FileSourceStream::GetSourceString,
    },
},));

impl FileSourceStream {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, filename: *const i8) {
        *(this as *mut CompileSourceStream) = CompileSourceStream::new();
        *(this as *mut *const rt::Table) = &raw const FileSourceStream_VTABLE.0.0.slots as *const rt::Table;
        (*this).file_ = std::ptr::null_mut::<_IO_FILE>();
        string::ctor(&raw mut (*this).data_);
        (*this).file_ = Fopen(filename, c"rb".as_ptr());
        if (*this).file_.is_null() {
            rt::large!(oss, ostringstream);
            ostringstream::ctor(oss);
            let _oss = rt::guard(oss);
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr(oss as *mut ostream, c"Error loading file for streaming: ".as_ptr()),
                TruncateForError(filename),
            );
            ThrowError(isolate, ostringstream::view(oss));
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const FileSourceStream_VTABLE.0.0.slots as *const rt::Table;
        if !(*this).file_.is_null() {
            Fclose((*this).file_);
        }
        string::dtor(&raw mut (*this).data_);
        CompileSourceStream::dtor(this as *mut CompileSourceStream);
    }

    #[inline]
    pub unsafe fn GetMoreData(this: *mut Self, src: *mut *const u8) -> usize {
        if (*this).file_.is_null() {
            return 0;
        }
        let mut buffer = make_unique_u8_array_0(Self::kChunkSize);
        let _buffer = rt::guard(&raw mut buffer);
        let bytes_read = fread(buffer.get() as *mut rt::c_void, 1, Self::kChunkSize, (*this).file_);
        if bytes_read == 0 {
            return 0;
        }
        if string::size(&raw const (*this).data_).wrapping_add(bytes_read) > String_::kMaxLength as usize {
            V8_Fatal(c"Input file too large (> %d bytes)".as_ptr(), rt::va!(String_::kMaxLength));
        }
        string::append_i8_ptr_usize(&raw mut (*this).data_, buffer.get() as *const i8, bytes_read);
        *src = unique_ptr_u8_array::release(&raw mut buffer);
        bytes_read
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool { !(*this).file_.is_null() }

    #[inline]
    pub unsafe fn GetSourceString(this: *mut Self, isolate: *mut Isolate) -> MaybeLocal_String_ {
        CreateStringFromExternalData(isolate, string::to_string_view(&raw const (*this).data_))
    }

    pub const kChunkSize: usize = 4096;
}

// Run a ScriptStreamingTask in a separate thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamerThread {
    pub base: Thread,
    pub task_: *mut ScriptCompiler_ScriptStreamingTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamerThread_vtable {
    pub destroy: unsafe fn(*mut StreamerThread),
    pub delete: unsafe fn(*mut StreamerThread),
    pub Run: unsafe fn(*mut StreamerThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut StreamerThread),
    pub Dispatch: unsafe fn(*mut StreamerThread),
}

impl rt::Destroy for StreamerThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut StreamerThread) { StreamerThread::dtor(this) }
}

pub static StreamerThread_VTABLE: rt::Const<(rt::VTable<StreamerThread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamerThread_vtable {
        destroy: StreamerThread::dtor,
        delete: |p0| unsafe {
            StreamerThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: StreamerThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl StreamerThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn StartThreadForTaskAndJoin(task: *mut ScriptCompiler_ScriptStreamingTask) {
        rt::large!(thread, Self);
        Self::ctor(thread, task);
        let _thread = rt::guard(thread);
        rt::check!(Thread::Start(thread as *mut Thread), V8_Fatal, c"thread.Start()");
        Thread::Join(thread as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, task: *mut ScriptCompiler_ScriptStreamingTask) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new());
        (*this).base.vptr = &raw const StreamerThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).task_ = task;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) { ScriptCompiler_ScriptStreamingTask::Run((*this).task_); }
}

pub unsafe fn CompileStreamed_Script(
    context: Local_Context,
    v8_source: *mut ScriptCompiler_StreamedSource,
    full_source_string: Local_String_,
    origin: *const ScriptOrigin,
) -> v8_MaybeLocal_Script_d6e5f {
    ScriptCompiler::Compile_StreamedSource_ptr(context, v8_source, full_source_string, origin)
}

pub unsafe fn CompileStreamed_Module(
    context: Local_Context,
    v8_source: *mut ScriptCompiler_StreamedSource,
    full_source_string: Local_String_,
    origin: *const ScriptOrigin,
) -> MaybeLocal_Module {
    ScriptCompiler::CompileModule_Local_Context(context, v8_source, full_source_string, origin)
}

pub unsafe fn Compile_Script(
    context: Local_Context,
    source: *mut ScriptCompiler_Source,
    options: ScriptCompiler_CompileOptions,
) -> v8_MaybeLocal_Script_d6e5f {
    ScriptCompiler::Compile(context, source, options, ScriptCompiler::kNoCacheNoReason)
}

pub unsafe fn Compile_Module(
    context: Local_Context,
    source: *mut ScriptCompiler_Source,
    options: ScriptCompiler_CompileOptions,
) -> MaybeLocal_Module {
    ScriptCompiler::CompileModule(Isolate::GetCurrent(), source, options, ScriptCompiler::kNoCacheNoReason)
}

impl Shell_Source {
    pub unsafe fn ConvertToString(this: *const Self, isolate: *mut Isolate) -> MaybeLocal_String_ {
        if (*this).type_ == shell_source_type::kString {
            return MaybeLocal_String_::new_String_((*this).string_);
        }
        let result = Shell::ReadFile_Isolate_ptr(isolate, (*this).filename_, true);
        if result.IsEmpty() {
            let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
            if crate::src::execution::isolate::Isolate::has_pending_message(i_isolate) {
                crate::src::execution::isolate::Isolate::ReportPendingMessages(i_isolate, true);
            }
        }
        result
    }
}

impl Shell {
    pub unsafe fn CompileSource_Module(
        isolate: *mut Isolate,
        context: Local_Context,
        source: *const Shell_Source,
        origin: *const ScriptOrigin,
    ) -> MaybeLocal_Module {
        if (*Shell_options.p()).streaming_compile.to_bool() {
            let mut source_stream = unique_ptr_CompileSourceStream::new_ffd7();
            let _source_stream = rt::guard(&raw mut source_stream);
            let mut encoding: ScriptCompiler_StreamedSource_Encoding = 0;
            if Shell_Source::type_(source) == shell_source_type::kString {
                unique_ptr_CompileSourceStream::op_assign_15bb(
                    &raw mut source_stream,
                    &mut rt::scoped(make_unique_7533(isolate, Shell_Source::string(source))).0,
                );
                encoding = ScriptCompiler_StreamedSource::TWO_BYTE;
            } else {
                let mut file_stream = make_unique_FileSourceStream_ce65(isolate, Shell_Source::filename(source));
                let _file_stream = rt::guard(&raw mut file_stream);
                if !FileSourceStream::IsValid(file_stream.op_arrow()) {
                    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
                    if crate::src::execution::isolate::Isolate::has_pending_message(i_isolate) {
                        crate::src::execution::isolate::Isolate::ReportPendingMessages(i_isolate, true);
                    }
                    return MaybeLocal_Module::new();
                }
                unique_ptr_CompileSourceStream::op_assign_FileSourceStream_e074(
                    &raw mut source_stream,
                    &raw mut file_stream,
                );
                encoding = ScriptCompiler_StreamedSource::UTF8;
            }
            let mut streamed_source = rt::room!(ScriptCompiler_StreamedSource);
            ScriptCompiler_StreamedSource::ctor_unique_ptr_ExternalSourceStream(
                &raw mut streamed_source,
                unique_ptr_ExternalSourceStream::new_905a(&raw mut source_stream),
                encoding,
            );
            let _streamed_source = rt::guard(&raw mut streamed_source);
            let mut streaming_task = unique_ptr_ScriptStreamingTask::new_3768(ScriptCompiler::StartStreaming(
                isolate,
                &raw mut streamed_source,
                script_type::kModule,
                ScriptCompiler::kNoCompileOptions,
                None,
                std::ptr::null_mut::<rt::c_void>(),
            ));
            let _streaming_task = rt::guard(&raw mut streaming_task);
            if streaming_task.to_bool() {
                StreamerThread::StartThreadForTaskAndJoin(streaming_task.get());
                let stream = (*ScriptCompiler_StreamedSource::impl_(&raw const streamed_source)).source_stream.get()
                    as *mut CompileSourceStream;
                let mut source_string = Local_String_::new();
                if !MaybeLocal_String_::ToLocal_String_(
                    &((**(stream as *const *const CompileSourceStream_vtable)).GetSourceString)(stream, isolate),
                    &raw mut source_string,
                ) {
                    return MaybeLocal_Module::new();
                }
                Self::update_script_size(String_::Length(Local_String_::op_arrow(&raw const source_string)));
                return CompileStreamed_Module(context, &raw mut streamed_source, source_string, origin);
            }
        }
        let mut source_string = Local_String_::new();
        if !MaybeLocal_String_::ToLocal_String_(&Shell_Source::ConvertToString(source, isolate), &raw mut source_string)
        {
            return MaybeLocal_Module::new();
        }
        Self::update_script_size(String_::Length(Local_String_::op_arrow(&raw const source_string)));
        let mut cached_code: *mut ScriptCompiler_CachedData = std::ptr::null_mut::<ScriptCompiler_CachedData>();
        if (ShellOptions_DisallowReassignment_CompileOptions_1::to_CompileOptions(
            &raw const (*Shell_options.p()).compile_options,
        ) as i32
            & ScriptCompiler::kConsumeCodeCache as i32)
            != 0
        {
            cached_code = Self::LookupCodeCache(isolate, Local_Value::new_String_(source_string), script_type::kModule);
        }
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_string,
            origin,
            cached_code,
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let result = Compile_Module(
            context,
            &raw mut script_source,
            if !cached_code.is_null() { ScriptCompiler::kConsumeCodeCache } else { ScriptCompiler::kNoCompileOptions },
        );
        if !cached_code.is_null() {
            rt::check!(!(*cached_code).rejected, V8_Fatal, c"!cached_code->rejected");
        }
        result
    }

    pub unsafe fn CompileSource_Script(
        isolate: *mut Isolate,
        context: Local_Context,
        source: *const Shell_Source,
        origin: *const ScriptOrigin,
    ) -> v8_MaybeLocal_Script_d6e5f {
        if (*Shell_options.p()).streaming_compile.to_bool() {
            let mut source_stream = unique_ptr_CompileSourceStream::new_ffd7();
            let _source_stream = rt::guard(&raw mut source_stream);
            let mut encoding: ScriptCompiler_StreamedSource_Encoding = 0;
            if Shell_Source::type_(source) == shell_source_type::kString {
                unique_ptr_CompileSourceStream::op_assign_15bb(
                    &raw mut source_stream,
                    &mut rt::scoped(make_unique_7533(isolate, Shell_Source::string(source))).0,
                );
                encoding = ScriptCompiler_StreamedSource::TWO_BYTE;
            } else {
                let mut file_stream = make_unique_FileSourceStream_ce65(isolate, Shell_Source::filename(source));
                let _file_stream = rt::guard(&raw mut file_stream);
                if !FileSourceStream::IsValid(file_stream.op_arrow()) {
                    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
                    if crate::src::execution::isolate::Isolate::has_pending_message(i_isolate) {
                        crate::src::execution::isolate::Isolate::ReportPendingMessages(i_isolate, true);
                    }
                    return v8_MaybeLocal_Script_d6e5f::new();
                }
                unique_ptr_CompileSourceStream::op_assign_FileSourceStream_e074(
                    &raw mut source_stream,
                    &raw mut file_stream,
                );
                encoding = ScriptCompiler_StreamedSource::UTF8;
            }
            let mut streamed_source = rt::room!(ScriptCompiler_StreamedSource);
            ScriptCompiler_StreamedSource::ctor_unique_ptr_ExternalSourceStream(
                &raw mut streamed_source,
                unique_ptr_ExternalSourceStream::new_905a(&raw mut source_stream),
                encoding,
            );
            let _streamed_source = rt::guard(&raw mut streamed_source);
            let mut streaming_task = unique_ptr_ScriptStreamingTask::new_3768(ScriptCompiler::StartStreaming(
                isolate,
                &raw mut streamed_source,
                script_type::kClassic,
                ScriptCompiler::kNoCompileOptions,
                None,
                std::ptr::null_mut::<rt::c_void>(),
            ));
            let _streaming_task = rt::guard(&raw mut streaming_task);
            if streaming_task.to_bool() {
                StreamerThread::StartThreadForTaskAndJoin(streaming_task.get());
                let stream = (*ScriptCompiler_StreamedSource::impl_(&raw const streamed_source)).source_stream.get()
                    as *mut CompileSourceStream;
                let mut source_string = Local_String_::new();
                if !MaybeLocal_String_::ToLocal_String_(
                    &((**(stream as *const *const CompileSourceStream_vtable)).GetSourceString)(stream, isolate),
                    &raw mut source_string,
                ) {
                    return v8_MaybeLocal_Script_d6e5f::new();
                }
                Self::update_script_size(String_::Length(Local_String_::op_arrow(&raw const source_string)));
                return CompileStreamed_Script(context, &raw mut streamed_source, source_string, origin);
            }
        }
        let mut source_string = Local_String_::new();
        if !MaybeLocal_String_::ToLocal_String_(&Shell_Source::ConvertToString(source, isolate), &raw mut source_string)
        {
            return v8_MaybeLocal_Script_d6e5f::new();
        }
        Self::update_script_size(String_::Length(Local_String_::op_arrow(&raw const source_string)));
        let mut cached_code: *mut ScriptCompiler_CachedData = std::ptr::null_mut::<ScriptCompiler_CachedData>();
        if (ShellOptions_DisallowReassignment_CompileOptions_1::to_CompileOptions(
            &raw const (*Shell_options.p()).compile_options,
        ) as i32
            & ScriptCompiler::kConsumeCodeCache as i32)
            != 0
        {
            cached_code =
                Self::LookupCodeCache(isolate, Local_Value::new_String_(source_string), script_type::kClassic);
        }
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_string,
            origin,
            cached_code,
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let result = Compile_Script(
            context,
            &raw mut script_source,
            if !cached_code.is_null() { ScriptCompiler::kConsumeCodeCache } else { ScriptCompiler::kNoCompileOptions },
        );
        if !cached_code.is_null() {
            rt::check!(!(*cached_code).rejected, V8_Fatal, c"!cached_code->rejected");
        }
        result
    }
}

// For testing.
pub const kHostDefinedOptionsLength: i32 = 2;

pub const kHostDefinedOptionsMagicConstant: u32 = 0xF1F2F3F0;

pub static kDataURLPrefix: rt::Const<[i8; 22]> = rt::Const::new(rt::chars(b"data:text/javascript,"));

pub unsafe fn ToSTLString(ret: *mut string, isolate: *mut Isolate, v8_str: Local_String_) {
    let mut utf8 = rt::room!(String__Utf8Value);
    String__Utf8Value::ctor(&raw mut utf8, isolate, Local_Value::new_String_(v8_str));
    let _utf8 = rt::guard(&raw mut utf8);
    rt::check!(!String__Utf8Value::op_deref(&raw mut utf8).is_null(), V8_Fatal, c"*utf8");
    string::ctor_0(ret, String__Utf8Value::op_deref(&raw mut utf8), rt::zeroed!(allocator_i8));
}

// Per-context Module data, allowing sharing of module maps
// across top-level module loads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleEmbedderData {
    pub isolate_: *mut Isolate,
    // Map from (normalized module specifier, module type) pair to Module.
    pub module_map: map_16a7,
    // Map from (normalized module specifier, module type) pair to ModuleSource.
    pub module_source_map: map_c187,
    // Map from Module to its URL as defined in the ScriptOrigin
    pub module_to_specifier_map: unordered_map_Global_Module_f4b6,
    // Origin location used for resolving modules when referrer is null.
    pub origin: string,
    // List of compiled JavaScript modules awaiting code cache production.
    pub modules_pending_code_cache: vector_85a0,
    // Modules inserted during the current FetchModuleTree call, for rollback on
    // failure.
    pub inserted_modules: vector_3d68,
}

impl ModuleEmbedderData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_3d68::dtor(&raw mut (*this).inserted_modules);
        vector_85a0::dtor(&raw mut (*this).modules_pending_code_cache);
        string::dtor(&raw mut (*this).origin);
        unordered_map_Global_Module_f4b6::dtor(&raw mut (*this).module_to_specifier_map);
        map_c187::dtor(&raw mut (*this).module_source_map);
        map_16a7::dtor(&raw mut (*this).module_map);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleEmbedderData_ModuleGlobalHash {
    pub isolate_: *mut Isolate,
}

impl ModuleEmbedderData_ModuleGlobalHash {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { isolate_: isolate } }

    #[inline]
    pub unsafe fn call(self, module: *const Global_Module) -> usize {
        Module::GetIdentityHash(Local_Module::op_arrow(&PersistentBase_Module::Get(
            module as *const PersistentBase_Module,
            self.isolate_,
        ))) as usize
    }
}

impl ModuleEmbedderData {
    pub const kTypeID: ManagedTypeId = managed_type_id::kD8ModuleEmbedderData;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        map_16a7::ctor(&raw mut (*this).module_map);
        map_c187::ctor(&raw mut (*this).module_source_map);
        unordered_map_Global_Module_f4b6::ctor(
            &raw mut (*this).module_to_specifier_map,
            10,
            ModuleEmbedderData_ModuleGlobalHash::new(isolate),
            rt::zeroed!(equal_to_Global_Module),
        );
        string::ctor(&raw mut (*this).origin);
        (*this).modules_pending_code_cache = vector_85a0::new();
        (*this).inserted_modules = vector_3d68::new();
    }

    #[inline]
    pub unsafe fn GetModuleSpecifier(ret: *mut string, this: *mut Self, module: Local_Module) {
        let mut global_module = Global_Module::new_Module((*this).isolate_, module);
        let _global_module = rt::guard(&raw mut global_module);
        let specifier_it =
            unordered_map_Global_Module_f4b6::find(&raw mut (*this).module_to_specifier_map, &raw const global_module);
        rt::check!(
            !op_eq___hash_map_iterator_fedd_ref(
                specifier_it,
                unordered_map_Global_Module_f4b6::end(&raw mut (*this).module_to_specifier_map)
            ),
            V8_Fatal,
            c"specifier_it != module_to_specifier_map.end()"
        );
        string::__Cr_ctor_string_ref_366d5(ret, &raw const (*specifier_it.op_arrow()).second);
    }

    #[inline]
    pub unsafe fn GetModule(this: *mut Self, module_specifier_and_type: *mut pair_string_ModuleType) -> Local_Module {
        let module_it = map_16a7::find(&raw mut (*this).module_map, module_specifier_and_type);
        rt::check!(
            op_ne___map_iterator_fbf0_ref(module_it, map_16a7::end(&raw mut (*this).module_map)),
            V8_Fatal,
            c"module_it != module_map.end()"
        );
        PersistentBase_Module::Get(
            &raw const (*__map_iterator_fbf0::op_arrow(&raw const module_it)).second.base,
            (*this).isolate_,
        )
    }

    #[inline]
    pub unsafe fn GetModuleSource(
        this: *mut Self,
        module_specifier_and_type: *mut pair_string_ModuleType,
    ) -> Local_Object {
        let module_source_it = map_c187::find(&raw mut (*this).module_source_map, module_specifier_and_type);
        rt::check!(
            op_ne___map_iterator_db7e_ref(module_source_it, map_c187::end(&raw mut (*this).module_source_map)),
            V8_Fatal,
            c"module_source_it != module_source_map.end()"
        );
        PersistentBase_Object::Get(
            &raw const (*__map_iterator_db7e::op_arrow(&raw const module_source_it)).second.base,
            (*this).isolate_,
        )
    }

    #[inline]
    pub unsafe fn ModuleTypeFromImportSpecifierAndAttributes(
        specifier: *const string,
        import_attributes: Local_FixedArray,
        hasPositions: bool,
    ) -> ModuleType {
        let isolate = Isolate::GetCurrent();
        let kV8AssertionEntrySize: i32 = if hasPositions { 3 } else { 2 };
        let mut i: i32 = 0;
        while i < FixedArray::Length(Local_FixedArray::op_arrow(&raw const import_attributes)) {
            {
                let v8_assertion_key: Local_String_ =
                    FixedArray::Get(Local_FixedArray::op_arrow(&raw const import_attributes), i).As_String_();
                let mut assertion_key = rt::room!(string);
                ToSTLString(&raw mut assertion_key, isolate, v8_assertion_key);
                let _assertion_key = rt::guard(&raw mut assertion_key);
                if op_eq_i8_char_traits_i8_allocator_i8(&raw const assertion_key, c"type".as_ptr()) {
                    let v8_assertion_value: Local_String_ =
                        FixedArray::Get(Local_FixedArray::op_arrow(&raw const import_attributes), i.wrapping_add(1))
                            .As_String_();
                    let mut assertion_value = rt::room!(string);
                    ToSTLString(&raw mut assertion_value, isolate, v8_assertion_value);
                    let _assertion_value = rt::guard(&raw mut assertion_value);
                    if op_eq_i8_char_traits_i8_allocator_i8(&raw const assertion_value, c"json".as_ptr()) {
                        return module_type::kJSON;
                    } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const assertion_value, c"text".as_ptr())
                        && (*v8_flags.p()).js_import_text.to_bool()
                    {
                        return module_type::kText;
                    } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const assertion_value, c"bytes".as_ptr())
                        && (*v8_flags.p()).js_import_bytes.to_bool()
                    {
                        return module_type::kBytes;
                    } else {
                        // JSON, text, bytes, and WebAssembly are currently the only
                        // supported non-JS types
                        return module_type::kInvalid;
                    }
                }
            }
            i = i.wrapping_add(kV8AssertionEntrySize);
        }
        // If no type is asserted, check for the extension. Otherwise default to JS.
        if string::ends_with(specifier, c".wasm".as_ptr()) {
            return module_type::kWebAssembly;
        }
        module_type::kJavaScript
    }
}

pub type Enum = u32;
pub const kModuleEmbedderDataIndex: Enum = 0;
pub const kInspectorClientIndex: Enum = 1;

pub unsafe fn InitializeModuleEmbedderData(context: Local_Context) -> CppGCManaged_ModuleEmbedderData_Ptr {
    let i_isolate = crate::src::execution::isolate::Isolate::Current();
    let kModuleEmbedderDataEstimate = (4i32 * 1024) as usize;
    let module_data_managed = DirectHandle_CppGCManaged_ModuleEmbedderData::new_CppGCManaged_ModuleEmbedderData(
        CppGCManaged_ModuleEmbedderData::Create(
            i_isolate,
            kModuleEmbedderDataEstimate,
            make_shared_ModuleEmbedderData_Isolate_ptr_0(&mut (i_isolate as *mut Isolate)),
            allocation_type::kYoung,
        ),
    );
    let module_data = Local_Data::new_Value(Utils::ToLocal_DirectHandle_Object(
        DirectHandle_Object::new_CppGCManaged_ModuleEmbedderData(module_data_managed),
    ));
    Context::SetEmbedderDataV3(
        Local_Context::op_arrow(&raw const context),
        kModuleEmbedderDataIndex as i32,
        module_data,
    );
    CppGCManaged_ModuleEmbedderData::ptr(module_data_managed.op_arrow().op_arrow().op_arrow())
}

pub unsafe fn GetModuleDataFromContext(context: Local_Context) -> CppGCManaged_ModuleEmbedderData_Ptr {
    let module_data =
        Context::GetEmbedderDataV2(Local_Context::op_arrow(&raw const context), kModuleEmbedderDataIndex as i32);
    let module_data_managed =
        Cast_14d4(Utils::OpenDirectHandle_Data_Object(module_data), SourceLocation::CurrentIfDebug());
    CppGCManaged_ModuleEmbedderData::ptr(module_data_managed.op_arrow().op_arrow().op_arrow())
}

pub unsafe fn CreateScriptOrigin(
    isolate: *mut Isolate,
    resource_name: Local_String_,
    type_: ScriptType,
) -> ScriptOrigin {
    let options = PrimitiveArray::New(isolate, kHostDefinedOptionsLength);
    PrimitiveArray::Set(
        Local_PrimitiveArray::op_arrow(&raw const options),
        isolate,
        0,
        Local_Primitive::new_Integer(Integer::New(isolate, kHostDefinedOptionsMagicConstant as i32)),
    );
    PrimitiveArray::Set(
        Local_PrimitiveArray::op_arrow(&raw const options),
        isolate,
        1,
        Local_Primitive::new_String_(resource_name),
    );
    {
        let mut v_1 = rt::room!(ScriptOrigin);
        ScriptOrigin::ctor(
            &raw mut v_1,
            Local_Value::new_String_(resource_name),
            0,
            0,
            false,
            -1,
            Local_Value::new(),
            false,
            false,
            type_ == script_type::kModule,
            Local_Data::new_PrimitiveArray(options),
        );
        v_1
    }
}

pub unsafe fn IsValidHostDefinedOptions(
    context: Local_Context,
    options: Local_Data,
    resource_name: Local_Value,
) -> bool {
    if !Data::IsFixedArray(Local_Data::op_arrow(&raw const options)) {
        return false;
    }
    let array: Local_FixedArray = options.As_FixedArray();
    if FixedArray::Length(Local_FixedArray::op_arrow(&raw const array)) != kHostDefinedOptionsLength {
        return false;
    }
    let mut magic: u32 = 0;
    if !Maybe_u32::To(
        &Value::Uint32Value(
            Local_Value::op_arrow(&FixedArray::Get(Local_FixedArray::op_arrow(&raw const array), 0).As_Value()),
            context,
        ),
        &raw mut magic,
    ) {
        return false;
    }
    if magic != kHostDefinedOptionsMagicConstant {
        return false;
    }
    Value::StrictEquals(
        Local_String_::op_arrow(&FixedArray::Get(Local_FixedArray::op_arrow(&raw const array), 1).As_String_())
            as *const Value,
        resource_name,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D8WasmAsyncResolvePromiseTask {
    pub base: Task,
    pub isolate_: *mut Isolate,
    pub context_: Global_Context,
    pub resolver_: Global_Resolver,
    pub result_: Global_Value,
    pub success_: WasmAsyncSuccess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D8WasmAsyncResolvePromiseTask_vtable {
    pub destroy: unsafe fn(*mut D8WasmAsyncResolvePromiseTask),
    pub delete: unsafe fn(*mut D8WasmAsyncResolvePromiseTask),
    pub Run: unsafe fn(*mut D8WasmAsyncResolvePromiseTask),
}

pub static D8WasmAsyncResolvePromiseTask_VTABLE: rt::Const<(rt::VTable<D8WasmAsyncResolvePromiseTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: D8WasmAsyncResolvePromiseTask_vtable {
            destroy: D8WasmAsyncResolvePromiseTask::dtor,
            delete: |p0| unsafe {
                D8WasmAsyncResolvePromiseTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: D8WasmAsyncResolvePromiseTask::Run,
        },
    },));

impl D8WasmAsyncResolvePromiseTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const D8WasmAsyncResolvePromiseTask_VTABLE.0.0.slots as *const rt::Table;
        Global_Value::dtor(&raw mut (*this).result_);
        Global_Resolver::dtor(&raw mut (*this).resolver_);
        Global_Context::dtor(&raw mut (*this).context_);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        context: Local_Context,
        resolver: Local_Resolver,
        result: Local_Value,
        success: WasmAsyncSuccess,
    ) -> Self {
        let mut this = Self {
            base: Task::new(),
            isolate_: isolate,
            context_: Global_Context::new_Context(isolate, context),
            resolver_: Global_Resolver::new_Resolver(isolate, resolver),
            result_: Global_Value::new_Value(isolate, result),
            success_: success,
        };
        this.base.vptr = &raw const D8WasmAsyncResolvePromiseTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let context = PersistentBase_Context::Get(&raw const (*this).context_.base, (*this).isolate_);
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        let mut microtasks_scope = rt::room!(MicrotasksScope);
        MicrotasksScope::ctor(&raw mut microtasks_scope, context, MicrotasksScope::kDoNotRunMicrotasks);
        let _microtasks_scope = rt::guard(&raw mut microtasks_scope);
        let resolver = PersistentBase_Resolver::Get(&raw const (*this).resolver_.base, (*this).isolate_);
        let result = PersistentBase_Value::Get(&raw const (*this).result_.base, (*this).isolate_);
        let ret_: Maybe_bool = if (*this).success_ == wasm_async_success::kSuccess {
            Promise_Resolver::Resolve(Local_Resolver::op_arrow(&raw const resolver), context, result)
        } else {
            Promise_Resolver::Reject(Local_Resolver::op_arrow(&raw const resolver), context, result)
        };
        rt::check!(
            if ret_.IsJust() {
                Maybe_bool::FromJust_const(&raw const ret_)
            } else {
                Isolate::IsExecutionTerminating((*this).isolate_)
            },
            V8_Fatal,
            c"ret.IsJust() ? ret.FromJust() : isolate_->IsExecutionTerminating()"
        );
    }
}

pub unsafe fn D8WasmAsyncResolvePromiseCallback(
    isolate: *mut Isolate,
    context: Local_Context,
    resolver: Local_Resolver,
    result: Local_Value,
    success: WasmAsyncSuccess,
) {
    // We have to resolve the promise in a separate task which is not a cancelable
    // task, to avoid a deadlock when {quit()} is called in the then-handler of
    // the result promise.
    TaskRunner::PostTask(
        rt::scoped(Platform::GetForegroundTaskRunner((*g_platform.p()).op_arrow(), isolate)).0.op_arrow(),
        __Cr_unique_ptr_Task_abff1::new_ba93(
            &mut rt::scoped(make_unique_8d4f(isolate, context, resolver, result, success)).0,
        ),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6dea0.p() }),
    );
}

pub unsafe fn D8WasmAsyncResolvePromiseCallback_plain(
    p0: *mut Isolate,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: WasmAsyncSuccess,
) {
    D8WasmAsyncResolvePromiseCallback(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RethrowIfNotReportingScope {
    pub try_catch_: *mut TryCatch,
    pub report_exceptions_: Shell_ReportExceptions,
}

impl rt::Destroy for RethrowIfNotReportingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut RethrowIfNotReportingScope) { RethrowIfNotReportingScope::dtor(this) }
}

impl RethrowIfNotReportingScope {
    #[inline]
    pub unsafe fn new(try_catch: *mut TryCatch, report_exceptions: Shell_ReportExceptions) -> Self {
        Self { try_catch_: try_catch, report_exceptions_: report_exceptions }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).report_exceptions_ == Shell::kNoReportExceptions
            && TryCatch::HasCaught((*this).try_catch_)
            && !TryCatch::HasTerminated((*this).try_catch_)
        {
            TryCatch::ReThrow((*this).try_catch_);
        }
    }
}

impl Shell {
    // Executes a source within the current v8 context.
    pub unsafe fn ExecuteSource(
        isolate: *mut Isolate,
        source: *const Shell_Source,
        name: Local_String_,
        report_exceptions: Shell_ReportExceptions,
        out_result: *mut Global_Value,
    ) -> bool {
        let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
        if crate::src::execution::isolate::Isolate::is_execution_terminating(i_isolate) {
            return true;
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        TryCatch::SetVerbose(&raw mut try_catch, report_exceptions == Self::kReportExceptions);
        let _rethrow_scope = rt::scoped(RethrowIfNotReportingScope::new(&raw mut try_catch, report_exceptions));
        let mut source_str = Local_String_::new();
        if (*v8_flags.p()).parse_only.to_bool()
            || ShellOptions_DisallowReassignment_CodeCacheOptions_1::to_CodeCacheOptions(
                &raw const (*Shell_options.p()).code_cache_options,
            ) as i32
                == ShellOptions::kProduceCache as i32
            || ShellOptions_DisallowReassignment_CodeCacheOptions_1::to_CodeCacheOptions(
                &raw const (*Shell_options.p()).code_cache_options,
            ) as i32
                == ShellOptions::kProduceCacheAfterExecute as i32
        {
            if !MaybeLocal_String_::ToLocal_String_(
                &Shell_Source::ConvertToString(source, isolate),
                &raw mut source_str,
            ) {
                return false;
            }
        }
        if (*v8_flags.p()).parse_only.to_bool() {
            let _state = rt::scoped(VMState_2::new(i_isolate));
            let str_ = Utils::OpenDirectHandle_String__ptr(Local_String_::op_deref(&raw const source_str), false);
            // Set up ParseInfo.
            let mut compile_state = UnoptimizedCompileState::new();
            let _compile_state = rt::guard(&raw mut compile_state);
            rt::large!(reusable_state, ReusableUnoptimizedCompileState);
            ReusableUnoptimizedCompileState::ctor(reusable_state, i_isolate);
            let _reusable_state = rt::guard(reusable_state);
            let mut flags = UnoptimizedCompileFlags::ForToplevelCompile(
                i_isolate,
                true,
                construct_language_mode((*v8_flags.p()).use_strict.to_bool()),
                repl_mode::kNo,
                script_type::kClassic,
                (*v8_flags.p()).lazy.to_bool(),
            );
            if (ShellOptions_DisallowReassignment_CompileOptions_1::to_CompileOptions(
                &raw const (*Shell_options.p()).compile_options,
            ) as i32
                & ScriptCompiler::kEagerCompile as i32)
                != 0
            {
                UnoptimizedCompileFlags::set_is_eager(&raw mut flags, true);
            }
            rt::large!(parse_info, ParseInfo);
            ParseInfo::ctor(parse_info, i_isolate, flags, &raw mut compile_state, reusable_state);
            let _parse_info = rt::guard(parse_info);
            let mut script = ParseInfo::CreateScript_Isolate(
                parse_info,
                i_isolate,
                str_,
                MaybeDirectHandle_FixedArray::new_NullMaybeHandleType(kNullMaybeHandle),
                ScriptOriginOptions::new_bool(false, false, false, false),
                NOT_NATIVES_CODE,
            );
            if !ParseProgram(
                parse_info,
                DirectHandle_Script::new_Script(script),
                i_isolate,
                ReportStatisticsMode::new(true),
            ) {
                PendingCompilationErrorHandler::PrepareErrors_Isolate(
                    ParseInfo::pending_error_handler(parse_info),
                    i_isolate,
                    ParseInfo::ast_value_factory(parse_info),
                );
                PendingCompilationErrorHandler::ReportErrors(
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
        if StackLimitCheck::new(i_isolate).HasOverflowed() {
            crate::src::execution::isolate::Isolate::StackOverflow(i_isolate);
            if report_exceptions == Self::kReportExceptions {
                crate::src::execution::isolate::Isolate::ReportPendingMessages(i_isolate, true);
            }
            return false;
        }
        let data = PerIsolateData::Get(isolate);
        let realm = Local_Context::New_PersistentBase_Context_ref(
            isolate,
            &raw const (*vector_Realm::op_index(&raw mut (*data).realms_, (*data).realm_current_ as usize))
                .context
                .base,
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, realm);
        let _context_scope = rt::guard(&raw mut context_scope);
        let context = Isolate::GetCurrentContext(isolate);
        let origin = CreateScriptOrigin(isolate, name, script_type::kClassic);
        let mut i: i32 = 1;
        while i < ShellOptions_DisallowReassignment_i32_0::to_i32(&raw const (*Shell_options.p()).repeat_compile) {
            {
                let _handle_scope_for_compiling = rt::scoped(HandleScope::new(isolate));
                if Self::CompileSource_Script(isolate, context, source, &raw const origin).IsEmpty() {
                    return false;
                }
            }
            i = i.wrapping_add(1);
        }
        let mut script = v8_Local_Script_c65f6::new();
        if !v8_MaybeLocal_Script_d6e5f::ToLocal_Script(
            &Self::CompileSource_Script(isolate, context, source, &raw const origin),
            &raw mut script,
        ) {
            return false;
        }
        let mut module_data = GetModuleDataFromContext(realm);
        let _module_data = rt::guard(&raw mut module_data);
        {
            rt::temp!(t_1, string);
            ToSTLString(t_1.p(), isolate, name);
            let a_2 = t_1.live();
            string::__Cr_op_assign_string_ref_7549b(
                &raw mut (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data)).origin,
                a_2,
            )
        };
        if ShellOptions_DisallowReassignment_CodeCacheOptions_1::to_CodeCacheOptions(
            &raw const (*Shell_options.p()).code_cache_options,
        ) as i32
            == ShellOptions::kProduceCache as i32
        {
            // Serialize and store it in memory for the next execution.
            let cached_data = ScriptCompiler::CreateCodeCache(Script::GetUnboundScript(
                v8_Local_Script_c65f6::op_arrow(&raw const script),
            ));
            Self::StoreInCodeCache(isolate, Local_Value::new_String_(source_str), cached_data, script_type::kClassic);
            if !cached_data.is_null() {
                ScriptCompiler_CachedData::dtor(cached_data);
                rt::operator_delete(cached_data as *mut rt::c_void);
            }
        }
        if (*Shell_options.p()).compile_only.to_bool() {
            return true;
        }
        if (ShellOptions_DisallowReassignment_CompileOptions_1::to_CompileOptions(
            &raw const (*Shell_options.p()).compile_options,
        ) as i32
            & ScriptCompiler::kConsumeCodeCache as i32)
            != 0
        {
            let i_script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
                Cast_Script_HeapObject_Tagged(
                    SharedFunctionInfo::script(
                        JSFunction::shared(
                            Utils::v8_OpenDirectHandle_Script_ptr_bool_c5fad(
                                v8_Local_Script_c65f6::op_deref(&raw const script),
                                false,
                            )
                            .op_arrow()
                            .op_arrow()
                            .op_arrow(),
                        )
                        .op_arrow(),
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                i_isolate,
            );
            // TODO(cbruni, chromium:1244145): remove once context-allocated.
            crate::src::objects::script::Script::set_host_defined_options(
                i_script.op_arrow().op_arrow().op_arrow(),
                Cast_FixedArray_Object_Tagged(
                    Utils::OpenDirectHandle_Data_ptr(
                        Local_Data::op_deref(&ScriptOrigin::GetHostDefinedOptions(&raw const origin)),
                        false,
                    )
                    .op_deref(),
                    SourceLocation::CurrentIfDebug(),
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
        let maybe_result = Script::Run(v8_Local_Script_c65f6::op_arrow(&raw const script), realm);
        if ShellOptions_DisallowReassignment_CodeCacheOptions_1::to_CodeCacheOptions(
            &raw const (*Shell_options.p()).code_cache_options,
        ) as i32
            == ShellOptions::kProduceCacheAfterExecute as i32
            && !Isolate::IsExecutionTerminating(isolate)
        {
            // Serialize and store it in memory for the next execution.
            let cached_data = ScriptCompiler::CreateCodeCache(Script::GetUnboundScript(
                v8_Local_Script_c65f6::op_arrow(&raw const script),
            ));
            Self::StoreInCodeCache(isolate, Local_Value::new_String_(source_str), cached_data, script_type::kClassic);
            if !cached_data.is_null() {
                ScriptCompiler_CachedData::dtor(cached_data);
                rt::operator_delete(cached_data as *mut rt::c_void);
            }
        }
        (*data).realm_current_ = (*data).realm_switch_;
        let mut result = Local_Value::new();
        if !MaybeLocal_Value::ToLocal_Value(&raw const maybe_result, &raw mut result) {
            if TryCatch::HasTerminated(&raw const try_catch) {
                // Re-request terminate execution as it's been cleared, so
                // Shell::FinishExecuting doesn't waste time draining all enqueued tasks
                // and microtasks.
                Isolate::TerminateExecution(isolate);
                return true;
            }
            return false;
        } else if !out_result.is_null() {
            PersistentBase_Value::Reset_Value(out_result as *mut PersistentBase_Value, isolate, &raw const result);
        }
        // It's possible that a FinalizationRegistry cleanup task threw an error.
        !TryCatch::HasCaught(&raw const try_catch)
    }
}

pub unsafe fn IsAbsolutePath(path: *const string) -> bool { *string::op_index_const(path, 0) as u8 == b'/' }

pub unsafe fn GetWorkingDirectory(ret: *mut string) {
    rt::large!(curdir, [i8; 4096]);
    rt::check!(!getcwd(curdir as *mut i8, 4096).is_null(), V8_Fatal, c"(getcwd(curdir, 4096)) != nullptr");
    string::ctor_0(ret, curdir as *const i8, rt::zeroed!(allocator_i8));
}

// Returns the directory part of path, without the trailing '/'.
pub unsafe fn DirName(ret: *mut string, path: *const string) {
    if !IsAbsolutePath(path) {
        GetWorkingDirectory(ret);
        return;
    }
    let last_slash = string::find_last_of(path, b'/' as i8, usize::MAX);
    string::substr(ret, path, 0, last_slash);
}

// Resolves path to an absolute path if necessary, and does some
// normalization (eliding references to the current directory
// and replacing backslashes with slashes).
pub unsafe fn NormalizePath(ret: *mut string, path: *const string, dir_name: *const string) {
    let mut absolute_path = rt::room!(string);
    string::ctor(&raw mut absolute_path);
    let _absolute_path = rt::guard(&raw mut absolute_path);
    if IsAbsolutePath(path) {
        string::__Cr_op_assign_string_ref_d0e05(&raw mut absolute_path, path);
    } else {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8(t_2.p(), dir_name, b'/' as i8);
                    t_2.live()
                },
                path,
            );
            string::__Cr_op_assign_string_ref_7549b(&raw mut absolute_path, t_1.live())
        };
    }
    replace___wrap_iter_i8_ptr_i8(
        string::begin(&raw mut absolute_path),
        string::end(&raw mut absolute_path),
        &92,
        &(b'/' as i8),
    );
    let mut segments = vector_string::__Cr_new_5aa64();
    let _segments = rt::guard(&raw mut segments);
    rt::large!(segment_stream, istringstream);
    istringstream::__Cr_ctor_string_ref_u32_1dc80(segment_stream, &raw const absolute_path, ios_base::in_);
    let _segment_stream = rt::guard(segment_stream);
    let mut segment = rt::room!(string);
    string::ctor(&raw mut segment);
    let _segment = rt::guard(&raw mut segment);
    while ios::to_bool(rt::virtual_base_const::<istream, ios>(
        getline_i8_char_traits_i8_allocator_i8_i8(segment_stream as *mut istream, &raw mut segment, b'/' as i8),
        -3,
    )) {
        if op_eq_i8_char_traits_i8_allocator_i8(&raw const segment, c"..".as_ptr()) {
            if !vector_string::__Cr_empty_const_18faa(&raw const segments) {
                vector_string::__Cr_pop_back_055db(&raw mut segments);
            }
        } else if !op_eq_i8_char_traits_i8_allocator_i8(&raw const segment, rt::EMPTY.as_ptr())
            && !op_eq_i8_char_traits_i8_allocator_i8(&raw const segment, c".".as_ptr())
        {
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut segments, &raw const segment);
        }
    }
    // Join path segments.
    rt::large!(os, ostringstream);
    ostringstream::ctor(os);
    let _os = rt::guard(os);
    op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"/".as_ptr());
    if vector_string::__Cr_size_const_b1cb9(&raw const segments) > 1 {
        copy_7d9c(
            vector_string::__Cr_begin_03773(&raw mut segments),
            vector_string::__Cr_end_a9b74(&raw mut segments).__Cr_op_sub_isize_const_001ef(1),
            ostream_iterator_string::new(os as *mut ostream, c"/".as_ptr()),
        );
        op_shl_i8_char_traits_i8_allocator_i8(
            os as *mut ostream,
            vector_string::__Cr_rbegin_4fcfd(&raw mut segments).__Cr_op_deref_const_92017(),
        );
    } else if vector_string::__Cr_size_const_b1cb9(&raw const segments) == 1 {
        op_shl_i8_char_traits_i8_allocator_i8(
            os as *mut ostream,
            vector_string::__Cr_op_index_usize_63c67(&raw mut segments, 0),
        );
    }
    ostringstream::str__const(ret, os);
}

// Resolves specifier to an absolute path if necessary, and does some
// normalization (eliding references to the current directory
// and replacing backslashes with slashes).
//
// If specifier is a data URL or a regular URL, it is returned unchanged.
pub unsafe fn NormalizeModuleSpecifier(ret: *mut string, specifier: *const string, dir_name: *const string) {
    if string::starts_with(specifier, kDataURLPrefix.p() as *const i8)
        || string::starts_with(specifier, c"http://".as_ptr())
        || string::starts_with(specifier, c"https://".as_ptr())
    {
        string::__Cr_ctor_string_ref_366d5(ret, specifier);
        return;
    }
    NormalizePath(ret, specifier, dir_name);
}

pub unsafe fn RemoveExtension(ret: *mut string, file_path: *const string) {
    let last_slash = string::find_last_of_i8_ptr_usize_const(file_path, c"/\\".as_ptr(), usize::MAX);
    let last_dot = string::find_last_of(file_path, b'.' as i8, usize::MAX);
    // Check that the dot is part of the file name.
    if last_dot != usize::MAX && (last_slash == usize::MAX || last_dot > last_slash) {
        string::substr(ret, file_path, 0, last_dot);
        return;
    }
    string::__Cr_ctor_string_ref_366d5(ret, file_path);
}

pub unsafe fn ResolveModuleCallback(
    context: Local_Context,
    specifier: Local_String_,
    import_attributes: Local_FixedArray,
    referrer: Local_Module,
) -> MaybeLocal_Module {
    let isolate = Isolate::GetCurrent();
    let mut module_data = GetModuleDataFromContext(context);
    let _module_data = rt::guard(&raw mut module_data);
    let mut referrer_specifier = rt::room!(string);
    ModuleEmbedderData::GetModuleSpecifier(
        &raw mut referrer_specifier,
        CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data),
        referrer,
    );
    let _referrer_specifier = rt::guard(&raw mut referrer_specifier);
    let mut stl_specifier = rt::room!(string);
    ToSTLString(&raw mut stl_specifier, isolate, specifier);
    let _stl_specifier = rt::guard(&raw mut stl_specifier);
    let mut absolute_path = rt::room!(string);
    {
        rt::temp!(t_1, string);
        DirName(t_1.p(), &raw const referrer_specifier);
        NormalizeModuleSpecifier(&raw mut absolute_path, &raw const stl_specifier, t_1.live());
    }
    let _absolute_path = rt::guard(&raw mut absolute_path);
    let mut module_type = ModuleEmbedderData::ModuleTypeFromImportSpecifierAndAttributes(
        &raw const stl_specifier,
        import_attributes,
        true,
    );
    {
        rt::temp!(t_2, pair_string_ModuleType);
        MaybeLocal_Module::new_Module(ModuleEmbedderData::GetModule(
            CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data),
            {
                __Cr_make_pair_string_ref_ModuleType_ref_string_ref_ModuleType_ref_525_b2657(
                    t_2.p(),
                    &raw mut absolute_path,
                    &raw mut module_type,
                );
                t_2.live()
            },
        ))
    }
}

pub unsafe fn ResolveModuleCallback_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal_Module {
    ResolveModuleCallback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

pub unsafe fn ResolveModuleSourceCallback(
    context: Local_Context,
    specifier: Local_String_,
    import_attributes: Local_FixedArray,
    referrer: Local_Module,
) -> MaybeLocal_Object {
    let isolate = Isolate::GetCurrent();
    let mut module_data = GetModuleDataFromContext(context);
    let _module_data = rt::guard(&raw mut module_data);
    let mut referrer_specifier = rt::room!(string);
    ModuleEmbedderData::GetModuleSpecifier(
        &raw mut referrer_specifier,
        CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data),
        referrer,
    );
    let _referrer_specifier = rt::guard(&raw mut referrer_specifier);
    let mut stl_specifier = rt::room!(string);
    ToSTLString(&raw mut stl_specifier, isolate, specifier);
    let _stl_specifier = rt::guard(&raw mut stl_specifier);
    let mut absolute_path = rt::room!(string);
    {
        rt::temp!(t_1, string);
        DirName(t_1.p(), &raw const referrer_specifier);
        NormalizeModuleSpecifier(&raw mut absolute_path, &raw const stl_specifier, t_1.live());
    }
    let _absolute_path = rt::guard(&raw mut absolute_path);
    let mut module_type = ModuleEmbedderData::ModuleTypeFromImportSpecifierAndAttributes(
        &raw const stl_specifier,
        import_attributes,
        true,
    );
    {
        rt::temp!(t_2, pair_string_ModuleType);
        MaybeLocal_Object::new_Object(ModuleEmbedderData::GetModuleSource(
            CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data),
            {
                __Cr_make_pair_string_ref_ModuleType_ref_string_ref_ModuleType_ref_525_b2657(
                    t_2.p(),
                    &raw mut absolute_path,
                    &raw mut module_type,
                );
                t_2.live()
            },
        ))
    }
}

pub unsafe fn ResolveModuleSourceCallback_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal_Object {
    ResolveModuleSourceCallback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

impl Shell {
    pub unsafe fn FetchModuleSource(
        referrer: Local_Module,
        context: Local_Context,
        module_specifier: *const string,
        mut module_type: ModuleType,
    ) -> MaybeLocal_Object {
        let isolate = Isolate::GetCurrent();
        let mut module_data = GetModuleDataFromContext(context);
        let _module_data = rt::guard(&raw mut module_data);
        // Loading modules is only allowed for local absolute paths.
        if !IsAbsolutePath(module_specifier) {
            rt::large!(msg, ostringstream);
            ostringstream::ctor(msg);
            let _msg = rt::guard(msg);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(msg as *mut ostream, c"d8: Reading module from ".as_ptr()),
                    TruncateForError_string_view(string::to_string_view(module_specifier)),
                ),
                c" is not supported.".as_ptr(),
            );
            if !referrer.base.base.IsEmpty() {
                let mut referrer_specifier = rt::room!(string);
                ModuleEmbedderData::GetModuleSpecifier(
                    &raw mut referrer_specifier,
                    CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data),
                    referrer,
                );
                let _referrer_specifier = rt::guard(&raw mut referrer_specifier);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(msg as *mut ostream, c"\n    imported by ".as_ptr()),
                    &raw const referrer_specifier,
                );
            }
            ThrowError(isolate, ostringstream::view(msg));
            return MaybeLocal_Object::new();
        }
        let mut file = Self::ReadFileData(isolate, string::c_str(module_specifier), true);
        let _file = rt::guard(&raw mut file);
        if !file.to_bool() {
            rt::large!(msg, ostringstream);
            ostringstream::ctor(msg);
            let _msg_2 = rt::guard(msg);
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr(msg as *mut ostream, c"d8: Error reading module from ".as_ptr()),
                TruncateForError_string_view(string::to_string_view(module_specifier)),
            );
            if !referrer.base.base.IsEmpty() {
                let mut referrer_specifier = rt::room!(string);
                ModuleEmbedderData::GetModuleSpecifier(
                    &raw mut referrer_specifier,
                    CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data),
                    referrer,
                );
                let _referrer_specifier_2 = rt::guard(&raw mut referrer_specifier);
                {
                    rt::temp!(t_1, string);
                    crate::lib::string::op_add_i8_char_traits_i8_allocator_i8(
                        t_1.p(),
                        c"\n    imported by ".as_ptr(),
                        &raw const referrer_specifier,
                    );
                    op_shl_i8_char_traits_i8_allocator_i8(msg as *mut ostream, t_1.live())
                };
            }
            ThrowError(isolate, ostringstream::view(msg));
            return MaybeLocal_Object::new();
        }
        let mut module_source = Local_Object::new();
        match module_type {
            module_type::kWebAssembly => {
                let this_2 = file.op_arrow() as *const OS_MemoryMappedFile;
                if !MaybeLocal_WasmModuleObject::ToLocal_Object(
                    &WasmModuleObject::Compile(
                        isolate,
                        span_const_u8::new_u8_ptr(
                            PosixMemoryMappedFile::memory(this_2 as *const PosixMemoryMappedFile) as *mut u8,
                            {
                                let this_3 = file.op_arrow() as *const OS_MemoryMappedFile;
                                PosixMemoryMappedFile::size(this_3 as *const PosixMemoryMappedFile)
                            },
                        ),
                    ),
                    &raw mut module_source,
                ) {
                    return MaybeLocal_Object::new();
                }
            }
            _ => {
                // https://tc39.es/proposal-source-phase-imports/#table-abstract-methods-of-module-records
                // For Module Records that do not have a source representation,
                // GetModuleSource() must always return a throw completion whose [[Value]]
                // is a ReferenceError.
                ThrowException(
                    isolate,
                    Exception::SyntaxError(
                        String_::NewFromUtf8Literal_43(
                            isolate,
                            c"Module source can not be imported for type".as_ptr() as *const [i8; 43],
                            new_string_type::kNormal,
                        ),
                        Local_Value::new(),
                    ),
                );
                return MaybeLocal_Object::new();
            }
        }
        rt::check!(!{
            rt::temp!(t_5, pair_string_ModuleType);
            rt::temp!(t_6, Global_Object);
            rt::temp!(t_4, pair_b632);
            !map_c187::insert_7ced(&raw mut (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data)).module_source_map, {
                make_pair_34d3(t_4.p(), {
                    __Cr_make_pair_string_ref_ModuleType_ref_string_ref_ModuleType_ref_525_5b485(t_5.p(), module_specifier, &raw mut module_type);
                    t_5.live()
                }, {
                    *t_6.p() = Global_Object::new_Object(isolate, module_source);
                    t_6.live()
                });
                t_4.live()
            }).second
        }, V8_Fatal, c"module_data->module_source_map .insert(std::make_pair(std::make_pair(module_specifier, module_type), Global<Object>(isolate, module_source))) .second");
        MaybeLocal_Object::new_Object(module_source)
    }

    // file_name must be either an absolute path to the filesystem or a data URL.
    pub unsafe fn FetchModuleTree(
        referrer: Local_Module,
        context: Local_Context,
        module_specifier: *const string,
        mut module_type: ModuleType,
    ) -> MaybeLocal_Module {
        let isolate = Isolate::GetCurrent();
        if module_type == module_type::kWebAssembly {
            ThrowError_67(
                isolate,
                c"d8: WebAssembly modules are only supported in source phase imports".as_ptr() as *const [i8; 67],
            );
            return MaybeLocal_Module::new();
        }
        let mut module_data = GetModuleDataFromContext(context);
        let _module_data = rt::guard(&raw mut module_data);
        let mut source_text = MaybeLocal_String_::new();
        let mut raw_file = unique_ptr_MemoryMappedFile::new_b9c2();
        let _raw_file = rt::guard(&raw mut raw_file);
        let mut found_in_bundle: bool = false;
        if (*Shell_options.p()).bundle.to_bool() {
            let mut lock_guard = rt::room!(ParkedMutexGuard);
            ParkedMutexGuard::ctor_LocalIsolate_ptr(
                &raw mut lock_guard,
                crate::src::execution::isolate::Isolate::main_thread_local_isolate(
                    isolate as *mut crate::src::execution::isolate::Isolate,
                ),
                LazyMutex::Pointer(bundle_module_files_mutex.p()),
            );
            let _lock_guard = rt::guard(&raw mut lock_guard);
            let it = unordered_map_string_string::find(bundle_module_files.p(), module_specifier);
            if !op_eq___hash_map_iterator_cef4_ref(it, unordered_map_string_string::end(bundle_module_files.p())) {
                source_text = String_::NewFromUtf8(
                    isolate,
                    string::c_str(&raw const (*it.op_arrow()).second),
                    new_string_type::kNormal,
                    -1,
                );
                found_in_bundle = true;
            }
        }
        if !found_in_bundle {
            if string::starts_with(module_specifier, kDataURLPrefix.p() as *const i8) {
                if string::length(module_specifier) <= String_::kMaxLength as usize {
                    source_text = String_::NewFromUtf8(
                        isolate,
                        string::c_str(module_specifier).add(21),
                        new_string_type::kNormal,
                        -1,
                    );
                }
            } else if IsAbsolutePath(module_specifier) {
                if module_type == module_type::kBytes {
                    unique_ptr_MemoryMappedFile::op_assign(
                        &raw mut raw_file,
                        &mut rt::scoped(Self::ReadFileData(isolate, string::c_str(module_specifier), false)).0,
                    );
                } else {
                    source_text = Self::ReadFile_Isolate_ptr(isolate, string::c_str(module_specifier), false);
                    if source_text.IsEmpty() && (*Shell_options.p()).fuzzy_module_file_extensions.to_bool() {
                        let mut fallback_file_name = rt::room!(string);
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                            &raw mut fallback_file_name,
                            module_specifier,
                            c".js".as_ptr(),
                        );
                        let _fallback_file_name = rt::guard(&raw mut fallback_file_name);
                        source_text =
                            Self::ReadFile_Isolate_ptr(isolate, string::c_str(&raw const fallback_file_name), false);
                        if source_text.IsEmpty() {
                            {
                                rt::temp!(t_1, string);
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                    t_1.p(),
                                    module_specifier,
                                    c".mjs".as_ptr(),
                                );
                                string::__Cr_op_assign_string_ref_7549b(&raw mut fallback_file_name, t_1.live())
                            };
                            source_text =
                                Self::ReadFile_Isolate_ptr(isolate, string::c_str(&raw const fallback_file_name), true);
                        }
                    }
                }
            } else {
                // Loading modules is only allowed for local absolute paths.
                rt::large!(msg, ostringstream);
                ostringstream::ctor(msg);
                let _msg = rt::guard(msg);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8(
                        op_shl_char_traits_i8_i8_ptr(msg as *mut ostream, c"d8: Reading module from ".as_ptr()),
                        TruncateForError_string_view(string::to_string_view(module_specifier)),
                    ),
                    c" is not supported.".as_ptr(),
                );
                if !referrer.base.base.IsEmpty() {
                    let mut referrer_specifier = rt::room!(string);
                    ModuleEmbedderData::GetModuleSpecifier(
                        &raw mut referrer_specifier,
                        CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data),
                        referrer,
                    );
                    let _referrer_specifier = rt::guard(&raw mut referrer_specifier);
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(msg as *mut ostream, c"\n    imported by ".as_ptr()),
                        &raw const referrer_specifier,
                    );
                }
                ThrowError(isolate, ostringstream::view(msg));
                return MaybeLocal_Module::new();
            }
        }
        let mut resource_name = Local_String_::new();
        if (module_type == module_type::kBytes && !raw_file.to_bool())
            || (module_type != module_type::kBytes && source_text.IsEmpty())
            || !MaybeLocal_String_::ToLocal_String_(
                &String_::NewFromUtf8(isolate, string::c_str(module_specifier), new_string_type::kNormal, -1),
                &raw mut resource_name,
            )
        {
            rt::large!(msg, ostringstream);
            ostringstream::ctor(msg);
            let _msg_2 = rt::guard(msg);
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr(msg as *mut ostream, c"d8: Error reading module from ".as_ptr()),
                TruncateForError_string_view(string::to_string_view(module_specifier)),
            );
            if !referrer.base.base.IsEmpty() {
                let mut referrer_specifier = rt::room!(string);
                ModuleEmbedderData::GetModuleSpecifier(
                    &raw mut referrer_specifier,
                    CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data),
                    referrer,
                );
                let _referrer_specifier_2 = rt::guard(&raw mut referrer_specifier);
                {
                    rt::temp!(t_2, string);
                    crate::lib::string::op_add_i8_char_traits_i8_allocator_i8(
                        t_2.p(),
                        c"\n    imported by ".as_ptr(),
                        &raw const referrer_specifier,
                    );
                    op_shl_i8_char_traits_i8_allocator_i8(msg as *mut ostream, t_2.live())
                };
            }
            ThrowError(isolate, ostringstream::view(msg));
            return MaybeLocal_Module::new();
        }
        let origin = CreateScriptOrigin(isolate, resource_name, script_type::kModule);
        let mut module = Local_Module::new();
        if module_type == module_type::kJavaScript {
            let _source = rt::scoped(ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                MaybeLocal_String_::ToLocalChecked(&raw mut source_text),
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            ));
            if !MaybeLocal_Module::ToLocal_Module(
                &Self::CompileSource_Module(
                    isolate,
                    context,
                    &Shell_Source::FromString(MaybeLocal_String_::ToLocalChecked(&raw mut source_text)),
                    &raw const origin,
                ),
                &raw mut module,
            ) {
                return MaybeLocal_Module::new();
            }
            if ShellOptions_DisallowReassignment_CodeCacheOptions_1::to_CodeCacheOptions(
                &raw const (*Shell_options.p()).code_cache_options,
            ) as i32
                == ShellOptions::kProduceCache as i32
            {
                let cached_data = ScriptCompiler::CreateCodeCache_Local_UnboundModuleScript(
                    Module::GetUnboundModuleScript(Local_Module::op_arrow(&raw const module)),
                );
                Self::StoreInCodeCache(
                    isolate,
                    Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&raw mut source_text)),
                    cached_data,
                    script_type::kModule,
                );
                if !cached_data.is_null() {
                    ScriptCompiler_CachedData::dtor(cached_data);
                    rt::operator_delete(cached_data as *mut rt::c_void);
                }
            } else if ShellOptions_DisallowReassignment_CodeCacheOptions_1::to_CodeCacheOptions(
                &raw const (*Shell_options.p()).code_cache_options,
            ) as i32
                == ShellOptions::kProduceCacheAfterExecute as i32
            {
                vector_85a0::emplace_back_Global_String__Global_Module(
                    &raw mut (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data))
                        .modules_pending_code_cache,
                    &mut rt::scoped(Global_String_::new_String_(
                        isolate,
                        MaybeLocal_String_::ToLocalChecked(&raw mut source_text),
                    ))
                    .0,
                    &mut rt::scoped(Global_Module::new_Module(isolate, module)).0,
                );
            }
        } else if module_type == module_type::kJSON {
            let mut parsed_json = Local_Value::new();
            if !MaybeLocal_Value::ToLocal_Value(
                &JSON::Parse(
                    context,
                    MaybeLocal_String_::ToLocalChecked(&raw mut source_text),
                    optional_ScriptOrigin::new(nullopt),
                ),
                &raw mut parsed_json,
            ) {
                return MaybeLocal_Module::new();
            }
            let mut export_names = to_array_Local_String__1(&mut [MaybeLocal_String_::ToLocalChecked(
                &mut String_::NewFromUtf8(isolate, c"default".as_ptr(), new_string_type::kNormal, -1),
            )]);
            module = Module::v8_CreateSyntheticModule_Isolate_ptr_Local_String__span_const_Local_Stri_8176e(
                isolate,
                resource_name,
                &span_const_Local_String_::new_Local_String__1(&raw mut export_names),
                Some(Self::JSONModuleEvaluationSteps_plain),
                Local_Data::new_Value(parsed_json),
            );
        } else if module_type == module_type::kText {
            let mut export_names = to_array_Local_String__1(&mut [MaybeLocal_String_::ToLocalChecked(
                &mut String_::NewFromUtf8(isolate, c"default".as_ptr(), new_string_type::kNormal, -1),
            )]);
            module = Module::v8_CreateSyntheticModule_Isolate_ptr_Local_String__span_const_Local_Stri_8176e(
                isolate,
                resource_name,
                &span_const_Local_String_::new_Local_String__1(&raw mut export_names),
                Some(Self::TextModuleEvaluationSteps_plain),
                Local_Data::new_String_(MaybeLocal_String_::ToLocalChecked(&raw mut source_text)),
            );
        } else if module_type == module_type::kBytes {
            rt::check!(raw_file.to_bool(), V8_Fatal, c"raw_file");
            let this_3 = raw_file.op_arrow() as *const OS_MemoryMappedFile;
            let buffer = ArrayBuffer::New_usize(
                isolate,
                PosixMemoryMappedFile::size(this_3 as *const PosixMemoryMappedFile),
                backing_store_initialization_mode::kZeroInitialized,
            );
            let this_4 = raw_file.op_arrow() as *const OS_MemoryMappedFile;
            if PosixMemoryMappedFile::size(this_4 as *const PosixMemoryMappedFile) > 0 {
                rt::memcpy(
                    BackingStore::Data(
                        rt::scoped(ArrayBufferBase::GetBackingStore(
                            Local_ArrayBuffer::op_arrow(&raw const buffer) as *mut ArrayBufferBase
                        ))
                        .0
                        .op_arrow(),
                    ),
                    {
                        let this_5 = raw_file.op_arrow() as *const OS_MemoryMappedFile;
                        PosixMemoryMappedFile::memory(this_5 as *const PosixMemoryMappedFile)
                    },
                    {
                        let this_6 = raw_file.op_arrow() as *const OS_MemoryMappedFile;
                        PosixMemoryMappedFile::size(this_6 as *const PosixMemoryMappedFile)
                    },
                );
            }
            let i_buffer =
                Utils::OpenDirectHandle_ArrayBuffer_ptr(Local_ArrayBuffer::op_deref(&raw const buffer), false);
            JSArrayBuffer::MakeImmutable(
                i_buffer.op_arrow().op_arrow().op_arrow(),
                isolate as *mut crate::src::execution::isolate::Isolate,
            );
            let uint8_array = Uint8Array::New(Local_ArrayBufferBase::new_ArrayBuffer(buffer), 0, {
                let this_7 = raw_file.op_arrow() as *const OS_MemoryMappedFile;
                PosixMemoryMappedFile::size(this_7 as *const PosixMemoryMappedFile)
            });
            let mut export_names = to_array_Local_String__1(&mut [MaybeLocal_String_::ToLocalChecked(
                &mut String_::NewFromUtf8(isolate, c"default".as_ptr(), new_string_type::kNormal, -1),
            )]);
            module = Module::v8_CreateSyntheticModule_Isolate_ptr_Local_String__span_const_Local_Stri_8176e(
                isolate,
                resource_name,
                &span_const_Local_String_::new_Local_String__1(&raw mut export_names),
                Some(Self::BytesModuleEvaluationSteps_plain),
                Local_Data::new_Uint8Array(uint8_array),
            );
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        let module_map_inserted: pair_1397 = {
            rt::temp!(t_9, pair_string_ModuleType);
            rt::temp!(t_10, Global_Module);
            rt::temp!(t_8, pair_cfc1);
            map_16a7::insert_17a6(
                &raw mut (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data)).module_map,
                {
                    make_pair_6762(
                        t_8.p(),
                        {
                            __Cr_make_pair_string_ref_ModuleType_ref_string_ref_ModuleType_ref_525_5b485(
                                t_9.p(),
                                module_specifier,
                                &raw mut module_type,
                            );
                            t_9.live()
                        },
                        {
                            *t_10.p() = Global_Module::new_Module(isolate, module);
                            t_10.live()
                        },
                    );
                    t_8.live()
                },
            )
        };
        rt::check!(module_map_inserted.second, V8_Fatal, c"module_map_inserted.second");
        vector_3d68::push_back(
            &raw mut (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data)).inserted_modules,
            &raw const module_map_inserted.first,
        );
        let module_to_specifier_map_inserted: pair_d90b = {
            rt::temp!(t_12, Global_Module);
            rt::temp!(t_11, pair_Global_Module_string);
            unordered_map_Global_Module_f4b6::insert_pair_Global_Module_string_0(
                &raw mut (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data)).module_to_specifier_map,
                {
                    make_pair_Global_Module_string_ref(
                        t_11.p(),
                        {
                            *t_12.p() = Global_Module::new_Module(isolate, module);
                            t_12.live()
                        },
                        module_specifier,
                    );
                    t_11.live()
                },
            )
        };
        rt::check!(module_to_specifier_map_inserted.second, V8_Fatal, c"module_to_specifier_map_inserted.second");
        let mut dir_name = rt::room!(string);
        DirName(&raw mut dir_name, module_specifier);
        let _dir_name = rt::guard(&raw mut dir_name);
        let mut result = MaybeLocal_Module::new_Module(module);
        let module_requests = Module::GetModuleRequests(Local_Module::op_arrow(&raw const module));
        let mut i: i32 = 0;
        let length = FixedArray::Length(Local_FixedArray::op_arrow(&raw const module_requests));
        'outer: while i < length {
            'next: {
                let module_request: Local_ModuleRequest =
                    FixedArray::Get(Local_FixedArray::op_arrow(&raw const module_requests), i).As_ModuleRequest();
                let mut specifier = rt::room!(string);
                ToSTLString(
                    &raw mut specifier,
                    isolate,
                    ModuleRequest::GetSpecifier(Local_ModuleRequest::op_arrow(&raw const module_request)),
                );
                let _specifier = rt::guard(&raw mut specifier);
                let mut normalized_specifier = rt::room!(string);
                NormalizeModuleSpecifier(&raw mut normalized_specifier, &raw const specifier, &raw const dir_name);
                let _normalized_specifier = rt::guard(&raw mut normalized_specifier);
                let import_attributes =
                    ModuleRequest::GetImportAttributes(Local_ModuleRequest::op_arrow(&raw const module_request));
                let mut request_module_type = ModuleEmbedderData::ModuleTypeFromImportSpecifierAndAttributes(
                    &raw const normalized_specifier,
                    import_attributes,
                    true,
                );
                if request_module_type == module_type::kInvalid {
                    ThrowError_33(isolate, c"Invalid module type was asserted".as_ptr() as *const [i8; 33]);
                    result = MaybeLocal_Module::new();
                    break 'outer;
                }
                if ModuleRequest::GetPhase(Local_ModuleRequest::op_arrow(&raw const module_request))
                    == module_import_phase::kSource
                {
                    if {
                        rt::temp!(t_13, pair_string_ModuleType);
                        map_c187::count(
                            &raw const (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data))
                                .module_source_map,
                            {
                                __Cr_make_pair_string_ref_ModuleType_ref_string_ref_ModuleType_ref_525_b2657(
                                    t_13.p(),
                                    &raw mut normalized_specifier,
                                    &raw mut request_module_type,
                                );
                                t_13.live()
                            },
                        ) != 0
                    } {
                        break 'next;
                    }
                    if Self::FetchModuleSource(module, context, &raw const normalized_specifier, request_module_type)
                        .IsEmpty()
                    {
                        result = MaybeLocal_Module::new();
                        break 'outer;
                    }
                } else {
                    if {
                        rt::temp!(t_14, pair_string_ModuleType);
                        map_16a7::count(
                            &raw const (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data))
                                .module_map,
                            {
                                __Cr_make_pair_string_ref_ModuleType_ref_string_ref_ModuleType_ref_525_b2657(
                                    t_14.p(),
                                    &raw mut normalized_specifier,
                                    &raw mut request_module_type,
                                );
                                t_14.live()
                            },
                        ) != 0
                    } {
                        break 'next;
                    }
                    if Self::FetchModuleTree(module, context, &raw const normalized_specifier, request_module_type)
                        .IsEmpty()
                    {
                        result = MaybeLocal_Module::new();
                        break 'outer;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        if referrer.base.base.IsEmpty() {
            if result.IsEmpty() {
                let range_1: *mut vector_3d68 =
                    &raw mut (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data)).inserted_modules;
                for it in rt::values(vector_3d68::begin(range_1).__i_, vector_3d68::end(range_1).__i_) {
                    unordered_map_Global_Module_f4b6::erase(
                        &raw mut (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data))
                            .module_to_specifier_map,
                        &raw const (*__map_iterator_fbf0::op_arrow(&raw const it)).second,
                    );
                    map_16a7::erase(
                        &raw mut (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data)).module_map,
                        it,
                    );
                }
            }
            vector_3d68::clear(
                &raw mut (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data)).inserted_modules,
            );
        }
        result
    }

    pub unsafe fn JSONModuleEvaluationSteps(context: Local_Context, module: Local_Module) -> MaybeLocal_Promise {
        let isolate = Isolate::GetCurrent();
        let json_value: Local_Value =
            Module::GetSyntheticModuleHostDefinedOptions(Local_Module::op_arrow(&raw const module)).As_Value();
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        let result = Module::SetSyntheticModuleExport(
            Local_Module::op_arrow(&raw const module),
            isolate,
            String_::NewFromUtf8Literal_8(
                isolate,
                c"default".as_ptr() as *const [i8; 8],
                new_string_type::kInternalized,
            ),
            json_value,
        );
        rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        rt::check!(
            !result.IsNothing() && Maybe_bool::FromJust_const(&raw const result),
            V8_Fatal,
            c"!result.IsNothing() && result.FromJust()"
        );
        let resolver = MaybeLocal_Resolver::ToLocalChecked(&mut Promise_Resolver::New(context));
        Maybe_bool::ToChecked(&Promise_Resolver::Resolve(
            Local_Resolver::op_arrow(&raw const resolver),
            context,
            Local_Value::new_Primitive(Undefined(isolate)),
        ));
        MaybeLocal_Promise::new_Promise(Promise_Resolver::GetPromise(Local_Resolver::op_arrow(&raw const resolver)))
    }

    pub unsafe fn TextModuleEvaluationSteps(context: Local_Context, module: Local_Module) -> MaybeLocal_Promise {
        let isolate = Isolate::GetCurrent();
        let text_value: Local_Value =
            Module::GetSyntheticModuleHostDefinedOptions(Local_Module::op_arrow(&raw const module)).As_Value();
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        let result = Module::SetSyntheticModuleExport(
            Local_Module::op_arrow(&raw const module),
            isolate,
            String_::NewFromUtf8Literal_8(
                isolate,
                c"default".as_ptr() as *const [i8; 8],
                new_string_type::kInternalized,
            ),
            text_value,
        );
        rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        rt::check!(
            !result.IsNothing() && Maybe_bool::FromJust_const(&raw const result),
            V8_Fatal,
            c"!result.IsNothing() && result.FromJust()"
        );
        let resolver = MaybeLocal_Resolver::ToLocalChecked(&mut Promise_Resolver::New(context));
        Maybe_bool::ToChecked(&Promise_Resolver::Resolve(
            Local_Resolver::op_arrow(&raw const resolver),
            context,
            Local_Value::new_Primitive(Undefined(isolate)),
        ));
        MaybeLocal_Promise::new_Promise(Promise_Resolver::GetPromise(Local_Resolver::op_arrow(&raw const resolver)))
    }

    pub unsafe fn BytesModuleEvaluationSteps(context: Local_Context, module: Local_Module) -> MaybeLocal_Promise {
        let isolate = Isolate::GetCurrent();
        let bytes_value: Local_Value =
            Module::GetSyntheticModuleHostDefinedOptions(Local_Module::op_arrow(&raw const module)).As_Value();
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        let result = Module::SetSyntheticModuleExport(
            Local_Module::op_arrow(&raw const module),
            isolate,
            String_::NewFromUtf8Literal_8(
                isolate,
                c"default".as_ptr() as *const [i8; 8],
                new_string_type::kInternalized,
            ),
            bytes_value,
        );
        rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        rt::check!(
            !result.IsNothing() && Maybe_bool::FromJust_const(&raw const result),
            V8_Fatal,
            c"!result.IsNothing() && result.FromJust()"
        );
        let resolver = MaybeLocal_Resolver::ToLocalChecked(&mut Promise_Resolver::New(context));
        Maybe_bool::ToChecked(&Promise_Resolver::Resolve(
            Local_Resolver::op_arrow(&raw const resolver),
            context,
            Local_Value::new_Primitive(Undefined(isolate)),
        ));
        MaybeLocal_Promise::new_Promise(Promise_Resolver::GetPromise(Local_Resolver::op_arrow(&raw const resolver)))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DynamicImportData {
    pub isolate: *mut Isolate,
    // The initiating context. It can be the Realm created by d8, or the context
    // created by ShadowRealm built-in.
    pub context: Global_Context,
    pub referrer: Global_Value,
    pub specifier: Global_String_,
    pub phase: ModuleImportPhase,
    pub import_attributes: Global_FixedArray,
    pub resolver: Global_Resolver,
}

impl DynamicImportData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Global_Resolver::dtor(&raw mut (*this).resolver);
        Global_FixedArray::dtor(&raw mut (*this).import_attributes);
        Global_String_::dtor(&raw mut (*this).specifier);
        Global_Value::dtor(&raw mut (*this).referrer);
        Global_Context::dtor(&raw mut (*this).context);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate_: *mut Isolate,
        context_: Local_Context,
        referrer_: Local_Value,
        specifier_: Local_String_,
        phase_: ModuleImportPhase,
        import_attributes_: Local_FixedArray,
        resolver_: Local_Resolver,
    ) {
        (*this).isolate = isolate_;
        (*this).context = Global_Context::new();
        (*this).referrer = Global_Value::new();
        (*this).specifier = Global_String_::new();
        (*this).phase = phase_;
        (*this).import_attributes = Global_FixedArray::new();
        (*this).resolver = Global_Resolver::new();
        PersistentBase_Context::Reset_Context(&raw mut (*this).context.base, (*this).isolate, &raw const context_);
        PersistentBase_Value::Reset_Value(&raw mut (*this).referrer.base, (*this).isolate, &raw const referrer_);
        PersistentBase_String_::Reset_String_(&raw mut (*this).specifier.base, (*this).isolate, &raw const specifier_);
        PersistentBase_FixedArray::Reset_FixedArray(
            &raw mut (*this).import_attributes.base,
            (*this).isolate,
            &raw const import_attributes_,
        );
        PersistentBase_Resolver::Reset_Resolver(&raw mut (*this).resolver.base, (*this).isolate, &raw const resolver_);
    }
}

pub type ModuleResolutionDataIndex = u32;
pub const kResolver: ModuleResolutionDataIndex = 0;
pub const kNamespaceOrSource: ModuleResolutionDataIndex = 1;

impl Shell {
    pub unsafe fn ModuleResolutionSuccessCallback(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let module_resolution_data: Local_Array = FunctionCallbackInfo_Value::DataV2(info).As_Value().As_Array();
        let context = Isolate::GetCurrentContext(isolate);
        let resolver: Local_Resolver = MaybeLocal_Value::ToLocalChecked(&mut Object::Get(
            Local_Array::op_arrow(&raw const module_resolution_data) as *mut Object,
            context,
            kResolver,
        ))
        .As_Resolver();
        let namespace_or_source = MaybeLocal_Value::ToLocalChecked(&mut Object::Get(
            Local_Array::op_arrow(&raw const module_resolution_data) as *mut Object,
            context,
            kNamespaceOrSource,
        ));
        let data = PerIsolateData::Get(isolate);
        let realm = PersistentBase_Context::Get(
            &raw const (*vector_Realm::op_index(&raw mut (*data).realms_, (*data).realm_current_ as usize))
                .context
                .base,
            isolate,
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, realm);
        let _context_scope = rt::guard(&raw mut context_scope);
        Maybe_bool::ToChecked(&Promise_Resolver::Resolve(
            Local_Resolver::op_arrow(&raw const resolver),
            realm,
            namespace_or_source,
        ));
    }

    pub unsafe fn ModuleResolutionFailureCallback(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let module_resolution_data: Local_Array = FunctionCallbackInfo_Value::DataV2(info).As_Value().As_Array();
        let context = Isolate::GetCurrentContext(isolate);
        let resolver: Local_Resolver = MaybeLocal_Value::ToLocalChecked(&mut Object::Get(
            Local_Array::op_arrow(&raw const module_resolution_data) as *mut Object,
            context,
            kResolver,
        ))
        .As_Resolver();
        let data = PerIsolateData::Get(isolate);
        let realm = PersistentBase_Context::Get(
            &raw const (*vector_Realm::op_index(&raw mut (*data).realms_, (*data).realm_current_ as usize))
                .context
                .base,
            isolate,
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, realm);
        let _context_scope = rt::guard(&raw mut context_scope);
        Maybe_bool::ToChecked(&Promise_Resolver::Reject(
            Local_Resolver::op_arrow(&raw const resolver),
            realm,
            FunctionCallbackInfo_Value::op_index(info, 0),
        ));
    }

    pub unsafe fn HostImportModuleDynamically(
        context: Local_Context,
        host_defined_options: Local_Data,
        resource_name: Local_Value,
        specifier: Local_String_,
        import_attributes: Local_FixedArray,
    ) -> MaybeLocal_Promise {
        Self::HostImportModuleWithPhaseDynamically(
            context,
            host_defined_options,
            resource_name,
            specifier,
            module_import_phase::kEvaluation,
            import_attributes,
        )
    }

    pub unsafe fn HostImportModuleDynamically_plain(
        p0: usize,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> MaybeLocal_Promise {
        Self::HostImportModuleDynamically(
            rt::same_bytes(p0),
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    pub unsafe fn HostImportModuleWithPhaseDynamically(
        context: Local_Context,
        host_defined_options: Local_Data,
        resource_name: Local_Value,
        specifier: Local_String_,
        phase: ModuleImportPhase,
        import_attributes: Local_FixedArray,
    ) -> MaybeLocal_Promise {
        let isolate = Isolate::GetCurrent();
        let maybe_resolver = Promise_Resolver::New(context);
        let mut resolver = Local_Resolver::new();
        if !MaybeLocal_Resolver::ToLocal_Resolver(&raw const maybe_resolver, &raw mut resolver) {
            return MaybeLocal_Promise::new();
        }
        if !Value::IsNull(Local_Value::op_arrow(&raw const resource_name))
            && !IsValidHostDefinedOptions(context, host_defined_options, resource_name)
        {
            Maybe_bool::ToChecked(&Promise_Resolver::Reject(
                Local_Resolver::op_arrow(&raw const resolver),
                context,
                Exception::TypeError(
                    String_::NewFromUtf8Literal_29(
                        isolate,
                        c"Invalid host defined options".as_ptr() as *const [i8; 29],
                        new_string_type::kNormal,
                    ),
                    Local_Value::new(),
                ),
            ));
            return MaybeLocal_Promise::new_Promise(Promise_Resolver::GetPromise(Local_Resolver::op_arrow(
                &raw const resolver,
            )));
        }
        let microtask_queue = Context::GetMicrotaskQueue(Local_Context::op_arrow(&raw const context));
        if microtask_queue.is_null() {
            // The context is detached, so we reject the import.
            Maybe_bool::ToChecked(&Promise_Resolver::Reject(
                Local_Resolver::op_arrow(&raw const resolver),
                context,
                Exception::Error(
                    String_::NewFromUtf8Literal_46(
                        isolate,
                        c"Cannot import module from an inactive context".as_ptr() as *const [i8; 46],
                        new_string_type::kNormal,
                    ),
                    Local_Value::new(),
                ),
            ));
            return MaybeLocal_Promise::new_Promise(Promise_Resolver::GetPromise(Local_Resolver::op_arrow(
                &raw const resolver,
            )));
        }
        let data: *mut DynamicImportData = rt::operator_new(size_of::<DynamicImportData>()) as *mut DynamicImportData;
        DynamicImportData::ctor(data, isolate, context, resource_name, specifier, phase, import_attributes, resolver);
        PerIsolateData::AddDynamicImportData(PerIsolateData::Get(isolate), data);
        crate::src::execution::microtask_queue::MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_Local_Data(
            microtask_queue as *mut crate::src::execution::microtask_queue::MicrotaskQueue,
            isolate,
            Some(Self::DoHostImportModuleDynamically_plain),
            Local_Data::new_External(External::New(isolate, data as *mut rt::c_void, kExternalPointerTypeTagDefault)),
        );
        MaybeLocal_Promise::new_Promise(Promise_Resolver::GetPromise(Local_Resolver::op_arrow(&raw const resolver)))
    }

    pub unsafe fn HostImportModuleWithPhaseDynamically_plain(
        p0: usize,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: ModuleImportPhase,
        p5: usize,
    ) -> MaybeLocal_Promise {
        Self::HostImportModuleWithPhaseDynamically(
            rt::same_bytes(p0),
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            p4,
            rt::same_bytes(p5),
        )
    }

    pub unsafe fn HostInitializeImportMetaObject(context: Local_Context, module: Local_Module, meta: Local_Object) {
        let isolate = Isolate::GetCurrent();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut module_data = GetModuleDataFromContext(context);
        let _module_data = rt::guard(&raw mut module_data);
        let mut specifier = rt::room!(string);
        ModuleEmbedderData::GetModuleSpecifier(
            &raw mut specifier,
            CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data),
            module,
        );
        let _specifier = rt::guard(&raw mut specifier);
        let url_key =
            String_::NewFromUtf8Literal_4(isolate, c"url".as_ptr() as *const [i8; 4], new_string_type::kInternalized);
        let url = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            string::c_str(&raw const specifier),
            new_string_type::kNormal,
            -1,
        ));
        Maybe_bool::ToChecked(&Object::CreateDataProperty_Local_Name(
            Local_Object::op_arrow(&raw const meta),
            context,
            Local_Name::new_String_(url_key),
            Local_Value::new_String_(url),
        ));
    }

    pub unsafe fn HostInitializeImportMetaObject_plain(p0: usize, p1: usize, p2: usize) {
        Self::HostInitializeImportMetaObject(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn HostCreateShadowRealmContext(initiator_context: Local_Context) -> MaybeLocal_Context {
        let isolate = Isolate::GetCurrent();
        let context = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        if context.base.base.IsEmpty() {
            ThrowError_37(isolate, c"Failed to create ShadowRealm context".as_ptr() as *const [i8; 37]);
            return MaybeLocal_Context::new();
        }
        let mut shadow_realm_data = InitializeModuleEmbedderData(context);
        let _shadow_realm_data = rt::guard(&raw mut shadow_realm_data);
        let mut initiator_data = GetModuleDataFromContext(initiator_context);
        let _initiator_data = rt::guard(&raw mut initiator_data);
        // ShadowRealms are synchronously accessible and are always in the same origin
        // as the initiator context.
        Context::SetSecurityToken(
            Local_Context::op_arrow(&raw const context),
            Context::GetSecurityToken(Local_Context::op_arrow(&raw const initiator_context)),
        );
        string::__Cr_op_assign_string_ref_d0e05(
            &raw mut (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut shadow_realm_data)).origin,
            &raw const (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut initiator_data)).origin,
        );
        MaybeLocal_Context::new_Context(context)
    }

    pub unsafe fn HostCreateShadowRealmContext_plain(p0: usize) -> MaybeLocal_Context {
        Self::HostCreateShadowRealmContext(rt::same_bytes(p0))
    }
}

pub unsafe fn RejectPromiseIfExecutionIsNotTerminating(
    isolate: *mut Isolate,
    realm: Local_Context,
    resolver: Local_Resolver,
    try_catch: *const TryCatch,
) {
    rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
    if Isolate::IsExecutionTerminating(isolate) {
        Shell::ReportException(isolate, try_catch);
        // Re-request terminate execution as it's been cleared, so
        // Shell::FinishExecuting doesn't waste time draining all enqueued tasks
        // and microtasks.
        Isolate::TerminateExecution(isolate);
    } else {
        Maybe_bool::ToChecked(&Promise_Resolver::Reject(
            Local_Resolver::op_arrow(&raw const resolver),
            realm,
            TryCatch::Exception(try_catch),
        ));
    }
}

pub unsafe fn ChainDynamicImportPromise(
    isolate: *mut Isolate,
    realm: Local_Context,
    resolver: Local_Resolver,
    result_promise: Local_Promise,
    namespace_or_source: Local_Value,
) -> Maybe_bool {
    let module_resolution_data = Array::New(isolate, 0);
    if Object::SetPrototype(
        Local_Array::op_arrow(&raw const module_resolution_data) as *mut Object,
        realm,
        Local_Value::new_Primitive(Null(isolate)),
    )
    .IsNothing()
    {
        return Nothing_bool();
    }
    if Object::Set(
        Local_Array::op_arrow(&raw const module_resolution_data) as *mut Object,
        realm,
        kResolver,
        Local_Value::new_Resolver(resolver),
    )
    .IsNothing()
    {
        return Nothing_bool();
    }
    if Object::Set(
        Local_Array::op_arrow(&raw const module_resolution_data) as *mut Object,
        realm,
        kNamespaceOrSource,
        namespace_or_source,
    )
    .IsNothing()
    {
        return Nothing_bool();
    }
    let mut callback_success = Local_Function::new();
    if !MaybeLocal_Function::ToLocal_Function(
        &Function::New(
            realm,
            Some(Shell::ModuleResolutionSuccessCallback),
            Local_Data::new_Array(module_resolution_data),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
        ),
        &raw mut callback_success,
    ) {
        return Nothing_bool();
    }
    let mut callback_failure = Local_Function::new();
    if !MaybeLocal_Function::ToLocal_Function(
        &Function::New(
            realm,
            Some(Shell::ModuleResolutionFailureCallback),
            Local_Data::new_Array(module_resolution_data),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
        ),
        &raw mut callback_failure,
    ) {
        return Nothing_bool();
    }
    if Promise::Then_Local_Function(
        Local_Promise::op_arrow(&raw const result_promise),
        realm,
        callback_success,
        callback_failure,
    )
    .IsEmpty()
    {
        return Nothing_bool();
    }
    Just_bool_148(true)
}

impl Shell {
    pub unsafe fn DoHostImportModuleDynamically(data: Local_Data) {
        let current_isolate = crate::src::execution::isolate::Isolate::Current() as *mut Isolate;
        let raw_data = External::Value(Local_External::op_arrow(&data.As_External()), kExternalPointerTypeTagDefault);
        let import_data = PerIsolateData::LookupImportData(PerIsolateData::Get(current_isolate), raw_data);
        let _cmp = base_CmpEQImpl_Isolate_ptr_Isolate_ptr_Isolate_ptr_Isolate_ptr_424_fae69(
            current_isolate,
            (*import_data).isolate,
        );
        rt::check!(_cmp, V8_Fatal, c"current_isolate == import_data->isolate");
        let isolate = (*import_data).isolate;
        let mut global_realm = Global_Context::new();
        let _global_realm = rt::guard(&raw mut global_realm);
        let mut global_resolver = Global_Resolver::new();
        let _global_resolver = rt::guard(&raw mut global_resolver);
        let mut global_result_promise = Global_Promise::new();
        let _global_result_promise = rt::guard(&raw mut global_result_promise);
        let mut global_namespace_or_source = Global_Value::new();
        let _global_namespace_or_source = rt::guard(&raw mut global_namespace_or_source);
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        TryCatch::SetVerbose(&raw mut try_catch, true);
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let realm = PersistentBase_Context::Get(&raw const (*import_data).context.base, isolate);
            let referrer = PersistentBase_Value::Get(&raw const (*import_data).referrer.base, isolate);
            let v8_specifier = PersistentBase_String_::Get(&raw const (*import_data).specifier.base, isolate);
            let phase = (*import_data).phase;
            let import_attributes =
                PersistentBase_FixedArray::Get(&raw const (*import_data).import_attributes.base, isolate);
            let resolver = PersistentBase_Resolver::Get(&raw const (*import_data).resolver.base, isolate);
            PersistentBase_Context::Reset_Context(&raw mut global_realm.base, isolate, &raw const realm);
            PersistentBase_Resolver::Reset_Resolver(&raw mut global_resolver.base, isolate, &raw const resolver);
            PerIsolateData::DeleteDynamicImportData(PerIsolateData::Get(isolate), import_data);
            let mut context_scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut context_scope, realm);
            let _context_scope = rt::guard(&raw mut context_scope);
            let mut specifier = rt::room!(string);
            ToSTLString(&raw mut specifier, isolate, v8_specifier);
            let _specifier = rt::guard(&raw mut specifier);
            let mut module_type = ModuleEmbedderData::ModuleTypeFromImportSpecifierAndAttributes(
                &raw const specifier,
                import_attributes,
                false,
            );
            if module_type == module_type::kInvalid {
                ThrowError_33(isolate, c"Invalid module type was asserted".as_ptr() as *const [i8; 33]);
                RejectPromiseIfExecutionIsNotTerminating(isolate, realm, resolver, &raw const try_catch);
                return;
            }
            let mut module_data = GetModuleDataFromContext(realm);
            let _module_data = rt::guard(&raw mut module_data);
            let mut source_url = rt::room!(string);
            if Value::IsNull(Local_Value::op_arrow(&raw const referrer)) {
                string::__Cr_ctor_string_ref_366d5(
                    &raw mut source_url,
                    &raw const (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data)).origin,
                );
            } else {
                ToSTLString(&raw mut source_url, isolate, referrer.As_String_());
            }
            let _source_url = rt::guard(&raw mut source_url);
            let mut dir_name = rt::room!(string);
            {
                rt::temp!(t_2, string);
                rt::temp!(t_1, string);
                NormalizeModuleSpecifier(t_1.p(), &raw const source_url, {
                    GetWorkingDirectory(t_2.p());
                    t_2.live()
                });
                DirName(&raw mut dir_name, t_1.live());
            }
            let _dir_name = rt::guard(&raw mut dir_name);
            let mut absolute_path = rt::room!(string);
            NormalizeModuleSpecifier(&raw mut absolute_path, &raw const specifier, &raw const dir_name);
            let _absolute_path = rt::guard(&raw mut absolute_path);
            match phase {
                module_import_phase::kSource => 'switch: {
                    let mut module_source = Local_Object::new();
                    let module_it: __map_iterator_db7e = {
                        rt::temp!(t_3, pair_string_ModuleType);
                        map_c187::find(
                            &raw mut (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data))
                                .module_source_map,
                            {
                                __Cr_make_pair_string_ref_ModuleType_ref_string_ref_ModuleType_ref_525_b2657(
                                    t_3.p(),
                                    &raw mut absolute_path,
                                    &raw mut module_type,
                                );
                                t_3.live()
                            },
                        )
                    };
                    if op_ne___map_iterator_db7e_ref(
                        module_it,
                        map_c187::end(
                            &raw mut (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data))
                                .module_source_map,
                        ),
                    ) {
                        module_source = PersistentBase_Object::Get(
                            &raw const (*__map_iterator_db7e::op_arrow(&raw const module_it)).second.base,
                            isolate,
                        );
                    } else if !MaybeLocal_Object::ToLocal_Object(
                        &Self::FetchModuleSource(Local_Module::new(), realm, &raw const absolute_path, module_type),
                        &raw mut module_source,
                    ) {
                        break 'switch;
                    }
                    let module_resolver = MaybeLocal_Resolver::ToLocalChecked(&mut Promise_Resolver::New(realm));
                    Maybe_bool::ToChecked(&Promise_Resolver::Resolve(
                        Local_Resolver::op_arrow(&raw const module_resolver),
                        realm,
                        Local_Value::new_Object(module_source),
                    ));
                    PersistentBase_Value::Reset_Object(
                        &raw mut global_namespace_or_source.base,
                        isolate,
                        &raw const module_source,
                    );
                    PersistentBase_Promise::Reset_Promise(
                        &raw mut global_result_promise.base,
                        isolate,
                        &Promise_Resolver::GetPromise(Local_Resolver::op_arrow(&raw const module_resolver)),
                    );
                }
                module_import_phase::kDefer | module_import_phase::kEvaluation => 'switch: {
                    let mut root_module = Local_Module::new();
                    let module_it: __map_iterator_fbf0 = {
                        rt::temp!(t_4, pair_string_ModuleType);
                        map_16a7::find(
                            &raw mut (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data)).module_map,
                            {
                                __Cr_make_pair_string_ref_ModuleType_ref_string_ref_ModuleType_ref_525_b2657(
                                    t_4.p(),
                                    &raw mut absolute_path,
                                    &raw mut module_type,
                                );
                                t_4.live()
                            },
                        )
                    };
                    if op_ne___map_iterator_fbf0_ref(
                        module_it,
                        map_16a7::end(
                            &raw mut (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data)).module_map,
                        ),
                    ) {
                        root_module = PersistentBase_Module::Get(
                            &raw const (*__map_iterator_fbf0::op_arrow(&raw const module_it)).second.base,
                            isolate,
                        );
                    } else if !MaybeLocal_Module::ToLocal_Module(
                        &Self::FetchModuleTree(Local_Module::new(), realm, &raw const absolute_path, module_type),
                        &raw mut root_module,
                    ) {
                        break 'switch;
                    }
                    if Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                        Local_Module::op_arrow(&raw const root_module),
                        realm,
                        Some(ResolveModuleCallback_plain),
                        Some(ResolveModuleSourceCallback_plain),
                    )
                    .FromMaybe(&false)
                    {
                        if phase == module_import_phase::kEvaluation {
                            let mut maybe_result = MaybeLocal_Value::new_Promise_MaybeLocal_Promise(Module::Evaluate(
                                Local_Module::op_arrow(&raw const root_module),
                                realm,
                            ));
                            if maybe_result.IsEmpty() {
                                break 'switch;
                            }
                            PersistentBase_Promise::Reset_Promise(
                                &raw mut global_result_promise.base,
                                isolate,
                                &MaybeLocal_Value::ToLocalChecked(&raw mut maybe_result).As_Promise(),
                            );
                            PersistentBase_Value::Reset_Value(
                                &raw mut global_namespace_or_source.base,
                                isolate,
                                &Module::GetModuleNamespace(Local_Module::op_arrow(&raw const root_module), phase),
                            );
                        } else {
                            let mut maybe_result = MaybeLocal_Value::new_Promise_MaybeLocal_Promise(
                                Module::EvaluateForImportDefer(Local_Module::op_arrow(&raw const root_module), realm),
                            );
                            if maybe_result.IsEmpty() {
                                break 'switch;
                            }
                            PersistentBase_Promise::Reset_Promise(
                                &raw mut global_result_promise.base,
                                isolate,
                                &MaybeLocal_Value::ToLocalChecked(&raw mut maybe_result).As_Promise(),
                            );
                            PersistentBase_Value::Reset_Value(
                                &raw mut global_namespace_or_source.base,
                                isolate,
                                &Module::GetModuleNamespace(Local_Module::op_arrow(&raw const root_module), phase),
                            );
                        }
                    }
                }
                _ => {}
            }
        }
        if global_result_promise.base.base.IsEmpty() {
            let _handle_scope_2 = rt::scoped(HandleScope::new(isolate));
            let realm = PersistentBase_Context::Get(&raw const global_realm.base, isolate);
            let resolver = PersistentBase_Resolver::Get(&raw const global_resolver.base, isolate);
            RejectPromiseIfExecutionIsNotTerminating(isolate, realm, resolver, &raw const try_catch);
            return;
        }
        {
            // This method is invoked from a microtask, where in general we may have
            // a non-trivial stack. Emptying the message queue below may trigger the
            // execution of a stackless GC. We need to override the embedder stack
            // state, to force scanning the stack, if this happens.
            let heap =
                crate::src::execution::isolate::Isolate::heap(isolate as *mut crate::src::execution::isolate::Isolate);
            let mut scope = rt::room!(EmbedderStackStateScope);
            EmbedderStackStateScope::ctor(
                &raw mut scope,
                heap,
                embedder_stack_state_origin::kExplicitInvocation,
                embedder_stack_state::kMayContainHeapPointers,
            );
            let _scope = rt::guard(&raw mut scope);
            Self::EmptyMessageQueues(isolate);
        }
        // Setup callbacks, and then chain them to the result promise.
        let _handle_scope_3 = rt::scoped(HandleScope::new(isolate));
        let realm = PersistentBase_Context::Get(&raw const global_realm.base, isolate);
        let resolver = PersistentBase_Resolver::Get(&raw const global_resolver.base, isolate);
        let result_promise = PersistentBase_Promise::Get(&raw const global_result_promise.base, isolate);
        let namespace_or_source = PersistentBase_Value::Get(&raw const global_namespace_or_source.base, isolate);
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, realm);
        let _context_scope_2 = rt::guard(&raw mut context_scope);
        // Chaining the promise generally does not throw, but execution may be
        // terminating (e.g. when within a worker being terminated). Check the return
        // value to display a helpful message.
        if ChainDynamicImportPromise(isolate, realm, resolver, result_promise, namespace_or_source).IsNothing() {
            RejectPromiseIfExecutionIsNotTerminating(isolate, realm, resolver, &raw const try_catch);
        }
    }

    pub unsafe fn ProduceModuleCodeCacheAfterExecute(isolate: *mut Isolate) {
        if ShellOptions_DisallowReassignment_CodeCacheOptions_1::to_CodeCacheOptions(
            &raw const (*Shell_options.p()).code_cache_options,
        ) as i32
            != ShellOptions::kProduceCacheAfterExecute as i32
            || Isolate::IsExecutionTerminating(isolate)
        {
            return;
        }
        let data = PerIsolateData::Get(isolate);
        let realm = PersistentBase_Context::Get(
            &raw const (*vector_Realm::op_index(&raw mut (*data).realms_, (*data).realm_current_ as usize))
                .context
                .base,
            isolate,
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, realm);
        let _context_scope = rt::guard(&raw mut context_scope);
        let mut module_data = GetModuleDataFromContext(realm);
        let _module_data = rt::guard(&raw mut module_data);
        let range_1: *mut vector_85a0 =
            &raw mut (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data)).modules_pending_code_cache;
        let mut begin_1 = vector_85a0::begin(range_1);
        let end_1 = vector_85a0::end(range_1);
        while !op_eq(begin_1, end_1) {
            let parts: *const pair_Global_String__Global_Module = begin_1.op_deref();
            let source_str: *const Global_String_ = get_0_Global_String__Global_Module(parts);
            let mod_: *const Global_Module = get_1_Global_String__Global_Module(parts);
            let m = PersistentBase_Module::Get(mod_ as *const PersistentBase_Module, isolate);
            let cached_data = ScriptCompiler::CreateCodeCache_Local_UnboundModuleScript(
                Module::GetUnboundModuleScript(Local_Module::op_arrow(&raw const m)),
            );
            Self::StoreInCodeCache(
                isolate,
                Local_Value::new_String_(PersistentBase_String_::Get(
                    source_str as *const PersistentBase_String_,
                    isolate,
                )),
                cached_data,
                script_type::kModule,
            );
            if !cached_data.is_null() {
                ScriptCompiler_CachedData::dtor(cached_data);
                rt::operator_delete(cached_data as *mut rt::c_void);
            }
            __wrap_iter_073e::op_inc(&raw mut begin_1);
        }
        vector_85a0::clear(
            &raw mut (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data)).modules_pending_code_cache,
        );
    }

    pub unsafe fn ExecuteModule(isolate: *mut Isolate, file_name: *const i8) -> bool {
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut global_root_module = Global_Module::new();
        let _global_root_module = rt::guard(&raw mut global_root_module);
        let mut global_result_promise = Global_Promise::new();
        let _global_result_promise = rt::guard(&raw mut global_result_promise);
        // Use a non-verbose TryCatch and report exceptions manually using
        // Shell::ReportException, because some errors (such as file errors) are
        // thrown without entering JS and thus do not trigger
        // isolate->ReportPendingMessages().
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        {
            let data = PerIsolateData::Get(isolate);
            let realm = PersistentBase_Context::Get(
                &raw const (*vector_Realm::op_index(&raw mut (*data).realms_, (*data).realm_current_ as usize))
                    .context
                    .base,
                isolate,
            );
            let mut context_scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut context_scope, realm);
            let _context_scope = rt::guard(&raw mut context_scope);
            let mut absolute_path = rt::room!(string);
            {
                rt::temp!(t_1, string);
                rt::temp!(t_2, string);
                string::ctor_0(t_1.p(), file_name, rt::zeroed!(allocator_i8));
                NormalizeModuleSpecifier(&raw mut absolute_path, t_1.live(), {
                    GetWorkingDirectory(t_2.p());
                    t_2.live()
                });
            }
            let _absolute_path = rt::guard(&raw mut absolute_path);
            let mut module_data = GetModuleDataFromContext(realm);
            let _module_data = rt::guard(&raw mut module_data);
            let mut root_module = Local_Module::new();
            let module_it: __map_iterator_fbf0 = {
                let mut t_4 = rt::room!(ModuleType);
                rt::temp!(t_3, pair_string_ModuleType);
                map_16a7::find(
                    &raw mut (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data)).module_map,
                    {
                        make_pair_string_ref_ModuleType(t_3.p(), &raw mut absolute_path, {
                            t_4 = module_type::kJavaScript;
                            &raw mut t_4
                        });
                        t_3.live()
                    },
                )
            };
            if op_ne___map_iterator_fbf0_ref(
                module_it,
                map_16a7::end(
                    &raw mut (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data)).module_map,
                ),
            ) {
                root_module = PersistentBase_Module::Get(
                    &raw const (*__map_iterator_fbf0::op_arrow(&raw const module_it)).second.base,
                    isolate,
                );
            } else if !MaybeLocal_Module::ToLocal_Module(
                &Self::FetchModuleTree(Local_Module::new(), realm, &raw const absolute_path, module_type::kJavaScript),
                &raw mut root_module,
            ) {
                rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
                Self::ReportException(isolate, &raw const try_catch);
                return false;
            }
            PersistentBase_Module::Reset_Module(&raw mut global_root_module.base, isolate, &raw const root_module);
            string::__Cr_op_assign_string_ref_d0e05(
                &raw mut (*CppGCManaged_ModuleEmbedderData_Ptr::op_arrow(&raw mut module_data)).origin,
                &raw const absolute_path,
            );
            if (*Shell_options.p()).compile_only.to_bool() {
                return true;
            }
            if Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local_Module::op_arrow(&raw const root_module),
                realm,
                Some(ResolveModuleCallback_plain),
                Some(ResolveModuleSourceCallback_plain),
            )
            .FromMaybe(&false)
            {
                let mut result = Local_Value::new();
                if MaybeLocal_Promise::ToLocal_Value(
                    &Module::Evaluate(Local_Module::op_arrow(&raw const root_module), realm),
                    &raw mut result,
                ) {
                    PersistentBase_Promise::Reset_Promise(
                        &raw mut global_result_promise.base,
                        isolate,
                        &result.As_Promise(),
                    );
                } else {
                    rt::check!(TryCatch::HasTerminated(&raw const try_catch), V8_Fatal, c"try_catch.HasTerminated()");
                    // Re-request terminate execution as it's been cleared, so
                    // Shell::FinishExecuting doesn't waste time draining all enqueued tasks
                    // and microtasks.
                    Isolate::TerminateExecution(isolate);
                    return true;
                }
            }
        }
        if !global_result_promise.base.base.IsEmpty() {
            Self::EmptyMessageQueues(isolate);
        } else {
            Self::ReportException(isolate, &raw const try_catch);
            return false;
        }
        // Loop until module execution finishes
        while !TryCatch::HasTerminated(&raw const try_catch)
            && (Isolate::HasPendingBackgroundTasks(isolate)
                || (Promise::State(ValueHelper::HandleAsValue_Global_Promise(&raw const global_result_promise)) as i32
                    == Promise::kPending as i32
                    && crate::src::execution::microtask_queue::MicrotaskQueue::size(
                        crate::src::execution::isolate::Isolate::default_microtask_queue(
                            isolate as *const crate::src::execution::isolate::Isolate,
                        ),
                    ) > 0))
        {
            Self::CompleteMessageLoop(isolate);
        }
        if TryCatch::HasTerminated(&raw const try_catch) {
            // Re-request terminate execution as it's been cleared, so
            // Shell::FinishExecuting doesn't waste time draining all enqueued tasks
            // and microtasks.
            Isolate::TerminateExecution(isolate);
            return true;
        }
        {
            let result_promise = PersistentBase_Promise::Get(&raw const global_result_promise.base, isolate);
            let mut root_module = PersistentBase_Module::Get(&raw const global_root_module.base, isolate);
            if Promise::State(Local_Promise::op_arrow(&raw const result_promise)) as i32 == Promise::kRejected as i32 {
                // If the exception has been caught by the promise pipeline, we rethrow
                // here in order to ReportException.
                // TODO(cbruni): Clean this up after we create a new API for the case
                // where TLA is enabled.
                if !TryCatch::HasCaught(&raw const try_catch) {
                    ThrowException(isolate, Promise::Result_(Local_Promise::op_arrow(&raw const result_promise)));
                }
                Self::ReportException(isolate, &raw const try_catch);
                return false;
            }
            let mut parts = rt::room!(pair_cca7);
            Module::GetStalledTopLevelAwaitMessages(
                &raw mut parts,
                Local_Module::op_arrow(&raw const root_module),
                isolate,
            );
            let unused_ = rt::guard(&raw mut parts);
            let stalled_modules: *mut LocalVector_Module = get_0_e4f4(&raw mut parts);
            let stalled_messages: *mut LocalVector_Message = get_1_89fb(&raw mut parts);
            if LocalVector_Message::size(stalled_messages) > 0 {
                let message = *LocalVector_Message::op_index(stalled_messages, 0);
                Self::ReportException_Local_Message(
                    isolate,
                    message,
                    Exception::Error(Message::Get(Local_Message::op_arrow(&raw const message)), Local_Value::new()),
                );
                return false;
            }
        }
        Self::ProduceModuleCodeCacheAfterExecute(isolate);
        true
    }

    // Treat every line as a JSON value and parse it.
    pub unsafe fn LoadJSON(isolate: *mut Isolate, file_name: *const i8) -> bool {
        if string_view::__Cr_starts_with_i8_ptr_const_e23b3(
            &string_view::__Cr_new_i8_ptr_1bb49(file_name),
            c"data:".as_ptr(),
        ) {
            rt::printf(c"d8: --json does not support data URLs\n".as_ptr(), rt::va!());
            OS::ExitProcess(1);
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let isolate_data = PerIsolateData::Get(isolate);
        let realm = PersistentBase_Context::Get(
            &raw const (*vector_Realm::op_index(
                &raw mut (*isolate_data).realms_,
                (*isolate_data).realm_current_ as usize,
            ))
            .context
            .base,
            isolate,
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, realm);
        let _context_scope = rt::guard(&raw mut context_scope);
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        let mut absolute_path = rt::room!(string);
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            string::ctor_0(t_1.p(), file_name, rt::zeroed!(allocator_i8));
            NormalizePath(&raw mut absolute_path, t_1.live(), {
                GetWorkingDirectory(t_2.p());
                t_2.live()
            });
        }
        let _absolute_path = rt::guard(&raw mut absolute_path);
        let mut data = rt::room!(optional_UniqueArray_i8);
        Self::ReadChars(&raw mut data, string::c_str(&raw const absolute_path));
        let _data = rt::guard(&raw mut data);
        if !optional_UniqueArray_i8::to_bool(&raw const data) {
            rt::printf(c"Error reading '%s'\n".as_ptr(), rt::va!(file_name));
            OS::ExitProcess(1);
        }
        // TODO(C++23): Replace with std::ispanstream once Clang supports it.
        rt::large!(stream, stringstream);
        {
            rt::temp!(t_3, string);
            string::ctor_i8_ptr(
                t_3.p(),
                UniqueArray_i8::data(optional_UniqueArray_i8::op_arrow(&raw mut data)),
                UniqueArray_i8::size(optional_UniqueArray_i8::op_arrow(&raw mut data)),
                rt::zeroed!(allocator_i8),
            );
            stringstream::__Cr_ctor_string_ref_u32_119fb(stream, t_3.live(), ios_base::out | ios_base::in_);
        }
        let _stream = rt::guard(stream);
        let mut line = rt::room!(string);
        string::ctor(&raw mut line);
        let _line = rt::guard(&raw mut line);
        while ios::to_bool(rt::virtual_base_const::<istream, ios>(
            getline_i8_char_traits_i8_allocator_i8_i8(stream as *mut istream, &raw mut line, b'\n' as i8),
            -3,
        )) {
            let mut r: i32 = 0;
            while r < Self::DeserializationRunCount() {
                let source = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                    isolate,
                    string::c_str(&raw const line),
                    new_string_type::kNormal,
                    -1,
                ));
                let maybe_value = JSON::Parse(realm, source, optional_ScriptOrigin::new(nullopt));
                let mut value = Local_Value::new();
                if !MaybeLocal_Value::ToLocal_Value(&raw const maybe_value, &raw mut value) {
                    Self::ReportException(isolate, &raw const try_catch);
                    return false;
                }
                r = r.wrapping_add(1);
            }
        }
        true
    }
}

impl PerIsolateData {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).realms_ = vector_Realm::new();
        (*this).realm_shared_ = Global_Value::new();
        (*this).unhandled_promises_ = vector_3df2::new();
        (*this).realm_stack_ = vector_i32::new();
        (*this).import_data_ = unordered_set_DynamicImportData_ptr::new();
        (*this).test_api_object_ctor_ = Global_FunctionTemplate::new();
        (*this).dom_node_ctor_ = Global_FunctionTemplate::new();
        (*this).leaf_interface_type_template_ = Global_FunctionTemplate::new();
        (*this).global_template_ = Global_ObjectTemplate::new();
        set_shared_ptr_Worker::ctor(&raw mut (*this).registered_workers_);
        map_fd8b::ctor(&raw mut (*this).worker_message_callbacks_);
        (*this).performance_mark_map_ = unordered_map_string_f64::new();
        Isolate::SetData(isolate, 0, this as *mut rt::c_void);
        if (*v8_flags.p()).expose_async_hooks.to_bool() {
            let p_1 = rt::operator_new(size_of::<AsyncHooks>()) as *mut AsyncHooks;
            AsyncHooks::ctor(p_1, isolate);
            (*this).async_hooks_wrapper_ = p_1;
        }
        (*this).ignore_unhandled_promises_ = false;
    }

    pub unsafe fn dtor(this: *mut Self) {
        Isolate::SetData((*this).isolate_, 0, std::ptr::null_mut::<rt::c_void>());
        if (*v8_flags.p()).expose_async_hooks.to_bool() {
            if !(*this).async_hooks_wrapper_.is_null() {
                AsyncHooks::dtor((*this).async_hooks_wrapper_);
                rt::operator_delete((*this).async_hooks_wrapper_ as *mut rt::c_void);
            }
        }
        let mut begin_1 = unordered_set_DynamicImportData_ptr::begin(&raw mut (*this).import_data_);
        let end_1 = unordered_set_DynamicImportData_ptr::end(&raw mut (*this).import_data_);
        while op_ne(begin_1, end_1) {
            let data = *begin_1.op_deref();
            if !data.is_null() {
                DynamicImportData::dtor(data);
                rt::operator_delete(data as *mut rt::c_void);
            }
            __hash_const_iterator_07e7::op_inc(&raw mut begin_1);
        }
        unordered_map_string_f64::dtor(&raw mut (*this).performance_mark_map_);
        map_fd8b::dtor(&raw mut (*this).worker_message_callbacks_);
        set_shared_ptr_Worker::dtor(&raw mut (*this).registered_workers_);
        Global_ObjectTemplate::dtor(&raw mut (*this).global_template_);
        Global_FunctionTemplate::dtor(&raw mut (*this).leaf_interface_type_template_);
        Global_FunctionTemplate::dtor(&raw mut (*this).dom_node_ctor_);
        Global_FunctionTemplate::dtor(&raw mut (*this).test_api_object_ctor_);
        unordered_set_DynamicImportData_ptr::dtor(&raw mut (*this).import_data_);
        vector_i32::dtor(&raw mut (*this).realm_stack_);
        vector_3df2::dtor(&raw mut (*this).unhandled_promises_);
        Global_Value::dtor(&raw mut (*this).realm_shared_);
        vector_Realm::dtor(&raw mut (*this).realms_);
    }

    pub unsafe fn RemoveUnhandledPromise(this: *mut Self, promise: Local_Promise) {
        if (*this).ignore_unhandled_promises_ {
            return;
        }
        let mut it = vector_3df2::begin(&raw mut (*this).unhandled_promises_);
        while !{
            let a_2 = vector_3df2::end(&raw mut (*this).unhandled_promises_);
            op_eq___wrap_iter_6365_ref(it, a_2)
        } {
            let unhandled_promise = PersistentBase_Promise::Get(
                get_0_Global_Promise_0ea1(it.op_deref()) as *const PersistentBase_Promise,
                (*this).isolate_,
            );
            if Local_Promise::op_eq_Promise(&raw const unhandled_promise, &raw const promise) {
                vector_3df2::erase(
                    &raw mut (*this).unhandled_promises_,
                    __wrap_iter_e6a0::new_0e32(__wrap_iter_6365::op_post_dec(&raw mut it, 0)),
                );
            }
            __wrap_iter_6365::op_inc(&raw mut it);
        }
    }

    pub unsafe fn AddUnhandledPromise(
        this: *mut Self,
        promise: Local_Promise,
        message: Local_Message,
        exception: Local_Value,
    ) {
        if (*this).ignore_unhandled_promises_ {
            return;
        }
        vector_3df2::emplace_back_Global_Promise_8a7a(
            &raw mut (*this).unhandled_promises_,
            &mut rt::scoped(Global_Promise::new_Promise((*this).isolate_, promise)).0,
            &mut rt::scoped(Global_Message::new_Message((*this).isolate_, message)).0,
            &mut rt::scoped(Global_Value::new_Value((*this).isolate_, exception)).0,
        );
    }

    pub unsafe fn HandleUnhandledPromiseRejections(this: *mut Self) -> i32 {
        // Avoid recursive calls to HandleUnhandledPromiseRejections.
        if (*this).ignore_unhandled_promises_ {
            return 0;
        }
        if Isolate::IsExecutionTerminating((*this).isolate_) {
            return 0;
        }
        (*this).ignore_unhandled_promises_ = true;
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        // Ignore promises that get added during error reporting.
        let mut i: usize = 0;
        while i < vector_3df2::size(&raw const (*this).unhandled_promises_) {
            let tuple: *const tuple_Global_Promise_67ea =
                vector_3df2::op_index(&raw mut (*this).unhandled_promises_, i);
            let message = PersistentBase_Message::Get(
                get_1_Global_Promise_6b76(tuple) as *const PersistentBase_Message,
                (*this).isolate_,
            );
            let value = PersistentBase_Value::Get(
                get_2_Global_Promise_8105(tuple) as *const PersistentBase_Value,
                (*this).isolate_,
            );
            Shell::ReportException_Local_Message((*this).isolate_, message, value);
            i = i.wrapping_add(1);
        }
        vector_3df2::clear(&raw mut (*this).unhandled_promises_);
        (*this).ignore_unhandled_promises_ = false;
        i as i32
    }

    pub unsafe fn AddDynamicImportData(this: *mut Self, data: *mut DynamicImportData) {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpEQImpl_6425(
            unordered_set_DynamicImportData_ptr::end(&raw mut (*this).import_data_),
            unordered_set_DynamicImportData_ptr::find(&raw mut (*this).import_data_, &raw const data),
        );
        rt::check!(_cmp, V8_Fatal, c"import_data_.end() == import_data_.find(data)");
        unordered_set_DynamicImportData_ptr::insert(&raw mut (*this).import_data_, &raw const data);
    }

    pub unsafe fn DeleteDynamicImportData(this: *mut Self, data: *mut DynamicImportData) {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpNEImpl_dcb7(
            unordered_set_DynamicImportData_ptr::end(&raw mut (*this).import_data_),
            unordered_set_DynamicImportData_ptr::find(&raw mut (*this).import_data_, &raw const data),
        );
        rt::check!(_cmp, V8_Fatal, c"import_data_.end() != import_data_.find(data)");
        unordered_set_DynamicImportData_ptr::erase(&raw mut (*this).import_data_, &raw const data);
        if !data.is_null() {
            DynamicImportData::dtor(data);
            rt::operator_delete(data as *mut rt::c_void);
        }
    }

    pub unsafe fn LookupImportData(this: *mut Self, data: *mut rt::c_void) -> *mut DynamicImportData {
        let result = data as *mut DynamicImportData;
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpNEImpl_dcb7(
            unordered_set_DynamicImportData_ptr::end(&raw mut (*this).import_data_),
            unordered_set_DynamicImportData_ptr::find(&raw mut (*this).import_data_, &raw const result),
        );
        rt::check!(_cmp, V8_Fatal, c"import_data_.end() != import_data_.find(result)");
        result
    }

    pub unsafe fn GetTestApiObjectCtor(this: *const Self) -> Local_FunctionTemplate {
        PersistentBase_FunctionTemplate::Get(&raw const (*this).test_api_object_ctor_.base, (*this).isolate_)
    }

    pub unsafe fn SetTestApiObjectCtor(this: *mut Self, ctor: Local_FunctionTemplate) {
        PersistentBase_FunctionTemplate::Reset_FunctionTemplate(
            &raw mut (*this).test_api_object_ctor_.base,
            (*this).isolate_,
            &raw const ctor,
        );
    }

    pub unsafe fn GetDomNodeCtor(this: *const Self) -> Local_FunctionTemplate {
        PersistentBase_FunctionTemplate::Get(&raw const (*this).dom_node_ctor_.base, (*this).isolate_)
    }

    pub unsafe fn SetDomNodeCtor(this: *mut Self, ctor: Local_FunctionTemplate) {
        PersistentBase_FunctionTemplate::Reset_FunctionTemplate(
            &raw mut (*this).dom_node_ctor_.base,
            (*this).isolate_,
            &raw const ctor,
        );
    }

    pub unsafe fn HasRunningSubscribedWorkers(this: *mut Self) -> bool {
        // Only consider subscribed workers, so that code that spawns a worker and
        // never subscribes to message events will quit.
        !map_fd8b::empty(&raw const (*this).worker_message_callbacks_)
    }

    pub unsafe fn RegisterWorker(this: *mut Self, mut worker: shared_ptr_Worker) {
        let _worker = rt::guard(&raw mut worker);
        set_shared_ptr_Worker::insert(&raw mut (*this).registered_workers_, &raw mut worker);
    }

    pub unsafe fn SubscribeWorkerOnMessage(
        this: *mut Self,
        worker: *const shared_ptr_Worker,
        context: Local_Context,
        callback: Local_Function,
    ) {
        if !set_shared_ptr_Worker::contains(&raw const (*this).registered_workers_, worker) {
            // The worker has already terminated, so it won't be posting any more
            // messages. Don't try to subscribe to its events.
            rt::fprintf(*stderr.p(), c"Trying to subscribe to message events from a terminated worker -- consider registering the event handler before the event loop runs.\n".as_ptr(), rt::va!());
            return;
        }
        {
            rt::temp!(t_2, Global_Context);
            rt::temp!(t_3, Global_Function);
            rt::temp!(t_1, pair_Global_Context_Global_Function);
            make_pair_Global_Context_Global_Function(
                t_1.p(),
                {
                    *t_2.p() = Global_Context::new_Context((*this).isolate_, context);
                    t_2.live()
                },
                {
                    *t_3.p() = Global_Function::new_Function((*this).isolate_, callback);
                    t_3.live()
                },
            );
            map_fd8b::emplace_713c(&raw mut (*this).worker_message_callbacks_, worker, t_1.live())
        };
    }

    pub unsafe fn GetWorkerOnMessage(
        this: *const Self,
        worker: *const shared_ptr_Worker,
    ) -> pair_Local_Context_Local_Function {
        let it = map_fd8b::find(&raw const (*this).worker_message_callbacks_, worker);
        if op_eq___map_const_iterator_df52_ref(it, map_fd8b::end(&raw const (*this).worker_message_callbacks_)) {
            return pair_Local_Context_Local_Function::new_0cbb();
        }
        pair_Local_Context_Local_Function::new_Local_Context_Local_Function_0(
            PersistentBase_Context::Get(
                &raw const (*__map_const_iterator_df52::op_arrow(&raw const it)).second.first.base,
                (*this).isolate_,
            ),
            PersistentBase_Function::Get(
                &raw const (*__map_const_iterator_df52::op_arrow(&raw const it)).second.second.base,
                (*this).isolate_,
            ),
        )
    }

    pub unsafe fn UnregisterWorker(this: *mut Self, worker: *const shared_ptr_Worker) {
        set_shared_ptr_Worker::erase(&raw mut (*this).registered_workers_, worker);
        map_fd8b::erase(&raw mut (*this).worker_message_callbacks_, worker);
    }
}

impl PerIsolateData_RealmScope {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, context: *const Global_Context) {
        (*this).data_ = PerIsolateData::Get(isolate);
        let _cmp = CmpEQImpl_i32_isize(
            0,
            crate::src::execution::microtask_queue::MicrotaskQueue::size(
                crate::src::execution::isolate::Isolate::default_microtask_queue(
                    isolate as *const crate::src::execution::isolate::Isolate,
                ),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == reinterpret_cast<i::Isolate*>(isolate) ->default_microtask_queue() ->size()");
        (*(*this).data_).realm_current_ = 0;
        (*(*this).data_).realm_switch_ = 0;
        vector_Realm::clear(&raw mut (*(*this).data_).realms_);
        vector_Realm::emplace_back_Isolate_ptr_ref_72fe(
            &raw mut (*(*this).data_).realms_,
            &raw mut (*(*this).data_).isolate_,
            context,
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        // Discard all pending microtasks to prevent them from leaking outside this
        // realm scope.
        crate::src::execution::microtask_queue::MicrotaskQueue::ClearMicrotasks(
            crate::src::execution::isolate::Isolate::default_microtask_queue(
                (*(*this).data_).isolate_ as *const crate::src::execution::isolate::Isolate,
            ),
        );
        // Drop realms to avoid keeping them alive.
        vector_Realm::clear(&raw mut (*(*this).data_).realms_);
    }
}

impl PerIsolateData_ExplicitRealmScope {
    pub unsafe fn ctor(this: *mut Self, data: *mut PerIsolateData, index: i32) {
        (*this).data_ = data;
        (*this).realm_ = Local_Context::new();
        (*this).index_ = index;
        (*this).realm_ = Local_Context::New_PersistentBase_Context_ref(
            (*data).isolate_,
            &raw const (*vector_Realm::op_index(&raw mut (*data).realms_, (*this).index_ as usize)).context.base,
        );
        Context::Enter(Local_Context::op_arrow(&raw const (*this).realm_));
        (*this).previous_index_ = (*data).realm_current_;
        vector_i32::__Cr_push_back_i32_ref_d2721(&raw mut (*data).realm_stack_, &raw const (*this).previous_index_);
        (*data).realm_switch_ = (*this).index_;
        (*data).realm_current_ = (*data).realm_switch_;
    }

    pub unsafe fn dtor(this: *mut Self) {
        vector_i32::pop_back(&raw mut (*(*this).data_).realm_stack_);
        Context::Exit(Local_Context::op_arrow(&raw const (*this).realm_));
        let p_1 = &raw mut (*(*this).data_).realm_switch_;
        *p_1 = (*this).previous_index_;
        (*(*this).data_).realm_current_ = *p_1;
    }

    pub unsafe fn context(this: *const Self) -> Local_Context { (*this).realm_ }
}

impl PerIsolateData {
    pub unsafe fn RealmFind(this: *mut Self, context: Local_Context) -> i32 {
        for i in 0..vector_Realm::size(&raw const (*this).realms_) {
            if PersistentBase_Context::op_eq_Context(
                &raw const (*vector_Realm::op_index(&raw mut (*this).realms_, i)).context.base,
                &raw const context,
            ) {
                return i as i32;
            }
        }
        -1
    }

    pub unsafe fn RealmIndexOrThrow(this: *mut Self, info: *const FunctionCallbackInfo_Value, arg_offset: i32) -> i32 {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        if FunctionCallbackInfo_Value::Length(info) < arg_offset
            || !Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, arg_offset)))
        {
            ThrowError_17(isolate, c"Invalid argument".as_ptr() as *const [i8; 17]);
            return -1;
        }
        let index: i32 = Value::Int32Value(
            Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, arg_offset)),
            Isolate::GetCurrentContext(isolate),
        )
        .FromMaybe(&-1);
        if index < 0
            || index as usize >= vector_Realm::size(&raw const (*this).realms_)
            || (*vector_Realm::op_index(&raw mut (*this).realms_, index as usize)).context.base.base.IsEmpty()
        {
            ThrowError_20(isolate, c"Invalid realm index".as_ptr() as *const [i8; 20]);
            return -1;
        }
        index
    }
}

impl Shell {
    // GetTimestamp() returns a time stamp as double, measured in milliseconds.
    // When v8_flags.predictable mode is enabled it returns result of
    // v8::Platform::MonotonicallyIncreasingTime().
    pub unsafe fn GetTimestamp() -> f64 {
        if (*v8_flags.p()).predictable.to_bool() {
            let this_1 = (*g_platform.p()).op_arrow();
            ((**(this_1 as *const *const Platform_vtable)).MonotonicallyIncreasingTime)(this_1)
        } else {
            let delta: TimeDelta = TimeTicks::Now().base.op_sub_TimeTicks(*Shell_kInitialTicks.p());
            TimeDelta::InMillisecondsF(&raw const delta)
        }
    }

    pub unsafe fn GetTracingTimestampFromPerformanceTimestamp(performance_timestamp: f64) -> usize {
        let delta = TimeDelta::FromMillisecondsD(performance_timestamp);
        // See TracingController::CurrentTimestampMicroseconds().
        let internal_value: isize = op_add_TimeTicks_ref(delta, *Shell_kInitialTicks.p()).base.ToInternalValue();
        internal_value as usize
    }
}

pub unsafe fn SendPerfControlCommand(command: *const i8) -> bool {
    if ShellOptions_DisallowReassignment_i32_0::to_i32(&raw const (*Shell_options.p()).perf_ctl_fd) != -1
        && ShellOptions_DisallowReassignment_i32_0::to_i32(&raw const (*Shell_options.p()).perf_ack_fd) != -1
    {
        let command_len: usize = rt::strlen(command);
        let mut ret_ = write(
            ShellOptions_DisallowReassignment_i32_0::to_i32(&raw const (*Shell_options.p()).perf_ctl_fd),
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
        let mut ack: [i8; 6] = [0, 0, 0, 0, 0, 0];
        ret_ = read(
            ShellOptions_DisallowReassignment_i32_0::to_i32(&raw const (*Shell_options.p()).perf_ack_fd),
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
    // performance.now() returns GetTimestamp().
    pub unsafe fn PerformanceNow(info: *const FunctionCallbackInfo_Value) {
        ReturnValue_Value::Set(&mut FunctionCallbackInfo_Value::GetReturnValue(info), Self::GetTimestamp());
    }

    // performance.mark() records and returns a PerformanceEntry with the current
    // timestamp.
    pub unsafe fn PerformanceMark(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let data = PerIsolateData::Get(isolate);
        let context = Isolate::GetCurrentContext(isolate);
        if FunctionCallbackInfo_Value::Length(info) < 1
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            ThrowError_24(isolate, c"Invalid 'name' argument".as_ptr() as *const [i8; 24]);
            return;
        }
        let name: Local_String_ = FunctionCallbackInfo_Value::op_index(info, 0).As_String_();
        let timestamp = Self::GetTimestamp();
        {
            let mut utf8_name = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(&raw mut utf8_name, isolate, Local_Value::new_String_(name));
            let _utf8_name = rt::guard(&raw mut utf8_name);
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), String__Utf8Value::op_deref(&raw mut utf8_name), rt::zeroed!(allocator_i8));
                *unordered_map_string_f64::op_index(&raw mut (*data).performance_mark_map_, t_1.live()) = timestamp;
            }
        }
        let performance_entry = Object::New(isolate);
        Object::DefineOwnProperty(
            Local_Object::op_arrow(&raw const performance_entry),
            context,
            Local_Name::new_String_(String_::NewFromUtf8Literal_10(
                isolate,
                c"entryType".as_ptr() as *const [i8; 10],
                new_string_type::kNormal,
            )),
            Local_Value::new_String_(String_::NewFromUtf8Literal_5(
                isolate,
                c"mark".as_ptr() as *const [i8; 5],
                new_string_type::kNormal,
            )),
            ReadOnly,
        )
        .Check();
        Object::DefineOwnProperty(
            Local_Object::op_arrow(&raw const performance_entry),
            context,
            Local_Name::new_String_(String_::NewFromUtf8Literal_5(
                isolate,
                c"name".as_ptr() as *const [i8; 5],
                new_string_type::kNormal,
            )),
            Local_Value::new_String_(name),
            ReadOnly,
        )
        .Check();
        Object::DefineOwnProperty(
            Local_Object::op_arrow(&raw const performance_entry),
            context,
            Local_Name::new_String_(String_::NewFromUtf8Literal_10(
                isolate,
                c"startTime".as_ptr() as *const [i8; 10],
                new_string_type::kNormal,
            )),
            Local_Value::new_Number(Number::New(isolate, timestamp)),
            ReadOnly,
        )
        .Check();
        Object::DefineOwnProperty(
            Local_Object::op_arrow(&raw const performance_entry),
            context,
            Local_Name::new_String_(String_::NewFromUtf8Literal_9(
                isolate,
                c"duration".as_ptr() as *const [i8; 9],
                new_string_type::kNormal,
            )),
            Local_Value::new_Integer(Integer::New(isolate, 0)),
            ReadOnly,
        )
        .Check();
        ReturnValue_Value::Set_Object(&mut FunctionCallbackInfo_Value::GetReturnValue(info), performance_entry);
        if (*Shell_options.p()).scope_linux_perf_to_mark_measure.to_bool() {
            if !SendPerfControlCommand(c"enable".as_ptr()) {
                ShellOptions_DisallowReassignment_i32_0::Overwrite(&raw mut (*Shell_options.p()).perf_ctl_fd, -1);
                ShellOptions_DisallowReassignment_i32_0::Overwrite(&raw mut (*Shell_options.p()).perf_ack_fd, -1);
            }
        }
    }

    pub unsafe fn LookupPerformanceMark(isolate: *mut Isolate, name: Local_String_, result: *mut f64) -> bool {
        let mut utf8_name = rt::room!(String__Utf8Value);
        String__Utf8Value::ctor(&raw mut utf8_name, isolate, Local_Value::new_String_(name));
        let _utf8_name = rt::guard(&raw mut utf8_name);
        let data = PerIsolateData::Get(isolate);
        if {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), String__Utf8Value::op_deref(&raw mut utf8_name), rt::zeroed!(allocator_i8));
            !op_eq___hash_map_iterator_e989_ref(
                unordered_map_string_f64::find(&raw mut (*data).performance_mark_map_, t_1.live()),
                unordered_map_string_f64::end(&raw mut (*data).performance_mark_map_),
            )
        } {
            {
                rt::temp!(t_2, string);
                string::ctor_0(t_2.p(), String__Utf8Value::op_deref(&raw mut utf8_name), rt::zeroed!(allocator_i8));
                *result = *unordered_map_string_f64::op_index(&raw mut (*data).performance_mark_map_, t_2.live());
            }
            return true;
        }
        rt::large!(msg, ostringstream);
        ostringstream::ctor(msg);
        let _msg = rt::guard(msg);
        op_shl_char_traits_i8_i8_ptr(msg as *mut ostream, c"Invalid performance.mark \"".as_ptr());
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                msg as *mut ostream,
                TruncateForError(String__Utf8Value::op_deref(&raw mut utf8_name)),
            ),
            c"\" does not exist".as_ptr(),
        );
        {
            rt::temp!(t_3, string);
            ostringstream::str__const(t_3.p(), msg);
            ThrowError(isolate, string::to_string_view(t_3.live()))
        };
        false
    }

    // performance.measure() records and returns a PerformanceEntry with a duration
    // since a given mark, or since zero.
    pub unsafe fn PerformanceMeasure(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let context = Isolate::GetCurrentContext(isolate);
        if FunctionCallbackInfo_Value::Length(info) < 1
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            ThrowError_24(isolate, c"Invalid 'name' argument".as_ptr() as *const [i8; 24]);
            return;
        }
        let name: Local_String_ = FunctionCallbackInfo_Value::op_index(info, 0).As_String_();
        let mut start_timestamp: f64 = 0.0;
        let mut end_timestamp = Self::GetTimestamp();
        if (*Shell_options.p()).scope_linux_perf_to_mark_measure.to_bool() {
            if !SendPerfControlCommand(c"disable".as_ptr()) {
                ShellOptions_DisallowReassignment_i32_0::Overwrite(&raw mut (*Shell_options.p()).perf_ctl_fd, -1);
                ShellOptions_DisallowReassignment_i32_0::Overwrite(&raw mut (*Shell_options.p()).perf_ack_fd, -1);
            }
        }
        let start_mark: Local_Value = FunctionCallbackInfo_Value::op_index(info, 1).As_Value();
        if Value::IsString(Local_Value::op_arrow(&raw const start_mark)) {
            if !Self::LookupPerformanceMark(isolate, start_mark.As_String_(), &raw mut start_timestamp) {
                return;
            }
            if FunctionCallbackInfo_Value::Length(info) == 3 {
                let end_mark: Local_Value = FunctionCallbackInfo_Value::op_index(info, 2).As_Value();
                if !Value::IsString(Local_Value::op_arrow(&raw const end_mark)) {
                    ThrowError_27(isolate, c"Expect string as end mark.".as_ptr() as *const [i8; 27]);
                    return;
                } else if !Self::LookupPerformanceMark(isolate, end_mark.As_String_(), &raw mut end_timestamp) {
                    return;
                }
            }
        } else if !Value::IsUndefined(Local_Value::op_arrow(&raw const start_mark)) {
            if !Value::IsObject(Local_Value::op_arrow(&raw const start_mark)) {
                ThrowError_44(isolate, c"Invalid 'startMark' argument: Not an Object".as_ptr() as *const [i8; 44]);
                return;
            } else if FunctionCallbackInfo_Value::Length(info) > 2 {
                ThrowError_19(isolate, c"Too many arguments".as_ptr() as *const [i8; 19]);
                return;
            } else {
                // Legacy d8 behavior, not spec-compliant, because we expect a
                // PerformanceMark-like object here, not the measureOptions argument
                // as per the spec.
                let mut start_time_field = Local_Value::new();
                if !MaybeLocal_Value::ToLocal_Value(
                    &Object::Get_Local_Context_Local_Value(
                        Local_Object::op_arrow(&start_mark.As_Object()),
                        context,
                        Local_Value::new_String_(String_::NewFromUtf8Literal_10(
                            isolate,
                            c"startTime".as_ptr() as *const [i8; 10],
                            new_string_type::kNormal,
                        )),
                    ),
                    &raw mut start_time_field,
                ) {
                    return;
                }
                if !Value::IsNumber(Local_Value::op_arrow(&raw const start_time_field)) {
                    ThrowError_59(
                        isolate,
                        c"Invalid 'startMark' argument: No numeric 'startTime' field".as_ptr() as *const [i8; 59],
                    );
                    return;
                }
                start_timestamp = Number::Value(Local_Number::op_arrow(&start_time_field.As_Number()));
            }
        }
        if (*Shell_options.p()).trace_enabled.to_bool() {
            let hash = hash_combine_i32_f64_f64(
                Name::GetIdentityHash(Local_String_::op_arrow(&raw const name) as *mut Name),
                &raw const start_timestamp,
                &raw const end_timestamp,
            );
            let mut utf8 = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(&raw mut utf8, isolate, Local_Value::new_String_(name));
            let _utf8 = rt::guard(&raw mut utf8);
            let mut trace_event_unique_category_group_enabled2848: *const u8 =
                Acquire_Load_isize(Shell_PerformanceMeasure_trace_event_unique_atomic2848.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled2848.is_null() {
                let this_1 = TraceEventHelper::GetTracingController();
                trace_event_unique_category_group_enabled2848 = ((**(this_1
                    as *const *const TracingController_vtable))
                    .GetCategoryGroupEnabled)(
                    this_1, c"v8".as_ptr()
                );
                Release_Store_isize(
                    Shell_PerformanceMeasure_trace_event_unique_atomic2848.p(),
                    trace_event_unique_category_group_enabled2848 as usize as isize,
                );
            }
            if (Relaxed_Load_i8(trace_event_unique_category_group_enabled2848 as *const i8) as i32
                & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                    | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                != 0
            {
                let mut trace_event_flags: u32 = (1 << 0) | (1 << 1);
                let trace_event_trace_id = TraceID::new_usize(hash, &raw mut trace_event_flags);
                AddTraceEventWithTimestamp_f64_ref(
                    b'b' as i8,
                    trace_event_unique_category_group_enabled2848,
                    String__Utf8Value::op_deref(&raw mut utf8),
                    trace_event_trace_id.scope(),
                    trace_event_trace_id.raw_id(),
                    kNoId,
                    trace_event_flags,
                    Self::GetTracingTimestampFromPerformanceTimestamp(start_timestamp) as isize,
                    c"startTime".as_ptr(),
                    start_timestamp,
                );
            }
            let mut trace_event_unique_category_group_enabled2851: *const u8 =
                Acquire_Load_isize(Shell_PerformanceMeasure_trace_event_unique_atomic2851.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled2851.is_null() {
                let this_2 = TraceEventHelper::GetTracingController();
                trace_event_unique_category_group_enabled2851 = ((**(this_2
                    as *const *const TracingController_vtable))
                    .GetCategoryGroupEnabled)(
                    this_2, c"v8".as_ptr()
                );
                Release_Store_isize(
                    Shell_PerformanceMeasure_trace_event_unique_atomic2851.p(),
                    trace_event_unique_category_group_enabled2851 as usize as isize,
                );
            }
            if (Relaxed_Load_i8(trace_event_unique_category_group_enabled2851 as *const i8) as i32
                & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                    | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                != 0
            {
                let mut trace_event_flags: u32 = (1 << 0) | (1 << 1);
                let trace_event_trace_id = TraceID::new_usize(hash, &raw mut trace_event_flags);
                AddTraceEventWithTimestamp(
                    b'e' as i8,
                    trace_event_unique_category_group_enabled2851,
                    String__Utf8Value::op_deref(&raw mut utf8),
                    trace_event_trace_id.scope(),
                    trace_event_trace_id.raw_id(),
                    kNoId,
                    trace_event_flags,
                    Self::GetTracingTimestampFromPerformanceTimestamp(end_timestamp) as isize,
                );
            }
        }
        let performance_entry = Object::New(isolate);
        Object::DefineOwnProperty(
            Local_Object::op_arrow(&raw const performance_entry),
            context,
            Local_Name::new_String_(String_::NewFromUtf8Literal_10(
                isolate,
                c"entryType".as_ptr() as *const [i8; 10],
                new_string_type::kNormal,
            )),
            Local_Value::new_String_(String_::NewFromUtf8Literal_8(
                isolate,
                c"measure".as_ptr() as *const [i8; 8],
                new_string_type::kNormal,
            )),
            ReadOnly,
        )
        .Check();
        Object::DefineOwnProperty(
            Local_Object::op_arrow(&raw const performance_entry),
            context,
            Local_Name::new_String_(String_::NewFromUtf8Literal_5(
                isolate,
                c"name".as_ptr() as *const [i8; 5],
                new_string_type::kNormal,
            )),
            Local_Value::new_String_(name),
            ReadOnly,
        )
        .Check();
        Object::DefineOwnProperty(
            Local_Object::op_arrow(&raw const performance_entry),
            context,
            Local_Name::new_String_(String_::NewFromUtf8Literal_10(
                isolate,
                c"startTime".as_ptr() as *const [i8; 10],
                new_string_type::kNormal,
            )),
            Local_Value::new_Number(Number::New(isolate, start_timestamp)),
            ReadOnly,
        )
        .Check();
        Object::DefineOwnProperty(
            Local_Object::op_arrow(&raw const performance_entry),
            context,
            Local_Name::new_String_(String_::NewFromUtf8Literal_9(
                isolate,
                c"duration".as_ptr() as *const [i8; 9],
                new_string_type::kNormal,
            )),
            Local_Value::new_Number(Number::New(isolate, end_timestamp - start_timestamp)),
            ReadOnly,
        )
        .Check();
        ReturnValue_Value::Set_Object(&mut FunctionCallbackInfo_Value::GetReturnValue(info), performance_entry);
    }
}

pub static Shell_PerformanceMeasure_trace_event_unique_atomic2848: rt::Global<isize> = rt::Global::new(0);

pub static Shell_PerformanceMeasure_trace_event_unique_atomic2851: rt::Global<isize> = rt::Global::new(0);

impl Shell {
    // performance.measureMemory() implements JavaScript Memory API proposal.
    // See https://github.com/ulan/javascript-agent-memory/blob/master/explainer.md.
    pub unsafe fn PerformanceMeasureMemory(info: *const FunctionCallbackInfo_Value) {
        let mut mode: MeasureMemoryMode = measure_memory_mode::kSummary;
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let context = Isolate::GetCurrentContext(isolate);
        if FunctionCallbackInfo_Value::Length(info) >= 1
            && Value::IsObject(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            let object: Local_Object = FunctionCallbackInfo_Value::op_index(info, 0).As_Object();
            let value: Local_Value =
                TryGetValue(isolate, context, object, c"detailed".as_ptr()).FromMaybe_Value(Local_Value::new());
            if value.base.base.IsEmpty() {
                // Exception was thrown and scheduled, so return from the callback.
                return;
            }
            if Value::IsBoolean(Local_Value::op_arrow(&raw const value))
                && Value::BooleanValue(Local_Value::op_arrow(&raw const value), isolate)
            {
                mode = measure_memory_mode::kDetailed;
            }
        }
        let promise_resolver = MaybeLocal_Resolver::ToLocalChecked(&mut Promise_Resolver::New(context));
        Isolate::MeasureMemory(
            isolate,
            MeasureMemoryDelegate::Default_(isolate, context, promise_resolver, mode),
            measure_memory_execution::kEager,
        );
        ReturnValue_Value::Set_Promise(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            Promise_Resolver::GetPromise(Local_Resolver::op_arrow(&raw const promise_resolver)),
        );
    }

    // Stub for differential fuzzing.
    pub unsafe fn PerformanceStub(info: *const FunctionCallbackInfo_Value) {
        ReturnValue_Value::Set_Primitive(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            Undefined(FunctionCallbackInfo_Value::GetIsolate(info)),
        );
    }

    // Realm.current() returns the index of the currently active realm.
    pub unsafe fn RealmCurrent(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let data = PerIsolateData::Get(isolate);
        let index = PerIsolateData::RealmFind(data, Isolate::GetEnteredOrMicrotaskContext(isolate));
        if index == -1 {
            return;
        }
        ReturnValue_Value::Set_i32(&mut FunctionCallbackInfo_Value::GetReturnValue(info), index);
    }

    // Realm.owner(o) returns the index of the realm that created o.
    pub unsafe fn RealmOwner(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let data = PerIsolateData::Get(isolate);
        if FunctionCallbackInfo_Value::Length(info) < 1
            || !Value::IsObject(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            ThrowError_17(isolate, c"Invalid argument".as_ptr() as *const [i8; 17]);
            return;
        }
        let object = MaybeLocal_Object::ToLocalChecked(&mut Value::ToObject(
            Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)),
            Isolate::GetCurrentContext(isolate),
        ));
        let i_object = Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const object), false);
        if IsJSGlobalProxy_Tagged_HeapObject(i_object.op_deref().base)
            && JSGlobalProxy::IsDetached(
                Cast_JSGlobalProxy_2804(i_object, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
            )
        {
            return;
        }
        let mut creation_context = Local_Context::new();
        if !MaybeLocal_Context::ToLocal_Context(
            &Object::GetCreationContext_Isolate_ptr(Local_Object::op_arrow(&raw const object), isolate),
            &raw mut creation_context,
        ) {
            ThrowError_37(isolate, c"object doesn't have creation context".as_ptr() as *const [i8; 37]);
            return;
        }
        let index = PerIsolateData::RealmFind(data, creation_context);
        if index == -1 {
            return;
        }
        ReturnValue_Value::Set_i32(&mut FunctionCallbackInfo_Value::GetReturnValue(info), index);
    }

    pub unsafe fn ValidateRealmIndex(isolate: *mut Isolate, data: *mut PerIsolateData, index: i32) -> bool {
        if index >= 0
            && (index as usize) < vector_Realm::size(&raw const (*data).realms_)
            && !(*vector_Realm::op_index(&raw mut (*data).realms_, index as usize)).context.base.base.IsEmpty()
        {
            return true;
        }
        ThrowError_20(isolate, c"Invalid realm index".as_ptr() as *const [i8; 20]);
        false
    }

    pub unsafe fn ValidateRestrictedRealmIndex(isolate: *mut Isolate, data: *mut PerIsolateData, index: i32) -> bool {
        if index == PerIsolateData::kMainRealmIndex
            || index == (*data).realm_current_
            || index == (*data).realm_switch_
            || !op_eq___wrap_iter_i32_ptr_ref(
                find___wrap_iter_i32_ptr_i32(
                    vector_i32::begin(&raw mut (*data).realm_stack_),
                    vector_i32::end(&raw mut (*data).realm_stack_),
                    index,
                ),
                vector_i32::end(&raw mut (*data).realm_stack_),
            )
        {
            // We cannot dispose or navigate away from the main realm, the current
            // realm, the realm we are currently switching to, or any realm on the
            // stack.
            ThrowError_20(isolate, c"Invalid realm index".as_ptr() as *const [i8; 20]);
            return false;
        }
        Self::ValidateRealmIndex(isolate, data, index)
    }

    // Realm.global(i) returns the global object of realm i.
    // (Note that properties of global objects cannot be read/written cross-realm.)
    pub unsafe fn RealmGlobal(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let data = PerIsolateData::Get(isolate);
        let index = PerIsolateData::RealmIndexOrThrow(data, info, 0);
        if index == -1 {
            return;
        }
        let global = Context::Global(Local_Context::op_arrow(&Local_Context::New_PersistentBase_Context_ref(
            isolate,
            &raw const (*vector_Realm::op_index(&raw mut (*data).realms_, index as usize)).context.base,
        )));
        rt::check!(
            IsJSGlobalProxy_Tagged_HeapObject(
                Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const global), false).op_deref().base
            ),
            V8_Fatal,
            c"IsJSGlobalProxy(*Utils::OpenDirectHandle(*global))"
        );
        ReturnValue_Value::Set_Object(&mut FunctionCallbackInfo_Value::GetReturnValue(info), global);
    }

    pub unsafe fn CreateRealm(
        info: *const FunctionCallbackInfo_Value,
        mut index: i32,
        global_object: MaybeLocal_Value,
        create_own_microtask_queue: bool,
    ) -> MaybeLocal_Context {
        let kGlobalHandleLabel: *const i8 = c"d8::realm".as_ptr();
        let mut isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        if Isolate::IsExecutionTerminating(isolate) {
            return MaybeLocal_Context::new();
        }
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        let data = PerIsolateData::Get(isolate);
        let global_template = Self::GetOrCreateGlobalTemplate(isolate);
        let mut microtask_queue: *mut MicrotaskQueue = std::ptr::null_mut::<MicrotaskQueue>();
        if create_own_microtask_queue {
            microtask_queue = MicrotaskQueue::New(isolate, microtasks_policy::kAuto);
        }
        let mut context = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new_ObjectTemplate(global_template),
            global_object,
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            microtask_queue,
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        if context.base.base.IsEmpty() {
            return MaybeLocal_Context::new();
        }
        &mut rt::scoped(InitializeModuleEmbedderData(context)).0 as *mut CppGCManaged_ModuleEmbedderData_Ptr;
        if index < 0 {
            index = vector_Realm::size(&raw const (*data).realms_) as i32;
            vector_Realm::emplace_back_Isolate_ptr_ref_85c8(
                &raw mut (*data).realms_,
                &raw mut isolate,
                &raw mut context,
            );
        } else {
            PersistentBase_Context::Reset_Context(
                &raw mut (*vector_Realm::op_index(&raw mut (*data).realms_, index as usize)).context.base,
                isolate,
                &raw const context,
            );
        }
        PersistentBase_Context::AnnotateStrongRetainer(
            &raw mut (*vector_Realm::op_index(&raw mut (*data).realms_, index as usize)).context.base,
            kGlobalHandleLabel,
        );
        ReturnValue_Value::Set_i32(&mut FunctionCallbackInfo_Value::GetReturnValue(info), index);
        MaybeLocal_Context::new_Context(context)
    }

    pub unsafe fn DisposeRealm(info: *const FunctionCallbackInfo_Value, index: i32) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let data = PerIsolateData::Get(isolate);
        let context = PersistentBase_Context::Get(
            &raw const (*vector_Realm::op_index(&raw mut (*data).realms_, index as usize)).context.base,
            isolate,
        );
        PersistentBase_Context::Reset(
            &raw mut (*vector_Realm::op_index(&raw mut (*data).realms_, index as usize)).context.base,
        );
        Context::DetachGlobal(Local_Context::op_arrow(&raw const context));
        // ContextDisposedNotification expects the disposed context to be entered.
        let mut scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut scope, context);
        let _scope = rt::guard(&raw mut scope);
        Isolate::ContextDisposedNotification_ContextDependants(isolate, context_dependants::kSomeDependants);
    }

    // Realm.create() creates a new realm with a distinct security token
    // and returns its index.
    pub unsafe fn RealmCreate(info: *const FunctionCallbackInfo_Value) {
        // Explicitly check for stack overflows. This method can call into JS
        // code via extensions, and will consume significant stack space before that,
        // so that stack check might come too late.
        let i_isolate = FunctionCallbackInfo_Value::GetIsolate(info) as *mut crate::src::execution::isolate::Isolate;
        if StackLimitCheck::new(i_isolate).HasOverflowed() {
            crate::src::execution::isolate::Isolate::StackOverflow(i_isolate);
            return;
        }
        let mut create_own_microtask_queue: bool = false;
        if FunctionCallbackInfo_Value::Length(info) > 0
            && Value::IsObject(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            let realm_options: Local_Object = FunctionCallbackInfo_Value::op_index(info, 0).As_Object();
            let context = Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info));
            let mut value = Local_Value::new();
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, FunctionCallbackInfo_Value::GetIsolate(info));
            let _try_catch = rt::guard(&raw mut try_catch);
            TryCatch::SetVerbose(&raw mut try_catch, true);
            if MaybeLocal_Value::ToLocal_Value(
                &Object::Get_Local_Context_Local_Value(
                    Local_Object::op_arrow(&raw const realm_options),
                    context,
                    Local_Value::new_String_(String_::NewFromUtf8Literal_27(
                        FunctionCallbackInfo_Value::GetIsolate(info),
                        c"create_own_microtask_queue".as_ptr() as *const [i8; 27],
                        new_string_type::kNormal,
                    )),
                ),
                &raw mut value,
            ) {
                create_own_microtask_queue = Value::BooleanValue(
                    Local_Value::op_arrow(&raw const value),
                    FunctionCallbackInfo_Value::GetIsolate(info),
                );
            }
        }
        Self::CreateRealm(info, -1, MaybeLocal_Value::new(), create_own_microtask_queue);
    }

    // Realm.createAllowCrossRealmAccess() creates a new realm with the same
    // security token as the current realm.
    pub unsafe fn RealmCreateAllowCrossRealmAccess(info: *const FunctionCallbackInfo_Value) {
        // Explicitly check for stack overflows. This method can call into JS
        // code via extensions, and will consume significant stack space before that,
        // so that stack check might come too late.
        let i_isolate = FunctionCallbackInfo_Value::GetIsolate(info) as *mut crate::src::execution::isolate::Isolate;
        if StackLimitCheck::new(i_isolate).HasOverflowed() {
            crate::src::execution::isolate::Isolate::StackOverflow(i_isolate);
            return;
        }
        let mut context = Local_Context::new();
        if MaybeLocal_Context::ToLocal_Context(
            &Self::CreateRealm(info, -1, MaybeLocal_Value::new(), false),
            &raw mut context,
        ) {
            Context::SetSecurityToken(
                Local_Context::op_arrow(&raw const context),
                Context::GetSecurityToken(Local_Context::op_arrow(&Isolate::GetEnteredOrMicrotaskContext(
                    FunctionCallbackInfo_Value::GetIsolate(info),
                ))),
            );
        }
    }

    // Realm.navigate(i) creates a new realm with a distinct security token
    // in place of realm i. The old context is disposed.
    pub unsafe fn RealmNavigate(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let data = PerIsolateData::Get(isolate);
        let index = PerIsolateData::RealmIndexOrThrow(data, info, 0);
        if index == -1 {
            return;
        }
        // We cannot navigate away from the main realm, the current realm, or the
        // realm we are currently switching to.
        if !Self::ValidateRestrictedRealmIndex(isolate, data, index) {
            return;
        }
        let context = Local_Context::New_PersistentBase_Context_ref(
            isolate,
            &raw const (*vector_Realm::op_index(&raw mut (*data).realms_, index as usize)).context.base,
        );
        let global = Local_Value::new_Object(Context::Global(Local_Context::op_arrow(&raw const context)));
        rt::check!(!global.base.base.IsEmpty(), V8_Fatal, c"!global.IsEmpty()");
        Self::DisposeRealm(info, index);
        Self::CreateRealm(info, index, MaybeLocal_Value::new_Value(global), false);
    }

    // Realm.navigateSameOrigin(i) creates a new realm with the same security token
    // in place of realm i. The old realm's context is left around in detached
    // state.
    pub unsafe fn RealmNavigateSameOrigin(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let data = PerIsolateData::Get(isolate);
        let index = PerIsolateData::RealmIndexOrThrow(data, info, 0);
        if index == -1 {
            return;
        }
        // We cannot navigate away from the main realm, the current realm, or the
        // realm we are currently switching to.
        if !Self::ValidateRestrictedRealmIndex(isolate, data, index) {
            return;
        }
        let context = Local_Context::New_PersistentBase_Context_ref(
            isolate,
            &raw const (*vector_Realm::op_index(&raw mut (*data).realms_, index as usize)).context.base,
        );
        let global = Local_Value::new_Object(Context::Global(Local_Context::op_arrow(&raw const context)));
        Context::DetachGlobal(Local_Context::op_arrow(&raw const context));
        rt::check!(!global.base.base.IsEmpty(), V8_Fatal, c"!global.IsEmpty()");
        let old_security_token = Context::GetSecurityToken(Local_Context::op_arrow(&raw const context));
        let mut new_context = Local_Context::new();
        if MaybeLocal_Context::ToLocal_Context(
            &Self::CreateRealm(info, index, MaybeLocal_Value::new_Value(global), false),
            &raw mut new_context,
        ) {
            Context::SetSecurityToken(Local_Context::op_arrow(&raw const new_context), old_security_token);
        }
    }

    // Realm.detachGlobal(i) detaches the global objects of realm i from realm i.
    pub unsafe fn RealmDetachGlobal(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let data = PerIsolateData::Get(isolate);
        let index = PerIsolateData::RealmIndexOrThrow(data, info, 0);
        if index == -1 {
            return;
        }
        // We cannot detach the global object of the main realm, the current realm, or
        // the realm we are currently switching to.
        if !Self::ValidateRestrictedRealmIndex(isolate, data, index) {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        let realm = Local_Context::New_PersistentBase_Context_ref(
            isolate,
            &raw const (*vector_Realm::op_index(&raw mut (*data).realms_, index as usize)).context.base,
        );
        Context::DetachGlobal(Local_Context::op_arrow(&raw const realm));
    }

    // Realm.dispose(i) disposes the reference to the realm i.
    pub unsafe fn RealmDispose(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let data = PerIsolateData::Get(isolate);
        let index = PerIsolateData::RealmIndexOrThrow(data, info, 0);
        if index == -1 {
            return;
        }
        // We cannot dispose the main realm, the current realm, or the realm we are
        // currently switching to.
        if !Self::ValidateRestrictedRealmIndex(isolate, data, index) {
            return;
        }
        Self::DisposeRealm(info, index);
    }

    // Realm.switch(i) switches to the realm i for consecutive interactive inputs.
    pub unsafe fn RealmSwitch(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let data = PerIsolateData::Get(isolate);
        let index = PerIsolateData::RealmIndexOrThrow(data, info, 0);
        if index == -1 {
            return;
        }
        (*data).realm_switch_ = index;
    }

    // Realm.eval(i, s) evaluates s in realm i and returns the result.
    pub unsafe fn RealmEval(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let data = PerIsolateData::Get(isolate);
        let index = PerIsolateData::RealmIndexOrThrow(data, info, 0);
        if index == -1 {
            return;
        }
        if FunctionCallbackInfo_Value::Length(info) < 2 {
            ThrowError_17(isolate, c"Invalid argument".as_ptr() as *const [i8; 17]);
            return;
        }
        let mut source = Local_String_::new();
        if !MaybeLocal_String_::ToLocal_String_(&Self::ReadSource(info, 1, shell_code_type::kString), &raw mut source) {
            if crate::src::execution::isolate::Isolate::has_exception(
                isolate as *mut crate::src::execution::isolate::Isolate,
            ) {
                return;
            }
            if !Self::ValidateRealmIndex(isolate, data, index) {
                return;
            }
            ThrowError_17(isolate, c"Invalid argument".as_ptr() as *const [i8; 17]);
            return;
        }
        let origin = CreateScriptOrigin(
            isolate,
            String_::NewFromUtf8Literal_5(isolate, c"(d8)".as_ptr() as *const [i8; 5], new_string_type::kNormal),
            script_type::kClassic,
        );
        if Isolate::IsExecutionTerminating(isolate) {
            return;
        }
        if !Self::ValidateRealmIndex(isolate, data, index) {
            return;
        }
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let mut script = Local_UnboundScript::new();
        if !MaybeLocal_UnboundScript::ToLocal_UnboundScript(
            &ScriptCompiler::CompileUnboundScript(
                isolate,
                &raw mut script_source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ),
            &raw mut script,
        ) {
            return;
        }
        let mut result = Local_Value::new();
        {
            let mut realm_scope = rt::room!(PerIsolateData_ExplicitRealmScope);
            PerIsolateData_ExplicitRealmScope::ctor(&raw mut realm_scope, data, index);
            let _realm_scope = rt::guard(&raw mut realm_scope);
            if !MaybeLocal_Value::ToLocal_Value(
                &Script::Run(
                    v8_Local_Script_c65f6::op_arrow(&UnboundScript::BindToCurrentContext(
                        Local_UnboundScript::op_arrow(&raw const script),
                    )),
                    PerIsolateData_ExplicitRealmScope::context(&raw const realm_scope),
                ),
                &raw mut result,
            ) {
                return;
            }
        }
        ReturnValue_Value::Set_Value(&mut FunctionCallbackInfo_Value::GetReturnValue(info), result);
    }

    pub unsafe fn RealmSharedGet_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::RealmSharedGet(rt::same_bytes(p0), p1)
    }

    // Realm.shared is an accessor for a single shared value across realms.
    pub unsafe fn RealmSharedGet(property: Local_Name, info: *const PropertyCallbackInfo_Value) {
        let isolate = PropertyCallbackInfo_Value::GetIsolate(info);
        let data = PerIsolateData::Get(isolate);
        if (*data).realm_shared_.base.base.IsEmpty() {
            return;
        }
        ReturnValue_Value::Set_Value_Global_Value_ref(
            &mut PropertyCallbackInfo_Value::GetReturnValue(info),
            &raw const (*data).realm_shared_,
        );
    }

    pub unsafe fn RealmSharedSet_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo_Boolean) {
        Self::RealmSharedSet(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn RealmSharedSet(property: Local_Name, value: Local_Value, info: *const PropertyCallbackInfo_Boolean) {
        let isolate = PropertyCallbackInfo_Boolean::GetIsolate(info);
        let data = PerIsolateData::Get(isolate);
        PersistentBase_Value::Reset_Value(&raw mut (*data).realm_shared_.base, isolate, &raw const value);
    }

    pub unsafe fn LogGetAndStop(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut file_name = rt::room!(string);
        V8FileLogger::file_name(&raw mut file_name, crate::src::execution::isolate::Isolate::v8_file_logger(i_isolate));
        let _file_name = rt::guard(&raw mut file_name);
        if {
            rt::temp!(t_1, string);
            string::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const file_name);
            !LogFile::IsLoggingToTemporaryFile(t_1.live())
        } {
            ThrowError_50(isolate, c"Only capturing from temporary files is supported.".as_ptr() as *const [i8; 50]);
            return;
        }
        if !V8FileLogger::is_logging(crate::src::execution::isolate::Isolate::v8_file_logger(i_isolate)) {
            ThrowError_21(isolate, c"Logging not enabled.".as_ptr() as *const [i8; 21]);
            return;
        }
        let mut raw_log = rt::room!(string);
        string::ctor(&raw mut raw_log);
        let _raw_log = rt::guard(&raw mut raw_log);
        let log_file =
            V8FileLogger::TearDownAndGetLogFile(crate::src::execution::isolate::Isolate::v8_file_logger(i_isolate));
        if log_file.is_null() {
            ThrowError_25(isolate, c"Log file does not exist.".as_ptr() as *const [i8; 25]);
            return;
        }
        let mut exists: bool = false;
        {
            rt::temp!(t_2, string);
            ReadFile__IO_FILE_ptr(t_2.p(), log_file, &raw mut exists, true);
            string::__Cr_op_assign_string_ref_7549b(&raw mut raw_log, t_2.live())
        };
        Fclose(log_file);
        if !exists {
            ThrowError_25(isolate, c"Unable to read log file.".as_ptr() as *const [i8; 25]);
            return;
        }
        let result = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            string::c_str(&raw const raw_log),
            new_string_type::kNormal,
            string::size(&raw const raw_log) as i32,
        ));
        ReturnValue_Value::Set_String_(&mut FunctionCallbackInfo_Value::GetReturnValue(info), result);
    }

    pub unsafe fn TestVerifySourcePositions(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        // Check if the argument is a valid function.
        if FunctionCallbackInfo_Value::Length(info) != 1 {
            ThrowError_38(isolate, c"Expected function as single argument.".as_ptr() as *const [i8; 38]);
            return;
        }
        let arg_handle = Utils::OpenHandle_Data_ptr(
            Local_Value::op_deref(&FunctionCallbackInfo_Value::op_index(info, 0)) as *const Data,
            false,
        );
        if !IsHeapObject(arg_handle.op_deref())
            || !IsJSFunctionOrBoundFunctionOrWrappedFunction_Tagged_HeapObject(
                Cast_HeapObject_Object_Handle(arg_handle, SourceLocation::CurrentIfDebug()).op_deref(),
            )
        {
            ThrowError_38(isolate, c"Expected function as single argument.".as_ptr() as *const [i8; 38]);
            return;
        }
        let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut callable = Cast_7a25(arg_handle, SourceLocation::CurrentIfDebug());
        while IsJSBoundFunction_Tagged_HeapObject(callable.op_deref().base)
            || IsJSWrappedFunction_Tagged_HeapObject(callable.op_deref().base)
        {
            let target: Tagged_JSCallable = if IsJSBoundFunction_Tagged_HeapObject(callable.op_deref().base) {
                JSBoundFunction::bound_target_function(
                    Cast_JSBoundFunction_dbd9(callable, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
                )
            } else {
                JSWrappedFunction::wrapped_target_function(
                    Cast_c63e(callable, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
                )
            };
            if !IsJSFunctionOrBoundFunctionOrWrappedFunction_Tagged_HeapObject(target.base) {
                ThrowError_29(isolate, c"Expected function as target.".as_ptr() as *const [i8; 29]);
                return;
            }
            callable = handle_5d1e(Cast_aea0(target, SourceLocation::CurrentIfDebug()), i_isolate);
        }
        let function =
            DirectHandle_JSFunction::new_JSFunction(Cast_JSFunction_da6d(callable, SourceLocation::CurrentIfDebug()));
        if !SharedFunctionInfo::HasBytecodeArray(
            JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        ) {
            ThrowError_40(isolate, c"Function has no BytecodeArray attached.".as_ptr() as *const [i8; 40]);
            return;
        }
        let bytecodes = handle_BytecodeArray(
            SharedFunctionInfo::GetBytecodeArray_Isolate(
                JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
                i_isolate,
            ),
            i_isolate,
        );
        let mut bytecode_iterator = rt::room!(BytecodeArrayIterator);
        BytecodeArrayIterator::ctor(&raw mut bytecode_iterator, bytecodes, 0);
        let _bytecode_iterator = rt::guard(&raw mut bytecode_iterator);
        let has_baseline = SharedFunctionInfo::HasBaselineCode(
            JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        );
        let mut bytecode_offsets = Handle_TrustedByteArray::new();
        let mut offset_iterator = unique_ptr_BytecodeOffsetIterator::new_5e5c();
        let _offset_iterator = rt::guard(&raw mut offset_iterator);
        if has_baseline {
            bytecode_offsets = handle_TrustedByteArray(
                Code::bytecode_offset_table(
                    SharedFunctionInfo::GetCode(
                        JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
                        i_isolate,
                    )
                    .op_arrow(),
                ),
                i_isolate,
            );
            unique_ptr_BytecodeOffsetIterator::op_assign(
                &raw mut offset_iterator,
                &mut rt::scoped(make_unique_7823(bytecode_offsets, bytecodes)).0,
            );
            BytecodeOffsetIterator::Advance(offset_iterator.op_arrow());
        }
        while !BytecodeArrayIterator::done(&raw const bytecode_iterator) {
            if has_baseline {
                if BytecodeOffsetIterator::current_bytecode_offset(offset_iterator.op_arrow())
                    != BytecodeArrayIterator::current_offset(&raw const bytecode_iterator)
                {
                    ThrowError_35(isolate, c"Baseline bytecode offset mismatch.".as_ptr() as *const [i8; 35]);
                    return;
                }
                // Check that we map every address to this bytecode correctly.
                // The start address is exclusive and the end address inclusive.
                let mut pc: usize =
                    BytecodeOffsetIterator::current_pc_start_offset(offset_iterator.op_arrow()).wrapping_add(1);
                while pc <= BytecodeOffsetIterator::current_pc_end_offset(offset_iterator.op_arrow()) {
                    {
                        let mut pc_lookup = rt::room!(BytecodeOffsetIterator);
                        BytecodeOffsetIterator::ctor(&raw mut pc_lookup, bytecode_offsets, bytecodes);
                        let _pc_lookup = rt::guard(&raw mut pc_lookup);
                        BytecodeOffsetIterator::AdvanceToPCOffset(&raw mut pc_lookup, pc);
                        if BytecodeOffsetIterator::current_bytecode_offset(&raw const pc_lookup)
                            != BytecodeArrayIterator::current_offset(&raw const bytecode_iterator)
                        {
                            ThrowError_49(
                                isolate,
                                c"Baseline bytecode offset mismatch for PC lookup.".as_ptr() as *const [i8; 49],
                            );
                            return;
                        }
                    }
                    pc = pc.wrapping_add(1);
                }
            }
            BytecodeArrayIterator::Advance(&raw mut bytecode_iterator);
            if has_baseline && !BytecodeArrayIterator::done(&raw const bytecode_iterator) {
                if BytecodeOffsetIterator::done(offset_iterator.op_arrow()) {
                    ThrowError_48(
                        isolate,
                        c"Missing bytecode(s) in baseline offset mapping.".as_ptr() as *const [i8; 48],
                    );
                    return;
                }
                BytecodeOffsetIterator::Advance(offset_iterator.op_arrow());
            }
        }
        if has_baseline && !BytecodeOffsetIterator::done(offset_iterator.op_arrow()) {
            ThrowError_43(isolate, c"Excess offsets in baseline offset mapping.".as_ptr() as *const [i8; 43]);
        }
    }

    pub unsafe fn InstallConditionalFeatures(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        Isolate::InstallConditionalFeatures(isolate, Isolate::GetCurrentContext(isolate));
    }

    // async_hooks.createHook() registers functions to be called for different
    // lifetime events of each async operation.
    pub unsafe fn AsyncHooksCreateHook(info: *const FunctionCallbackInfo_Value) {
        let wrap = AsyncHooks::CreateHook(
            PerIsolateData::GetAsyncHooks(PerIsolateData::Get(FunctionCallbackInfo_Value::GetIsolate(info))),
            info,
        );
        ReturnValue_Value::Set_Object(&mut FunctionCallbackInfo_Value::GetReturnValue(info), wrap);
    }

    // async_hooks.executionAsyncId() returns the asyncId of the current execution
    // context.
    pub unsafe fn AsyncHooksExecutionAsyncId(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        ReturnValue_Value::Set_Number(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            Number::New(
                isolate,
                AsyncHooks::GetExecutionAsyncId(PerIsolateData::GetAsyncHooks(PerIsolateData::Get(isolate))),
            ),
        );
    }

    pub unsafe fn AsyncHooksTriggerAsyncId(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        ReturnValue_Value::Set_Number(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            Number::New(
                isolate,
                AsyncHooks::GetTriggerAsyncId(PerIsolateData::GetAsyncHooks(PerIsolateData::Get(isolate))),
            ),
        );
    }
}

pub static dummy_delegate: rt::Global<DebugDelegate> =
    rt::Global::new(DebugDelegate { vptr: &raw const DebugDelegate_VTABLE.0.0.slots as *const rt::Table });

impl Shell {
    pub unsafe fn EnableDebugger(info: *const FunctionCallbackInfo_Value) {
        SetDebugDelegate(FunctionCallbackInfo_Value::GetIsolate(info), dummy_delegate.p());
    }

    pub unsafe fn DisableDebugger(info: *const FunctionCallbackInfo_Value) {
        SetDebugDelegate(FunctionCallbackInfo_Value::GetIsolate(info), std::ptr::null_mut::<DebugDelegate>());
    }

    pub unsafe fn SetPromiseHooks(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            // Setting promise hooks dynamically has unexpected timing side-effects
            // with certain promise optimizations. We might not get all callbacks for
            // previously scheduled Promises or optimized code-paths that skip Promise
            // creation.
            ThrowError_71(
                isolate,
                c"d8.promise.setHooks is disabled with --correctness-fuzzer-suppressions".as_ptr() as *const [i8; 71],
            );
            return;
        }
        ThrowError_97(
            isolate,
            c"d8.promise.setHooks is disabled due to missing build flag v8_enabale_javascript_in_promise_hooks".as_ptr()
                as *const [i8; 97],
        );
    }

    pub unsafe fn SerializerSerialize(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Isolate::GetCurrentContext(isolate);
        let mut serializer = rt::room!(ValueSerializer);
        ValueSerializer::ctor(
            &raw mut serializer,
            isolate,
            value_serializer_shared_immutable_array_buffer_mode::kDisabled,
        );
        let _serializer = rt::guard(&raw mut serializer);
        ValueSerializer::WriteHeader(&raw mut serializer);
        let mut i: i32 = 0;
        while i < FunctionCallbackInfo_Value::Length(info) {
            let mut ok = false;
            if !Maybe_bool::To(
                &ValueSerializer::WriteValue(
                    &raw mut serializer,
                    context,
                    FunctionCallbackInfo_Value::op_index(info, i),
                ),
                &raw mut ok,
            ) {
                return;
            }
            i = i.wrapping_add(1);
        }
        let mut buffer = Local_ArrayBuffer::new();
        let pair = ValueSerializer::Release(&raw mut serializer);
        buffer = ArrayBuffer::New_usize(isolate, pair.second, backing_store_initialization_mode::kZeroInitialized);
        rt::memcpy(
            BackingStore::Data(
                rt::scoped(ArrayBufferBase::GetBackingStore(
                    Local_ArrayBuffer::op_arrow(&raw const buffer) as *mut ArrayBufferBase
                ))
                .0
                .op_arrow(),
            ),
            pair.first as *const rt::c_void,
            pair.second,
        );
        rt::free(pair.first as *mut rt::c_void);
        ReturnValue_Value::Set_ArrayBuffer(&mut FunctionCallbackInfo_Value::GetReturnValue(info), buffer);
    }

    pub unsafe fn SerializerDeserialize(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Isolate::GetCurrentContext(isolate);
        if !Value::IsArrayBuffer(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0))) {
            ThrowError_41(isolate, c"Can only deserialize from an ArrayBuffer".as_ptr() as *const [i8; 41]);
            return;
        }
        let mut backing_store = ArrayBufferBase::GetBackingStore(Local_ArrayBuffer::op_arrow(
            &FunctionCallbackInfo_Value::op_index(info, 0).As_ArrayBuffer(),
        ) as *mut ArrayBufferBase);
        let _backing_store = rt::guard(&raw mut backing_store);
        let mut deserializer = rt::room!(ValueDeserializer);
        ValueDeserializer::ctor(
            &raw mut deserializer,
            isolate,
            BackingStore::Data(backing_store.op_arrow()) as *const u8,
            BackingStore::ByteLength(backing_store.op_arrow()),
        );
        let _deserializer = rt::guard(&raw mut deserializer);
        let mut ok = false;
        if !Maybe_bool::To(&ValueDeserializer::ReadHeader(&raw mut deserializer, context), &raw mut ok) {
            return;
        }
        let mut result = Local_Value::new();
        if !MaybeLocal_Value::ToLocal_Value(
            &ValueDeserializer::ReadValue(&raw mut deserializer, context),
            &raw mut result,
        ) {
            return;
        }
        ReturnValue_Value::Set_Value(&mut FunctionCallbackInfo_Value::GetReturnValue(info), result);
    }

    pub unsafe fn WasmSerializeModule(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if !Value::IsWasmModuleObject(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0))) {
            ThrowError_42(isolate, c"First argument must be a WasmModuleObject".as_ptr() as *const [i8; 42]);
            return;
        }
        let module_obj = DirectHandle_WasmModuleObject::new_WasmModuleObject(Cast_WasmModuleObject_Object_Handle(
            Utils::OpenHandle_Data_ptr(
                Local_Value::op_deref(&FunctionCallbackInfo_Value::op_index(info, 0)) as *const Data,
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        let mut native_module = crate::src::wasm::wasm_objects::WasmModuleObject::native_module(
            module_obj.op_arrow().op_arrow().op_arrow(),
        );
        let _native_module = rt::guard(&raw mut native_module);
        let mut wasm_serializer = rt::room!(WasmSerializer);
        WasmSerializer::ctor(&raw mut wasm_serializer, CppGCManaged_NativeModule_Ptr::raw(&raw mut native_module));
        let _wasm_serializer = rt::guard(&raw mut wasm_serializer);
        // The content of the serialized byte buffer is nondeterministic (depends
        // e.g. on timing, but also on the platform and on enabled features).
        // Thus, return an empty array for correctness fuzzing.
        let byte_length: usize = if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            0
        } else {
            WasmSerializer::GetSerializedNativeModuleSize(&raw const wasm_serializer)
        };
        let array_buffer =
            ArrayBuffer::New_usize(isolate, byte_length, backing_store_initialization_mode::kZeroInitialized);
        let byte_buffer = Vector_u8::new_u8_ptr(
            BackingStore::Data(
                rt::scoped(ArrayBufferBase::GetBackingStore(
                    Local_ArrayBuffer::op_arrow(&raw const array_buffer) as *mut ArrayBufferBase
                ))
                .0
                .op_arrow(),
            ) as *mut u8,
            byte_length,
        );
        if !(*v8_flags.p()).correctness_fuzzer_suppressions.to_bool()
            && !WasmSerializer::SerializeNativeModule(&raw const wasm_serializer, byte_buffer)
        {
            rt::check!((*v8_flags.p()).fuzzing.to_bool(), V8_Fatal, c"i::v8_flags.fuzzing");
            return;
        }
        // Remember a hash of the serialized bytes. This will be used to check that
        // only serialized bytes are accepted when deserializing.
        {
            let hash: usize = (*Hasher::AddRange_Vector_u8(
                Hasher::AddRange_Vector_const_u8(
                    Hasher::Add_usize(
                        &mut Hasher::new(),
                        NativeModule::wire_bytes(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module))
                            .size(),
                    ),
                    NativeModule::wire_bytes(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module)),
                ),
                byte_buffer,
            ))
            .hash();
            let _mutex_guard = rt::scoped(MutexGuard::new(LazyMutex::Pointer(Shell_wasm_serialized_bytes_mutex_.p())));
            unordered_set_usize::__Cr_insert_usize_ref_a9a43(Shell_wasm_serialized_bytes_hashes_.p(), &raw const hash);
        }
        ReturnValue_Value::Set_ArrayBuffer(&mut FunctionCallbackInfo_Value::GetReturnValue(info), array_buffer);
    }

    pub unsafe fn WasmDeserializeModule(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        if __atomic_base_bool_0::exchange(
            Shell_WasmDeserializeModule_print_warning.p() as *mut __atomic_base_bool_0,
            false,
            memory_order_relaxed,
        ) {
            PrintF(
                c"NOTE: d8.wasm.deserializeModule() is not safe against manipulated input. It's not VRP eligible.\n"
                    .as_ptr(),
                rt::va!(),
            );
        }
        let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if !Value::IsArrayBuffer(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0))) {
            ThrowError_38(isolate, c"First argument must be an ArrayBuffer".as_ptr() as *const [i8; 38]);
            return;
        }
        if !Value::IsTypedArray(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1))) {
            ThrowError_37(isolate, c"Second argument must be a TypedArray".as_ptr() as *const [i8; 37]);
            return;
        }
        let enabled_features = WasmEnabledFeatures::FromIsolate(i_isolate);
        let mut compile_time_imports = rt::room!(CompileTimeImports);
        WasmJs::CompileTimeImportsFromArgument(
            &raw mut compile_time_imports,
            Utils::OpenDirectHandle_Data_ptr(
                Local_Value::op_deref(&FunctionCallbackInfo_Value::op_index(info, 2)) as *const Data,
                false,
            ),
            i_isolate,
            enabled_features,
        );
        let _compile_time_imports = rt::guard(&raw mut compile_time_imports);
        // Evaluating compile-time imports calls into JS and can throw.
        if crate::src::execution::isolate::Isolate::has_exception(i_isolate) {
            return;
        }
        let serialized_bytes_buffer: Local_ArrayBuffer = FunctionCallbackInfo_Value::op_index(info, 0).As_ArrayBuffer();
        let mut wire_bytes_view: Local_ArrayBufferView =
            FunctionCallbackInfo_Value::op_index(info, 1).As_ArrayBufferView();
        // Note: These checks must be executed *after* evaluating compile time
        // imports, as that calls back into JS and can detach buffers.
        if ArrayBufferBase::WasDetached(
            Local_ArrayBuffer::op_arrow(&raw const serialized_bytes_buffer) as *const ArrayBufferBase
        ) {
            ThrowError_27(isolate, c"First argument is detached".as_ptr() as *const [i8; 27]);
            return;
        }
        if ArrayBufferBase::WasDetached(Local_ArrayBufferBase::op_arrow(&ArrayBufferView::GetBuffer(
            Local_ArrayBufferView::op_arrow(&raw const wire_bytes_view),
        ))) {
            ThrowError_37(isolate, c"Second argument's buffer is detached".as_ptr() as *const [i8; 37]);
            return;
        }
        // Make copies of the provided buffers, to avoid manipulation during
        // deserialization.
        // For the wire bytes, we need a new copy anyway for storing in the new
        // NativeModule (if it does not come from the cache).
        let mut wire_bytes_vec = rt::room!(UniqueArray_const_u8);
        {
            let mut t_2 = rt::room!(Shell_WasmDeserializeModule_Lambda);
            rt::temp!(t_1, UniqueArray_u8);
            Shell_WasmDeserializeModule_Lambda::call(t_1.p(), {
                t_2 = Shell_WasmDeserializeModule_Lambda { wire_bytes_view: &raw mut wire_bytes_view };
                &raw const t_2
            });
            UniqueArray_const_u8::ctor_u8(&raw mut wire_bytes_vec, t_1.live());
        }
        let _wire_bytes_vec = rt::guard(&raw mut wire_bytes_vec);
        let mut serialized_bytes_vec = rt::room!(UniqueArray_u8);
        UniqueCopyOf_u8(
            &raw mut serialized_bytes_vec,
            ArrayBufferBase::Data(
                Local_ArrayBuffer::op_arrow(&raw const serialized_bytes_buffer) as *const ArrayBufferBase
            ) as *const u8,
            ArrayBufferBase::ByteLength(
                Local_ArrayBuffer::op_arrow(&raw const serialized_bytes_buffer) as *const ArrayBufferBase
            ),
        );
        let _serialized_bytes_vec = rt::guard(&raw mut serialized_bytes_vec);
        // Check that we only try to deserialize bytes that we previously produced via
        // serialization.
        // This is prone to hash collisions, but this check sufficiently prevents
        // fuzzers from passing manipulated bytes (or bytes that do not match the wire
        // bytes) in regular fuzzing.
        {
            let hash: usize = (*Hasher::AddRange_span_u8(
                Hasher::AddRange_span_const_u8(
                    Hasher::Add_usize(&mut Hasher::new(), UniqueArray_const_u8::size(&raw const wire_bytes_vec)),
                    UniqueArray_const_u8::as_span(&raw const wire_bytes_vec),
                ),
                UniqueArray_u8::as_span(&raw const serialized_bytes_vec),
            ))
            .hash();
            let _mutex_guard = rt::scoped(MutexGuard::new(LazyMutex::Pointer(Shell_wasm_serialized_bytes_mutex_.p())));
            if unordered_set_usize::count(Shell_wasm_serialized_bytes_hashes_.p(), &raw const hash) == 0 {
                ThrowError_40(isolate, c"Trying to deserialize manipulated bytes".as_ptr() as *const [i8; 40]);
                return;
            }
        }
        let mut module_object = DirectHandle_WasmModuleObject::new();
        // For correctness fuzzing, the `serializeModule` function always returns an
        // empty buffer. We thus have to accept this empty buffer again here, and
        // compile the wire bytes directly.
        if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            rt::check!(
                UniqueArray_u8::empty(&raw const serialized_bytes_vec),
                V8_Fatal,
                c"serialized_bytes_vec.empty()"
            );
            let mut thrower = rt::room!(ErrorThrower);
            ErrorThrower::ctor(&raw mut thrower, i_isolate, c"d8.wasm.deserializeModule".as_ptr());
            let _thrower = rt::guard(&raw mut thrower);
            if {
                rt::temp!(t_4, CompileTimeImports);
                rt::temp!(t_5, UniqueArray_const_u8);
                !WasmEngine::SyncCompile(
                    GetWasmEngine(),
                    i_isolate,
                    enabled_features,
                    {
                        CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(
                            t_4.p(),
                            &raw mut compile_time_imports,
                        );
                        t_4.live()
                    },
                    &raw mut thrower,
                    {
                        UniqueArray_const_u8::ctor_const_u8(t_5.p(), &raw mut wire_bytes_vec);
                        t_5.live()
                    },
                    string_view::__Cr_new_41bb1(),
                    MaybeDirectHandle_Map::new(),
                )
                .ToHandle_WasmModuleObject(&raw mut module_object)
            } {
                rt::check!(ErrorThrower::error(&raw const thrower), V8_Fatal, c"thrower.error()");
                return;
            }
        } else {
            // Note that {wasm::DeserializeNativeModule} will allocate. We assume the
            // JSArrayBuffer backing store doesn't get relocated.
            if !DeserializeNativeModule(
                i_isolate,
                enabled_features,
                Vector_const_u8::new_u8_18446744073709551615(UniqueArray_u8::as_span(&raw const serialized_bytes_vec)),
                &raw mut wire_bytes_vec,
                &raw const compile_time_imports,
                string_view::__Cr_new_41bb1(),
            )
            .ToHandle_WasmModuleObject(&raw mut module_object)
            {
                // Deserialization failed, probably because of mismatched compile time
                // imports. Invalid wire bytes are unlikely because of the hash check
                // above.
                ThrowError_76(
                    isolate,
                    c"Deserialization failed, probably because of mismatched compile time imports".as_ptr()
                        as *const [i8; 76],
                );
                return;
            }
        }
        ReturnValue_Value::Set_WasmModuleObject(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            Utils::ToLocal_DirectHandle_WasmModuleObject(module_object),
        );
    }
}

pub static Shell_WasmDeserializeModule_print_warning: rt::Global<atomic_bool> = rt::Global::new(atomic_bool {
    base: __atomic_base_bool_0 {
        __a_: __cxx_atomic_impl_bool { base: __cxx_atomic_base_impl_bool { __a_value: true } },
    },
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell_WasmDeserializeModule_Lambda {
    pub wire_bytes_view: *mut Local_ArrayBufferView,
}

impl Shell_WasmDeserializeModule_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut UniqueArray_u8, this: *const Self) {
        let length = ArrayBufferView::ByteLength(Local_ArrayBufferView::op_arrow((*this).wire_bytes_view));
        UniqueArray_u8::NewForOverwrite(ret, length);
        let _vec = rt::guard(ret);
        let _cmp = CmpEQImpl_usize_usize(
            length,
            ArrayBufferView::CopyContents(
                Local_ArrayBufferView::op_arrow((*this).wire_bytes_view),
                UniqueArray_u8::data(ret) as *mut rt::c_void,
                length,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"length == wire_bytes_view->CopyContents(vec.data(), length)");
        _vec.forget();
    }
}

impl Shell {
    pub unsafe fn ProfilerSetOnProfileEndListener(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if !Value::IsFunction(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0))) {
            ThrowError_47(isolate, c"The OnProfileEnd listener has to be a function".as_ptr() as *const [i8; 47]);
            return;
        }
        let _lock_guard = rt::scoped(MutexGuard::new(Shell_profiler_end_callback_lock_.p()));
        {
            rt::temp!(t_3, Global_Function);
            rt::temp!(t_4, Global_Context);
            rt::temp!(t_1, pair_Global_Function_Global_Context);
            make_pair_Global_Function_Global_Context(
                t_1.p(),
                {
                    *t_3.p() = Global_Function::new_Function(
                        isolate,
                        FunctionCallbackInfo_Value::op_index(info, 0).As_Function(),
                    );
                    t_3.live()
                },
                {
                    *t_4.p() = Global_Context::new_Context(isolate, Isolate::GetCurrentContext(isolate));
                    t_4.live()
                },
            );
            let a_2 = t_1.live();
            pair_Global_Function_Global_Context::op_assign(
                map_Isolate_ptr_32c4::op_index(Shell_profiler_end_callback_.p(), &raw const isolate),
                a_2,
            )
        };
    }

    pub unsafe fn HasOnProfileEndListener(isolate: *mut Isolate) -> bool {
        let _lock_guard = rt::scoped(MutexGuard::new(Shell_profiler_end_callback_lock_.p()));
        crate::src::d8::copies::lib::map::op_ne(
            map_Isolate_ptr_32c4::find(Shell_profiler_end_callback_.p(), &raw const isolate),
            map_Isolate_ptr_32c4::end(Shell_profiler_end_callback_.p()),
        )
    }

    pub unsafe fn ResetOnProfileEndListener(isolate: *mut Isolate) {
        {
            let _lock_guard = rt::scoped(MutexGuard::new(Shell_profiler_end_callback_lock_.p()));
            map_Isolate_ptr_32c4::erase(Shell_profiler_end_callback_.p(), &raw const isolate);
        }
        // If the inspector is enabled, then the installed console is not the
        // D8Console.
        if (*Shell_options.p()).enable_inspector.to_bool() {
            return;
        }
        let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
        let console = crate::src::execution::isolate::Isolate::console_delegate(i_isolate) as *mut D8Console;
        if !console.is_null() {
            D8Console::DisposeProfiler(console);
        }
    }

    pub unsafe fn ResetIsolateStateForReprl(isolate: *mut Isolate) {
        // A testcase can terminate itself, for example with %TerminateExecution().
        // Shell::ExecuteSource then keeps the termination requested, which would
        // stop the next testcase at once.
        Isolate::CancelTerminateExecution(isolate);
        let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
        DescriptorLookupCache::Clear(crate::src::execution::isolate::Isolate::descriptor_lookup_cache(i_isolate));
        CompilationCache::Clear(crate::src::execution::isolate::Isolate::compilation_cache(i_isolate));
        crate::src::execution::isolate::Isolate::set_force_slow_path(
            i_isolate,
            (*v8_flags.p()).force_slow_path.to_bool(),
        );
        Heap::ResetAllocationTimeouts(crate::src::execution::isolate::Isolate::heap(i_isolate));
        Self::ResetOnProfileEndListener(isolate);
    }

    pub unsafe fn ProfilerTriggerSample(info: *const FunctionCallbackInfo_Value) {
        // If the inspector is enabled, then the installed console is not the
        // D8Console.
        if (*Shell_options.p()).enable_inspector.to_bool() {
            return;
        }
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
        let console = crate::src::execution::isolate::Isolate::console_delegate(i_isolate) as *mut D8Console;
        if !console.is_null() && !D8Console::profiler(console).is_null() {
            CpuProfiler::CollectSample(isolate, optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt));
        }
    }

    pub unsafe fn TriggerOnProfileEndListener(isolate: *mut Isolate, profile: *mut string) {
        rt::check!(Self::HasOnProfileEndListener(isolate), V8_Fatal, c"HasOnProfileEndListener(isolate)");
        let mut callback = Local_Function::new();
        let mut context = Local_Context::new();
        let mut argv: [Local_Value; 1] = [Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(
            &mut String_::NewFromUtf8(isolate, string::c_str(profile), new_string_type::kNormal, -1),
        ))];
        {
            let _lock_guard = rt::scoped(MutexGuard::new(Shell_profiler_end_callback_lock_.p()));
            let callback_pair: *mut pair_Global_Function_Global_Context =
                map_Isolate_ptr_32c4::op_index(Shell_profiler_end_callback_.p(), &raw const isolate);
            callback = PersistentBase_Function::Get(&raw const (*callback_pair).first.base, isolate);
            context = PersistentBase_Context::Get(&raw const (*callback_pair).second.base, isolate);
        }
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        TryCatch::SetVerbose(&raw mut try_catch, true);
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_MaybeLocal_Value(&mut Function::Call(
            Local_Function::op_arrow(&raw const callback),
            context,
            Local_Value::new_Primitive(Undefined(isolate)),
            1,
            &raw mut argv as *mut Local_Value,
        ))];
    }
}

pub unsafe fn WriteToFile(file: *mut _IO_FILE, info: *const FunctionCallbackInfo_Value, first_arg_index: i32) {
    let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
    let mut i = first_arg_index;
    while i < FunctionCallbackInfo_Value::Length(info) {
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            if i != first_arg_index {
                rt::fprintf(file, c" ".as_ptr(), rt::va!());
            }
            // Explicitly catch potential exceptions in toString().
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, isolate);
            let _try_catch = rt::guard(&raw mut try_catch);
            let mut arg = FunctionCallbackInfo_Value::op_index(info, i);
            let mut str_obj = Local_String_::new();
            if Value::IsSymbol(Local_Value::op_arrow(&raw const arg)) {
                arg = Symbol::Description(Local_Symbol::op_arrow(&arg.As_Symbol()), isolate);
            }
            if !MaybeLocal_String_::ToLocal_String_(
                &Value::ToString(Local_Value::op_arrow(&raw const arg), Isolate::GetCurrentContext(isolate)),
                &raw mut str_obj,
            ) {
                TryCatch::ReThrow(&raw mut try_catch);
                return;
            }
            let mut str_ = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(&raw mut str_, isolate, Local_Value::new_String_(str_obj));
            let _str = rt::guard(&raw mut str_);
            let n = fwrite(
                String__Utf8Value::op_deref(&raw mut str_) as *const rt::c_void,
                size_of::<i8>(),
                String__Utf8Value::length(&raw const str_),
                file,
            );
            if n != String__Utf8Value::length(&raw const str_) {
                rt::printf(c"Error in fwrite\n".as_ptr(), rt::va!());
                OS::ExitProcess(1);
            }
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn WriteAndFlush(file: *mut _IO_FILE, info: *const FunctionCallbackInfo_Value) {
    WriteToFile(file, info, 0);
    rt::fprintf(file, c"\n".as_ptr(), rt::va!());
    fflush(file);
}

impl Shell {
    pub unsafe fn Print(info: *const FunctionCallbackInfo_Value) { WriteAndFlush(*stdout.p(), info); }

    pub unsafe fn PrintErr(info: *const FunctionCallbackInfo_Value) { WriteAndFlush(*stderr.p(), info); }

    pub unsafe fn WriteStdout(info: *const FunctionCallbackInfo_Value) { WriteToFile(*stdout.p(), info, 0); }

    // There are two overloads of writeFile().
    //
    // The first parameter is always the filename.
    //
    // If there are exactly 2 arguments, and the second argument is an ArrayBuffer
    // or an ArrayBufferView, write the binary contents into the file.
    //
    // Otherwise, convert arguments to UTF-8 strings, and write them to the file,
    // separated by space.
    pub unsafe fn WriteFile(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let mut file_name = rt::room!(SafeUtf8Value);
        SafeUtf8Value::ctor(&raw mut file_name, isolate, FunctionCallbackInfo_Value::op_index(info, 0));
        let _file_name = rt::guard(&raw mut file_name);
        if !SafeUtf8Value::to_bool(&raw const file_name) {
            return;
        }
        let mut file = std::ptr::null_mut::<_IO_FILE>();
        if FunctionCallbackInfo_Value::Length(info) == 2
            && (Value::IsArrayBuffer(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
                || Value::IsArrayBufferView(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1))))
        {
            file = Fopen(SafeUtf8Value::op_deref(&raw mut file_name), c"wb".as_ptr());
            if file.is_null() {
                ThrowError_19(isolate, c"Error opening file".as_ptr() as *const [i8; 19]);
                return;
            }
            let mut data = std::ptr::null_mut::<rt::c_void>();
            let mut length: usize = 0;
            if Value::IsArrayBuffer(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1))) {
                let buffer = Local_ArrayBuffer::Cast_Value(FunctionCallbackInfo_Value::op_index(info, 1));
                length = ArrayBufferBase::ByteLength(
                    Local_ArrayBuffer::op_arrow(&raw const buffer) as *const ArrayBufferBase
                );
                data = ArrayBufferBase::Data(Local_ArrayBuffer::op_arrow(&raw const buffer) as *const ArrayBufferBase);
            } else {
                let buffer_view = Local_ArrayBufferView::Cast_Value(FunctionCallbackInfo_Value::op_index(info, 1));
                length = ArrayBufferView::ByteLength(Local_ArrayBufferView::op_arrow(&raw const buffer_view));
                data = (ArrayBufferBase::Data(Local_ArrayBufferBase::op_arrow(&ArrayBufferView::GetBuffer(
                    Local_ArrayBufferView::op_arrow(&raw const buffer_view),
                ))) as *mut u8)
                    .add(ArrayBufferView::ByteOffset(Local_ArrayBufferView::op_arrow(&raw const buffer_view)))
                    as *mut rt::c_void;
            }
            fwrite(data, 1, length, file);
        } else {
            file = Fopen(SafeUtf8Value::op_deref(&raw mut file_name), c"w".as_ptr());
            if file.is_null() {
                ThrowError_19(isolate, c"Error opening file".as_ptr() as *const [i8; 19]);
                return;
            }
            WriteToFile(file, info, 1);
        }
        Fclose(file);
    }

    pub unsafe fn ReadFile(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let mut file_name = rt::room!(SafeUtf8Value);
        SafeUtf8Value::ctor(&raw mut file_name, isolate, FunctionCallbackInfo_Value::op_index(info, 0));
        let _file_name = rt::guard(&raw mut file_name);
        if !SafeUtf8Value::to_bool(&raw const file_name) {
            return;
        }
        if FunctionCallbackInfo_Value::Length(info) == 2 {
            let mut format = rt::room!(SafeUtf8Value);
            SafeUtf8Value::ctor(&raw mut format, isolate, FunctionCallbackInfo_Value::op_index(info, 1));
            let _format = rt::guard(&raw mut format);
            if !SafeUtf8Value::to_bool(&raw const format) {
                return;
            }
            if strcmp(SafeUtf8Value::op_deref(&raw mut format), c"binary".as_ptr()) == 0 {
                Self::ReadBuffer(info);
                return;
            }
        }
        let mut source = Local_String_::new();
        if !MaybeLocal_String_::ToLocal_String_(
            &Self::ReadFile_Isolate_ptr(isolate, SafeUtf8Value::op_deref(&raw mut file_name), true),
            &raw mut source,
        ) {
            return;
        }
        ReturnValue_Value::Set_String_(&mut FunctionCallbackInfo_Value::GetReturnValue(info), source);
    }

    pub unsafe fn CreateWasmMemoryMapDescriptor(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        rt::check!((*v8_flags.p()).wasm_memory_control.to_bool(), V8_Fatal, c"i::v8_flags.wasm_memory_control");
        let mut file_name = rt::room!(SafeUtf8Value);
        SafeUtf8Value::ctor(&raw mut file_name, isolate, FunctionCallbackInfo_Value::op_index(info, 0));
        let _file_name = rt::guard(&raw mut file_name);
        if !SafeUtf8Value::to_bool(&raw const file_name) {
            return;
        }
        let file_descriptor = open64_a3272(SafeUtf8Value::op_deref(&raw mut file_name), 2);
        let wasm_fd = file_descriptor;
        ReturnValue_Value::Set_WasmMemoryMapDescriptor(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            WasmMemoryMapDescriptor::New(isolate, wasm_fd),
        );
    }

    pub unsafe fn ReadFromStdin(isolate: *mut Isolate) -> MaybeLocal_String_ {
        rt::large!(buffer, [i8; 256]);
        let mut accumulator =
            String_::NewFromUtf8Literal_1(isolate, rt::EMPTY.as_ptr() as *const [i8; 1], new_string_type::kNormal);
        // Flush stdout before reading stdin, as stdout isn't guaranteed to be flushed
        // automatically.
        fflush(*stdout.p());
        loop {
            // Continue reading if the line ends with an escape '\\' or the line has
            // not been fully read into the buffer yet (does not end with '\n').
            // If fgets gets an error, throw and give up.
            let input: *mut i8 = fgets(buffer as *mut i8, Shell_ReadFromStdin_kBufferSize, *stdin.p());
            if ferror(*stdin.p()) != 0 {
                ThrowError_31(isolate, c"Error while reading from stdin".as_ptr() as *const [i8; 31]);
                return MaybeLocal_String_::new();
            }
            if input.is_null() {
                if String_::Length(Local_String_::op_arrow(&raw const accumulator)) == 0 {
                    return MaybeLocal_String_::new();
                }
                return MaybeLocal_String_::new_String_(accumulator);
            }
            let length = checked_cast_i32_CheckOnFailure_usize(rt::strlen(buffer as *const i8));
            if length == 0 {
                return MaybeLocal_String_::new_String_(accumulator);
            } else if *(buffer as *mut i8).offset(length.wrapping_sub(1) as isize) as u8 != b'\n' {
                accumulator = String_::Concat(
                    isolate,
                    accumulator,
                    MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                        isolate,
                        buffer as *const i8,
                        new_string_type::kNormal,
                        length,
                    )),
                );
            } else if length > 1 && *(buffer as *mut i8).offset(length.wrapping_sub(2) as isize) == 92 {
                *(buffer as *mut i8).offset(length.wrapping_sub(2) as isize) = b'\n' as i8;
                accumulator = String_::Concat(
                    isolate,
                    accumulator,
                    MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                        isolate,
                        buffer as *const i8,
                        new_string_type::kNormal,
                        length.wrapping_sub(1),
                    )),
                );
            } else {
                return MaybeLocal_String_::new_String_(String_::Concat(
                    isolate,
                    accumulator,
                    MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                        isolate,
                        buffer as *const i8,
                        new_string_type::kNormal,
                        length.wrapping_sub(1),
                    )),
                ));
            }
            if accumulator.base.base.IsEmpty() {
                ThrowError_22(isolate, c"String limit exceeded".as_ptr() as *const [i8; 22]);
                return MaybeLocal_String_::new();
            }
        }
    }
}

pub const Shell_ReadFromStdin_kBufferSize: i32 = 256;

impl Shell {
    pub unsafe fn ExecuteFile(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let mut i: i32 = 0;
        while i < FunctionCallbackInfo_Value::Length(info) {
            {
                if Isolate::IsExecutionTerminating(isolate) {
                    return;
                }
                let _handle_scope = rt::scoped(HandleScope::new(isolate));
                let mut file_name = rt::room!(SafeUtf8Value);
                SafeUtf8Value::ctor(&raw mut file_name, isolate, FunctionCallbackInfo_Value::op_index(info, i));
                let _file_name = rt::guard(&raw mut file_name);
                if !SafeUtf8Value::to_bool(&raw const file_name) {
                    return;
                }
                if !Self::ExecuteSource(
                    isolate,
                    &Shell_Source::FromFile(SafeUtf8Value::op_deref(&raw mut file_name)),
                    SafeUtf8Value::string(&raw const file_name),
                    Self::kNoReportExceptions,
                    std::ptr::null_mut::<Global_Value>(),
                ) {
                    return;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetTimeoutTask {
    pub base: Task,
    pub isolate_: *mut Isolate,
    pub context_: Global_Context,
    pub callback_: Global_Function,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetTimeoutTask_vtable {
    pub destroy: unsafe fn(*mut SetTimeoutTask),
    pub delete: unsafe fn(*mut SetTimeoutTask),
    pub Run: unsafe fn(*mut SetTimeoutTask),
}

pub static SetTimeoutTask_VTABLE: rt::Const<(rt::VTable<SetTimeoutTask_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SetTimeoutTask_vtable {
        destroy: SetTimeoutTask::dtor,
        delete: |p0| unsafe {
            SetTimeoutTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: SetTimeoutTask::Run,
    },
},));

impl SetTimeoutTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const SetTimeoutTask_VTABLE.0.0.slots as *const rt::Table;
        Global_Function::dtor(&raw mut (*this).callback_);
        Global_Context::dtor(&raw mut (*this).context_);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, context: Local_Context, callback: Local_Function) -> Self {
        let mut this = Self {
            base: Task::new(),
            isolate_: isolate,
            context_: Global_Context::new_Context(isolate, context),
            callback_: Global_Function::new_Function(isolate, callback),
        };
        this.base.vptr = &raw const SetTimeoutTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let context = PersistentBase_Context::Get(&raw const (*this).context_.base, (*this).isolate_);
        let callback = PersistentBase_Function::Get(&raw const (*this).callback_.base, (*this).isolate_);
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_MaybeLocal_Value(&mut Function::Call(
            Local_Function::op_arrow(&raw const callback),
            context,
            Local_Value::new_Primitive(Undefined((*this).isolate_)),
            0,
            std::ptr::null_mut::<Local_Value>(),
        ))];
    }
}

impl Shell {
    pub unsafe fn SetTimeout(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        ReturnValue_Value::Set_Number(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            Number::New_i32(isolate, 0),
        );
        if FunctionCallbackInfo_Value::Length(info) == 0
            || !Value::IsFunction(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            return;
        }
        let callback: Local_Function = FunctionCallbackInfo_Value::op_index(info, 0).As_Function();
        let context = Isolate::GetCurrentContext(isolate);
        TaskRunner::PostTask(
            rt::scoped(Platform::GetForegroundTaskRunner((*g_platform.p()).op_arrow(), isolate)).0.op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_SetTimeoutTask_4113(
                &mut rt::scoped(make_unique_SetTimeoutTask_8983(isolate, context, callback)).0,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_32313.p() }),
        );
    }

    pub unsafe fn GetContinuationPreservedEmbedderData(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let mut data = Isolate::GetContinuationPreservedEmbedderData(isolate);
        if !Data::IsValue(Local_Data::op_arrow(&raw const data)) {
            data = Local_Data::new_Primitive(Undefined(isolate));
        }
        ReturnValue_Value::Set_Value(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            Local_Value::Cast_Data(data),
        );
    }

    pub unsafe fn GetExtrasBindingObject(info: *const FunctionCallbackInfo_Value) {
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info));
        ReturnValue_Value::Set_Object(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            Context::GetExtrasBindingObject(Local_Context::op_arrow(&raw const context)),
        );
    }

    pub unsafe fn ReadCodeTypeAndArguments(
        info: *const FunctionCallbackInfo_Value,
        index: i32,
        code_type: *mut Shell_CodeType,
        arguments: *mut Local_Value,
    ) -> bool {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
        if FunctionCallbackInfo_Value::Length(info) > index
            && Value::IsObject(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, index)))
        {
            let object: Local_Object = FunctionCallbackInfo_Value::op_index(info, index).As_Object();
            let context = Isolate::GetCurrentContext(isolate);
            let mut value = Local_Value::new();
            if !MaybeLocal_Value::ToLocal_Value(
                &TryGetValue(isolate, context, object, c"type".as_ptr()),
                &raw mut value,
            ) {
                if crate::src::execution::isolate::Isolate::has_exception(i_isolate) {
                    return false;
                }
                *code_type = shell_code_type::kNone;
                return true;
            }
            if !Value::IsString(Local_Value::op_arrow(&raw const value)) {
                *code_type = shell_code_type::kInvalid;
                return true;
            }
            let worker_type_string = MaybeLocal_String_::ToLocalChecked(&mut Value::ToString(
                Local_Value::op_arrow(&raw const value),
                context,
            ));
            let mut str_ = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(&raw mut str_, isolate, Local_Value::new_String_(worker_type_string));
            let _str = rt::guard(&raw mut str_);
            if strcmp(c"classic".as_ptr(), String__Utf8Value::op_deref(&raw mut str_)) == 0 {
                *code_type = shell_code_type::kFileName;
            } else if strcmp(c"string".as_ptr(), String__Utf8Value::op_deref(&raw mut str_)) == 0 {
                *code_type = shell_code_type::kString;
            } else if strcmp(c"function".as_ptr(), String__Utf8Value::op_deref(&raw mut str_)) == 0 {
                *code_type = shell_code_type::kFunction;
            } else {
                *code_type = shell_code_type::kInvalid;
            }
            if !arguments.is_null() {
                if !MaybeLocal_Value::ToLocal_Value(
                    &TryGetValue(isolate, context, object, c"arguments".as_ptr()),
                    arguments,
                ) {
                    if crate::src::execution::isolate::Isolate::has_exception(i_isolate) {
                        return false;
                    }
                }
            }
        } else {
            *code_type = shell_code_type::kNone;
        }
        true
    }

    pub unsafe fn FunctionAndArgumentsToString(
        function: Local_Function,
        arguments: Local_Value,
        source: *mut Local_String_,
        isolate: *mut Isolate,
    ) -> bool {
        let context = Isolate::GetCurrentContext(isolate);
        let maybe_function_string =
            Function::FunctionProtoToString(Local_Function::op_arrow(&raw const function), context);
        let mut function_string = Local_String_::new();
        if !MaybeLocal_String_::ToLocal_String_(&raw const maybe_function_string, &raw mut function_string) {
            ThrowError_37(isolate, c"Failed to convert function to string".as_ptr() as *const [i8; 37]);
            return false;
        }
        *source = String_::NewFromUtf8Literal_2(isolate, c"(".as_ptr() as *const [i8; 2], new_string_type::kNormal);
        *source = String_::Concat(isolate, *source, function_string);
        if (*source).base.base.IsEmpty() {
            ThrowError_22(isolate, c"String limit exceeded".as_ptr() as *const [i8; 22]);
            return false;
        }
        let middle = String_::NewFromUtf8Literal_3(isolate, c")(".as_ptr() as *const [i8; 3], new_string_type::kNormal);
        *source = String_::Concat(isolate, *source, middle);
        if (*source).base.base.IsEmpty() {
            ThrowError_22(isolate, c"String limit exceeded".as_ptr() as *const [i8; 22]);
            return false;
        }
        if !arguments.base.base.IsEmpty() && !Value::IsUndefined(Local_Value::op_arrow(&raw const arguments)) {
            if !Value::IsArray(Local_Value::op_arrow(&raw const arguments)) {
                ThrowError_29(isolate, c"'arguments' must be an array".as_ptr() as *const [i8; 29]);
                return false;
            }
            let comma =
                String_::NewFromUtf8Literal_2(isolate, c",".as_ptr() as *const [i8; 2], new_string_type::kNormal);
            let array: Local_Array = arguments.As_Array();
            let mut i: u32 = 0;
            while i < Array::Length(Local_Array::op_arrow(&raw const array)) {
                if i > 0 {
                    *source = String_::Concat(isolate, *source, comma);
                    if (*source).base.base.IsEmpty() {
                        ThrowError_22(isolate, c"String limit exceeded".as_ptr() as *const [i8; 22]);
                        return false;
                    }
                }
                let maybe_argument = Object::Get(Local_Array::op_arrow(&raw const array) as *mut Object, context, i);
                let mut argument = Local_Value::new();
                if !MaybeLocal_Value::ToLocal_Value(&raw const maybe_argument, &raw mut argument) {
                    ThrowError_23(isolate, c"Failed to get argument".as_ptr() as *const [i8; 23]);
                    return false;
                }
                if !Value::IsObject(Local_Value::op_arrow(&raw const argument))
                    && !Value::IsPrimitive(Local_Value::op_arrow(&raw const argument))
                {
                    ThrowError_53(
                        isolate,
                        c"Invalid argument, must be a JSON-serializable object".as_ptr() as *const [i8; 53],
                    );
                    return false;
                }
                let mut argument_string = Local_String_::new();
                if !MaybeLocal_String_::ToLocal_String_(
                    &JSON::Stringify(context, argument, Local_String_::new()),
                    &raw mut argument_string,
                ) {
                    ThrowError_37(isolate, c"Failed to convert argument to string".as_ptr() as *const [i8; 37]);
                    return false;
                }
                *source = String_::Concat(isolate, *source, argument_string);
                if (*source).base.base.IsEmpty() {
                    ThrowError_22(isolate, c"String limit exceeded".as_ptr() as *const [i8; 22]);
                    return false;
                }
                i = i.wrapping_add(1);
            }
        }
        let suffix = String_::NewFromUtf8Literal_2(isolate, c")".as_ptr() as *const [i8; 2], new_string_type::kNormal);
        *source = String_::Concat(isolate, *source, suffix);
        if (*source).base.base.IsEmpty() {
            ThrowError_22(isolate, c"String limit exceeded".as_ptr() as *const [i8; 22]);
            return false;
        }
        true
    }

    // ReadSource() supports reading source code through `info[index]` as specified
    // by the `default_type` or an optional options bag provided in `info[index+1]`
    // (e.g. `options={type: 'code_type', arguments:[...]}`).
    pub unsafe fn ReadSource(
        info: *const FunctionCallbackInfo_Value,
        index: i32,
        default_type: Shell_CodeType,
    ) -> MaybeLocal_String_ {
        let mut code_type: Shell_CodeType = 0;
        let mut arguments = Local_Value::new();
        if !Self::ReadCodeTypeAndArguments(info, index.wrapping_add(1), &raw mut code_type, &raw mut arguments) {
            return MaybeLocal_String_::new();
        }
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let mut source = Local_String_::new();
        if code_type == shell_code_type::kNone {
            code_type = default_type;
        }
        match code_type {
            shell_code_type::kFunction => {
                if !Value::IsFunction(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, index))) {
                    return MaybeLocal_String_::new();
                }
                // Source: ( function_to_string )( params )
                if !Self::FunctionAndArgumentsToString(
                    FunctionCallbackInfo_Value::op_index(info, index).As_Function(),
                    arguments,
                    &raw mut source,
                    isolate,
                ) {
                    return MaybeLocal_String_::new();
                }
            }
            shell_code_type::kFileName => {
                if !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, index))) {
                    return MaybeLocal_String_::new();
                }
                let mut filename = rt::room!(String__Utf8Value);
                String__Utf8Value::ctor(&raw mut filename, isolate, FunctionCallbackInfo_Value::op_index(info, index));
                let _filename = rt::guard(&raw mut filename);
                if !MaybeLocal_String_::ToLocal_String_(
                    &Self::ReadFile_Isolate_ptr(isolate, String__Utf8Value::op_deref(&raw mut filename), true),
                    &raw mut source,
                ) {
                    return MaybeLocal_String_::new();
                }
            }
            shell_code_type::kString => {
                if !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, index))) {
                    return MaybeLocal_String_::new();
                }
                source = FunctionCallbackInfo_Value::op_index(info, index).As_String_();
            }
            shell_code_type::kNone | shell_code_type::kInvalid => return MaybeLocal_String_::new(),
            _ => {}
        }
        MaybeLocal_String_::new_String_(source)
    }

    pub unsafe fn WorkerNew(info: *const FunctionCallbackInfo_Value) {
        let mut isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo_Value::Length(info) < 1
            || (!Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
                && !Value::IsFunction(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0))))
        {
            ThrowError_44(isolate, c"1st argument must be a string or a function".as_ptr() as *const [i8; 44]);
            return;
        }
        let mut source = Local_String_::new();
        if !MaybeLocal_String_::ToLocal_String_(&Self::ReadSource(info, 0, shell_code_type::kFileName), &raw mut source)
        {
            if crate::src::execution::isolate::Isolate::has_exception(
                isolate as *mut crate::src::execution::isolate::Isolate,
            ) {
                return;
            }
            ThrowError_17(isolate, c"Invalid argument".as_ptr() as *const [i8; 17]);
            return;
        }
        if !FunctionCallbackInfo_Value::IsConstructCall(info) {
            ThrowError_36(isolate, c"Worker must be constructed with new".as_ptr() as *const [i8; 36]);
            return;
        }
        // Initialize the embedder field to 0; if we return early without
        // creating a new Worker (because the main thread is terminating) we can
        // early-out from the instance calls.
        Object::SetInternalField(
            Local_Object::op_arrow(&FunctionCallbackInfo_Value::This(info)),
            0,
            Local_Data::new_Integer(Integer::New(isolate, 0)),
        );
        {
            // Don't allow workers to create more workers if the main thread
            // is waiting for existing running workers to terminate.
            let mut lock_guard = rt::room!(ParkedMutexGuard);
            ParkedMutexGuard::ctor_LocalIsolate_ptr(
                &raw mut lock_guard,
                crate::src::execution::isolate::Isolate::main_thread_local_isolate(
                    isolate as *mut crate::src::execution::isolate::Isolate,
                ),
                LazyMutex::Pointer(Shell_workers_mutex_.p()),
            );
            let _lock_guard = rt::guard(&raw mut lock_guard);
            if !*Shell_allow_new_workers_.p() {
                return;
            }
            let mut script = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(&raw mut script, isolate, Local_Value::new_String_(source));
            let _script = rt::guard(&raw mut script);
            if String__Utf8Value::op_deref(&raw mut script).is_null()
                || String__Utf8Value::length(&raw const script) > String_::kMaxLength as usize
            {
                ThrowError_24(isolate, c"Can't get worker script".as_ptr() as *const [i8; 24]);
                return;
            }
            // The C++ worker object's lifetime is shared between the
            // CppGCManaged<Worker> object on the heap, which the JavaScript object
            // points to, and an internal std::shared_ptr in the worker thread itself.
            let mut worker = make_shared_Worker_Isolate_ptr_ref_i8_ptr_0(
                &raw mut isolate,
                &mut String__Utf8Value::op_deref(&raw mut script),
            );
            let _worker = rt::guard(&raw mut worker);
            let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
            let kWorkerSizeEstimate = (4i32 * 1024 * 1024) as usize;
            let managed = DirectHandle_Object::new_CppGCManaged_Worker(CppGCManaged_Worker::Create(
                i_isolate,
                kWorkerSizeEstimate,
                shared_ptr_Worker::__Cr_new_shared_ptr_Worker_ref_a6a9a(worker),
                allocation_type::kYoung,
            ));
            Object::SetInternalField(
                Local_Object::op_arrow(&FunctionCallbackInfo_Value::This(info)),
                0,
                Local_Data::new_Value(Utils::ToLocal_DirectHandle_Object(managed)),
            );
            let priority: Thread_Priority = if (*Shell_options.p()).apply_priority.to_bool() {
                thread_priority::kUserBlocking
            } else {
                thread_priority::kDefault
            };
            if !Worker::StartWorkerThread(
                isolate,
                shared_ptr_Worker::__Cr_new_shared_ptr_Worker_ref_a6a9a(worker),
                priority,
            ) {
                ThrowError_19(isolate, c"Can't start thread".as_ptr() as *const [i8; 19]);
                return;
            }
            PerIsolateData::RegisterWorker(
                PerIsolateData::Get(isolate),
                shared_ptr_Worker::__Cr_new_shared_ptr_Worker_ref_a6a9a(worker),
            );
        }
    }

    pub unsafe fn WorkerPostMessage(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo_Value::Length(info) < 1 {
            ThrowError_17(isolate, c"Invalid argument".as_ptr() as *const [i8; 17]);
            return;
        }
        let mut worker = GetWorkerFromInternalField(isolate, FunctionCallbackInfo_Value::This(info));
        let _worker = rt::guard(&raw mut worker);
        if !CppGCManaged_Worker_Ptr::to_bool(&raw const worker) {
            return;
        }
        let message = FunctionCallbackInfo_Value::op_index(info, 0);
        let transfer: Local_Value = if FunctionCallbackInfo_Value::Length(info) >= 2 {
            FunctionCallbackInfo_Value::op_index(info, 1)
        } else {
            Undefined(isolate).As_Value()
        };
        let mut data = Self::SerializeValue(isolate, message, transfer);
        let _data = rt::guard(&raw mut data);
        if data.to_bool() {
            Worker::PostMessage(
                CppGCManaged_Worker_Ptr::op_arrow(&raw mut worker),
                unique_ptr_SerializationData::new(&raw mut data),
            );
        }
    }

    pub unsafe fn WorkerGetMessage(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut worker = GetWorkerFromInternalField(isolate, FunctionCallbackInfo_Value::This(info));
        let _worker = rt::guard(&raw mut worker);
        if !CppGCManaged_Worker_Ptr::to_bool(&raw const worker) {
            return;
        }
        let mut data = Worker::GetMessage(CppGCManaged_Worker_Ptr::op_arrow(&raw mut worker), isolate);
        let _data = rt::guard(&raw mut data);
        if data.to_bool() {
            let mut value = Local_Value::new();
            if MaybeLocal_Value::ToLocal_Value(
                &Self::DeserializeValue(isolate, unique_ptr_SerializationData::new(&raw mut data)),
                &raw mut value,
            ) {
                ReturnValue_Value::Set_Value(&mut FunctionCallbackInfo_Value::GetReturnValue(info), value);
            }
        }
    }
}

// Task processing one onmessage event received from a Worker.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnMessageFromWorkerTask {
    pub base: Task,
    pub isolate_: *mut Isolate,
    pub context_: Global_Context,
    pub callback_: Global_Value,
    pub data_: unique_ptr_SerializationData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnMessageFromWorkerTask_vtable {
    pub destroy: unsafe fn(*mut OnMessageFromWorkerTask),
    pub delete: unsafe fn(*mut OnMessageFromWorkerTask),
    pub Run: unsafe fn(*mut OnMessageFromWorkerTask),
}

pub static OnMessageFromWorkerTask_VTABLE: rt::Const<(rt::VTable<OnMessageFromWorkerTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OnMessageFromWorkerTask_vtable {
            destroy: OnMessageFromWorkerTask::dtor,
            delete: |p0| unsafe {
                OnMessageFromWorkerTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: OnMessageFromWorkerTask::Run,
        },
    },));

impl OnMessageFromWorkerTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const OnMessageFromWorkerTask_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_SerializationData::dtor(&raw mut (*this).data_);
        Global_Value::dtor(&raw mut (*this).callback_);
        Global_Context::dtor(&raw mut (*this).context_);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        context: Local_Context,
        callback: Local_Value,
        mut data: unique_ptr_SerializationData,
    ) -> Self {
        let _data = rt::guard(&raw mut data);
        let mut this = Self {
            base: Task::new(),
            isolate_: isolate,
            context_: Global_Context::new_Context(isolate, context),
            callback_: Global_Value::new_Value(isolate, callback),
            data_: unique_ptr_SerializationData::new(&raw mut data),
        };
        this.base.vptr = &raw const OnMessageFromWorkerTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let context = PersistentBase_Context::Get(&raw const (*this).context_.base, (*this).isolate_);
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        let mut microtasks_scope = rt::room!(MicrotasksScope);
        MicrotasksScope::ctor(&raw mut microtasks_scope, context, MicrotasksScope::kDoNotRunMicrotasks);
        let _microtasks_scope = rt::guard(&raw mut microtasks_scope);
        let global = Context::Global(Local_Context::op_arrow(&raw const context));
        // Get the message handler.
        let onmessage = PersistentBase_Value::Get(&raw const (*this).callback_.base, (*this).isolate_);
        if !Value::IsFunction(Local_Value::op_arrow(&raw const onmessage)) {
            return;
        }
        let onmessage_fun: Local_Function = onmessage.As_Function();
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, (*this).isolate_);
        let _try_catch = rt::guard(&raw mut try_catch);
        TryCatch::SetVerbose(&raw mut try_catch, true);
        let mut value = Local_Value::new();
        if MaybeLocal_Value::ToLocal_Value(
            &Shell::DeserializeValue((*this).isolate_, unique_ptr_SerializationData::new(&raw mut (*this).data_)),
            &raw mut value,
        ) {
            let event = Object::New((*this).isolate_);
            Maybe_bool::ToChecked(&Object::CreateDataProperty_Local_Name(
                Local_Object::op_arrow(&raw const event),
                context,
                Local_Name::new_String_(String_::NewFromUtf8Literal_5(
                    (*this).isolate_,
                    c"data".as_ptr() as *const [i8; 5],
                    new_string_type::kInternalized,
                )),
                value,
            ));
            let mut argv: [Local_Value; 1] = [Local_Value::new_Object(event)];
            let result = Function::Call(
                Local_Function::op_arrow(&raw const onmessage_fun),
                context,
                Local_Value::new_Object(global),
                1,
                &raw mut argv as *mut Local_Value,
            );
        }
    }
}

// Check, on the main thread, whether a worker has any enqueued any message
// events. Workers post this task when posting a message, instead of posting
// OnMessageFromWorkerTask directly, to avoid races between message posting
// and onmessage subscription.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckMessageFromWorkerTask {
    pub base: Task,
    pub isolate_: *mut Isolate,
    pub worker_: shared_ptr_Worker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckMessageFromWorkerTask_vtable {
    pub destroy: unsafe fn(*mut CheckMessageFromWorkerTask),
    pub delete: unsafe fn(*mut CheckMessageFromWorkerTask),
    pub Run: unsafe fn(*mut CheckMessageFromWorkerTask),
}

pub static CheckMessageFromWorkerTask_VTABLE: rt::Const<(rt::VTable<CheckMessageFromWorkerTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CheckMessageFromWorkerTask_vtable {
            destroy: CheckMessageFromWorkerTask::dtor,
            delete: |p0| unsafe {
                CheckMessageFromWorkerTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: CheckMessageFromWorkerTask::Run,
        },
    },));

impl CheckMessageFromWorkerTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const CheckMessageFromWorkerTask_VTABLE.0.0.slots as *const rt::Table;
        shared_ptr_Worker::dtor(&raw mut (*this).worker_);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, mut worker: shared_ptr_Worker) -> Self {
        let _worker = rt::guard(&raw mut worker);
        let mut this = Self {
            base: Task::new(),
            isolate_: isolate,
            worker_: shared_ptr_Worker::__Cr_new_shared_ptr_Worker_ref_850fd(&raw mut worker),
        };
        this.base.vptr = &raw const CheckMessageFromWorkerTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        // Get the callback for onmessage events from this worker. It's important to
        // do this here, and not in OnMessageFromWorkerTask, because we may get a
        // CleanUpWorkerTask scheduled before the posted OnMessageFromWorkerTask
        // executes, which will
        let callback_pair =
            PerIsolateData::GetWorkerOnMessage(PerIsolateData::Get((*this).isolate_), &raw const (*this).worker_);
        // Bail out if there's no callback -- leave the message queue untouched so
        // that we don't lose the messages and can read them with GetMessage later.
        // This is slightly different to browser behaviour, where events can be
        // missed, but it's helpful for d8's GetMessage behaviour.
        if callback_pair.second.base.base.IsEmpty() {
            return;
        }
        let mut result = unique_ptr_SerializationData::new_1528();
        let _result = rt::guard(&raw mut result);
        while (*unique_ptr_SerializationData::op_assign(
            &raw mut result,
            &mut rt::scoped(Worker::TryGetMessage((*this).worker_.op_arrow())).0,
        ))
        .to_bool()
        {
            // Each onmessage callback call is posted as a separate task.
            TaskRunner::PostTask(
                rt::scoped(Platform::GetForegroundTaskRunner((*g_platform.p()).op_arrow(), (*this).isolate_))
                    .0
                    .op_arrow(),
                __Cr_unique_ptr_Task_abff1::new_a034(
                    &mut rt::scoped(make_unique_bc28(
                        (*this).isolate_,
                        callback_pair.first,
                        callback_pair.second,
                        &raw mut result,
                    ))
                    .0,
                ),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7ca75.p() }),
            );
        }
    }
}

// Unregister the given isolate from message events from the given worker.
// This must be done before the isolate or worker are destroyed, so that the
// global handles for context and callback are cleaned up correctly -- thus the
// event loop blocks until all workers are unregistered.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CleanUpWorkerTask {
    pub base: Task,
    pub isolate_: *mut Isolate,
    pub worker_: shared_ptr_Worker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CleanUpWorkerTask_vtable {
    pub destroy: unsafe fn(*mut CleanUpWorkerTask),
    pub delete: unsafe fn(*mut CleanUpWorkerTask),
    pub Run: unsafe fn(*mut CleanUpWorkerTask),
}

pub static CleanUpWorkerTask_VTABLE: rt::Const<(rt::VTable<CleanUpWorkerTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CleanUpWorkerTask_vtable {
            destroy: CleanUpWorkerTask::dtor,
            delete: |p0| unsafe {
                CleanUpWorkerTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: CleanUpWorkerTask::Run,
        },
    },));

impl CleanUpWorkerTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const CleanUpWorkerTask_VTABLE.0.0.slots as *const rt::Table;
        shared_ptr_Worker::dtor(&raw mut (*this).worker_);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, mut worker: shared_ptr_Worker) -> Self {
        let _worker = rt::guard(&raw mut worker);
        let mut this = Self {
            base: Task::new(),
            isolate_: isolate,
            worker_: shared_ptr_Worker::__Cr_new_shared_ptr_Worker_ref_850fd(&raw mut worker),
        };
        this.base.vptr = &raw const CleanUpWorkerTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        PerIsolateData::UnregisterWorker(PerIsolateData::Get((*this).isolate_), &raw const (*this).worker_);
    }
}

impl Shell {
    pub unsafe fn WorkerOnMessageGetter(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut worker = GetWorkerFromInternalField(isolate, FunctionCallbackInfo_Value::This(info));
        let _worker = rt::guard(&raw mut worker);
        if !CppGCManaged_Worker_Ptr::to_bool(&raw const worker) {
            return;
        }
        let callback = PerIsolateData::GetWorkerOnMessage(
            PerIsolateData::Get(isolate),
            &rt::scoped(CppGCManaged_Worker_Ptr::as_shared_ptr(&raw mut worker)).0,
        )
        .second;
        if !callback.base.base.IsEmpty() {
            ReturnValue_Value::Set_Function(&mut FunctionCallbackInfo_Value::GetReturnValue(info), callback);
        }
    }

    pub unsafe fn WorkerOnMessageSetter(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo_Value::Length(info) < 1 {
            ThrowError_17(isolate, c"Invalid argument".as_ptr() as *const [i8; 17]);
            return;
        }
        let mut worker = GetWorkerFromInternalField(isolate, FunctionCallbackInfo_Value::This(info));
        let _worker = rt::guard(&raw mut worker);
        if !CppGCManaged_Worker_Ptr::to_bool(&raw const worker) {
            return;
        }
        let callback = FunctionCallbackInfo_Value::op_index(info, 0);
        if !Value::IsFunction(Local_Value::op_arrow(&raw const callback)) {
            return;
        }
        PerIsolateData::SubscribeWorkerOnMessage(
            PerIsolateData::Get(isolate),
            &rt::scoped(CppGCManaged_Worker_Ptr::as_shared_ptr(&raw mut worker)).0,
            Isolate::GetCurrentContext(isolate),
            Local_Function::Cast_Value(callback),
        );
    }

    pub unsafe fn WorkerTerminate(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut worker = GetWorkerFromInternalField(isolate, FunctionCallbackInfo_Value::This(info));
        let _worker = rt::guard(&raw mut worker);
        if !CppGCManaged_Worker_Ptr::to_bool(&raw const worker) {
            return;
        }
        Worker::Terminate(CppGCManaged_Worker_Ptr::op_arrow(&raw mut worker));
    }

    pub unsafe fn WorkerTerminateAndWait(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut worker = GetWorkerFromInternalField(isolate, FunctionCallbackInfo_Value::This(info));
        let _worker = rt::guard(&raw mut worker);
        if !CppGCManaged_Worker_Ptr::to_bool(&raw const worker) {
            return;
        }
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_c3bc4(
            crate::src::execution::isolate::Isolate::main_thread_local_isolate(
                isolate as *mut crate::src::execution::isolate::Isolate,
            ),
            Shell_WorkerTerminateAndWait_Lambda { worker: CppGCManaged_Worker_Ptr::new_Ptr_ref(&raw mut worker) },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell_WorkerTerminateAndWait_Lambda {
    pub worker: CppGCManaged_Worker_Ptr,
}

impl rt::Destroy for Shell_WorkerTerminateAndWait_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut Shell_WorkerTerminateAndWait_Lambda) {
        Shell_WorkerTerminateAndWait_Lambda::dtor(this)
    }
}

impl Shell_WorkerTerminateAndWait_Lambda {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { worker: CppGCManaged_Worker_Ptr::new_Ptr_ref(&raw mut (*p1).worker) }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, parked: *const ParkedScope) {
        Worker::TerminateAndWaitForThread(CppGCManaged_Worker_Ptr::op_arrow(&raw mut (*this).worker), parked);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppGCManaged_Worker_Ptr::dtor(&raw mut (*this).worker); }
}

impl Shell {
    pub unsafe fn QuitOnce(info: *mut FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let exit_code: i32 = Value::Int32Value(
            Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)),
            Isolate::GetCurrentContext(isolate),
        )
        .FromMaybe(&0);
        Self::ResetOnProfileEndListener(isolate);
        // As we exit the process anyway, we do not dispose the platform and other
        // global data and manually unlock to quell DCHECKs. Other isolates might
        // still be running, so disposing here can cause them to crash.
        let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
        if ThreadManager::IsLockedByCurrentThread(crate::src::execution::isolate::Isolate::thread_manager(i_isolate)) {
            ThreadManager::Unlock(crate::src::execution::isolate::Isolate::thread_manager(i_isolate));
        }
        // When disposing the shared space isolate, the workers (client isolates) need
        // to be terminated first.
        if crate::src::execution::isolate::Isolate::is_shared_space_isolate(i_isolate) {
            LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_c31a7(
                crate::src::execution::isolate::Isolate::main_thread_local_isolate(i_isolate),
                Shell_QuitOnce_Lambda { _empty: 0 },
            );
        }
        // Reset thread-locals here only after stopping workers. They are still used
        // e.g. during heap verification in shared GCs.
        Isolate::Exit(isolate);
        Self::OnExit(isolate, false);
        OS::ExitProcess(exit_code)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell_QuitOnce_Lambda {
    pub _empty: u8,
}

impl Shell_QuitOnce_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) { Shell::WaitForRunningWorkers(parked); }
}

pub unsafe fn SkipTerminationForFuzzing() -> bool {
    // Triggering termination from JS can cause some non-determinism thus we
    // skip it for correctness fuzzing.
    if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
        return true;
    }
    // Termination also currently breaks Fuzzilli's REPRL mechanism as the
    // scheduled termination will prevent the next testcase sent by Fuzzilli from
    // being processed. This will in turn desynchronize the communication
    // between d8 and Fuzzilli, leading to a crash.
    if *fuzzilli_reprl.p() {
        return true;
    }
    // --bundle-reprl runs the parts of a bundle in the same way as REPRL runs
    // testcases, so it skips termination too.
    if (*Shell_options.p()).bundle_reprl.to_bool() {
        return true;
    }
    false
}

impl Shell {
    pub unsafe fn TerminateNow(info: *const FunctionCallbackInfo_Value) {
        if SkipTerminationForFuzzing() {
            return;
        }
        let v8_isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        if !Isolate::IsExecutionTerminating(v8_isolate) {
            // Force a termination exception for immediate termination.
            let i_isolate = v8_isolate as *mut crate::src::execution::isolate::Isolate;
            crate::src::execution::isolate::Isolate::TerminateExecution(i_isolate);
        }
    }

    pub unsafe fn ScheduleTermination(info: *const FunctionCallbackInfo_Value) {
        if SkipTerminationForFuzzing() {
            return;
        }
        let v8_isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        // Schedule a termination request, handled by an interrupt later.
        if !Isolate::IsExecutionTerminating(v8_isolate) {
            Isolate::TerminateExecution(v8_isolate);
        }
    }

    pub unsafe fn Quit(info: *const FunctionCallbackInfo_Value) {
        CallOnce_FunctionCallbackInfo_Value_ptr(
            Shell_quit_once_.p(),
            Some(Self::QuitOnce),
            info as *mut FunctionCallbackInfo_Value,
        );
    }

    pub unsafe fn Version(info: *const FunctionCallbackInfo_Value) {
        ReturnValue_Value::Set_String_(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                FunctionCallbackInfo_Value::GetIsolate(info),
                crate::include::v8_initialization::V8::GetVersion(),
                new_string_type::kNormal,
                -1,
            )),
        );
    }

    pub unsafe fn ReportException_Local_Message(
        isolate: *mut Isolate,
        message: Local_Message,
        exception_obj: Local_Value,
    ) {
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut context = Isolate::GetCurrentContext(isolate);
        let mut context_scope = optional_Scope::new();
        let _context_scope = rt::guard(&raw mut context_scope);
        if context.base.base.IsEmpty() {
            context = Local_Context::New_PersistentBase_Context_ref(
                isolate,
                Shell_evaluation_context_.p() as *const PersistentBase_Context,
            );
            optional_Scope::emplace_Local_Context_ref_0(&raw mut context_scope, &raw mut context);
        }
        // Exception reporting shouldn't recursively trigger exception reporting, so
        // wrap in a TryCatch.
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        TryCatch::SetVerbose(&raw mut try_catch, false);
        // Light-weight onerror event handling, similar to that in
        // https://html.spec.whatwg.org/multipage/webappapis.html#report-an-exception
        //
        // TODO(leszeks): Really onerror should be an accessor that sets a proper
        // event handler, add this if we ever actually need it.
        let onerror_name =
            String_::NewFromUtf8Literal_8(isolate, c"onerror".as_ptr() as *const [i8; 8], new_string_type::kNormal);
        let mut onerror = Local_Value::new();
        if MaybeLocal_Value::ToLocal_Value(
            &Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
                context,
                Local_Value::new_String_(onerror_name),
            ),
            &raw mut onerror,
        ) && Value::IsFunction(Local_Value::op_arrow(&raw const onerror))
        {
            let fun = Local_Function::Cast_Value(onerror);
            let mut message_val = Local_Value::new_Primitive(Undefined(isolate));
            let mut source_val = Local_Value::new_Primitive(Undefined(isolate));
            let mut lineno_val = Local_Value::new_Primitive(Undefined(isolate));
            let mut colno_val = Local_Value::new_Primitive(Undefined(isolate));
            if !message.base.base.IsEmpty() {
                message_val = Local_Value::new_String_(Message::Get(Local_Message::op_arrow(&raw const message)));
                source_val =
                    ScriptOrigin::ResourceName(&Message::GetScriptOrigin(Local_Message::op_arrow(&raw const message)));
                lineno_val = Local_Value::new_Integer(Integer::New(
                    isolate,
                    Message::GetLineNumber(Local_Message::op_arrow(&raw const message), context).FromMaybe(&0),
                ));
                colno_val = Local_Value::new_Integer(Integer::New(
                    isolate,
                    Message::GetStartColumn_Local_Context(Local_Message::op_arrow(&raw const message), context)
                        .FromMaybe(&0)
                        .wrapping_add(1),
                ));
            }
            let mut args: [Local_Value; 5] = [message_val, source_val, lineno_val, colno_val, exception_obj];
            let mut result = Local_Value::new();
            if MaybeLocal_Value::ToLocal_Value(
                &Function::Call(
                    Local_Function::op_arrow(&raw const fun),
                    context,
                    Local_Value::new_Object(Context::Global(Local_Context::op_arrow(&raw const context))),
                    5,
                    &raw mut args as *mut Local_Value,
                ),
                &raw mut result,
            ) {
                if Value::IsTrue(Local_Value::op_arrow(&raw const result)) {
                    return;
                }
            }
        }
        if Isolate::IsExecutionTerminating(isolate) {
            return;
        }
        // Converts a V8 value to a C string.
        let ToCString = Shell_ReportException_Lambda { _empty: 0 };
        // Stringify the exception explicitly. Constructing the Utf8Value below would
        // do this implicitly, but exception_obj may carry a user toString that
        // terminates execution (or throws); doing it here lets us bail before
        // re-entering V8 for the message conversions further down.
        let mut exception_str = Local_String_::new();
        if !MaybeLocal_String_::ToLocal_String_(
            &Value::ToString(Local_Value::op_arrow(&raw const exception_obj), context),
            &raw mut exception_str,
        ) {
            return;
        }
        let mut exception = rt::room!(String__Utf8Value);
        String__Utf8Value::ctor(&raw mut exception, isolate, Local_Value::new_String_(exception_str));
        let _exception = rt::guard(&raw mut exception);
        let exception_string = Shell_ReportException_Lambda::call(&raw const ToCString, &raw const exception);
        if message.base.base.IsEmpty() {
            // V8 didn't provide any extra information about this error; just
            // print the exception.
            rt::printf(c"%s\n".as_ptr(), rt::va!(exception_string));
        } else if ScriptOrigin::Options(&Message::GetScriptOrigin(Local_Message::op_arrow(&raw const message))).IsWasm()
        {
            // Print wasm-function[(function index)]:(offset): (message).
            let function_index = Message::GetWasmFunctionIndex(Local_Message::op_arrow(&raw const message));
            let offset = Maybe_i32::FromJust(&mut Message::GetStartColumn_Local_Context(
                Local_Message::op_arrow(&raw const message),
                context,
            ));
            rt::printf(c"wasm-function[%d]:0x%x: %s\n".as_ptr(), rt::va!(function_index, offset, exception_string));
        } else {
            // Print (filename):(line number): (message).
            let mut filename = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(
                &raw mut filename,
                isolate,
                ScriptOrigin::ResourceName(&Message::GetScriptOrigin(Local_Message::op_arrow(&raw const message))),
            );
            let _filename = rt::guard(&raw mut filename);
            let filename_string = Shell_ReportException_Lambda::call(&raw const ToCString, &raw const filename);
            let linenum: i32 =
                Message::GetLineNumber(Local_Message::op_arrow(&raw const message), context).FromMaybe(&-1);
            rt::printf(c"%s:%i: %s\n".as_ptr(), rt::va!(filename_string, linenum, exception_string));
            let mut sourceline = Local_String_::new();
            if MaybeLocal_String_::ToLocal_String_(
                &Message::GetSourceLine(Local_Message::op_arrow(&raw const message), context),
                &raw mut sourceline,
            ) {
                // Print line of source code.
                let mut sourcelinevalue = rt::room!(String__Utf8Value);
                String__Utf8Value::ctor(&raw mut sourcelinevalue, isolate, Local_Value::new_String_(sourceline));
                let _sourcelinevalue = rt::guard(&raw mut sourcelinevalue);
                let sourceline_string =
                    Shell_ReportException_Lambda::call(&raw const ToCString, &raw const sourcelinevalue);
                rt::printf(c"%s\n".as_ptr(), rt::va!(sourceline_string));
                // Print wavy underline (GetUnderline is deprecated).
                let start = Maybe_i32::FromJust(&mut Message::GetStartColumn_Local_Context(
                    Local_Message::op_arrow(&raw const message),
                    context,
                ));
                for _ in 0..start {
                    rt::printf(c" ".as_ptr(), rt::va!());
                }
                let end = Maybe_i32::FromJust(&mut Message::GetEndColumn_Local_Context(
                    Local_Message::op_arrow(&raw const message),
                    context,
                ));
                for _ in start..end {
                    rt::printf(c"^".as_ptr(), rt::va!());
                }
                rt::printf(c"\n".as_ptr(), rt::va!());
            }
        }
        let mut stack_trace_string = Local_Value::new();
        if MaybeLocal_Value::ToLocal_Value(
            &TryCatch::StackTrace_Local_Value(context, exception_obj),
            &raw mut stack_trace_string,
        ) && Value::IsString(Local_Value::op_arrow(&raw const stack_trace_string))
        {
            let mut stack_trace = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(
                &raw mut stack_trace,
                isolate,
                Local_Value::new_String_(stack_trace_string.As_String_()),
            );
            let _stack_trace = rt::guard(&raw mut stack_trace);
            rt::printf(
                c"%s\n".as_ptr(),
                rt::va!(Shell_ReportException_Lambda::call(&raw const ToCString, &raw const stack_trace)),
            );
        }
        rt::printf(c"\n".as_ptr(), rt::va!());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell_ReportException_Lambda {
    pub _empty: u8,
}

impl Shell_ReportException_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const String__Utf8Value) -> *const i8 {
        if !String__Utf8Value::op_deref_const(value).is_null() {
            String__Utf8Value::op_deref_const(value)
        } else {
            c"<string conversion failed>".as_ptr()
        }
    }
}

impl Shell {
    pub unsafe fn ReportException(isolate: *mut Isolate, try_catch: *const TryCatch) {
        if Isolate::IsExecutionTerminating(isolate) {
            rt::printf(c"Got Execution Termination Exception\n".as_ptr(), rt::va!());
        } else {
            Self::ReportException_Local_Message(isolate, TryCatch::Message(try_catch), TryCatch::Exception(try_catch));
        }
    }
}

impl Counter {
    pub unsafe fn Bind(this: *mut Self, name: *const i8, is_histogram: bool) {
        OS::StrNCpy(&raw mut (*this).name_ as *mut i8, Self::kMaxNameSize as usize, name, Self::kMaxNameSize as usize);
        // Explicitly null-terminate, in case {name} is longer than {kMaxNameSize}.
        (*this).name_[63] = 0;
        (*this).is_histogram_ = is_histogram;
    }

    pub unsafe fn AddSample(this: *mut Self, sample: i32) {
        __atomic_base_i32_1::fetch_add(&raw mut (*this).count_.base, 1, memory_order_relaxed);
        __atomic_base_i32_1::fetch_add(&raw mut (*this).sample_total_.base, sample, memory_order_relaxed);
    }
}

impl CounterCollection {
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(&raw mut (*this).counters_ as *mut Counter, 512usize, |e_1| *e_1 = Counter::new());
        (*this).magic_number_ = 0xDEADFACE;
        (*this).max_counters_ = Self::kMaxCounters;
        (*this).max_name_size_ = Counter::kMaxNameSize as u32;
        (*this).counters_in_use_ = 0;
    }

    pub unsafe fn GetNextCounter(this: *mut Self) -> *mut Counter {
        if (*this).counters_in_use_ == Self::kMaxCounters {
            return std::ptr::null_mut::<Counter>();
        }
        let v_1 = (*this).counters_in_use_;
        (*this).counters_in_use_ = v_1.wrapping_add(1);
        (&raw mut (*this).counters_ as *mut Counter).offset(v_1 as isize)
    }
}

impl Shell {
    pub unsafe fn MapCounters(isolate: *mut Isolate, name: *const i8) {
        *Shell_counters_file_.p() = OS_MemoryMappedFile::create(
            name,
            size_of::<CounterCollection>(),
            Shell_local_counters_.p() as *mut rt::c_void,
        );
        let memory: *mut rt::c_void = if (*Shell_counters_file_.p()).is_null() {
            std::ptr::null_mut::<rt::c_void>()
        } else {
            let this_1 = *Shell_counters_file_.p() as *const OS_MemoryMappedFile;
            PosixMemoryMappedFile::memory(this_1 as *const PosixMemoryMappedFile)
        };
        if memory.is_null() {
            rt::printf(c"Could not map counters file %s\n".as_ptr(), rt::va!(name));
            OS::ExitProcess(1);
        }
        *Shell_counters_.p() = memory as *mut CounterCollection;
    }

    pub unsafe fn GetCounter(name: *const i8, is_histogram: bool) -> *mut Counter {
        let mut counter: *mut Counter = std::ptr::null_mut::<Counter>();
        {
            let _mutex_guard = rt::scoped(MutexGuard::new(Shell_counter_mutex_.p()));
            let map_entry: __hash_map_iterator_a77a = {
                rt::temp!(t_1, string);
                unordered_map_string_Counter_ptr::find(*Shell_counter_map_.p(), {
                    string::ctor_0(t_1.p(), name, rt::zeroed!(allocator_i8));
                    t_1.live()
                })
            };
            if !crate::src::d8::copies::lib::unordered_map::op_eq(
                map_entry,
                unordered_map_string_Counter_ptr::end(*Shell_counter_map_.p()),
            ) {
                counter = (*map_entry.op_arrow()).second;
            }
        }
        if counter.is_null() {
            let _mutex_guard_2 = rt::scoped(MutexGuard::new(Shell_counter_mutex_.p()));
            {
                rt::temp!(t_2, string);
                counter = *unordered_map_string_Counter_ptr::op_index(*Shell_counter_map_.p(), {
                    string::ctor_0(t_2.p(), name, rt::zeroed!(allocator_i8));
                    t_2.live()
                });
            }
            if counter.is_null() {
                counter = CounterCollection::GetNextCounter(*Shell_counters_.p());
                if counter.is_null() {
                    // Too many counters.
                    return std::ptr::null_mut::<Counter>();
                }
                {
                    rt::temp!(t_3, string);
                    *unordered_map_string_Counter_ptr::op_index(*Shell_counter_map_.p(), {
                        string::ctor_0(t_3.p(), name, rt::zeroed!(allocator_i8));
                        t_3.live()
                    }) = counter;
                }
                Counter::Bind(counter, name, is_histogram);
            }
        }
        counter
    }

    pub unsafe fn LookupCounter(name: *const i8) -> *mut i32 {
        let counter = Self::GetCounter(name, false);
        if !counter.is_null() { Counter::ptr(counter) } else { std::ptr::null_mut::<i32>() }
    }

    pub unsafe fn CreateHistogram(name: *const i8, min: i32, max: i32, buckets: usize) -> *mut rt::c_void {
        Self::GetCounter(name, true) as *mut rt::c_void
    }

    pub unsafe fn AddHistogramSample(histogram: *mut rt::c_void, sample: i32) {
        let counter = histogram as *mut Counter;
        Counter::AddSample(counter, sample);
    }

    // Turn a value into a human-readable string.
    pub unsafe fn Stringify(isolate: *mut Isolate, value: Local_Value) -> Local_String_ {
        let context = Local_Context::New_PersistentBase_Context_ref(
            isolate,
            Shell_evaluation_context_.p() as *const PersistentBase_Context,
        );
        if (*Shell_stringify_function_.p()).base.base.IsEmpty() {
            let source = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                *Shell_stringify_source_.p(),
                new_string_type::kNormal,
                -1,
            ));
            let name = String_::NewFromUtf8Literal_13(
                isolate,
                c"d8-stringify".as_ptr() as *const [i8; 13],
                new_string_type::kNormal,
            );
            let mut origin = rt::room!(ScriptOrigin);
            ScriptOrigin::ctor(
                &raw mut origin,
                Local_Value::new_String_(name),
                0,
                0,
                false,
                -1,
                Local_Value::new(),
                false,
                false,
                false,
                Local_Data::new(),
            );
            let script =
                v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(context, source, &raw mut origin));
            PersistentBase_Function::Reset_Function(
                Shell_stringify_function_.p() as *mut PersistentBase_Function,
                isolate,
                &MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
                    v8_Local_Script_c65f6::op_arrow(&raw const script),
                    context,
                ))
                .As_Function(),
            );
        }
        let fun = Local_Function::New_PersistentBase_Function_ref(
            isolate,
            Shell_stringify_function_.p() as *const PersistentBase_Function,
        );
        let mut argv: [Local_Value; 1] = [value];
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        let mut result = Function::Call(
            Local_Function::op_arrow(&raw const fun),
            context,
            Local_Value::new_Primitive(Undefined(isolate)),
            1,
            &raw mut argv as *mut Local_Value,
        );
        if result.IsEmpty() {
            return String_::Empty(isolate);
        }
        MaybeLocal_Value::ToLocalChecked(&raw mut result).As_String_()
    }

    pub unsafe fn NodeTypeCallback(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        ReturnValue_Value::Set_Number(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            Number::New_i32(isolate, 1),
        );
    }
}

pub type JSApiInstanceType = u16;
pub mod js_api_instance_type {
    pub const kGenericApiObject: u16 = 0;
    pub const kEventTarget: u16 = 1;
    pub const kNode: u16 = 2;
    pub const kElement: u16 = 3;
    pub const kHTMLElement: u16 = 4;
    pub const kHTMLDivElement: u16 = 5;
}

pub unsafe fn NewDOMFunctionTemplate(
    isolate: *mut Isolate,
    instance_type: JSApiInstanceType,
) -> Local_FunctionTemplate {
    FunctionTemplate::New(
        isolate,
        None,
        Local_Data::new_Value(Local_Value::new()),
        Local_Signature::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
        std::ptr::null::<CFunction>(),
        instance_type,
        0,
        0,
    )
}

impl Shell {
    pub unsafe fn CreateEventTargetTemplate(isolate: *mut Isolate) -> Local_FunctionTemplate {
        let event_target = NewDOMFunctionTemplate(isolate, js_api_instance_type::kEventTarget);
        event_target
    }

    pub unsafe fn CreateNodeTemplates(
        isolate: *mut Isolate,
        event_target: Local_FunctionTemplate,
    ) -> Local_FunctionTemplate {
        let node = NewDOMFunctionTemplate(isolate, js_api_instance_type::kNode);
        FunctionTemplate::Inherit(Local_FunctionTemplate::op_arrow(&raw const node), event_target);
        let data = PerIsolateData::Get(isolate);
        PerIsolateData::SetDomNodeCtor(data, node);
        let proto_template = FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(&raw const node));
        let signature = Signature::New(isolate, node);
        let nodeType = FunctionTemplate::New(
            isolate,
            Some(Self::NodeTypeCallback),
            Local_Data::new_Value(Local_Value::new()),
            signature,
            0,
            constructor_behavior::kThrow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            js_api_instance_type::kGenericApiObject,
            js_api_instance_type::kElement,
            js_api_instance_type::kHTMLDivElement,
        );
        FunctionTemplate::SetAcceptAnyReceiver(Local_FunctionTemplate::op_arrow(&raw const nodeType), false);
        Template::SetAccessorProperty(
            Local_ObjectTemplate::op_arrow(&raw const proto_template) as *mut Template,
            Local_Name::new_String_(String_::NewFromUtf8Literal_9(
                isolate,
                c"nodeType".as_ptr() as *const [i8; 9],
                new_string_type::kNormal,
            )),
            nodeType,
            Local_FunctionTemplate::new(),
            None_,
        );
        let element = NewDOMFunctionTemplate(isolate, js_api_instance_type::kElement);
        FunctionTemplate::Inherit(Local_FunctionTemplate::op_arrow(&raw const element), node);
        let html_element = NewDOMFunctionTemplate(isolate, js_api_instance_type::kHTMLElement);
        FunctionTemplate::Inherit(Local_FunctionTemplate::op_arrow(&raw const html_element), element);
        let div_element = NewDOMFunctionTemplate(isolate, js_api_instance_type::kHTMLDivElement);
        FunctionTemplate::Inherit(Local_FunctionTemplate::op_arrow(&raw const div_element), html_element);
        div_element
    }

    // Note: the result is cached per isolate (see GetOrCreateGlobalTemplate), so
    // it must not depend on the context or on state that changes after startup.
    pub unsafe fn CreateGlobalTemplate(isolate: *mut Isolate) -> Local_ObjectTemplate {
        let global_template = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        Template::Set(
            Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
            Local_Name::new_Symbol(Symbol::GetToStringTag(isolate)),
            Local_Data::new_String_(String_::NewFromUtf8Literal_7(
                isolate,
                c"global".as_ptr() as *const [i8; 7],
                new_string_type::kNormal,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
            isolate,
            c"onerror".as_ptr(),
            Local_Data::new_Primitive(Null(isolate)),
            None_,
        );
        let version_func_template = FunctionTemplate::New(
            isolate,
            Some(Self::Version),
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::SetAcceptAnyReceiver(
            Local_FunctionTemplate::op_arrow(&raw const version_func_template),
            false,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
            isolate,
            c"version".as_ptr(),
            Local_Data::new_FunctionTemplate(version_func_template),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
            isolate,
            c"print".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::Print),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
            isolate,
            c"printErr".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::PrintErr),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
            isolate,
            c"write".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::WriteStdout),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        if !(*v8_flags.p()).fuzzing.to_bool() {
            Template::Set_Isolate_ptr(
                Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
                isolate,
                c"writeFile".as_ptr(),
                Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                    isolate,
                    Some(Self::WriteFile),
                    Local_Data::new(),
                    Local_Signature::new(),
                    0,
                    constructor_behavior::kAllow,
                    side_effect_type::kHasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                None_,
            );
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
            isolate,
            c"read".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::ReadFile),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
            isolate,
            c"readbuffer".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::ReadBuffer),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
            isolate,
            c"readline".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::ReadLine),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
            isolate,
            c"load".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::ExecuteFile),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
            isolate,
            c"setTimeout".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::SetTimeout),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        // Some Emscripten-generated code tries to call 'quit', which in turn would
        // call C's exit(). This would lead to memory leaks, because there is no way
        // we can terminate cleanly then, so we need a way to hide 'quit'.
        if !(*Shell_options.p()).omit_quit.to_bool() {
            Template::Set_Isolate_ptr(
                Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
                isolate,
                c"quit".as_ptr(),
                Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                    isolate,
                    Some(Self::Quit),
                    Local_Data::new(),
                    Local_Signature::new(),
                    0,
                    constructor_behavior::kAllow,
                    side_effect_type::kHasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                None_,
            );
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
            isolate,
            c"Realm".as_ptr(),
            Local_Data::new_ObjectTemplate(Self::CreateRealmTemplate(isolate)),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
            isolate,
            c"performance".as_ptr(),
            Local_Data::new_ObjectTemplate(Self::CreatePerformanceTemplate(isolate)),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
            isolate,
            c"Worker".as_ptr(),
            Local_Data::new_FunctionTemplate(Self::CreateWorkerTemplate(isolate)),
            None_,
        );
        // Prevent fuzzers from creating side effects.
        if !(*v8_flags.p()).fuzzing.to_bool() {
            Template::Set_Isolate_ptr(
                Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
                isolate,
                c"os".as_ptr(),
                Local_Data::new_ObjectTemplate(Self::CreateOSTemplate(isolate)),
                None_,
            );
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
            isolate,
            c"d8".as_ptr(),
            Local_Data::new_ObjectTemplate(Self::CreateD8Template(isolate)),
            None_,
        );
        if (*v8_flags.p()).expose_async_hooks.to_bool() {
            Template::Set_Isolate_ptr(
                Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
                isolate,
                c"async_hooks".as_ptr(),
                Local_Data::new_ObjectTemplate(Self::CreateAsyncHookTemplate(isolate)),
                None_,
            );
        }
        global_template
    }

    pub unsafe fn GetOrCreateGlobalTemplate(isolate: *mut Isolate) -> Local_ObjectTemplate {
        // Creating the global template is fairly expensive compared to the rest of
        // the context setup, e.g. in REPRL mode, which creates a new context for
        // every script. None of the templates depend on the context, so all contexts
        // of an isolate (including realms) share one global template. In particular,
        // all d8.dom objects of an isolate are instances of the same templates (see
        // SetDomNodeCtor), no matter in which context they were created.
        let data = PerIsolateData::Get(isolate);
        if (*data).global_template_.base.base.IsEmpty() {
            PersistentBase_ObjectTemplate::Reset_ObjectTemplate(
                &raw mut (*data).global_template_.base,
                isolate,
                &Self::CreateGlobalTemplate(isolate),
            );
        }
        PersistentBase_ObjectTemplate::Get(&raw const (*data).global_template_.base, isolate)
    }

    pub unsafe fn ChangeDirectoryCallback(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        if FunctionCallbackInfo_Value::Length(info) != 1 {
            ThrowError_27(isolate, c"chdir() takes one argument".as_ptr() as *const [i8; 27]);
            return;
        }
        let mut directory = rt::room!(SafeUtf8Value);
        SafeUtf8Value::ctor(&raw mut directory, isolate, FunctionCallbackInfo_Value::op_index(info, 0));
        let _directory = rt::guard(&raw mut directory);
        if !SafeUtf8Value::to_bool(&raw const directory) {
            return;
        }
        if {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), SafeUtf8Value::op_deref(&raw mut directory), rt::zeroed!(allocator_i8));
            !Self::ChangeWorkingDirectory(t_1.live(), false)
        } {
            ThrowError_39(isolate, c"os.chdir(): Failed to change directory".as_ptr() as *const [i8; 39]);
        }
    }

    pub unsafe fn CreateOSTemplate(isolate: *mut Isolate) -> Local_ObjectTemplate {
        let os_template = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        Self::AddOSMethods(isolate, os_template);
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const os_template) as *mut Template,
            isolate,
            c"chdir".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::ChangeDirectoryCallback),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const os_template) as *mut Template,
            isolate,
            c"name".as_ptr(),
            Local_Data::new_String_(String_::NewFromUtf8Literal_6(
                isolate,
                c"linux".as_ptr() as *const [i8; 6],
                new_string_type::kNormal,
            )),
            ReadOnly,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const os_template) as *mut Template,
            isolate,
            c"d8Path".as_ptr(),
            Local_Data::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                ShellOptions_DisallowReassignment_const_i8_ptr_0::to_i8_ptr(&raw const (*Shell_options.p()).d8_path),
                new_string_type::kNormal,
                -1,
            ))),
            ReadOnly,
        );
        os_template
    }

    pub unsafe fn CreateWorkerTemplate(isolate: *mut Isolate) -> Local_FunctionTemplate {
        let worker_fun_template = FunctionTemplate::New(
            isolate,
            Some(Self::WorkerNew),
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let worker_signature = Signature::New(isolate, worker_fun_template);
        FunctionTemplate::SetClassName(
            Local_FunctionTemplate::op_arrow(&raw const worker_fun_template),
            String_::NewFromUtf8Literal_7(isolate, c"Worker".as_ptr() as *const [i8; 7], new_string_type::kNormal),
        );
        FunctionTemplate::ReadOnlyPrototype(Local_FunctionTemplate::op_arrow(&raw const worker_fun_template));
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const worker_fun_template,
            ))) as *mut Template,
            isolate,
            c"terminate".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::WorkerTerminate),
                Local_Data::new_Value(Local_Value::new()),
                worker_signature,
                0,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const worker_fun_template,
            ))) as *mut Template,
            isolate,
            c"terminateAndWait".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::WorkerTerminateAndWait),
                Local_Data::new_Value(Local_Value::new()),
                worker_signature,
                0,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const worker_fun_template,
            ))) as *mut Template,
            isolate,
            c"postMessage".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::WorkerPostMessage),
                Local_Data::new_Value(Local_Value::new()),
                worker_signature,
                0,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const worker_fun_template,
            ))) as *mut Template,
            isolate,
            c"getMessage".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::WorkerGetMessage),
                Local_Data::new_Value(Local_Value::new()),
                worker_signature,
                0,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::SetAccessorProperty(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const worker_fun_template,
            ))) as *mut Template,
            Local_Name::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                c"onmessage".as_ptr(),
                new_string_type::kInternalized,
                -1,
            ))),
            FunctionTemplate::New(
                isolate,
                Some(Self::WorkerOnMessageGetter),
                Local_Data::new_Value(Local_Value::new()),
                worker_signature,
                0,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            ),
            FunctionTemplate::New(
                isolate,
                Some(Self::WorkerOnMessageSetter),
                Local_Data::new_Value(Local_Value::new()),
                worker_signature,
                0,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            ),
            None_,
        );
        ObjectTemplate::SetInternalFieldCount(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const worker_fun_template,
            ))),
            1,
        );
        worker_fun_template
    }

    pub unsafe fn CreateAsyncHookTemplate(isolate: *mut Isolate) -> Local_ObjectTemplate {
        let async_hooks_templ = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const async_hooks_templ) as *mut Template,
            isolate,
            c"createHook".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::AsyncHooksCreateHook),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const async_hooks_templ) as *mut Template,
            isolate,
            c"executionAsyncId".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::AsyncHooksExecutionAsyncId),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const async_hooks_templ) as *mut Template,
            isolate,
            c"triggerAsyncId".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::AsyncHooksTriggerAsyncId),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        async_hooks_templ
    }

    pub unsafe fn CreatePerformanceTemplate(isolate: *mut Isolate) -> Local_ObjectTemplate {
        let performance_template = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            // Stubs for differential fuzzing.
            Template::Set_Isolate_ptr(
                Local_ObjectTemplate::op_arrow(&raw const performance_template) as *mut Template,
                isolate,
                c"now".as_ptr(),
                Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                    isolate,
                    Some(Self::PerformanceStub),
                    Local_Data::new(),
                    Local_Signature::new(),
                    0,
                    constructor_behavior::kAllow,
                    side_effect_type::kHasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                None_,
            );
            Template::Set_Isolate_ptr(
                Local_ObjectTemplate::op_arrow(&raw const performance_template) as *mut Template,
                isolate,
                c"mark".as_ptr(),
                Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                    isolate,
                    Some(Self::PerformanceStub),
                    Local_Data::new(),
                    Local_Signature::new(),
                    0,
                    constructor_behavior::kAllow,
                    side_effect_type::kHasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                None_,
            );
            Template::Set_Isolate_ptr(
                Local_ObjectTemplate::op_arrow(&raw const performance_template) as *mut Template,
                isolate,
                c"measure".as_ptr(),
                Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                    isolate,
                    Some(Self::PerformanceStub),
                    Local_Data::new(),
                    Local_Signature::new(),
                    0,
                    constructor_behavior::kAllow,
                    side_effect_type::kHasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                None_,
            );
            Template::Set_Isolate_ptr(
                Local_ObjectTemplate::op_arrow(&raw const performance_template) as *mut Template,
                isolate,
                c"measureMemory".as_ptr(),
                Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                    isolate,
                    Some(Self::PerformanceStub),
                    Local_Data::new(),
                    Local_Signature::new(),
                    0,
                    constructor_behavior::kAllow,
                    side_effect_type::kHasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                None_,
            );
        } else {
            Template::Set_Isolate_ptr(
                Local_ObjectTemplate::op_arrow(&raw const performance_template) as *mut Template,
                isolate,
                c"now".as_ptr(),
                Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                    isolate,
                    Some(Self::PerformanceNow),
                    Local_Data::new(),
                    Local_Signature::new(),
                    0,
                    constructor_behavior::kAllow,
                    side_effect_type::kHasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                None_,
            );
            Template::Set_Isolate_ptr(
                Local_ObjectTemplate::op_arrow(&raw const performance_template) as *mut Template,
                isolate,
                c"mark".as_ptr(),
                Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                    isolate,
                    Some(Self::PerformanceMark),
                    Local_Data::new(),
                    Local_Signature::new(),
                    0,
                    constructor_behavior::kAllow,
                    side_effect_type::kHasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                None_,
            );
            Template::Set_Isolate_ptr(
                Local_ObjectTemplate::op_arrow(&raw const performance_template) as *mut Template,
                isolate,
                c"measure".as_ptr(),
                Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                    isolate,
                    Some(Self::PerformanceMeasure),
                    Local_Data::new(),
                    Local_Signature::new(),
                    0,
                    constructor_behavior::kAllow,
                    side_effect_type::kHasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                None_,
            );
            Template::Set_Isolate_ptr(
                Local_ObjectTemplate::op_arrow(&raw const performance_template) as *mut Template,
                isolate,
                c"measureMemory".as_ptr(),
                Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                    isolate,
                    Some(Self::PerformanceMeasureMemory),
                    Local_Data::new(),
                    Local_Signature::new(),
                    0,
                    constructor_behavior::kAllow,
                    side_effect_type::kHasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                None_,
            );
        }
        performance_template
    }

    pub unsafe fn CreateRealmTemplate(isolate: *mut Isolate) -> Local_ObjectTemplate {
        let realm_template = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const realm_template) as *mut Template,
            isolate,
            c"current".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::RealmCurrent),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const realm_template) as *mut Template,
            isolate,
            c"owner".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::RealmOwner),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const realm_template) as *mut Template,
            isolate,
            c"global".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::RealmGlobal),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const realm_template) as *mut Template,
            isolate,
            c"create".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::RealmCreate),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const realm_template) as *mut Template,
            isolate,
            c"createAllowCrossRealmAccess".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::RealmCreateAllowCrossRealmAccess),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const realm_template) as *mut Template,
            isolate,
            c"navigate".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::RealmNavigate),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const realm_template) as *mut Template,
            isolate,
            c"navigateSameOrigin".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::RealmNavigateSameOrigin),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const realm_template) as *mut Template,
            isolate,
            c"detachGlobal".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::RealmDetachGlobal),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const realm_template) as *mut Template,
            isolate,
            c"dispose".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::RealmDispose),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const realm_template) as *mut Template,
            isolate,
            c"switch".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::RealmSwitch),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const realm_template) as *mut Template,
            isolate,
            c"eval".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::RealmEval),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::SetNativeDataProperty(
            Local_ObjectTemplate::op_arrow(&raw const realm_template) as *mut Template,
            Local_Name::new_String_(String_::NewFromUtf8Literal_7(
                isolate,
                c"shared".as_ptr() as *const [i8; 7],
                new_string_type::kNormal,
            )),
            Some(Self::RealmSharedGet_plain),
            Some(Self::RealmSharedSet_plain),
            Local_Data::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        realm_template
    }
}

// Getter helper for lazily created function template properties: instantiates
// `templ` in the creation context of the holder, i.e. in the same context in
// which an eagerly instantiated template property would have been created.
// This is not necessarily the current context, e.g. when another realm
// accesses the property first.
pub unsafe fn ReturnLazyTemplateFunction(info: *const PropertyCallbackInfo_Value, templ: Local_FunctionTemplate) {
    let isolate = PropertyCallbackInfo_Value::GetIsolate(info);
    // The holder is an instance of an ObjectTemplate, so it always has a
    // creation context.
    let context = Object::GetCreationContextChecked_Isolate_ptr(
        Local_Object::op_arrow(&PropertyCallbackInfo_Value::Holder(info)),
        isolate,
    );
    let mut function = Local_Function::new();
    if MaybeLocal_Function::ToLocal_Function(
        &FunctionTemplate::GetFunction(Local_FunctionTemplate::op_arrow(&raw const templ), context),
        &raw mut function,
    ) {
        ReturnValue_Value::Set_Function(&mut PropertyCallbackInfo_Value::GetReturnValue(info), function);
    }
}

impl Shell {
    pub unsafe fn GetOrCreateTestFastCApiTemplate(isolate: *mut Isolate) -> Local_FunctionTemplate {
        // CreateTestFastCApiTemplate registers the template as the test API object
        // constructor, which is_fast_c_api_object() checks against. Creating it only
        // once per isolate makes that check consistent for all contexts.
        let mut templ = PerIsolateData::GetTestApiObjectCtor(PerIsolateData::Get(isolate));
        if templ.base.base.IsEmpty() {
            templ = Self::CreateTestFastCApiTemplate(isolate);
        }
        templ
    }

    pub unsafe fn GetOrCreateLeafInterfaceTypeTemplate(isolate: *mut Isolate) -> Local_FunctionTemplate {
        let data = PerIsolateData::Get(isolate);
        if (*data).leaf_interface_type_template_.base.base.IsEmpty() {
            PersistentBase_FunctionTemplate::Reset_FunctionTemplate(
                &raw mut (*data).leaf_interface_type_template_.base,
                isolate,
                &Self::CreateLeafInterfaceTypeTemplate(isolate),
            );
        }
        PersistentBase_FunctionTemplate::Get(&raw const (*data).leaf_interface_type_template_.base, isolate)
    }

    pub unsafe fn CreateD8Template(isolate: *mut Isolate) -> Local_ObjectTemplate {
        let d8_template = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        let file_template = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const file_template) as *mut Template,
            isolate,
            c"read".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::ReadFile),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const file_template) as *mut Template,
            isolate,
            c"execute".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::ExecuteFile),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const file_template) as *mut Template,
            isolate,
            c"exists".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::FileExists),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        if (*v8_flags.p()).wasm_memory_control.to_bool() {
            Template::Set_Isolate_ptr(
                Local_ObjectTemplate::op_arrow(&raw const file_template) as *mut Template,
                isolate,
                c"create_wasm_memory_map_descriptor".as_ptr(),
                Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                    isolate,
                    Some(Self::CreateWasmMemoryMapDescriptor),
                    Local_Data::new(),
                    Local_Signature::new(),
                    0,
                    constructor_behavior::kAllow,
                    side_effect_type::kHasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                None_,
            );
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"file".as_ptr(),
            Local_Data::new_ObjectTemplate(file_template),
            None_,
        );
        let log_template = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const log_template) as *mut Template,
            isolate,
            c"getAndStop".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::LogGetAndStop),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"log".as_ptr(),
            Local_Data::new_ObjectTemplate(log_template),
            None_,
        );
        let dom_template = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        let event_target = Self::CreateEventTargetTemplate(isolate);
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const dom_template) as *mut Template,
            isolate,
            c"EventTarget".as_ptr(),
            Local_Data::new_FunctionTemplate(event_target),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const dom_template) as *mut Template,
            isolate,
            c"Div".as_ptr(),
            Local_Data::new_FunctionTemplate(Self::CreateNodeTemplates(isolate, event_target)),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"dom".as_ptr(),
            Local_Data::new_ObjectTemplate(dom_template),
            None_,
        );
        let test_template = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        // For different runs of correctness fuzzing the bytecode of a function
        // might get flushed, resulting in spurious errors.
        if !(*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            Template::Set_Isolate_ptr(
                Local_ObjectTemplate::op_arrow(&raw const test_template) as *mut Template,
                isolate,
                c"verifySourcePositions".as_ptr(),
                Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                    isolate,
                    Some(Self::TestVerifySourcePositions),
                    Local_Data::new(),
                    Local_Signature::new(),
                    0,
                    constructor_behavior::kAllow,
                    side_effect_type::kHasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                None_,
            );
        }
        // Correctness fuzzing will attempt to compare results of tests with and
        // without turbo_fast_api_calls, so we don't expose the fast_c_api
        // constructor when --correctness_fuzzer_suppressions is on.
        if (*Shell_options.p()).expose_fast_api.to_bool()
            && (*v8_flags.p()).turbo_fast_api_calls.to_bool()
            && !(*v8_flags.p()).correctness_fuzzer_suppressions.to_bool()
        {
            // Instantiating these templates is fairly expensive compared to the rest
            // of the context setup, and most scripts do not use them, so they are
            // only instantiated on first access.
            Template::SetLazyDataProperty(
                Local_ObjectTemplate::op_arrow(&raw const test_template) as *mut Template,
                Local_Name::new_String_(String_::NewFromUtf8Literal_9(
                    isolate,
                    c"FastCAPI".as_ptr() as *const [i8; 9],
                    new_string_type::kNormal,
                )),
                Shell_CreateD8Template_Lambda_5136::to_fn(&Shell_CreateD8Template_Lambda_5136 { _empty: 0 }),
                Local_Data::new(),
                None_,
                side_effect_type::kHasSideEffect,
                side_effect_type::kHasSideEffect,
            );
            Template::SetLazyDataProperty(
                Local_ObjectTemplate::op_arrow(&raw const test_template) as *mut Template,
                Local_Name::new_String_(String_::NewFromUtf8Literal_18(
                    isolate,
                    c"LeafInterfaceType".as_ptr() as *const [i8; 18],
                    new_string_type::kNormal,
                )),
                Shell_CreateD8Template_Lambda_5142::to_fn(&Shell_CreateD8Template_Lambda_5142 { _empty: 0 }),
                Local_Data::new(),
                None_,
                side_effect_type::kHasSideEffect,
                side_effect_type::kHasSideEffect,
            );
        }
        // Allows testing code paths that are triggered when Origin Trials are
        // added in the browser.
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const test_template) as *mut Template,
            isolate,
            c"installConditionalFeatures".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::InstallConditionalFeatures),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const test_template) as *mut Template,
            isolate,
            c"createInterceptorObject".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::CreateInterceptorObject),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const test_template) as *mut Template,
            isolate,
            c"createAccessCheckedObject".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::CreateAccessCheckedObject),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const test_template) as *mut Template,
            isolate,
            c"createAccessCheckedInterceptorObject".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::CreateAccessCheckedInterceptorObject),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const test_template) as *mut Template,
            isolate,
            c"setAccessPolicy".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::SetAccessPolicy),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"test".as_ptr(),
            Local_Data::new_ObjectTemplate(test_template),
            None_,
        );
        let promise_template = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const promise_template) as *mut Template,
            isolate,
            c"setHooks".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::SetPromiseHooks),
                Local_Data::new_Value(Local_Value::new()),
                Local_Signature::new(),
                4,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"promise".as_ptr(),
            Local_Data::new_ObjectTemplate(promise_template),
            None_,
        );
        let debugger_template = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const debugger_template) as *mut Template,
            isolate,
            c"enable".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::EnableDebugger),
                Local_Data::new_Value(Local_Value::new()),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const debugger_template) as *mut Template,
            isolate,
            c"disable".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::DisableDebugger),
                Local_Data::new_Value(Local_Value::new()),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"debugger".as_ptr(),
            Local_Data::new_ObjectTemplate(debugger_template),
            None_,
        );
        let serializer_template = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const serializer_template) as *mut Template,
            isolate,
            c"serialize".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::SerializerSerialize),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const serializer_template) as *mut Template,
            isolate,
            c"deserialize".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::SerializerDeserialize),
                Local_Data::new_Value(Local_Value::new()),
                Local_Signature::new(),
                1,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"serializer".as_ptr(),
            Local_Data::new_ObjectTemplate(serializer_template),
            None_,
        );
        let wasm_template = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const wasm_template) as *mut Template,
            isolate,
            c"serializeModule".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::WasmSerializeModule),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const wasm_template) as *mut Template,
            isolate,
            c"deserializeModule".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::WasmDeserializeModule),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"wasm".as_ptr(),
            Local_Data::new_ObjectTemplate(wasm_template),
            None_,
        );
        let profiler_template = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const profiler_template) as *mut Template,
            isolate,
            c"setOnProfileEndListener".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::ProfilerSetOnProfileEndListener),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const profiler_template) as *mut Template,
            isolate,
            c"triggerSample".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::ProfilerTriggerSample),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"profiler".as_ptr(),
            Local_Data::new_ObjectTemplate(profiler_template),
            None_,
        );
        let constants_template = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        if !(*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            // Don't expose these constants in differential-fuzzing builds as they
            // differ with lower-limits mode.
            Template::Set(
                Local_ObjectTemplate::op_arrow(&raw const constants_template) as *mut Template,
                Local_Name::new_String_(String_::NewFromUtf8Literal_22(
                    isolate,
                    c"maxFixedArrayCapacity".as_ptr() as *const [i8; 22],
                    new_string_type::kInternalized,
                )),
                Local_Data::new_Number(Number::New_u32(isolate, kMaxFixedArrayCapacity)),
                None_,
            );
            Template::Set(
                Local_ObjectTemplate::op_arrow(&raw const constants_template) as *mut Template,
                Local_Name::new_String_(String_::NewFromUtf8Literal_19(
                    isolate,
                    c"maxFastArrayLength".as_ptr() as *const [i8; 19],
                    new_string_type::kInternalized,
                )),
                Local_Data::new_Number(Number::New_u32(isolate, JSArray::kMaxFastArrayLength)),
                None_,
            );
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"constants".as_ptr(),
            Local_Data::new_ObjectTemplate(constants_template),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"getContinuationPreservedEmbedderDataViaAPIForTesting".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::GetContinuationPreservedEmbedderData),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"terminateNow".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::TerminateNow),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"terminate".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::ScheduleTermination),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const d8_template) as *mut Template,
            isolate,
            c"getExtrasBindingObject".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::GetExtrasBindingObject),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        if !(*Shell_options.p()).omit_quit.to_bool() {
            Template::Set_Isolate_ptr(
                Local_ObjectTemplate::op_arrow(&raw const d8_template) as *mut Template,
                isolate,
                c"quit".as_ptr(),
                Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                    isolate,
                    Some(Self::Quit),
                    Local_Data::new(),
                    Local_Signature::new(),
                    0,
                    constructor_behavior::kAllow,
                    side_effect_type::kHasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                None_,
            );
        }
        d8_template
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell_CreateD8Template_Lambda_5136 {
    pub _empty: u8,
}

impl Shell_CreateD8Template_Lambda_5136 {
    #[inline]
    pub unsafe fn __invoke(property: Local_Name, info: *const PropertyCallbackInfo_Value) {
        Self::call(std::ptr::null::<Self>(), property, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo_Value)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, property: Local_Name, info: *const PropertyCallbackInfo_Value) {
        ReturnLazyTemplateFunction(
            info,
            Shell::GetOrCreateTestFastCApiTemplate(PropertyCallbackInfo_Value::GetIsolate(info)),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell_CreateD8Template_Lambda_5142 {
    pub _empty: u8,
}

impl Shell_CreateD8Template_Lambda_5142 {
    #[inline]
    pub unsafe fn __invoke(property: Local_Name, info: *const PropertyCallbackInfo_Value) {
        Self::call(std::ptr::null::<Self>(), property, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo_Value)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, property: Local_Name, info: *const PropertyCallbackInfo_Value) {
        ReturnLazyTemplateFunction(
            info,
            Shell::GetOrCreateLeafInterfaceTypeTemplate(PropertyCallbackInfo_Value::GetIsolate(info)),
        );
    }
}

pub unsafe fn PrintMessageCallback(message: Local_Message, error: Local_Value) {
    let isolate = Isolate::GetCurrent();
    match Message::ErrorLevel(Local_Message::op_arrow(&raw const message)) {
        16 /* kMessageWarning */ | 1 /* kMessageLog */ | 4 /* kMessageInfo */ | 2 /* kMessageDebug */ => {}
        8 /* kMessageError */ => {
            Shell::ReportException_Local_Message(isolate, message, error);
            return;
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    // Converts a V8 value to a C string.
    let ToCString = PrintMessageCallback_Lambda { _empty: 0 };
    let mut msg = rt::room!(String__Utf8Value);
    String__Utf8Value::ctor(
        &raw mut msg,
        isolate,
        Local_Value::new_String_(Message::Get(Local_Message::op_arrow(&raw const message))),
    );
    let _msg = rt::guard(&raw mut msg);
    let msg_string = PrintMessageCallback_Lambda::call(&raw const ToCString, &raw const msg);
    // Print (filename):(line number): (message).
    let mut filename = rt::room!(String__Utf8Value);
    String__Utf8Value::ctor(
        &raw mut filename,
        isolate,
        ScriptOrigin::ResourceName(&Message::GetScriptOrigin(Local_Message::op_arrow(&raw const message))),
    );
    let _filename = rt::guard(&raw mut filename);
    let filename_string = PrintMessageCallback_Lambda::call(&raw const ToCString, &raw const filename);
    let maybeline =
        Message::GetLineNumber(Local_Message::op_arrow(&raw const message), Isolate::GetCurrentContext(isolate));
    let linenum: i32 = if maybeline.IsJust() { Maybe_i32::FromJust_const(&raw const maybeline) } else { -1 };
    rt::printf(c"%s:%i: %s\n".as_ptr(), rt::va!(filename_string, linenum, msg_string));
}

pub unsafe fn PrintMessageCallback_plain(p0: usize, p1: usize) {
    PrintMessageCallback(rt::same_bytes(p0), rt::same_bytes(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintMessageCallback_Lambda {
    pub _empty: u8,
}

impl PrintMessageCallback_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const String__Utf8Value) -> *const i8 {
        if !String__Utf8Value::op_deref_const(value).is_null() {
            String__Utf8Value::op_deref_const(value)
        } else {
            c"<string conversion failed>".as_ptr()
        }
    }
}

impl Shell {
    pub unsafe fn PromiseRejectCallback(data: PromiseRejectMessage) {
        if (*Shell_options.p()).ignore_unhandled_promises.to_bool() {
            return;
        }
        let promise = PromiseRejectMessage::GetPromise(&raw const data);
        let isolate = Isolate::GetCurrent();
        let isolate_data = PerIsolateData::Get(isolate);
        if PromiseRejectMessage::GetEvent(&raw const data) as i32 == kPromiseHandlerAddedAfterReject as i32 {
            PerIsolateData::RemoveUnhandledPromise(isolate_data, promise);
            return;
        }
        let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
        let capture_exceptions =
            crate::src::execution::isolate::Isolate::get_capture_stack_trace_for_uncaught_exceptions(i_isolate);
        Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, true, 10, StackTrace::kOverview);
        let mut exception = PromiseRejectMessage::GetValue(&raw const data);
        let mut message = Local_Message::new();
        // Assume that all objects are stack-traces.
        if Value::IsObject(Local_Value::op_arrow(&raw const exception)) {
            message = Exception::CreateMessage(isolate, exception);
        }
        if !Value::IsNativeError(Local_Value::op_arrow(&raw const exception))
            && (message.base.base.IsEmpty()
                || Message::GetStackTrace(Local_Message::op_arrow(&raw const message)).base.base.IsEmpty())
        {
            // If there is no real Error object, manually create a stack trace.
            exception = Exception::Error(
                String_::NewFromUtf8Literal_19(
                    isolate,
                    c"Unhandled Promise.".as_ptr() as *const [i8; 19],
                    new_string_type::kNormal,
                ),
                Local_Value::new(),
            );
            message = Exception::CreateMessage(isolate, exception);
        }
        Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, capture_exceptions, 10, StackTrace::kOverview);
        PerIsolateData::AddUnhandledPromise(isolate_data, promise, message, exception);
    }

    pub unsafe fn InitializeMainThreadCounters(isolate: *mut Isolate) {
        {
            let _mutex_guard = rt::scoped(MutexGuard::new(Shell_counter_mutex_.p()));
            unordered_map_string_Counter_ptr::clear(*Shell_counter_map_.p());
        }
        if *(*v8_flags.p()).map_counters.to_i8_ptr().add(0) != 0 {
            Self::MapCounters(isolate, (*v8_flags.p()).map_counters.to_i8_ptr());
        }
        Self::InitializeDefaultCounters(isolate);
    }

    pub unsafe fn InitializeDefaultCounters(v8_isolate: *mut Isolate) {
        if !(*Shell_options.p()).dump_counters.to_bool() && !(*Shell_options.p()).dump_counters_nvp.to_bool() {
            return;
        }
        let i_isolate = v8_isolate as *mut crate::src::execution::isolate::Isolate;
        let counters = crate::src::execution::isolate::Isolate::counters(i_isolate);
        // Force-initialize common counters that are used in our benchmarks
        // and thus should always be printed if --dump-counters is used.
        StatsCounter::Get(Counters::deopts(counters));
        StatsCounter::Get(Counters::maps_created(counters));
    }

    pub unsafe fn Initialize(isolate: *mut Isolate, console: *mut D8Console, isOnMainThread: bool) {
        if !(*Shell_options.p()).can_block.to_bool() {
            Isolate::SetAllowAtomicsWait(isolate, false);
        }
        Isolate::SetPromiseRejectCallback(isolate, Some(Self::PromiseRejectCallback));
        Isolate::SetWasmAsyncResolvePromiseCallback(isolate, Some(D8WasmAsyncResolvePromiseCallback_plain));
        if isOnMainThread {
            Self::InitializeMainThreadCounters(isolate);
        }
        // Disable default message reporting.
        Isolate::AddMessageListenerWithErrorLevel(
            isolate,
            Some(PrintMessageCallback_plain),
            Isolate::kMessageError as i32
                | Isolate::kMessageWarning as i32
                | Isolate::kMessageInfo as i32
                | Isolate::kMessageDebug as i32
                | Isolate::kMessageLog as i32,
            Local_Value::new(),
        );
        Isolate::SetHostImportModuleDynamicallyCallback(isolate, Some(Self::HostImportModuleDynamically_plain));
        Isolate::SetHostImportModuleWithPhaseDynamicallyCallback(
            isolate,
            Some(Self::HostImportModuleWithPhaseDynamically_plain),
        );
        Isolate::SetHostInitializeImportMetaObjectCallback(isolate, Some(Self::HostInitializeImportMetaObject_plain));
        Isolate::SetHostCreateShadowRealmContextCallback(isolate, Some(Self::HostCreateShadowRealmContext_plain));
        SetConsoleDelegate(isolate, console as *mut ConsoleDelegate);
    }

    pub unsafe fn WasmLoadSourceMapCallback(isolate: *mut Isolate, path: *const i8) -> Local_String_ {
        let mut result = Self::ReadFile_Isolate_ptr(isolate, path, false);
        if result.IsEmpty() {
            rt::fprintf(*stderr.p(), c"Error loading Wasm source map file '%s'\n".as_ptr(), rt::va!(path));
            return Local_String_::new();
        }
        MaybeLocal_String_::ToLocalChecked(&raw mut result)
    }

    pub unsafe fn CreateEvaluationContext(isolate: *mut Isolate) -> MaybeLocal_Context {
        // This needs to be a critical section since this is not thread-safe
        let mut lock_guard = rt::room!(ParkedMutexGuard);
        ParkedMutexGuard::ctor_LocalIsolate_ptr(
            &raw mut lock_guard,
            crate::src::execution::isolate::Isolate::main_thread_local_isolate(
                isolate as *mut crate::src::execution::isolate::Isolate,
            ),
            LazyMutex::Pointer(Shell_context_mutex_.p()),
        );
        let _lock_guard = rt::guard(&raw mut lock_guard);
        // Initialize the global objects
        let global_template = Self::GetOrCreateGlobalTemplate(isolate);
        let mut handle_scope = rt::room!(EscapableHandleScope);
        EscapableHandleScope::ctor(&raw mut handle_scope, isolate);
        let _handle_scope = rt::guard(&raw mut handle_scope);
        let context = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new_ObjectTemplate(global_template),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        if context.base.base.IsEmpty() {
            return MaybeLocal_Context::new();
        }
        if (*v8_flags.p()).perf_prof_annotate_wasm.to_bool() || (*v8_flags.p()).vtune_prof_annotate_wasm.to_bool() {
            Isolate::SetWasmLoadSourceMapCallback(isolate, Some(Self::WasmLoadSourceMapCallback));
        }
        &mut rt::scoped(InitializeModuleEmbedderData(context)).0 as *mut CppGCManaged_ModuleEmbedderData_Ptr;
        let mut scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut scope, context);
        let _scope = rt::guard(&raw mut scope);
        if (*Shell_options.p()).include_arguments.to_bool() {
            let args: *const vector_const_i8_ptr = &raw const (*Shell_options.p()).arguments;
            let size = vector_const_i8_ptr::size(args) as i32;
            let array = Array::New(isolate, size);
            for i in 0..size {
                let arg = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                    isolate,
                    *vector_const_i8_ptr::op_index_const(args, i as usize),
                    new_string_type::kNormal,
                    -1,
                ));
                let index = Number::New_i32(isolate, i);
                Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                    Local_Array::op_arrow(&raw const array) as *mut Object,
                    context,
                    Local_Value::new_Number(index),
                    Local_Value::new_String_(arg),
                ));
            }
            let name = String_::NewFromUtf8Literal_10(
                isolate,
                c"arguments".as_ptr() as *const [i8; 10],
                new_string_type::kInternalized,
            );
            Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
                context,
                Local_Value::new_String_(name),
                Local_Value::new_Array(array),
            ));
        }
        // setup console global.
        let name = String_::NewFromUtf8Literal_8(
            isolate,
            c"console".as_ptr() as *const [i8; 8],
            new_string_type::kInternalized,
        );
        let console = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&Context::GetExtrasBindingObject(Local_Context::op_arrow(&raw const context))),
            context,
            Local_Value::new_String_(name),
        ));
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
            context,
            Local_Value::new_String_(name),
            console,
        ));
        MaybeLocal_Context::new_Context(EscapableHandleScope::Escape_Context(&raw mut handle_scope, context))
    }
}

pub unsafe fn LineFromOffset(script: v8_Local_Script_dacc5, offset: i32) -> i32 {
    let location = crate::src::debug::debug_interface::Script::GetSourceLocation(
        v8_Local_Script_dacc5::op_arrow(&raw const script),
        offset,
    );
    Location::GetLineNumber(&raw const location)
}

pub unsafe fn WriteLcovDataForRange(lines: *mut vector_u32, start_line: i32, end_line: i32, count: u32) {
    // Ensure space in the array.
    vector_u32::resize_u32_ref(lines, (end_line.wrapping_add(1) as usize).max(vector_u32::size(lines)), &0);
    // Boundary lines could be shared between two functions with different
    // invocation counts. Take the maximum.
    *vector_u32::op_index(lines, start_line as usize) = (*vector_u32::op_index(lines, start_line as usize)).max(count);
    *vector_u32::op_index(lines, end_line as usize) = (*vector_u32::op_index(lines, end_line as usize)).max(count);
    // Invocation counts for non-boundary lines are overwritten.
    for k in start_line.wrapping_add(1)..end_line {
        *vector_u32::op_index(lines, k as usize) = count;
    }
}

pub unsafe fn WriteLcovDataForNamedRange(
    sink: *mut ostream,
    lines: *mut vector_u32,
    name: *const string,
    start_line: i32,
    end_line: i32,
    count: u32,
) {
    WriteLcovDataForRange(lines, start_line, end_line, count);
    ostream::__Cr_op_shl_fn_54236(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(sink, c"FN:".as_ptr()), start_line.wrapping_add(1)),
                c",".as_ptr(),
            ),
            name,
        ),
        Some(endl_i8_char_traits_i8),
    );
    ostream::__Cr_op_shl_fn_54236(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr(sink, c"FNDA:".as_ptr()), count),
                c",".as_ptr(),
            ),
            name,
        ),
        Some(endl_i8_char_traits_i8),
    );
}

pub unsafe fn WriteWasmLcovData(isolate: *mut Isolate, file: *const i8) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut coverage = Coverage::CollectWasmData(isolate);
    let _coverage = rt::guard(&raw mut coverage);
    let kMaxPath: usize = 4096;
    let mut normalized_js_lcov_file = rt::room!(string);
    {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        string::ctor_0(t_1.p(), file, rt::zeroed!(allocator_i8));
        NormalizePath(&raw mut normalized_js_lcov_file, t_1.live(), {
            GetWorkingDirectory(t_2.p());
            t_2.live()
        });
    }
    let _normalized_js_lcov_file = rt::guard(&raw mut normalized_js_lcov_file);
    let mut folder_path = rt::room!(string);
    DirName(&raw mut folder_path, &raw const normalized_js_lcov_file);
    let _folder_path = rt::guard(&raw mut folder_path);
    let mut wasm_lcov_file = rt::room!(string);
    {
        rt::temp!(t_3, string);
        RemoveExtension(t_3.p(), &raw const normalized_js_lcov_file);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            &raw mut wasm_lcov_file,
            t_3.live(),
            c"-wasm.lcov".as_ptr(),
        );
    }
    let _wasm_lcov_file = rt::guard(&raw mut wasm_lcov_file);
    if string::length(&raw const wasm_lcov_file) >= kMaxPath {
        rt::fprintf(
            *stderr.p(),
            c"Invalid wasm-lcov filename '%s', the path is too long.\n".as_ptr(),
            rt::va!(string::c_str(&raw const wasm_lcov_file)),
        );
        return;
    }
    rt::large!(sink, ofstream);
    ofstream::ctor_i8_ptr(sink, string::c_str(&raw const wasm_lcov_file), ios_base::app);
    let _sink = rt::guard(sink);
    let mut i_script: usize = 0;
    while i_script < Coverage::ScriptCount(&raw const coverage) {
        {
            let mut script_data = Coverage::GetScriptData(&raw const coverage, i_script);
            let _script_data = rt::guard(&raw mut script_data);
            let script = Coverage_ScriptData::GetScript(&raw const script_data);
            let wasm_script = Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(
                v8_Local_Script_dacc5::op_deref(&raw const script),
                false,
            );
            let mut native_module =
                crate::src::objects::script::Script::wasm_native_module(wasm_script.op_arrow().op_arrow().op_arrow());
            let _native_module = rt::guard(&raw mut native_module);
            let wasm_module = NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
            let kMaxDisasmFileNameSize: i32 = 33;
            rt::large!(disasm_file_name, [i8; 33]);
            rt::snprintf(
                disasm_file_name as *mut i8,
                kMaxDisasmFileNameSize as usize,
                c"wasm-%zu.disasm".as_ptr(),
                rt::va!(i_script),
            );
            let mut disasm_file_path = rt::room!(string);
            {
                rt::temp!(t_4, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                    t_4.p(),
                    &raw const folder_path,
                    c"/".as_ptr(),
                );
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    &raw mut disasm_file_path,
                    t_4.live(),
                    disasm_file_name as *const i8,
                );
            }
            let _disasm_file_path = rt::guard(&raw mut disasm_file_path);
            if string::length(&raw const disasm_file_path) >= kMaxPath {
                rt::fprintf(
                    *stderr.p(),
                    c"Invalid wasm disassembly filename '%s', the path is too long.\n".as_ptr(),
                    rt::va!(string::c_str(&raw const disasm_file_path)),
                );
                return;
            }
            rt::large!(disasm_file, ofstream);
            ofstream::ctor_i8_ptr(disasm_file, string::c_str(&raw const disasm_file_path), ios_base::out);
            let _disasm_file = rt::guard(disasm_file);
            let mut function_body_offsets = vector_i32::new();
            let _function_body_offsets = rt::guard(&raw mut function_body_offsets);
            let mut bytecode_disasm_offsets = rt::room!(map_u32_u32);
            map_u32_u32::ctor(&raw mut bytecode_disasm_offsets);
            let _bytecode_disasm_offsets = rt::guard(&raw mut bytecode_disasm_offsets);
            let lines_count = NativeModule::DisassembleForLcov(
                CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module),
                disasm_file as *mut ostream,
                &raw mut function_body_offsets,
                &raw mut bytecode_disasm_offsets,
            );
            let mut lines = vector_u32::new();
            let _lines = rt::guard(&raw mut lines);
            vector_u32::resize(&raw mut lines, lines_count as usize);
            op_shl_char_traits_i8_i8_ptr(sink as *mut ostream, c"SF:".as_ptr());
            ostream::__Cr_op_shl_fn_54236(
                op_shl_i8_char_traits_i8_allocator_i8(sink as *mut ostream, &raw const disasm_file_path),
                Some(endl_i8_char_traits_i8),
            );
            let mut declared_function_index: usize = 0;
            while declared_function_index < (*wasm_module).num_declared_functions as usize {
                {
                    let mut function_data =
                        Coverage_ScriptData::GetFunctionData(&raw const script_data, declared_function_index);
                    let _function_data = rt::guard(&raw mut function_data);
                    let function: *const WasmFunction = vector_WasmFunction::op_index_const(
                        &raw const (*wasm_module).functions,
                        ((*wasm_module).num_imported_functions as usize).wrapping_add(declared_function_index),
                    );
                    // Write function stats.
                    {
                        // {function_body_offsets} contains 2 * num_defined_functions entries,
                        // for each not imported function it contains the bytecode offset of the
                        // first instruction in the function, followed by the end offset.
                        let start_line = *map_u32_u32::__Cr_op_index_u32_ref_c1333(
                            &raw mut bytecode_disasm_offsets,
                            &mut (*function).code.offset(),
                        ) as i32;
                        let first_instruction_offset = *vector_i32::op_index(
                            &raw mut function_body_offsets,
                            declared_function_index.wrapping_mul(2),
                        ) as u32;
                        let first_instruction_line = *map_u32_u32::__Cr_op_index_u32_ref_69cb0(
                            &raw mut bytecode_disasm_offsets,
                            &raw const first_instruction_offset,
                        ) as i32;
                        let block_count: u32 = if Coverage_FunctionData::BlockCount(&raw const function_data) == 0 {
                            0
                        } else {
                            Coverage_BlockData::Count(
                                &rt::scoped(Coverage_FunctionData::GetBlockData(&raw const function_data, 0)).0,
                            )
                        };
                        let mut function_name = Local_String_::new();
                        rt::large!(name_stream, stringstream);
                        stringstream::ctor(name_stream);
                        let _name_stream = rt::guard(name_stream);
                        if MaybeLocal_String_::ToLocal_String_(
                            &Coverage_FunctionData::Name(&raw const function_data),
                            &raw mut function_name,
                        ) {
                            {
                                rt::temp!(t_5, string);
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    (name_stream as *mut u8).add(16) as *mut ostream,
                                    {
                                        ToSTLString(t_5.p(), isolate, function_name);
                                        t_5.live()
                                    },
                                )
                            };
                        } else {
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        (name_stream as *mut u8).add(16) as *mut ostream,
                                        c"<".as_ptr(),
                                    ),
                                    start_line,
                                ),
                                c">".as_ptr(),
                            );
                        }
                        // Function header.
                        {
                            rt::temp!(t_6, string);
                            stringstream::str__const(t_6.p(), name_stream);
                            WriteLcovDataForNamedRange(
                                sink as *mut ostream,
                                &raw mut lines,
                                t_6.live(),
                                start_line,
                                first_instruction_line,
                                block_count,
                            );
                        }
                    }
                    // Process inner blocks.
                    let mut i_block: usize = 0;
                    while i_block < Coverage_FunctionData::BlockCount(&raw const function_data) {
                        {
                            let mut block_data = Coverage_FunctionData::GetBlockData(&raw const function_data, i_block);
                            let _block_data = rt::guard(&raw mut block_data);
                            let start_offset = (Coverage_BlockData::StartOffset(&raw const block_data) as u32)
                                .wrapping_add((*function).code.offset())
                                as i32;
                            let mut it =
                                map_u32_u32::upper_bound(&raw mut bytecode_disasm_offsets, &(start_offset as u32));
                            let start_line = (*__map_iterator_51cf::op_arrow(__map_iterator_51cf::op_dec(&raw mut it)))
                                .second as i32;
                            let end_offset = (Coverage_BlockData::EndOffset(&raw const block_data) as u32)
                                .wrapping_add((*function).code.offset())
                                as i32;
                            it = map_u32_u32::upper_bound(&raw mut bytecode_disasm_offsets, &(end_offset as u32));
                            let end_line = (*__map_iterator_51cf::op_arrow(__map_iterator_51cf::op_dec(&raw mut it)))
                                .second as i32;
                            WriteLcovDataForRange(
                                &raw mut lines,
                                start_line,
                                end_line,
                                Coverage_BlockData::Count(&raw const block_data),
                            );
                        }
                        i_block = i_block.wrapping_add(1);
                    }
                }
                declared_function_index = declared_function_index.wrapping_add(1);
            }
            // Write per-line coverage. LCOV uses 1-based line numbers.
            let mut j: usize = 0;
            while j < vector_u32::size(&raw const lines) {
                ostream::__Cr_op_shl_fn_54236(
                    ostream::op_shl_u32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_usize(
                                op_shl_char_traits_i8_i8_ptr(sink as *mut ostream, c"DA:".as_ptr()),
                                j.wrapping_add(1),
                            ),
                            c",".as_ptr(),
                        ),
                        *vector_u32::op_index(&raw mut lines, j),
                    ),
                    Some(endl_i8_char_traits_i8),
                );
                j = j.wrapping_add(1);
            }
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(sink as *mut ostream, c"end_of_record".as_ptr()),
                Some(endl_i8_char_traits_i8),
            );
        }
        i_script = i_script.wrapping_add(1);
    }
    rt::printf(c"Wrote WebAssembly LCOV data to %s\n".as_ptr(), rt::va!(string::c_str(&raw const wasm_lcov_file)));
}

impl Shell {
    // Write coverage data in LCOV format. See man page for geninfo(1).
    pub unsafe fn WriteLcovData(isolate: *mut Isolate, file: *const i8) {
        if file.is_null() {
            return;
        }
        if (*v8_flags.p()).wasm_code_coverage.to_bool() {
            WriteWasmLcovData(isolate, file);
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut coverage = Coverage::CollectPrecise(isolate);
        let _coverage = rt::guard(&raw mut coverage);
        rt::large!(sink, ofstream);
        ofstream::ctor_i8_ptr(sink, file, ios_base::app);
        let _sink = rt::guard(sink);
        let mut i: usize = 0;
        while i < Coverage::ScriptCount(&raw const coverage) {
            'next: {
                let mut script_data = Coverage::GetScriptData(&raw const coverage, i);
                let _script_data = rt::guard(&raw mut script_data);
                let script = Coverage_ScriptData::GetScript(&raw const script_data);
                // Skip unnamed scripts.
                let mut name = Local_String_::new();
                if !MaybeLocal_String_::ToLocal_String_(
                    &crate::src::debug::debug_interface::Script::Name(v8_Local_Script_dacc5::op_arrow(
                        &raw const script,
                    )),
                    &raw mut name,
                ) {
                    break 'next;
                }
                let mut file_name = rt::room!(string);
                ToSTLString(&raw mut file_name, isolate, name);
                let _file_name = rt::guard(&raw mut file_name);
                // Skip scripts not backed by a file.
                if {
                    rt::large_temp!(t_1, ifstream);
                    ifstream::ctor_string_ref(t_1.p(), &raw const file_name, ios_base::in_);
                    !ios::good(rt::virtual_base_const::<ifstream, ios>(t_1.live(), -3))
                } {
                    break 'next;
                }
                op_shl_char_traits_i8_i8_ptr(sink as *mut ostream, c"SF:".as_ptr());
                {
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    NormalizePath(t_2.p(), &raw const file_name, {
                        GetWorkingDirectory(t_3.p());
                        t_3.live()
                    });
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_char_traits_i8_allocator_i8(sink as *mut ostream, t_2.live()),
                        Some(endl_i8_char_traits_i8),
                    )
                };
                let mut lines = vector_u32::new();
                let _lines = rt::guard(&raw mut lines);
                let mut j: usize = 0;
                while j < Coverage_ScriptData::FunctionCount(&raw const script_data) {
                    {
                        let mut function_data = Coverage_ScriptData::GetFunctionData(&raw const script_data, j);
                        let _function_data = rt::guard(&raw mut function_data);
                        // Write function stats.
                        {
                            let start = crate::src::debug::debug_interface::Script::GetSourceLocation(
                                v8_Local_Script_dacc5::op_arrow(&raw const script),
                                Coverage_FunctionData::StartOffset(&raw const function_data),
                            );
                            let end = crate::src::debug::debug_interface::Script::GetSourceLocation(
                                v8_Local_Script_dacc5::op_arrow(&raw const script),
                                Coverage_FunctionData::EndOffset(&raw const function_data),
                            );
                            let start_line = Location::GetLineNumber(&raw const start);
                            let end_line = Location::GetLineNumber(&raw const end);
                            let count = Coverage_FunctionData::Count(&raw const function_data);
                            let mut function_name = Local_String_::new();
                            rt::large!(name_stream, stringstream);
                            stringstream::ctor(name_stream);
                            let _name_stream = rt::guard(name_stream);
                            if MaybeLocal_String_::ToLocal_String_(
                                &Coverage_FunctionData::Name(&raw const function_data),
                                &raw mut function_name,
                            ) {
                                {
                                    rt::temp!(t_4, string);
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        (name_stream as *mut u8).add(16) as *mut ostream,
                                        {
                                            ToSTLString(t_4.p(), isolate, function_name);
                                            t_4.live()
                                        },
                                    )
                                };
                            } else {
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_i32(
                                        op_shl_char_traits_i8_i8_ptr(
                                            (name_stream as *mut u8).add(16) as *mut ostream,
                                            c"<".as_ptr(),
                                        ),
                                        start_line.wrapping_add(1),
                                    ),
                                    c"-".as_ptr(),
                                );
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_i32(
                                        (name_stream as *mut u8).add(16) as *mut ostream,
                                        Location::GetColumnNumber(&raw const start),
                                    ),
                                    c">".as_ptr(),
                                );
                            }
                            {
                                rt::temp!(t_5, string);
                                stringstream::str__const(t_5.p(), name_stream);
                                WriteLcovDataForNamedRange(
                                    sink as *mut ostream,
                                    &raw mut lines,
                                    t_5.live(),
                                    start_line,
                                    end_line,
                                    count,
                                );
                            }
                        }
                        // Process inner blocks.
                        let mut k: usize = 0;
                        while k < Coverage_FunctionData::BlockCount(&raw const function_data) {
                            {
                                let mut block_data = Coverage_FunctionData::GetBlockData(&raw const function_data, k);
                                let _block_data = rt::guard(&raw mut block_data);
                                let start_line =
                                    LineFromOffset(script, Coverage_BlockData::StartOffset(&raw const block_data));
                                let end_line = LineFromOffset(
                                    script,
                                    Coverage_BlockData::EndOffset(&raw const block_data).wrapping_sub(1),
                                );
                                let count = Coverage_BlockData::Count(&raw const block_data);
                                WriteLcovDataForRange(&raw mut lines, start_line, end_line, count);
                            }
                            k = k.wrapping_add(1);
                        }
                    }
                    j = j.wrapping_add(1);
                }
                // Write per-line coverage. LCOV uses 1-based line numbers.
                let mut j: usize = 0;
                while j < vector_u32::size(&raw const lines) {
                    ostream::__Cr_op_shl_fn_54236(
                        ostream::op_shl_u32(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_usize(
                                    op_shl_char_traits_i8_i8_ptr(sink as *mut ostream, c"DA:".as_ptr()),
                                    j.wrapping_add(1),
                                ),
                                c",".as_ptr(),
                            ),
                            *vector_u32::op_index(&raw mut lines, j),
                        ),
                        Some(endl_i8_char_traits_i8),
                    );
                    j = j.wrapping_add(1);
                }
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_char_traits_i8_i8_ptr(sink as *mut ostream, c"end_of_record".as_ptr()),
                    Some(endl_i8_char_traits_i8),
                );
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn OnExit(isolate: *mut Isolate, dispose: bool) {
        NotifyIsolateShutdown(*g_default_platform.p(), isolate);
        let worker = Worker::GetCurrentWorker();
        if !worker.is_null() {
            // When invoking `quit` on a worker isolate, the worker needs to reach
            // State::kTerminated before invoking Isolate::Dispose. This is because the
            // main thread tries to terminate all workers at the end, which can happen
            // concurrently to Isolate::Dispose.
            Worker::EnterTerminatedState(worker);
        }
        if dispose {
            Isolate::Dispose(isolate);
        } else {
            // Normally, Dispose() prints counters. Benchmarks expect counters to be
            // printed on process exit, so do so manually if not disposing.
            Isolate::DumpAndResetStats(isolate);
        }
        // Simulate errors before disposing V8, as that resets flags (via
        // FlagList::ResetAllFlags()), but error simulation reads the random seed.
        if (*Shell_options.p()).simulate_errors.to_bool() && Self::is_valid_fuzz_script() {
            // Simulate several errors detectable by fuzzers behind a flag if the
            // minimum file size for fuzzing was executed.
            FuzzerMonitor::SimulateErrors();
        }
        if dispose {
            crate::include::v8_initialization::V8::Dispose();
            crate::include::v8_initialization::V8::DisposePlatform();
        }
        if (*Shell_options.p()).dump_counters.to_bool() || (*Shell_options.p()).dump_counters_nvp.to_bool() {
            Self::DumpCounters();
        }
        if (*Shell_options.p()).dump_system_memory_stats.to_bool() {
            let peak_memory_usage = OS::GetPeakMemoryUsageKb();
            ostream::__Cr_op_shl_fn_54236(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(cout.p(), c"System peak memory usage (kb): ".as_ptr()),
                    peak_memory_usage,
                ),
                Some(endl_i8_char_traits_i8),
            );
        }
        // Only delete the counters if we are done executing; after calling `quit`,
        // other isolates might still be running and accessing that memory. This is a
        // memory leak, which is OK in this case.
        if dispose {
            let p_1 = *Shell_counters_file_.p();
            if !p_1.is_null() {
                ((**(p_1 as *const *const OS_MemoryMappedFile_vtable)).delete)(p_1);
            }
            let p_2 = *Shell_counter_map_.p();
            if !p_2.is_null() {
                unordered_map_string_Counter_ptr::dtor(p_2);
                rt::operator_delete(p_2 as *mut rt::c_void);
            }
        }
    }

    pub unsafe fn DumpCounters() {
        let _mutex_guard = rt::scoped(MutexGuard::new(Shell_counter_mutex_.p()));
        let mut counters = rt::room!(vector_pair_string_Counter_ptr);
        vector_pair_string_Counter_ptr::ctor_b528(
            &raw mut counters,
            unordered_map_string_Counter_ptr::begin(*Shell_counter_map_.p()),
            unordered_map_string_Counter_ptr::end(*Shell_counter_map_.p()),
        );
        let _counters = rt::guard(&raw mut counters);
        sort_5d3b(
            vector_pair_string_Counter_ptr::begin(&raw mut counters),
            vector_pair_string_Counter_ptr::end(&raw mut counters),
        );
        if (*Shell_options.p()).dump_counters_nvp.to_bool() {
            // Dump counters as name-value pairs.
            for pair in rt::each(
                vector_pair_string_Counter_ptr::begin(&raw mut counters).__i_,
                vector_pair_string_Counter_ptr::end(&raw mut counters).__i_,
            ) {
                let mut key = rt::room!(string);
                string::__Cr_ctor_string_ref_366d5(&raw mut key, &raw const (*pair).first);
                let _key = rt::guard(&raw mut key);
                let counter = (*pair).second;
                if Counter::is_histogram(counter) {
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(cout.p(), c"\"c:".as_ptr()),
                                    &raw const key,
                                ),
                                c"\"=".as_ptr(),
                            ),
                            Counter::count(counter),
                        ),
                        c"\n".as_ptr(),
                    );
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(cout.p(), c"\"t:".as_ptr()),
                                    &raw const key,
                                ),
                                c"\"=".as_ptr(),
                            ),
                            Counter::sample_total(counter),
                        ),
                        c"\n".as_ptr(),
                    );
                } else {
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(cout.p(), c"\"".as_ptr()),
                                    &raw const key,
                                ),
                                c"\"=".as_ptr(),
                            ),
                            Counter::count(counter),
                        ),
                        c"\n".as_ptr(),
                    );
                }
            }
            return;
        }
        // Dump counters in formatted boxes.
        let kNameBoxSize: i32 = 64;
        let kValueBoxSize: i32 = 13;
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            string::ctor_0_usize(t_1.p(), kNameBoxSize as usize, b'-' as i8, rt::zeroed!(allocator_i8));
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(cout.p(), t_1.live()),
                        c"+".as_ptr(),
                    ),
                    {
                        string::ctor_0_usize(
                            t_2.p(),
                            kValueBoxSize.wrapping_sub(1) as usize,
                            b'-' as i8,
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                ),
                c"\n".as_ptr(),
            )
        };
        {
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(cout.p(), c"Name".as_ptr()),
                            {
                                string::ctor_0_usize(
                                    t_3.p(),
                                    kNameBoxSize.wrapping_sub(4) as usize,
                                    b' ' as i8,
                                    rt::zeroed!(allocator_i8),
                                );
                                t_3.live()
                            },
                        ),
                        c"| Value".as_ptr(),
                    ),
                    {
                        string::ctor_0_usize(
                            t_4.p(),
                            kValueBoxSize.wrapping_sub(7) as usize,
                            b' ' as i8,
                            rt::zeroed!(allocator_i8),
                        );
                        t_4.live()
                    },
                ),
                c"\n".as_ptr(),
            )
        };
        {
            rt::temp!(t_5, string);
            rt::temp!(t_6, string);
            string::ctor_0_usize(t_5.p(), kNameBoxSize as usize, b'-' as i8, rt::zeroed!(allocator_i8));
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(cout.p(), t_5.live()),
                        c"+".as_ptr(),
                    ),
                    {
                        string::ctor_0_usize(
                            t_6.p(),
                            kValueBoxSize.wrapping_sub(1) as usize,
                            b'-' as i8,
                            rt::zeroed!(allocator_i8),
                        );
                        t_6.live()
                    },
                ),
                c"\n".as_ptr(),
            )
        };
        for pair in rt::each(
            vector_pair_string_Counter_ptr::begin(&raw mut counters).__i_,
            vector_pair_string_Counter_ptr::end(&raw mut counters).__i_,
        ) {
            let mut key = rt::room!(string);
            string::__Cr_ctor_string_ref_366d5(&raw mut key, &raw const (*pair).first);
            let _key_2 = rt::guard(&raw mut key);
            let counter = (*pair).second;
            if Counter::is_histogram(counter) {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        ostream::__Cr_op_shl_fn_912af(
                            crate::lib::iomanip::op_shl_i8_char_traits_i8(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    ostream::__Cr_op_shl_fn_912af(
                                        crate::lib::iomanip::op_shl_i8_char_traits_i8(
                                            op_shl_char_traits_i8_i8_ptr(cout.p(), c"c:".as_ptr()),
                                            setw(kNameBoxSize.wrapping_sub(2)),
                                        ),
                                        Some(left),
                                    ),
                                    &raw const key,
                                ),
                                setw(kValueBoxSize),
                            ),
                            Some(right),
                        ),
                        Counter::count(counter),
                    ),
                    c"\n".as_ptr(),
                );
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        ostream::__Cr_op_shl_fn_912af(
                            crate::lib::iomanip::op_shl_i8_char_traits_i8(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    ostream::__Cr_op_shl_fn_912af(
                                        crate::lib::iomanip::op_shl_i8_char_traits_i8(
                                            op_shl_char_traits_i8_i8_ptr(cout.p(), c"t:".as_ptr()),
                                            setw(kNameBoxSize.wrapping_sub(2)),
                                        ),
                                        Some(left),
                                    ),
                                    &raw const key,
                                ),
                                setw(kValueBoxSize),
                            ),
                            Some(right),
                        ),
                        Counter::sample_total(counter),
                    ),
                    c"\n".as_ptr(),
                );
            } else {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        ostream::__Cr_op_shl_fn_912af(
                            crate::lib::iomanip::op_shl_i8_char_traits_i8(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    ostream::__Cr_op_shl_fn_912af(
                                        crate::lib::iomanip::op_shl_i8_char_traits_i8(cout.p(), setw(kNameBoxSize)),
                                        Some(left),
                                    ),
                                    &raw const key,
                                ),
                                setw(kValueBoxSize),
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

pub unsafe fn Dummy(arg: *mut i8) {}

impl FuzzerMonitor {
    #[inline(never)]
    pub unsafe fn SimulateErrors() {
        // Initialize a fresh RNG to not interfere with JS execution.
        let mut rng = unique_ptr_RandomNumberGenerator::new_1b33();
        let _rng = rt::guard(&raw mut rng);
        let seed = (*v8_flags.p()).random_seed.to_i32() as isize;
        if seed != 0 {
            unique_ptr_RandomNumberGenerator::op_assign(&raw mut rng, &mut rt::scoped(make_unique_30c3(seed)).0);
        } else {
            unique_ptr_RandomNumberGenerator::op_assign(
                &raw mut rng,
                &mut rt::scoped(make_unique_RandomNumberGenerator_0()).0,
            );
        }
        let p = RandomNumberGenerator::NextDouble(rng.op_arrow());
        if p < 0.1 {
            Self::ControlFlowViolation();
        } else if p < 0.2 {
            Self::DCheck();
        } else if p < 0.3 {
            Self::Fatal();
        } else if p < 0.4 {
            Self::ObservableDifference();
        } else if p < 0.5 {
            Self::UndefinedBehavior();
        } else if p < 0.6 {
            Self::UseAfterFree();
        } else if p < 0.7 {
            Self::UseOfUninitializedValue();
        }
    }

    #[inline(never)]
    pub unsafe fn ControlFlowViolation() {
        // Control flow violation caught by CFI.
        let func: Option<unsafe fn()> = rt::bit_cast(Some(Dummy as unsafe fn(*mut i8)));
        rt::known(func)();
    }

    #[inline(never)]
    pub unsafe fn DCheck() {
        // Caught in debug builds.
    }

    #[inline(never)]
    pub unsafe fn Fatal() { rt::fatal!(V8_Fatal, c"Fake error.") }

    #[inline(never)]
    pub unsafe fn ObservableDifference() {
        // Observable difference caught by differential fuzzing.
        rt::printf(c"___fake_difference___\n".as_ptr(), rt::va!());
    }

    #[inline(never)]
    pub unsafe fn UndefinedBehavior() {
        // Caught by UBSAN.
    }

    #[inline(never)]
    pub unsafe fn UseAfterFree() {
        let storage: *mut vector_bool = rt::operator_new(size_of::<vector_bool>()) as *mut vector_bool;
        vector_bool::ctor(storage, 3);
        if !storage.is_null() {
            vector_bool::dtor(storage);
            rt::operator_delete(storage as *mut rt::c_void);
        }
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new___bit_reference_vector_bool_1(&mut vector_bool::at(storage, 1))];
    }

    #[inline(never)]
    pub unsafe fn UseOfUninitializedValue() {
        let uninitialized = rt::room!([i32; 1]);
        if uninitialized[0] != 0 {}
    }
}

impl Shell {
    pub unsafe fn ReadChars(ret: *mut optional_UniqueArray_i8, name: *const i8) {
        if ShellOptions_DisallowReassignment_i32_0::to_i32(&raw const (*Shell_options.p()).read_from_tcp_port) >= 0 {
            Self::ReadCharsFromTcpPort(ret, name);
            return;
        }
        let file = OS::FOpen(name, c"rb".as_ptr());
        if file.is_null() {
            *ret = optional_UniqueArray_i8::new(nullopt);
            return;
        }
        fseek(file, 0, 2);
        let size = ftell(file) as usize;
        rewind(file);
        let mut chars = rt::room!(UniqueArray_i8);
        UniqueArray_i8::NewForOverwrite(&raw mut chars, size);
        let _chars = rt::guard(&raw mut chars);
        let mut i: usize = 0;
        while i < size {
            i = i.wrapping_add(fread(
                UniqueArray_i8::op_index(&raw const chars, i) as *mut rt::c_void,
                1,
                size.wrapping_sub(i),
                file,
            ));
            if ferror(file) != 0 {
                Fclose(file);
                *ret = optional_UniqueArray_i8::new(nullopt);
                return;
            }
        }
        Fclose(file);
        optional_UniqueArray_i8::ctor_UniqueArray_i8_0(ret, &raw mut chars);
    }

    pub unsafe fn ReadLines(isolate: *mut Isolate, name: *const i8) -> MaybeLocal_PrimitiveArray {
        let mut data = rt::room!(optional_UniqueArray_i8);
        Self::ReadChars(&raw mut data, name);
        let _data = rt::guard(&raw mut data);
        if !optional_UniqueArray_i8::to_bool(&raw const data) {
            return MaybeLocal_PrimitiveArray::new();
        }
        // TODO(C++23): Replace with std::ispanstream once Clang supports it.
        rt::large!(stream, stringstream);
        {
            rt::temp!(t_1, string);
            string::ctor_i8_ptr(
                t_1.p(),
                UniqueArray_i8::data(optional_UniqueArray_i8::op_arrow(&raw mut data)),
                UniqueArray_i8::size(optional_UniqueArray_i8::op_arrow(&raw mut data)),
                rt::zeroed!(allocator_i8),
            );
            stringstream::__Cr_ctor_string_ref_u32_119fb(stream, t_1.live(), ios_base::out | ios_base::in_);
        }
        let _stream = rt::guard(stream);
        let mut line = rt::room!(string);
        string::ctor(&raw mut line);
        let _line = rt::guard(&raw mut line);
        let mut lines = vector_string::__Cr_new_5aa64();
        let _lines = rt::guard(&raw mut lines);
        while ios::to_bool(rt::virtual_base_const::<istream, ios>(
            getline_i8_char_traits_i8_allocator_i8_i8(stream as *mut istream, &raw mut line, b'\n' as i8),
            -3,
        )) {
            vector_string::__Cr_emplace_back_string_ref_string_ref_1084_90317(&raw mut lines, &raw mut line);
        }
        // Create a Local<PrimitiveArray> off the read lines.
        let size = checked_cast_i32_CheckOnFailure_usize(vector_string::__Cr_size_const_b1cb9(&raw const lines));
        let exports = PrimitiveArray::New(isolate, size);
        for i in 0..size {
            let maybe_str = String_::NewFromUtf8(
                isolate,
                string::c_str(vector_string::__Cr_op_index_usize_63c67(&raw mut lines, i as usize)),
                new_string_type::kNormal,
                string::length(vector_string::__Cr_op_index_usize_63c67(&raw mut lines, i as usize)) as i32,
            );
            let mut str_ = Local_String_::new();
            if !MaybeLocal_String_::ToLocal_String_(&raw const maybe_str, &raw mut str_) {
                return MaybeLocal_PrimitiveArray::new();
            }
            PrimitiveArray::Set(
                Local_PrimitiveArray::op_arrow(&raw const exports),
                isolate,
                i,
                Local_Primitive::new_String_(str_),
            );
        }
        MaybeLocal_PrimitiveArray::new_PrimitiveArray(exports)
    }

    pub unsafe fn ReadBuffer(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let mut filename = rt::room!(SafeUtf8Value);
        SafeUtf8Value::ctor(&raw mut filename, isolate, FunctionCallbackInfo_Value::op_index(info, 0));
        let _filename = rt::guard(&raw mut filename);
        if !SafeUtf8Value::to_bool(&raw const filename) {
            return;
        }
        let mut data = rt::room!(optional_UniqueArray_i8);
        Self::ReadChars(&raw mut data, SafeUtf8Value::op_deref(&raw mut filename));
        let _data = rt::guard(&raw mut data);
        if !optional_UniqueArray_i8::to_bool(&raw const data) {
            rt::large!(error_msg, ostringstream);
            ostringstream::ctor(error_msg);
            let _error_msg = rt::guard(error_msg);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8(
                        op_shl_char_traits_i8_i8_ptr(error_msg as *mut ostream, c"Error reading file \"".as_ptr()),
                        string_view::new_i8_ptr_usize(
                            SafeUtf8Value::op_deref(&raw mut filename),
                            SafeUtf8Value::length(&raw const filename).min(50),
                        ),
                    ),
                    if SafeUtf8Value::length(&raw const filename) > 50 {
                        c"[...]".as_ptr()
                    } else {
                        rt::EMPTY.as_ptr()
                    },
                ),
                c"\"".as_ptr(),
            );
            {
                rt::temp!(t_1, string);
                ostringstream::str__const(t_1.p(), error_msg);
                ThrowError(isolate, string::to_string_view(t_1.live()))
            };
            return;
        }
        let buffer = ArrayBuffer::New_usize(
            isolate,
            UniqueArray_i8::size(optional_UniqueArray_i8::op_arrow(&raw mut data)),
            backing_store_initialization_mode::kZeroInitialized,
        );
        MemCopy(
            BackingStore::Data(
                rt::scoped(ArrayBufferBase::GetBackingStore(
                    Local_ArrayBuffer::op_arrow(&raw const buffer) as *mut ArrayBufferBase
                ))
                .0
                .op_arrow(),
            ),
            UniqueArray_i8::data(optional_UniqueArray_i8::op_arrow(&raw mut data)) as *const rt::c_void,
            UniqueArray_i8::size(optional_UniqueArray_i8::op_arrow(&raw mut data)),
        );
        ReturnValue_Value::Set_ArrayBuffer(&mut FunctionCallbackInfo_Value::GetReturnValue(info), buffer);
    }

    pub unsafe fn ReadLine(info: *const FunctionCallbackInfo_Value) {
        let mut input = Local_String_::new();
        if !MaybeLocal_String_::ToLocal_String_(
            &Self::ReadFromStdin(FunctionCallbackInfo_Value::GetIsolate(info)),
            &raw mut input,
        ) {
            rt::check!(input.base.base.IsEmpty(), V8_Fatal, c"input.IsEmpty()");
        }
        ReturnValue_Value::Set_String_(&mut FunctionCallbackInfo_Value::GetReturnValue(info), input);
    }

    // Reads a file into a memory blob.
    pub unsafe fn ReadFileData(
        isolate: *mut Isolate,
        name: *const i8,
        should_throw: bool,
    ) -> unique_ptr_MemoryMappedFile {
        let mut file = unique_ptr_MemoryMappedFile::new_ad07(OS_MemoryMappedFile::open(
            name,
            os_memory_mapped_file_file_mode::kReadOnly,
        ));
        let _file = rt::guard(&raw mut file);
        if !file.to_bool() {
            if should_throw {
                rt::large!(oss, ostringstream);
                ostringstream::ctor(oss);
                let _oss = rt::guard(oss);
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(oss as *mut ostream, c"Error loading file: ".as_ptr()),
                    TruncateForError(name),
                );
                ThrowError(isolate, ostringstream::view(oss));
            }
            return unique_ptr_MemoryMappedFile::new_3b89(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr_MemoryMappedFile::new(&raw mut file)
    }

    // Reads a file into a v8 string.
    pub unsafe fn ReadFile_Isolate_ptr(
        isolate: *mut Isolate,
        name: *const i8,
        should_throw: bool,
    ) -> MaybeLocal_String_ {
        let mut file = Self::ReadFileData(isolate, name, should_throw);
        let _file = rt::guard(&raw mut file);
        if !file.to_bool() {
            return MaybeLocal_String_::new();
        }
        let this_1 = file.op_arrow() as *const OS_MemoryMappedFile;
        let full_file_size: usize = PosixMemoryMappedFile::size(this_1 as *const PosixMemoryMappedFile);
        if full_file_size > String_::kMaxLength as usize {
            V8_Fatal(c"Input file too large (%zu bytes)".as_ptr(), rt::va!(full_file_size));
        }
        let size = full_file_size as i32;
        let this_2 = file.op_arrow() as *const OS_MemoryMappedFile;
        let chars = PosixMemoryMappedFile::memory(this_2 as *const PosixMemoryMappedFile) as *mut i8;
        CreateStringFromExternalData(isolate, string_view::new_i8_ptr_usize(chars, size as usize))
    }

    // Reads a file into a std::string.
    pub unsafe fn ReadFileToString(ret: *mut optional_string, name: *const i8) {
        let mut file = unique_ptr_MemoryMappedFile::new_ad07(OS_MemoryMappedFile::open(
            name,
            os_memory_mapped_file_file_mode::kReadOnly,
        ));
        let _file = rt::guard(&raw mut file);
        if !file.to_bool() {
            *ret = optional_string::__Cr_new_nullopt_t_e9fad(nullopt);
            return;
        }
        let this_1 = file.op_arrow() as *const OS_MemoryMappedFile;
        if PosixMemoryMappedFile::size(this_1 as *const PosixMemoryMappedFile) == 0 {
            {
                rt::temp!(t_2, string);
                string::ctor(t_2.p());
                optional_string::__Cr_ctor_string_0_string_ref_389_4b8f5(ret, t_2.live());
            }
            return;
        }
        {
            rt::temp!(t_3, string);
            string::ctor_i8_ptr(
                t_3.p(),
                {
                    let this_4 = file.op_arrow() as *const OS_MemoryMappedFile;
                    PosixMemoryMappedFile::memory(this_4 as *const PosixMemoryMappedFile)
                } as *const i8,
                {
                    let this_5 = file.op_arrow() as *const OS_MemoryMappedFile;
                    PosixMemoryMappedFile::size(this_5 as *const PosixMemoryMappedFile)
                },
                rt::zeroed!(allocator_i8),
            );
            optional_string::__Cr_ctor_string_0_string_ref_389_4b8f5(ret, t_3.live());
        }
    }

    pub unsafe fn WriteChars(name: *const i8, buffer: *mut u8, buffer_size: usize) {
        let file = Fopen(name, c"w".as_ptr());
        if file.is_null() {
            return;
        }
        fwrite(buffer as *const rt::c_void, 1, buffer_size, file);
        Fclose(file);
    }

    pub unsafe fn RunShell(isolate: *mut Isolate) {
        let mut context = Global_Context::new();
        let _context = rt::guard(&raw mut context);
        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            PersistentBase_Context::Reset_Context(
                &raw mut context.base,
                isolate,
                &Local_Context::New_PersistentBase_Context_ref(
                    isolate,
                    Shell_evaluation_context_.p() as *const PersistentBase_Context,
                ),
            );
        }
        let mut realm_scope = rt::room!(PerIsolateData_RealmScope);
        PerIsolateData_RealmScope::ctor(&raw mut realm_scope, isolate, &raw const context);
        let _realm_scope = rt::guard(&raw mut realm_scope);
        rt::printf(c"V8 version %s\n".as_ptr(), rt::va!(crate::include::v8_initialization::V8::GetVersion()));
        loop {
            let mut global_result = Global_Value::new();
            let _global_result = rt::guard(&raw mut global_result);
            let mut success = false;
            {
                let _scope_2 = rt::scoped(HandleScope::new(isolate));
                let mut context_scope = rt::room!(Context_Scope);
                Context_Scope::ctor(
                    &raw mut context_scope,
                    PersistentBase_Context::Get(&raw const context.base, isolate),
                );
                let _context_scope = rt::guard(&raw mut context_scope);
                rt::printf(c"d8> ".as_ptr(), rt::va!());
                let mut input = Local_String_::new();
                if !MaybeLocal_String_::ToLocal_String_(&Self::ReadFromStdin(isolate), &raw mut input) {
                    break;
                }
                let name = String_::NewFromUtf8Literal_5(
                    isolate,
                    c"(d8)".as_ptr() as *const [i8; 5],
                    new_string_type::kNormal,
                );
                success = Self::ExecuteSource(
                    isolate,
                    &Shell_Source::FromString(input),
                    name,
                    Self::kReportExceptions,
                    &raw mut global_result,
                );
                let _cmp = CmpEQImpl_bool_bool(success, !global_result.base.base.IsEmpty());
                rt::check!(_cmp, V8_Fatal, c"success == !global_result.IsEmpty()");
            }
            if !Self::FinishExecuting(isolate, &raw const context) {
                success = false;
            }
            if success {
                let _scope_3 = rt::scoped(HandleScope::new(isolate));
                let mut context_scope = rt::room!(Context_Scope);
                Context_Scope::ctor(
                    &raw mut context_scope,
                    PersistentBase_Context::Get(&raw const context.base, isolate),
                );
                let _context_scope_2 = rt::guard(&raw mut context_scope);
                let result = PersistentBase_Value::Get(&raw const global_result.base, isolate);
                if (*Shell_options.p()).test_shell {
                    if !Value::IsUndefined(Local_Value::op_arrow(&raw const result)) {
                        // If all went well and the result wasn't undefined then print
                        // the returned value.
                        let mut str_ = rt::room!(String__Utf8Value);
                        String__Utf8Value::ctor(&raw mut str_, isolate, result);
                        let _str = rt::guard(&raw mut str_);
                        fwrite(
                            String__Utf8Value::op_deref(&raw mut str_) as *const rt::c_void,
                            size_of::<i8>(),
                            String__Utf8Value::length(&raw const str_),
                            *stdout.p(),
                        );
                        rt::printf(c"\n".as_ptr(), rt::va!());
                    }
                } else {
                    let mut str_ = rt::room!(String__Utf8Value);
                    String__Utf8Value::ctor(
                        &raw mut str_,
                        isolate,
                        Local_Value::new_String_(Self::Stringify(isolate, result)),
                    );
                    let _str_2 = rt::guard(&raw mut str_);
                    fwrite(
                        String__Utf8Value::op_deref(&raw mut str_) as *const rt::c_void,
                        size_of::<i8>(),
                        String__Utf8Value::length(&raw const str_),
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
    pub base: V8Inspector_Channel,
    pub isolate_: *mut Isolate,
    pub context_: Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorFrontend_vtable {
    pub destroy: unsafe fn(*mut InspectorFrontend),
    pub delete: unsafe fn(*mut InspectorFrontend),
    pub sendResponse: unsafe fn(*mut InspectorFrontend, i32, usize),
    pub sendNotification: unsafe fn(*mut InspectorFrontend, usize),
    pub flushProtocolNotifications: unsafe fn(*mut InspectorFrontend),
}

pub static InspectorFrontend_VTABLE: rt::Const<(rt::VTable<InspectorFrontend_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InspectorFrontend_vtable {
            destroy: InspectorFrontend::dtor,
            delete: |p0| unsafe {
                InspectorFrontend::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            sendResponse: |p0, p1, p2| unsafe { InspectorFrontend::sendResponse(p0, p1, rt::same_bytes(p2)) },
            sendNotification: |p0, p1| unsafe { InspectorFrontend::sendNotification(p0, rt::same_bytes(p1)) },
            flushProtocolNotifications: InspectorFrontend::flushProtocolNotifications,
        },
    },));

impl InspectorFrontend {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, context: Local_Context) {
        *(this as *mut V8Inspector_Channel) = V8Inspector_Channel::new();
        (*this).base.vptr = &raw const InspectorFrontend_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global_Context::new();
        (*this).isolate_ = Isolate::GetCurrent();
        PersistentBase_Context::Reset_Context(&raw mut (*this).context_.base, (*this).isolate_, &raw const context);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Global_Context::dtor(&raw mut (*this).context_);
        V8Inspector_Channel::dtor(this as *mut V8Inspector_Channel);
    }

    #[inline]
    pub unsafe fn sendResponse(this: *mut Self, callId: i32, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
        let this_1 = message.op_arrow() as *const StringBuffer;
        Self::Send_(this, &((**(this_1 as *const *const StringBuffer_vtable)).string)(this_1));
    }

    #[inline]
    pub unsafe fn sendNotification(this: *mut Self, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
        let this_1 = message.op_arrow() as *const StringBuffer;
        Self::Send_(this, &((**(this_1 as *const *const StringBuffer_vtable)).string)(this_1));
    }

    #[inline]
    pub unsafe fn flushProtocolNotifications(this: *mut Self) {}

    #[inline]
    pub unsafe fn Send_(this: *mut Self, string: *const StringView) {
        let mut allow_script = rt::room!(Isolate_AllowJavascriptExecutionScope);
        Isolate_AllowJavascriptExecutionScope::ctor(&raw mut allow_script, (*this).isolate_);
        let _allow_script = rt::guard(&raw mut allow_script);
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        let context = PersistentBase_Context::Get(&raw const (*this).context_.base, (*this).isolate_);
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        if StringView::length(string) > String_::kMaxLength as usize {
            rt::fprintf(*stderr.p(), c"Response from inspector exceeds max string length.\n".as_ptr(), rt::va!());
            return;
        }
        let length = StringView::length(string) as i32;
        let message = MaybeLocal_String_::ToLocalChecked(&mut if StringView::is8Bit(string) {
            String_::NewFromOneByte((*this).isolate_, StringView::characters8(string), new_string_type::kNormal, length)
        } else {
            String_::NewFromTwoByte(
                (*this).isolate_,
                StringView::characters16(string),
                new_string_type::kNormal,
                length,
            )
        });
        let callback_name = String_::NewFromUtf8Literal_8(
            (*this).isolate_,
            c"receive".as_ptr() as *const [i8; 8],
            new_string_type::kInternalized,
        );
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, (*this).isolate_);
        let _try_catch = rt::guard(&raw mut try_catch);
        let mut callback = Local_Value::new();
        if !MaybeLocal_Value::ToLocal_Value(
            &Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
                context,
                Local_Value::new_String_(callback_name),
            ),
            &raw mut callback,
        ) {
            return;
        }
        if Value::IsFunction(Local_Value::op_arrow(&raw const callback)) {
            let i_isolate = (*this).isolate_ as *mut crate::src::execution::isolate::Isolate;
            let i_callback =
                Utils::OpenDirectHandle_Data_ptr(Local_Value::op_deref(&raw const callback) as *const Data, false);
            let i_receiver = DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                crate::src::execution::isolate::Isolate::factory(i_isolate) as *mut FactoryBase_Factory,
            ));
            let mut i_args: [DirectHandle_Object; 1] = [DirectHandle_Object::new_String__DirectHandle_String_(
                Utils::OpenDirectHandle_String__ptr(Local_String_::op_deref(&raw const message), false),
            )];
            let mut maybe_exception = MaybeDirectHandle_Object::new();
            __ignore_type::op_assign_MaybeDirectHandle_Object(
                ignore_.p(),
                &Execution::TryCall(
                    i_isolate,
                    i_callback,
                    i_receiver,
                    base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(
                        &raw mut i_args,
                    )
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                    execution_message_handling::kKeepPending,
                    &raw mut maybe_exception,
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorClient {
    pub base: V8InspectorClient,
    pub channel_: unique_ptr_Channel,
    pub inspector_: unique_ptr_V8Inspector,
    pub session_: unique_ptr_V8InspectorSession,
    pub is_paused: bool,
    pub context_: Global_Context,
    pub isolate_: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorClient_vtable {
    pub destroy: unsafe fn(*mut InspectorClient),
    pub delete: unsafe fn(*mut InspectorClient),
    pub runMessageLoopOnPause: unsafe fn(*mut InspectorClient, i32),
    pub runMessageLoopOnInstrumentationPause: unsafe fn(*mut InspectorClient, i32),
    pub quitMessageLoopOnPause: unsafe fn(*mut InspectorClient),
    pub runIfWaitingForDebugger: unsafe fn(*mut InspectorClient, i32),
    pub muteMetrics: unsafe fn(*mut InspectorClient, i32),
    pub unmuteMetrics: unsafe fn(*mut InspectorClient, i32),
    pub beginUserGesture: unsafe fn(*mut InspectorClient),
    pub endUserGesture: unsafe fn(*mut InspectorClient),
    pub deepSerialize: unsafe fn(*mut InspectorClient, usize, i32, usize) -> unique_ptr_DeepSerializationResult,
    pub valueSubtype: unsafe fn(*mut InspectorClient, usize) -> unique_ptr_StringBuffer,
    pub descriptionForValueSubtype: unsafe fn(*mut InspectorClient, usize, usize) -> unique_ptr_StringBuffer,
    pub isInspectableHeapObject: unsafe fn(*mut InspectorClient, usize) -> bool,
    pub ensureDefaultContextInGroup: unsafe fn(*mut InspectorClient, i32) -> Local_Context,
    pub beginEnsureAllContextsInGroup: unsafe fn(*mut InspectorClient, i32),
    pub endEnsureAllContextsInGroup: unsafe fn(*mut InspectorClient, i32),
    pub installAdditionalCommandLineAPI: unsafe fn(*mut InspectorClient, usize, usize),
    pub consoleAPIMessage: unsafe fn(
        *mut InspectorClient,
        i32,
        Isolate_MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub consoleAPIMessage_2: unsafe fn(
        *mut InspectorClient,
        i32,
        i32,
        Isolate_MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub memoryInfo: unsafe fn(*mut InspectorClient, *mut Isolate, usize) -> MaybeLocal_Value,
    pub consoleTime: unsafe fn(*mut InspectorClient, *mut Isolate, usize),
    pub consoleTimeEnd: unsafe fn(*mut InspectorClient, *mut Isolate, usize),
    pub consoleTimeStamp: unsafe fn(*mut InspectorClient, *mut Isolate, usize),
    pub consoleTimeStampWithArgs: unsafe fn(*mut InspectorClient, *mut Isolate, usize, *const LocalVector_Value),
    pub consoleClear: unsafe fn(*mut InspectorClient, i32),
    pub currentTimeMS: unsafe fn(*mut InspectorClient) -> f64,
    pub startRepeatingTimer: unsafe fn(*mut InspectorClient, f64, Option<unsafe fn(*mut rt::c_void)>, *mut rt::c_void),
    pub cancelTimer: unsafe fn(*mut InspectorClient, *mut rt::c_void),
    pub canExecuteScripts: unsafe fn(*mut InspectorClient, i32) -> bool,
    pub maxAsyncCallStackDepthChanged: unsafe fn(*mut InspectorClient, i32),
    pub resourceNameToUrl: unsafe fn(*mut InspectorClient, *const StringView) -> unique_ptr_StringBuffer,
    pub generateUniqueId: unsafe fn(*mut InspectorClient) -> isize,
    pub dispatchError: unsafe fn(*mut InspectorClient, usize, usize, usize),
}

impl rt::Destroy for InspectorClient {
    #[inline(always)]
    unsafe fn destroy(this: *mut InspectorClient) { InspectorClient::dtor(this) }
}

pub static InspectorClient_VTABLE: rt::Const<(rt::VTable<InspectorClient_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorClient_vtable {
        destroy: InspectorClient::dtor,
        delete: |p0| unsafe {
            InspectorClient::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        runMessageLoopOnPause: InspectorClient::runMessageLoopOnPause,
        runMessageLoopOnInstrumentationPause: |p0, p1| unsafe {
            V8InspectorClient::runMessageLoopOnInstrumentationPause(p0 as *mut V8InspectorClient, p1)
        },
        quitMessageLoopOnPause: InspectorClient::quitMessageLoopOnPause,
        runIfWaitingForDebugger: |p0, p1| unsafe {
            V8InspectorClient::runIfWaitingForDebugger(p0 as *mut V8InspectorClient, p1)
        },
        muteMetrics: |p0, p1| unsafe { V8InspectorClient::muteMetrics(p0 as *mut V8InspectorClient, p1) },
        unmuteMetrics: |p0, p1| unsafe { V8InspectorClient::unmuteMetrics(p0 as *mut V8InspectorClient, p1) },
        beginUserGesture: |p0| unsafe { V8InspectorClient::beginUserGesture(p0 as *mut V8InspectorClient) },
        endUserGesture: |p0| unsafe { V8InspectorClient::endUserGesture(p0 as *mut V8InspectorClient) },
        deepSerialize: |p0, p1, p2, p3| unsafe {
            V8InspectorClient::deepSerialize(p0 as *mut V8InspectorClient, rt::same_bytes(p1), p2, rt::same_bytes(p3))
        },
        valueSubtype: |p0, p1| unsafe {
            V8InspectorClient::valueSubtype(p0 as *mut V8InspectorClient, rt::same_bytes(p1))
        },
        descriptionForValueSubtype: |p0, p1, p2| unsafe {
            V8InspectorClient::descriptionForValueSubtype(
                p0 as *mut V8InspectorClient,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        isInspectableHeapObject: |p0, p1| unsafe {
            V8InspectorClient::isInspectableHeapObject(p0 as *mut V8InspectorClient, rt::same_bytes(p1))
        },
        ensureDefaultContextInGroup: InspectorClient::ensureDefaultContextInGroup,
        beginEnsureAllContextsInGroup: |p0, p1| unsafe {
            V8InspectorClient::beginEnsureAllContextsInGroup(p0 as *mut V8InspectorClient, p1)
        },
        endEnsureAllContextsInGroup: |p0, p1| unsafe {
            V8InspectorClient::endEnsureAllContextsInGroup(p0 as *mut V8InspectorClient, p1)
        },
        installAdditionalCommandLineAPI: |p0, p1, p2| unsafe {
            V8InspectorClient::installAdditionalCommandLineAPI(
                p0 as *mut V8InspectorClient,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        consoleAPIMessage: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
            V8InspectorClient::consoleAPIMessage(p0 as *mut V8InspectorClient, p1, p2, p3, p4, p5, p6, p7)
        },
        consoleAPIMessage_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
            V8InspectorClient::consoleAPIMessage_i32(p0 as *mut V8InspectorClient, p1, p2, p3, p4, p5, p6, p7, p8)
        },
        memoryInfo: |p0, p1, p2| unsafe {
            V8InspectorClient::memoryInfo(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
        },
        consoleTime: |p0, p1, p2| unsafe {
            V8InspectorClient::consoleTime(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
        },
        consoleTimeEnd: |p0, p1, p2| unsafe {
            V8InspectorClient::consoleTimeEnd(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
        },
        consoleTimeStamp: |p0, p1, p2| unsafe {
            V8InspectorClient::consoleTimeStamp(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
        },
        consoleTimeStampWithArgs: |p0, p1, p2, p3| unsafe {
            V8InspectorClient::consoleTimeStampWithArgs(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2), p3)
        },
        consoleClear: |p0, p1| unsafe { V8InspectorClient::consoleClear(p0 as *mut V8InspectorClient, p1) },
        currentTimeMS: |p0| unsafe { V8InspectorClient::currentTimeMS(p0 as *mut V8InspectorClient) },
        startRepeatingTimer: |p0, p1, p2, p3| unsafe {
            V8InspectorClient::startRepeatingTimer(p0 as *mut V8InspectorClient, p1, p2, p3)
        },
        cancelTimer: |p0, p1| unsafe { V8InspectorClient::cancelTimer(p0 as *mut V8InspectorClient, p1) },
        canExecuteScripts: |p0, p1| unsafe { V8InspectorClient::canExecuteScripts(p0 as *mut V8InspectorClient, p1) },
        maxAsyncCallStackDepthChanged: |p0, p1| unsafe {
            V8InspectorClient::maxAsyncCallStackDepthChanged(p0 as *mut V8InspectorClient, p1)
        },
        resourceNameToUrl: |p0, p1| unsafe { V8InspectorClient::resourceNameToUrl(p0 as *mut V8InspectorClient, p1) },
        generateUniqueId: |p0| unsafe { V8InspectorClient::generateUniqueId(p0 as *mut V8InspectorClient) },
        dispatchError: |p0, p1, p2, p3| unsafe {
            V8InspectorClient::dispatchError(
                p0 as *mut V8InspectorClient,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
    },
},));

impl InspectorClient {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, global_context: *const Global_Context, connect: bool) {
        *(this as *mut V8InspectorClient) = V8InspectorClient::new();
        (*this).base.vptr = &raw const InspectorClient_VTABLE.0.0.slots as *const rt::Table;
        (*this).channel_ = unique_ptr_Channel::new_default_delete_Channel_0();
        (*this).inspector_ = unique_ptr_V8Inspector::new_default_delete_V8Inspector_0();
        (*this).session_ = unique_ptr_V8InspectorSession::new_f754();
        (*this).is_paused = false;
        (*this).context_ = Global_Context::new();
        (*this).isolate_ = std::ptr::null_mut::<Isolate>();
        if !connect {
            return;
        }
        (*this).isolate_ = isolate;
        let context = PersistentBase_Context::Get(global_context as *const PersistentBase_Context, isolate);
        let p_1 = rt::operator_new(size_of::<InspectorFrontend>()) as *mut InspectorFrontend;
        InspectorFrontend::ctor(p_1, context);
        unique_ptr_Channel::reset(&raw mut (*this).channel_, p_1 as *mut V8Inspector_Channel);
        unique_ptr_V8Inspector::op_assign(
            &raw mut (*this).inspector_,
            &mut rt::scoped(V8Inspector::create((*this).isolate_, this as *mut V8InspectorClient)).0,
        );
        let this_2 = (*this).inspector_.op_arrow();
        unique_ptr_V8InspectorSession::op_assign(
            &raw mut (*this).session_,
            &mut rt::scoped(V8InspectorImpl::connect(
                this_2 as *mut V8InspectorImpl,
                1,
                (*this).channel_.get(),
                StringView::new(),
                V8Inspector::kFullyTrusted,
                V8Inspector::kNotWaitingForDebugger,
            ))
            .0,
        );
        Context::SetAlignedPointerInEmbedderData(
            Local_Context::op_arrow(&raw const context),
            kInspectorClientIndex as i32,
            this as *mut rt::c_void,
            kInspectorClientTag,
        );
        let this_3 = (*this).inspector_.op_arrow();
        V8InspectorImpl::contextCreated(
            this_3 as *mut V8InspectorImpl,
            &V8ContextInfo::new(context, Self::kContextGroupId, StringView::new()),
        );
        let function =
            Local_Value::new_Function(MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local_FunctionTemplate::op_arrow(&FunctionTemplate::New(
                    (*this).isolate_,
                    Some(Self::SendInspectorMessage),
                    Local_Data::new(),
                    Local_Signature::new(),
                    0,
                    constructor_behavior::kAllow,
                    side_effect_type::kHasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                context,
            )));
        let function_name = String_::NewFromUtf8Literal_5(
            (*this).isolate_,
            c"send".as_ptr() as *const [i8; 5],
            new_string_type::kInternalized,
        );
        rt::check!(
            Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
                context,
                Local_Value::new_String_(function_name),
                function
            )),
            V8_Fatal,
            c"context->Global()->Set(context, function_name, function).FromJust()"
        );
        PersistentBase_Context::Reset_Context_PersistentBase_Context_ref(
            &raw mut (*this).context_.base,
            (*this).isolate_,
            global_context as *const PersistentBase_Context,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const InspectorClient_VTABLE.0.0.slots as *const rt::Table;
        'body: {
            // The InspectorClient is stack-allocated in RunMainIsolate(). Async tasks
            // (e.g. WebAssembly compilation) may outlive that frame and later invoke
            // `send()` in the old context. Clear the raw pointer we stashed in the
            // context's embedder data so those calls fail safely instead of touching
            // dead stack memory.
            if (*this).isolate_.is_null() {
                break 'body;
            }
            let _scope = rt::scoped(HandleScope::new((*this).isolate_));
            let context = PersistentBase_Context::Get(&raw const (*this).context_.base, (*this).isolate_);
            Context::SetAlignedPointerInEmbedderDataV2(
                Local_Context::op_arrow(&raw const context),
                kInspectorClientIndex as i32,
                std::ptr::null_mut::<rt::c_void>(),
                kInspectorClientTag,
            );
        }
        Global_Context::dtor(&raw mut (*this).context_);
        unique_ptr_V8InspectorSession::dtor(&raw mut (*this).session_);
        unique_ptr_V8Inspector::dtor(&raw mut (*this).inspector_);
        unique_ptr_Channel::dtor(&raw mut (*this).channel_);
        V8InspectorClient::dtor(this as *mut V8InspectorClient);
    }

    #[inline]
    pub unsafe fn runMessageLoopOnPause(this: *mut Self, contextGroupId: i32) {
        let mut allow_script = rt::room!(Isolate_AllowJavascriptExecutionScope);
        Isolate_AllowJavascriptExecutionScope::ctor(&raw mut allow_script, (*this).isolate_);
        let _allow_script = rt::guard(&raw mut allow_script);
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, (*this).isolate_);
        let _try_catch = rt::guard(&raw mut try_catch);
        let callback_name = String_::NewFromUtf8Literal_23(
            (*this).isolate_,
            c"handleInspectorMessage".as_ptr() as *const [i8; 23],
            new_string_type::kInternalized,
        );
        let context = PersistentBase_Context::Get(&raw const (*this).context_.base, (*this).isolate_);
        let mut callback = Local_Value::new();
        if !MaybeLocal_Value::ToLocal_Value(
            &Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
                context,
                Local_Value::new_String_(callback_name),
            ),
            &raw mut callback,
        ) {
            return;
        }
        if !Value::IsFunction(Local_Value::op_arrow(&raw const callback)) {
            return;
        }
        // Running the message loop below may trigger the execution of a stackless
        // GC. We need to override the embedder stack state, to force scanning the
        // stack, if this happens.
        let heap = crate::src::execution::isolate::Isolate::heap(
            (*this).isolate_ as *mut crate::src::execution::isolate::Isolate,
        );
        let mut stack_scanning_scope = rt::room!(EmbedderStackStateScope);
        EmbedderStackStateScope::ctor(
            &raw mut stack_scanning_scope,
            heap,
            embedder_stack_state_origin::kExplicitInvocation,
            embedder_stack_state::kMayContainHeapPointers,
        );
        let _stack_scanning_scope = rt::guard(&raw mut stack_scanning_scope);
        TryCatch::SetVerbose(&raw mut try_catch, true);
        (*this).is_paused = true;
        while (*this).is_paused {
            {
                let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_MaybeLocal_Value(&mut Function::Call(
                    Local_Function::op_arrow(&callback.As_Function()),
                    context,
                    Local_Value::new_Primitive(Undefined((*this).isolate_)),
                    0,
                    std::ptr::null_mut::<Local_Value>(),
                ))];
            }
            if TryCatch::HasCaught(&raw const try_catch) {
                (*this).is_paused = false;
            }
        }
    }

    #[inline]
    pub unsafe fn quitMessageLoopOnPause(this: *mut Self) { (*this).is_paused = false; }

    #[inline]
    pub unsafe fn GetSession(context: Local_Context) -> *mut V8InspectorSession {
        let inspector_client = Context::GetAlignedPointerFromEmbedderData(
            Local_Context::op_arrow(&raw const context),
            kInspectorClientIndex as i32,
            kInspectorClientTag,
        ) as *mut Self;
        if !inspector_client.is_null() {
            (*inspector_client).session_.get()
        } else {
            std::ptr::null_mut::<V8InspectorSession>()
        }
    }

    #[inline]
    pub unsafe fn ensureDefaultContextInGroup(this: *mut Self, group_id: i32) -> Local_Context {
        PersistentBase_Context::Get(&raw const (*this).context_.base, (*this).isolate_)
    }

    #[inline]
    pub unsafe fn SendInspectorMessage(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Isolate::GetCurrentContext(isolate);
        ReturnValue_Value::Set_Primitive(&mut FunctionCallbackInfo_Value::GetReturnValue(info), Undefined(isolate));
        let mut message = Local_String_::new();
        if !MaybeLocal_String_::ToLocal_String_(
            &Value::ToString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)), context),
            &raw mut message,
        ) {
            return;
        }
        let session = Self::GetSession(context);
        if session.is_null() {
            return;
        }
        let length = String_::Length(Local_String_::op_arrow(&raw const message)) as u32;
        let mut buffer = __Cr_unique_ptr_u16_array_96984::new_u16_ptr_7b33(rt::operator_new(rt::array_size::<u16>(
            length as usize,
            0,
        )) as *mut u16);
        let _buffer = rt::guard(&raw mut buffer);
        String_::Write(
            Local_String_::op_arrow(&raw const message),
            isolate,
            0,
            length,
            buffer.get(),
            String__WriteFlags::kNone as i32,
        );
        let message_view = StringView::new_u16_ptr(buffer.get(), length as usize);
        {
            let mut seal_handle_scope = rt::room!(SealHandleScope);
            SealHandleScope::ctor(&raw mut seal_handle_scope, isolate);
            let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
            V8InspectorSessionImpl::dispatchProtocolMessage(
                session as *mut V8InspectorSessionImpl,
                message_view,
                StringView::new(),
            );
        }
        ReturnValue_Value::Set_Boolean(&mut FunctionCallbackInfo_Value::GetReturnValue(info), True(isolate));
    }

    pub const kContextGroupId: i32 = 1;
}

impl SourceGroup {
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).thread_.is_null() {
            ((**((*this).thread_ as *const *const Thread_vtable)).delete)((*this).thread_);
        }
        (*this).thread_ = std::ptr::null_mut::<Thread>();
        ParkingSemaphore::dtor(&raw mut (*this).done_semaphore_);
        ParkingSemaphore::dtor(&raw mut (*this).next_semaphore_);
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

pub unsafe fn AddBundleModule(isolate: *mut Isolate, name: *const string, content: *const string) -> bool {
    {
        let mut lock_guard = rt::room!(ParkedMutexGuard);
        ParkedMutexGuard::ctor_LocalIsolate_ptr(
            &raw mut lock_guard,
            crate::src::execution::isolate::Isolate::main_thread_local_isolate(
                isolate as *mut crate::src::execution::isolate::Isolate,
            ),
            LazyMutex::Pointer(bundle_module_files_mutex.p()),
        );
        let _lock_guard = rt::guard(&raw mut lock_guard);
        if unordered_map_string_string::emplace_string_ref_string_ref(bundle_module_files.p(), name, content).second {
            return true;
        }
    }
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(cout.p(), c"Error: Duplicate bundle module: ".as_ptr()),
            name,
        ),
        c"\n".as_ptr(),
    );
    false
}

pub static kBundleMarkerPrefix: rt::Const<[i8; 14]> = rt::Const::new(rt::chars(b"// JS_BUNDLE_"));

pub static kBundleScriptMarker: rt::Const<[i8; 20]> = rt::Const::new(rt::chars(b"// JS_BUNDLE_SCRIPT"));

// One part of a bundle: the marker line (without the line break) and the
// content up to the next marker.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BundlePart {
    pub header: string,
    pub content: string,
}

impl rt::Destroy for BundlePart {
    #[inline(always)]
    unsafe fn destroy(this: *mut BundlePart) { BundlePart::dtor(this) }
}

impl BundlePart {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).header, &raw mut (*p1).header);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).content, &raw mut (*p1).content);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).content);
        string::dtor(&raw mut (*this).header);
    }
}

// Splits a bundle into its parts. Returns false if the content is not a bundle.
pub unsafe fn SplitBundle(content: *const string, parts: *mut vector_BundlePart) -> bool {
    // Find the first // JS_BUNDLE_ comment. It's either
    // "// JS_BUNDLE_SCRIPT", "// JS_BUNDLE_MODULE:filename.mjs", or "//
    // JS_BUNDLE_MODULE_ENTRYPOINT". Then find either the end of the file, or the
    // next // JS_BUNDLE_ comment. Between those locations, we have our file (or
    // module).
    let mut marker_prefix = rt::room!(string);
    string::ctor_0(&raw mut marker_prefix, kBundleMarkerPrefix.p() as *const i8, rt::zeroed!(allocator_i8));
    let _marker_prefix = rt::guard(&raw mut marker_prefix);
    let mut pos: usize = 0;
    // Skip whitespace and comments before the first marker.
    while pos < string::length(content) {
        if isspace(*string::op_index_const(content, pos) as i32) != 0 {
            pos = pos.wrapping_add(1);
            continue;
        }
        if pos.wrapping_add(2) <= string::length(content) && *string::op_index_const(content, pos) as u8 == b'/' {
            if *string::op_index_const(content, pos.wrapping_add(1)) as u8 == b'/' {
                // Check if it's a marker.
                if string::compare_usize_usize_string_ref_const(
                    content,
                    pos,
                    string::length(&raw const marker_prefix),
                    &raw const marker_prefix,
                ) == 0
                {
                    break;
                }
                // Skip single line comment.
                pos = string::find(content, b'\n' as i8, pos);
                if pos == usize::MAX {
                    return false;
                }
                pos = pos.wrapping_add(1);
                continue;
            } else if *string::op_index_const(content, pos.wrapping_add(1)) as u8 == b'*' {
                // Skip multi-line comment.
                pos = string::find_i8_ptr_usize_const(content, c"*/".as_ptr(), pos.wrapping_add(2));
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
    if pos >= string::length(content) {
        return false;
    }
    while pos < string::length(content) {
        // We expect a marker at pos.
        if string::compare_usize_usize_string_ref_const(
            content,
            pos,
            string::length(&raw const marker_prefix),
            &raw const marker_prefix,
        ) != 0
        {
            break;
        }
        let nl_pos = string::find(content, b'\n' as i8, pos);
        let mut header = rt::room!(string);
        string::ctor(&raw mut header);
        let _header = rt::guard(&raw mut header);
        if nl_pos == usize::MAX {
            {
                rt::temp!(t_1, string);
                string::substr(t_1.p(), content, pos, usize::MAX);
                string::__Cr_op_assign_string_ref_7549b(&raw mut header, t_1.live())
            };
            pos = string::length(content);
        } else {
            {
                rt::temp!(t_2, string);
                string::substr(t_2.p(), content, pos, nl_pos.wrapping_sub(pos));
                string::__Cr_op_assign_string_ref_7549b(&raw mut header, t_2.live())
            };
            if !string::empty(&raw const header) && *string::back(&raw mut header) == 13 {
                string::pop_back(&raw mut header);
            }
            pos = nl_pos.wrapping_add(1);
        }
        // Find the next marker.
        let next_marker = string::find_string_ref(content, &raw const marker_prefix, pos);
        let part_end: usize = if next_marker == usize::MAX { string::length(content) } else { next_marker };
        {
            rt::temp!(t_3, BundlePart);
            let v_4 = t_3.p();
            string::__Cr_ctor_string_ref_c350e(&raw mut (*v_4).header, &raw mut header);
            string::substr(&raw mut (*v_4).content, content, pos, part_end.wrapping_sub(pos));
            vector_BundlePart::push_back(parts, t_3.live());
        }
        pos = part_end;
    }
    true
}

pub unsafe fn TryExecuteBundle(
    isolate: *mut Isolate,
    content: *const string,
    file_name: Local_String_,
    out_success: *mut bool,
) -> bool {
    // We first gather all scripts and modules, and then execute the scripts and
    // the module entrypoints in order.
    let mut parts = vector_BundlePart::new();
    let _parts = rt::guard(&raw mut parts);
    if !SplitBundle(content, &raw mut parts) {
        return false;
    }
    let mut script_marker = rt::room!(string);
    string::ctor_0(&raw mut script_marker, kBundleScriptMarker.p() as *const i8, rt::zeroed!(allocator_i8));
    let _script_marker = rt::guard(&raw mut script_marker);
    let mut module_marker_prefix = rt::room!(string);
    string::ctor_0(&raw mut module_marker_prefix, c"// JS_BUNDLE_MODULE:".as_ptr(), rt::zeroed!(allocator_i8));
    let _module_marker_prefix = rt::guard(&raw mut module_marker_prefix);
    let mut entrypoint_marker_prefix = rt::room!(string);
    string::ctor_0(
        &raw mut entrypoint_marker_prefix,
        c"// JS_BUNDLE_MODULE_ENTRYPOINT".as_ptr(),
        rt::zeroed!(allocator_i8),
    );
    let _entrypoint_marker_prefix = rt::guard(&raw mut entrypoint_marker_prefix);
    let mut execution_order = vector_ExecutionItem::new();
    let _execution_order = rt::guard(&raw mut execution_order);
    for part in rt::each(vector_BundlePart::begin(&raw mut parts).__i_, vector_BundlePart::end(&raw mut parts).__i_) {
        let header: *const string = &raw const (*part).header;
        let part_content: *const string = &raw const (*part).content;
        if op_eq_i8_char_traits_i8_allocator_i8_string_ref(header, &raw const script_marker) {
            {
                rt::temp!(t_1, TryExecuteBundle_ExecutionItem);
                let v_2 = t_1.p();
                (*v_2).type_ = TryExecuteBundle_ExecutionItem::kScript;
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_2).content_or_name, part_content);
                vector_ExecutionItem::push_back(&raw mut execution_order, t_1.live());
            }
        } else if string::starts_with_string_view(header, string::to_string_view(&raw const module_marker_prefix)) {
            let mut m_name = rt::room!(string);
            string::substr(&raw mut m_name, header, string::length(&raw const module_marker_prefix), usize::MAX);
            let _m_name = rt::guard(&raw mut m_name);
            let mut normalized_name = rt::room!(string);
            {
                rt::temp!(t_3, string);
                GetWorkingDirectory(t_3.p());
                NormalizeModuleSpecifier(&raw mut normalized_name, &raw const m_name, t_3.live());
            }
            let _normalized_name = rt::guard(&raw mut normalized_name);
            if !AddBundleModule(isolate, &raw const normalized_name, part_content) {
                *out_success = false;
                return true;
            }
        } else if string::starts_with_string_view(header, string::to_string_view(&raw const entrypoint_marker_prefix)) {
            let mut m_name = rt::room!(string);
            string::ctor(&raw mut m_name);
            let _m_name_2 = rt::guard(&raw mut m_name);
            if string::length(header) > string::length(&raw const entrypoint_marker_prefix)
                && *string::op_index_const(header, string::length(&raw const entrypoint_marker_prefix)) as u8 == b':'
            {
                {
                    rt::temp!(t_4, string);
                    string::substr(
                        t_4.p(),
                        header,
                        string::length(&raw const entrypoint_marker_prefix).wrapping_add(1),
                        usize::MAX,
                    );
                    string::__Cr_op_assign_string_ref_7549b(&raw mut m_name, t_4.live())
                };
            } else {
                {
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, string);
                    rt::temp!(t_5, string);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_5.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_3740(t_6.p(), c"entrypoint_".as_ptr(), {
                                to_string_i32(t_7.p(), {
                                    let v_9 = *bundle_anon_module_counter.p();
                                    *bundle_anon_module_counter.p() = v_9.wrapping_add(1);
                                    v_9
                                });
                                t_7.live()
                            });
                            t_6.live()
                        },
                        c".mjs".as_ptr(),
                    );
                    string::__Cr_op_assign_string_ref_7549b(&raw mut m_name, t_5.live())
                };
            }
            let mut normalized_name = rt::room!(string);
            {
                rt::temp!(t_10, string);
                GetWorkingDirectory(t_10.p());
                NormalizeModuleSpecifier(&raw mut normalized_name, &raw const m_name, t_10.live());
            }
            let _normalized_name_2 = rt::guard(&raw mut normalized_name);
            if !AddBundleModule(isolate, &raw const normalized_name, part_content) {
                *out_success = false;
                return true;
            }
            {
                rt::temp!(t_11, TryExecuteBundle_ExecutionItem);
                let v_12 = t_11.p();
                (*v_12).type_ = TryExecuteBundle_ExecutionItem::kModuleEntrypoint;
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_12).content_or_name, &raw const normalized_name);
                vector_ExecutionItem::push_back(&raw mut execution_order, t_11.live());
            }
        } else {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(cout.p(), c"Warning: Unknown bundle marker: ".as_ptr()),
                    header,
                ),
                c"\n".as_ptr(),
            );
        }
    }
    // Second pass: Execution
    for item in rt::each(
        vector_ExecutionItem::begin(&raw mut execution_order).__i_,
        vector_ExecutionItem::end(&raw mut execution_order).__i_,
    ) {
        Shell::set_script_executed();
        if (*item).type_ as i32 == TryExecuteBundle_ExecutionItem::kScript as i32 {
            let source = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                string::c_str(&raw const (*item).content_or_name),
                new_string_type::kNormal,
                -1,
            ));
            if !Shell::ExecuteSource(
                isolate,
                &Shell_Source::FromString(source),
                file_name,
                Shell::kReportExceptions,
                std::ptr::null_mut::<Global_Value>(),
            ) {
                *out_success = false;
            }
        } else if (*item).type_ as i32 == TryExecuteBundle_ExecutionItem::kModuleEntrypoint as i32 {
            if !Shell::ExecuteModule(isolate, string::c_str(&raw const (*item).content_or_name)) {
                *out_success = false;
            }
        }
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryExecuteBundle_ExecutionItem {
    pub type_: TryExecuteBundle_ExecutionItem_Type,
    pub content_or_name: string,
}

impl rt::Destroy for TryExecuteBundle_ExecutionItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut TryExecuteBundle_ExecutionItem) { TryExecuteBundle_ExecutionItem::dtor(this) }
}

impl TryExecuteBundle_ExecutionItem {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).type_ = (*p1).type_;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).content_or_name, &raw mut (*p1).content_or_name);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).content_or_name); }
}

pub type TryExecuteBundle_ExecutionItem_Type = u32;
impl TryExecuteBundle_ExecutionItem {
    pub const kScript: TryExecuteBundle_ExecutionItem_Type = 0;
    pub const kModuleEntrypoint: TryExecuteBundle_ExecutionItem_Type = 1;
}

impl SourceGroup {
    pub unsafe fn ReadBundleReprlScripts(this: *mut Self, scripts: *mut vector_string) -> bool {
        let mut file_name: *const i8 = std::ptr::null::<i8>();
        let mut i = (*this).begin_offset_;
        while i < (*this).end_offset_ {
            'next: {
                let arg = *(*this).argv_.offset(i as isize);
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
            i = i.wrapping_add(1);
        }
        if file_name.is_null() {
            rt::printf(c"Error: --bundle-reprl needs exactly one bundle file\n".as_ptr(), rt::va!());
            return false;
        }
        let mut content = rt::room!(optional_string);
        Shell::ReadFileToString(&raw mut content, file_name);
        let _content = rt::guard(&raw mut content);
        if !optional_string::__Cr_to_bool_const_a2d0d(&raw const content) {
            rt::printf(c"Error reading '%s'\n".as_ptr(), rt::va!(file_name));
            return false;
        }
        let mut parts = vector_BundlePart::new();
        let _parts = rt::guard(&raw mut parts);
        if !SplitBundle(optional_string::__Cr_op_deref_925f3(&raw mut content), &raw mut parts) {
            rt::printf(c"Error: '%s' is not a bundle\n".as_ptr(), rt::va!(file_name));
            return false;
        }
        for part in rt::each(vector_BundlePart::begin(&raw mut parts).__i_, vector_BundlePart::end(&raw mut parts).__i_)
        {
            if !op_eq_i8_char_traits_i8_allocator_i8(&raw const (*part).header, kBundleScriptMarker.p() as *const i8) {
                rt::printf(
                    c"Error: --bundle-reprl supports only %s parts, not: %s\n".as_ptr(),
                    rt::va!(kBundleScriptMarker.p() as *const i8, string::c_str(&raw const (*part).header)),
                );
                return false;
            }
            vector_string::__Cr_push_back_string_ref_206d1(scripts, &raw mut (*part).content);
        }
        true
    }

    pub unsafe fn Execute(this: *mut Self, isolate: *mut Isolate) -> bool {
        let mut success: bool = true;
        let mut i = (*this).begin_offset_;
        'outer: while i < (*this).end_offset_ {
            'next: {
                let mut arg = *(*this).argv_.offset(i as isize);
                if arg.is_null() {
                    break 'next;
                }
                // When we hit -C, switch to the new CWD and stay there
                if i == (*Shell_options.p()).post_filtering_cwd_index {
                    {
                        rt::temp!(t_1, string);
                        ShellOptions_DisallowReassignment_string_0::to_string(
                            t_1.p(),
                            &raw const (*Shell_options.p()).cwd,
                        );
                        Shell::ChangeWorkingDirectory(t_1.live(), true)
                    };
                    break 'next;
                }
                if strcmp(arg, c"-e".as_ptr()) == 0 && i.wrapping_add(1) < (*this).end_offset_ {
                    // Execute argument given to -e option directly.
                    let _handle_scope = rt::scoped(HandleScope::new(isolate));
                    let file_name = String_::NewFromUtf8Literal_8(
                        isolate,
                        c"unnamed".as_ptr() as *const [i8; 8],
                        new_string_type::kNormal,
                    );
                    let mut source = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                        isolate,
                        *(*this).argv_.offset(i.wrapping_add(1) as isize),
                        new_string_type::kNormal,
                        -1,
                    ));
                    Shell::set_script_executed();
                    if !Shell::ExecuteSource(
                        isolate,
                        &Shell_Source::FromString(source),
                        file_name,
                        Shell::kReportExceptions,
                        std::ptr::null_mut::<Global_Value>(),
                    ) {
                        success = false;
                        break 'outer;
                    }
                    i = i.wrapping_add(1);
                    break 'next;
                } else if ends_with(arg, c".mjs".as_ptr()) {
                    Shell::set_script_executed();
                    if !Shell::ExecuteModule(isolate, arg) {
                        success = false;
                        break 'outer;
                    }
                    break 'next;
                } else if strcmp(arg, c"--module".as_ptr()) == 0 && i.wrapping_add(1) < (*this).end_offset_ {
                    // Treat the next file as a module.
                    i = i.wrapping_add(1);
                    arg = *(*this).argv_.offset(i as isize);
                    Shell::set_script_executed();
                    if !Shell::ExecuteModule(isolate, arg) {
                        success = false;
                        break 'outer;
                    }
                    break 'next;
                } else if strcmp(arg, c"--json".as_ptr()) == 0 && i.wrapping_add(1) < (*this).end_offset_ {
                    // Treat the next file as a JSON file.
                    i = i.wrapping_add(1);
                    arg = *(*this).argv_.offset(i as isize);
                    Shell::set_script_executed();
                    if !Shell::LoadJSON(isolate, arg) {
                        success = false;
                        break 'outer;
                    }
                    break 'next;
                } else if *arg.add(0) as u8 == b'-' {
                    // Ignore other options. They have been parsed already.
                    break 'next;
                }
                // Use all other arguments as names of files to load and run.
                let _handle_scope_2 = rt::scoped(HandleScope::new(isolate));
                let file_name = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                    isolate,
                    arg,
                    new_string_type::kNormal,
                    -1,
                ));
                if (*Shell_options.p()).bundle.to_bool() {
                    let mut source = Local_String_::new();
                    if !MaybeLocal_String_::ToLocal_String_(
                        &Shell::ReadFile_Isolate_ptr(isolate, arg, true),
                        &raw mut source,
                    ) {
                        rt::printf(c"Error reading '%s'\n".as_ptr(), rt::va!(arg));
                        OS::ExitProcess(1);
                    }
                    Shell::set_script_executed();
                    Shell::update_script_size(String_::Length(Local_String_::op_arrow(&raw const source)));
                    let mut handled_as_bundle: bool = false;
                    let mut utf8 = rt::room!(String__Utf8Value);
                    String__Utf8Value::ctor(&raw mut utf8, isolate, Local_Value::new_String_(source));
                    let _utf8 = rt::guard(&raw mut utf8);
                    let mut content = rt::room!(string);
                    string::ctor_i8_ptr(
                        &raw mut content,
                        String__Utf8Value::op_deref(&raw mut utf8),
                        String__Utf8Value::length(&raw const utf8),
                        rt::zeroed!(allocator_i8),
                    );
                    let _content = rt::guard(&raw mut content);
                    if TryExecuteBundle(isolate, &raw const content, file_name, &raw mut success) {
                        handled_as_bundle = true;
                        if !success {
                            break 'outer;
                        }
                    }
                    if !handled_as_bundle
                        && !Shell::ExecuteSource(
                            isolate,
                            &Shell_Source::FromString(source),
                            file_name,
                            Shell::kReportExceptions,
                            std::ptr::null_mut::<Global_Value>(),
                        )
                    {
                        success = false;
                        break 'outer;
                    }
                } else {
                    Shell::set_script_executed();
                    if !Shell::ExecuteSource(
                        isolate,
                        &Shell_Source::FromFile(arg),
                        file_name,
                        Shell::kReportExceptions,
                        std::ptr::null_mut::<Global_Value>(),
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

impl SourceGroup_IsolateThread {
    pub unsafe fn ctor(this: *mut Self, group: *mut SourceGroup) {
        Thread::ctor(this as *mut Thread, &GetThreadOptions(c"IsolateThread".as_ptr()));
        (*this).base.vptr = &raw const SourceGroup_IsolateThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).group_ = group;
    }
}

impl SourceGroup {
    pub unsafe fn ExecuteInThread(this: *mut Self) {
        rt::large!(create_params, Isolate_CreateParams);
        GetDefaultIsolateCreateParams(create_params);
        let _create_params = rt::guard(create_params);
        let mut isolate = Isolate::New(create_params);
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
            let console = MakeGarbageCollected_D8Console_Isolate_ptr_ref(
                CppHeap::GetAllocationHandle(Isolate::GetCppHeap(isolate)),
                &raw mut isolate,
            );
            Shell::Initialize(isolate, console, false);
            rt::large!(data, PerIsolateData);
            PerIsolateData::ctor(data, isolate);
            let _data = rt::guard(data);
            let mut i: i32 = 0;
            while i < ShellOptions_DisallowReassignment_i32_0::to_i32(&raw const (*Shell_options.p()).stress_runs) {
                ParkingSemaphore::ParkedWait_LocalIsolate_ptr(
                    &raw mut (*this).next_semaphore_,
                    crate::src::execution::isolate::Isolate::main_thread_local_isolate(
                        isolate as *mut crate::src::execution::isolate::Isolate,
                    ),
                );
                if __atomic_base_bool_0::to_bool(&raw const (*this).terminate_.base) {
                    break;
                }
                {
                    let mut global_context = Global_Context::new();
                    let _global_context = rt::guard(&raw mut global_context);
                    let _scope = rt::scoped(HandleScope::new(isolate));
                    let mut context = Local_Context::new();
                    if !MaybeLocal_Context::ToLocal_Context(&Shell::CreateEvaluationContext(isolate), &raw mut context)
                    {
                        break;
                    }
                    PersistentBase_Context::Reset_Context(&raw mut global_context.base, isolate, &raw const context);
                    let mut realm_scope = rt::room!(PerIsolateData_RealmScope);
                    PerIsolateData_RealmScope::ctor(&raw mut realm_scope, isolate, &raw const global_context);
                    let _realm_scope = rt::guard(&raw mut realm_scope);
                    let mut inspector_client = rt::room!(InspectorClient);
                    InspectorClient::ctor(
                        &raw mut inspector_client,
                        isolate,
                        &raw const global_context,
                        (*Shell_options.p()).enable_inspector.to_bool(),
                    );
                    let _inspector_client = rt::guard(&raw mut inspector_client);
                    // We cannot use a Context::Scope here, as it keeps a local handle to
                    // the context and SourceGroup::Execute may execute a non-nestable
                    // task, e.g. a stackless GC.
                    Context::Enter(Local_Context::op_arrow(&PersistentBase_Context::Get(
                        &raw const global_context.base,
                        isolate,
                    )));
                    Self::Execute(this, isolate);
                    Context::Exit(Local_Context::op_arrow(&PersistentBase_Context::Get(
                        &raw const global_context.base,
                        isolate,
                    )));
                    Shell::FinishExecuting(isolate, &raw const global_context);
                }
                Shell::CollectGarbage(isolate);
                Semaphore::Signal(&raw mut (*this).done_semaphore_.base);
                i = i.wrapping_add(1);
            }
            Shell::ResetOnProfileEndListener(isolate);
        }
        NotifyIsolateShutdown(*g_default_platform.p(), isolate);
        Isolate::Dispose(isolate);
    }

    pub unsafe fn StartExecuteInThread(this: *mut Self) {
        if (*this).thread_.is_null() {
            let p_1 = rt::operator_new(size_of::<SourceGroup_IsolateThread>()) as *mut SourceGroup_IsolateThread;
            SourceGroup_IsolateThread::ctor(p_1, this);
            (*this).thread_ = p_1 as *mut Thread;
            rt::check!(Thread::Start((*this).thread_), V8_Fatal, c"thread_->Start()");
        }
        Semaphore::Signal(&raw mut (*this).next_semaphore_.base);
    }

    pub unsafe fn WaitForThread(this: *mut Self, parked: *const ParkedScope) {
        if (*this).thread_.is_null() {
            return;
        }
        ParkingSemaphore::ParkedWait_ParkedScope_ref(&raw mut (*this).done_semaphore_, parked);
    }

    pub unsafe fn JoinThread(this: *mut Self, parked: *const ParkedScope) {
        if (*this).thread_.is_null() {
            return;
        }
        atomic_bool::op_assign(&raw mut (*this).terminate_, true);
        Semaphore::Signal(&raw mut (*this).next_semaphore_.base);
        Thread::Join((*this).thread_);
        if !(*this).thread_.is_null() {
            ((**((*this).thread_ as *const *const Thread_vtable)).delete)((*this).thread_);
        }
        (*this).thread_ = std::ptr::null_mut::<Thread>();
    }
}

impl SerializationDataQueue {
    pub unsafe fn Enqueue(this: *mut Self, mut data: unique_ptr_SerializationData) {
        let _data = rt::guard(&raw mut data);
        let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        vector_unique_ptr_SerializationData::push_back(&raw mut (*this).data_, &raw mut data);
    }

    pub unsafe fn Dequeue(this: *mut Self, out_data: *mut unique_ptr_SerializationData) -> bool {
        unique_ptr_SerializationData::reset(out_data, std::ptr::null_mut::<SerializationData>());
        let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        if vector_unique_ptr_SerializationData::empty(&raw const (*this).data_) {
            return false;
        }
        unique_ptr_SerializationData::op_assign(
            out_data,
            vector_unique_ptr_SerializationData::op_index(&raw mut (*this).data_, 0),
        );
        vector_unique_ptr_SerializationData::erase(
            &raw mut (*this).data_,
            __wrap_iter_9936::new_efad(vector_unique_ptr_SerializationData::begin(&raw mut (*this).data_)),
        );
        true
    }

    pub unsafe fn IsEmpty(this: *mut Self) -> bool {
        let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        vector_unique_ptr_SerializationData::empty(&raw const (*this).data_)
    }

    pub unsafe fn Clear(this: *mut Self) {
        let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        vector_unique_ptr_SerializationData::clear(&raw mut (*this).data_);
    }
}

impl Worker {
    pub unsafe fn ctor(this: *mut Self, parent_isolate: *mut Isolate, script: *const i8) {
        *(this as *mut enable_shared_from_this_Worker) = enable_shared_from_this_Worker::new();
        ParkingSemaphore::ctor(&raw mut (*this).out_semaphore_, 0);
        SerializationDataQueue::ctor(&raw mut (*this).out_queue_);
        (*this).thread_ = std::ptr::null_mut::<Thread>();
        (*this).script_ = StrDup(script);
        (*this).state_ = atomic_State::new();
        (*this).is_joined_ = false;
        ParkingSemaphore::ctor(&raw mut (*this).started_semaphore_, 0);
        (*this).task_runner_ = shared_ptr_TaskRunner::new();
        Mutex::ctor(&raw mut (*this).worker_mutex_);
        (*this).isolate_ = std::ptr::null_mut::<Isolate>();
        (*this).parent_isolate_ = parent_isolate;
        (*this).parent_task_runner_ = Platform::GetForegroundTaskRunner((*g_platform.p()).op_arrow(), parent_isolate);
        (*this).context_ = Global_Context::new();
        __atomic_base_State_0::store(&raw mut (*this).state_.base, worker_state::kReady, memory_order_seq_cst);
    }

    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(
            __atomic_base_State_0::load(&raw const (*this).state_.base, memory_order_seq_cst)
                == worker_state::kTerminated,
            V8_Fatal,
            c"state_.load() == State::kTerminated"
        );
        if !(*this).thread_.is_null() {
            ((**((*this).thread_ as *const *const Thread_vtable)).delete)((*this).thread_);
        }
        (*this).thread_ = std::ptr::null_mut::<Thread>();
        if !(*this).script_.is_null() {
            rt::operator_delete((*this).script_ as *mut rt::c_void);
        }
        (*this).script_ = std::ptr::null_mut::<i8>();
        Global_Context::dtor(&raw mut (*this).context_);
        shared_ptr_TaskRunner::dtor(&raw mut (*this).parent_task_runner_);
        Mutex::dtor(&raw mut (*this).worker_mutex_);
        shared_ptr_TaskRunner::dtor(&raw mut (*this).task_runner_);
        ParkingSemaphore::dtor(&raw mut (*this).started_semaphore_);
        SerializationDataQueue::dtor(&raw mut (*this).out_queue_);
        ParkingSemaphore::dtor(&raw mut (*this).out_semaphore_);
        enable_shared_from_this_Worker::dtor(this as *mut enable_shared_from_this_Worker);
    }

    pub unsafe fn is_running(this: *const Self) -> bool {
        __atomic_base_State_0::load(&raw const (*this).state_.base, memory_order_seq_cst) == worker_state::kRunning
    }

    pub unsafe fn StartWorkerThread(
        requester: *mut Isolate,
        mut worker: shared_ptr_Worker,
        priority: Thread_Priority,
    ) -> bool {
        let _worker = rt::guard(&raw mut worker);
        let mut expected: Worker_State = worker_state::kReady;
        rt::check!(
            __atomic_base_State_0::compare_exchange_strong(
                &raw mut (*worker.op_arrow()).state_.base,
                &raw mut expected,
                worker_state::kPrepareRunning,
                memory_order_seq_cst
            ),
            V8_Fatal,
            c"worker->state_.compare_exchange_strong(expected, State::kPrepareRunning)"
        );
        let thread: *mut Worker_WorkerThread =
            rt::operator_new(size_of::<Worker_WorkerThread>()) as *mut Worker_WorkerThread;
        Worker_WorkerThread::ctor(thread, shared_ptr_Worker::__Cr_new_shared_ptr_Worker_ref_a6a9a(worker), priority);
        (*worker.op_arrow()).thread_ = &raw mut (*thread).base.base;
        if !Thread::Start(&raw mut (*thread).base.base) {
            // If starting the thread fails, we must clean up the thread object and
            // clear worker->thread_. Otherwise, the strong reference cycle (Worker <->
            // WorkerThread) prevents the Worker shared_ptr from being freed, leaking
            // script_ and the Worker instance.
            // If starting succeeds, this cycle is resolved in WorkerThread::Run().
            (*worker.op_arrow()).thread_ = std::ptr::null_mut::<Thread>();
            __atomic_base_State_0::store(
                &raw mut (*worker.op_arrow()).state_.base,
                worker_state::kTerminated,
                memory_order_seq_cst,
            );
            if !thread.is_null() {
                ((**(thread as *const *const Worker_WorkerThread_vtable)).delete)(thread);
            }
            return false;
        }
        // Wait until the worker is ready to receive messages.
        ParkingSemaphore::ParkedWait_LocalIsolate_ptr(
            &raw mut (*worker.op_arrow()).started_semaphore_,
            crate::src::execution::isolate::Isolate::main_thread_local_isolate(
                requester as *mut crate::src::execution::isolate::Isolate,
            ),
        );
        Shell::AddRunningWorker(shared_ptr_Worker::__Cr_new_shared_ptr_Worker_ref_850fd(&raw mut worker));
        true
    }
}

impl Worker_WorkerThread {
    pub unsafe fn Run(this: *mut Self) {
        // Prevent a lifetime cycle from Worker -> WorkerThread -> Worker.
        // We must clear the worker_ field of the thread, but we keep the
        // worker alive via a stack root until the thread finishes execution
        // and removes itself from the running set. Thereafter the only
        // remaining reference can be from a JavaScript object via a Managed.
        let mut worker = shared_ptr_Worker::__Cr_new_shared_ptr_Worker_ref_850fd(&raw mut (*this).worker_);
        let _worker = rt::guard(&raw mut worker);
        shared_ptr_Worker::op_assign(
            &raw mut (*this).worker_,
            &mut rt::scoped(shared_ptr_Worker::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        );
        Worker::ExecuteInThread(worker.op_arrow());
        // Hand over our reference, so that it is dropped while holding the
        // workers_mutex_ (see Shell::RemoveRunningWorker). The Worker (and
        // therefore this WorkerThread) may be deleted by this call, so `this` must
        // not be accessed afterwards.
        Shell::RemoveRunningWorker(shared_ptr_Worker::__Cr_new_shared_ptr_Worker_ref_850fd(&raw mut worker));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessMessageTask {
    pub base: CancelableTask,
    pub worker_: shared_ptr_Worker,
    pub data_: unique_ptr_SerializationData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessMessageTask_vtable {
    pub destroy: unsafe fn(*mut ProcessMessageTask),
    pub delete: unsafe fn(*mut ProcessMessageTask),
    pub Run: unsafe fn(*mut ProcessMessageTask),
    pub RunInternal: unsafe fn(*mut ProcessMessageTask),
}

pub static ProcessMessageTask_VTABLE: rt::Const<(rt::VTable<ProcessMessageTask_vtable>, rt::VTable<Task_vtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: ProcessMessageTask_vtable {
                destroy: ProcessMessageTask::dtor,
                delete: |p0| unsafe {
                    ProcessMessageTask::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
                RunInternal: ProcessMessageTask::RunInternal,
            },
        },
        rt::VTable {
            offset_to_top: -32,
            type_info: std::ptr::null(),
            slots: Task_vtable {
                destroy: |p0| unsafe { ProcessMessageTask::dtor((p0 as *mut u8).sub(32) as *mut ProcessMessageTask) },
                delete: |p0| unsafe {
                    ProcessMessageTask::dtor((p0 as *mut u8).sub(32) as *mut ProcessMessageTask);
                    rt::operator_delete((p0 as *mut u8).sub(32) as *mut rt::c_void);
                },
                Run: |p0| unsafe { CancelableTask::Run((p0 as *mut u8).sub(32) as *mut CancelableTask) },
            },
        },
    ));

impl ProcessMessageTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base_Cancelable.vptr = &raw const ProcessMessageTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const ProcessMessageTask_VTABLE.0.1.slots as *const rt::Table;
        unique_ptr_SerializationData::dtor(&raw mut (*this).data_);
        shared_ptr_Worker::dtor(&raw mut (*this).worker_);
        CancelableTask::dtor(this as *mut CancelableTask);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        task_manager: *mut CancelableTaskManager,
        mut worker: shared_ptr_Worker,
        mut data: unique_ptr_SerializationData,
    ) {
        let _worker = rt::guard(&raw mut worker);
        let _data = rt::guard(&raw mut data);
        CancelableTask::ctor_CancelableTaskManager_ptr(this as *mut CancelableTask, task_manager);
        (*this).base.base_Cancelable.vptr = &raw const ProcessMessageTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const ProcessMessageTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).worker_ = shared_ptr_Worker::__Cr_new_shared_ptr_Worker_ref_a6a9a(worker);
        (*this).data_ = unique_ptr_SerializationData::new(&raw mut data);
    }

    #[inline]
    pub unsafe fn RunInternal(this: *mut Self) {
        Worker::ProcessMessage((*this).worker_.op_arrow(), unique_ptr_SerializationData::new(&raw mut (*this).data_));
    }
}

impl Worker {
    pub unsafe fn PostMessage(this: *mut Self, mut data: unique_ptr_SerializationData) {
        let _data = rt::guard(&raw mut data);
        let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).worker_mutex_));
        if !Self::is_running(this) {
            return;
        }
        let p_1 = rt::operator_new(size_of::<ProcessMessageTask>()) as *mut ProcessMessageTask;
        ProcessMessageTask::ctor(
            p_1,
            (*this).task_manager_,
            enable_shared_from_this_Worker::shared_from_this(this as *mut enable_shared_from_this_Worker),
            unique_ptr_SerializationData::new(&raw mut data),
        );
        let mut task = __Cr_unique_ptr_Task_abff1::new_default_delete_Task_0_Task_ptr(&raw mut (*p_1).base.base_Task);
        let _task = rt::guard(&raw mut task);
        TaskRunner::PostNonNestableTask(
            (*this).task_runner_.op_arrow(),
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a0448.p() }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateTask {
    pub base: CancelableTask,
    pub worker_: shared_ptr_Worker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateTask_vtable {
    pub destroy: unsafe fn(*mut TerminateTask),
    pub delete: unsafe fn(*mut TerminateTask),
    pub Run: unsafe fn(*mut TerminateTask),
    pub RunInternal: unsafe fn(*mut TerminateTask),
}

pub static TerminateTask_VTABLE: rt::Const<(rt::VTable<TerminateTask_vtable>, rt::VTable<Task_vtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: TerminateTask_vtable {
                destroy: TerminateTask::dtor,
                delete: |p0| unsafe {
                    TerminateTask::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
                RunInternal: TerminateTask::RunInternal,
            },
        },
        rt::VTable {
            offset_to_top: -32,
            type_info: std::ptr::null(),
            slots: Task_vtable {
                destroy: |p0| unsafe { TerminateTask::dtor((p0 as *mut u8).sub(32) as *mut TerminateTask) },
                delete: |p0| unsafe {
                    TerminateTask::dtor((p0 as *mut u8).sub(32) as *mut TerminateTask);
                    rt::operator_delete((p0 as *mut u8).sub(32) as *mut rt::c_void);
                },
                Run: |p0| unsafe { CancelableTask::Run((p0 as *mut u8).sub(32) as *mut CancelableTask) },
            },
        },
    ));

impl TerminateTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base_Cancelable.vptr = &raw const TerminateTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const TerminateTask_VTABLE.0.1.slots as *const rt::Table;
        shared_ptr_Worker::dtor(&raw mut (*this).worker_);
        CancelableTask::dtor(this as *mut CancelableTask);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, task_manager: *mut CancelableTaskManager, mut worker: shared_ptr_Worker) {
        let _worker = rt::guard(&raw mut worker);
        CancelableTask::ctor_CancelableTaskManager_ptr(this as *mut CancelableTask, task_manager);
        (*this).base.base_Cancelable.vptr = &raw const TerminateTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const TerminateTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).worker_ = shared_ptr_Worker::__Cr_new_shared_ptr_Worker_ref_a6a9a(worker);
    }

    #[inline]
    pub unsafe fn RunInternal(this: *mut Self) {
        let mut expected: Worker_State = worker_state::kTerminating;
        rt::check!(
            __atomic_base_State_0::compare_exchange_strong(
                &raw mut (*(*this).worker_.op_arrow()).state_.base,
                &raw mut expected,
                worker_state::kTerminated,
                memory_order_seq_cst
            ),
            V8_Fatal,
            c"worker_->state_.compare_exchange_strong(expected, Worker::State::kTerminated)"
        );
    }
}

impl Worker {
    pub unsafe fn GetMessage(this: *mut Self, requester: *mut Isolate) -> unique_ptr_SerializationData {
        let mut result = unique_ptr_SerializationData::new_1528();
        let _result = rt::guard(&raw mut result);
        while !SerializationDataQueue::Dequeue(&raw mut (*this).out_queue_, &raw mut result) {
            // If the worker is no longer running, and there are no messages in the
            // queue, don't expect any more messages from it.
            if !Self::is_running(this) {
                // Do try to read one more message from the queue though, in case a
                // message was posted between the previous Dequeue and the is_running()
                // check.
                SerializationDataQueue::Dequeue(&raw mut (*this).out_queue_, &raw mut result);
                break;
            }
            ParkingSemaphore::ParkedWait_LocalIsolate_ptr(
                &raw mut (*this).out_semaphore_,
                crate::src::execution::isolate::Isolate::main_thread_local_isolate(
                    requester as *mut crate::src::execution::isolate::Isolate,
                ),
            );
        }
        _result.forget();
        result
    }

    pub unsafe fn TryGetMessage(this: *mut Self) -> unique_ptr_SerializationData {
        let mut result = unique_ptr_SerializationData::new_1528();
        let _result = rt::guard(&raw mut result);
        if !SerializationDataQueue::Dequeue(&raw mut (*this).out_queue_, &raw mut result) {
            return unique_ptr_SerializationData::new_1875(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr_SerializationData::new(&raw mut result)
    }

    pub unsafe fn TerminateAndWaitForThread(this: *mut Self, parked: *const ParkedScope) {
        Self::Terminate(this);
        {
            let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).worker_mutex_));
            // Prevent double-joining.
            if (*this).is_joined_ {
                return;
            }
            (*this).is_joined_ = true;
        }
        Thread::Join((*this).thread_);
    }

    pub unsafe fn Terminate(this: *mut Self) {
        let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).worker_mutex_));
        let mut expected: Worker_State = worker_state::kRunning;
        if !__atomic_base_State_0::compare_exchange_strong(
            &raw mut (*this).state_.base,
            &raw mut expected,
            worker_state::kTerminating,
            memory_order_seq_cst,
        ) {
            return;
        }
        let p_1 = rt::operator_new(size_of::<TerminateTask>()) as *mut TerminateTask;
        TerminateTask::ctor(
            p_1,
            (*this).task_manager_,
            enable_shared_from_this_Worker::shared_from_this(this as *mut enable_shared_from_this_Worker),
        );
        let mut task = __Cr_unique_ptr_Task_abff1::new_default_delete_Task_0_Task_ptr(&raw mut (*p_1).base.base_Task);
        let _task = rt::guard(&raw mut task);
        TaskRunner::PostTask(
            (*this).task_runner_.op_arrow(),
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_71178.p() }),
        );
        // Also schedule an interrupt in case the worker is running code and never
        // returning to the event queue. Since we checked the state before, and we are
        // holding the {worker_mutex_}, it's safe to access the isolate.
        Isolate::TerminateExecution((*this).isolate_);
    }

    pub unsafe fn EnterTerminatedState(this: *mut Self) {
        let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).worker_mutex_));
        __atomic_base_State_0::store(&raw mut (*this).state_.base, worker_state::kTerminated, memory_order_seq_cst);
        rt::check!(!Self::is_running(this), V8_Fatal, c"!is_running()");
        shared_ptr_TaskRunner::reset(&raw mut (*this).task_runner_);
        (*this).task_manager_ = std::ptr::null_mut::<CancelableTaskManager>();
    }

    pub unsafe fn ProcessMessage(this: *mut Self, mut data: unique_ptr_SerializationData) {
        let _data = rt::guard(&raw mut data);
        if !Self::is_running(this) {
            return;
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let context = PersistentBase_Context::Get(&raw const (*this).context_.base, (*this).isolate_);
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        let global = Context::Global(Local_Context::op_arrow(&raw const context));
        // Get the message handler.
        let maybe_onmessage = Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const global),
            context,
            Local_Value::new_String_(String_::NewFromUtf8Literal_10(
                (*this).isolate_,
                c"onmessage".as_ptr() as *const [i8; 10],
                new_string_type::kInternalized,
            )),
        );
        let mut onmessage = Local_Value::new();
        if !MaybeLocal_Value::ToLocal_Value(&raw const maybe_onmessage, &raw mut onmessage)
            || !Value::IsFunction(Local_Value::op_arrow(&raw const onmessage))
        {
            return;
        }
        let onmessage_fun: Local_Function = onmessage.As_Function();
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, (*this).isolate_);
        let _try_catch = rt::guard(&raw mut try_catch);
        TryCatch::SetVerbose(&raw mut try_catch, true);
        let mut value = Local_Value::new();
        if MaybeLocal_Value::ToLocal_Value(
            &Shell::DeserializeValue((*this).isolate_, unique_ptr_SerializationData::new(&raw mut data)),
            &raw mut value,
        ) {
            let event = Object::New((*this).isolate_);
            Maybe_bool::ToChecked(&Object::CreateDataProperty_Local_Name(
                Local_Object::op_arrow(&raw const event),
                context,
                Local_Name::new_String_(String_::NewFromUtf8Literal_5(
                    (*this).isolate_,
                    c"data".as_ptr() as *const [i8; 5],
                    new_string_type::kInternalized,
                )),
                value,
            ));
            let mut argv: [Local_Value; 1] = [Local_Value::new_Object(event)];
            let result = Function::Call(
                Local_Function::op_arrow(&raw const onmessage_fun),
                context,
                Local_Value::new_Object(global),
                1,
                &raw mut argv as *mut Local_Value,
            );
        }
        if Isolate::IsExecutionTerminating((*this).isolate_) {
            // Re-schedule an interrupt in case the worker is going to run more code
            // and never return to the event queue.
            Isolate::TerminateExecution((*this).isolate_);
        }
    }

    pub unsafe fn ProcessMessages(this: *mut Self) {
        let i_isolate = (*this).isolate_ as *mut crate::src::execution::isolate::Isolate;
        let mut saved_context = rt::room!(SaveAndSwitchContext);
        SaveAndSwitchContext::ctor(&raw mut saved_context, i_isolate, Tagged_Context::new());
        let _saved_context = rt::guard(&raw mut saved_context);
        let mut shs = rt::room!(SealHandleScope);
        SealHandleScope::ctor(&raw mut shs, (*this).isolate_);
        let _shs = rt::guard(&raw mut shs);
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, (*this).isolate_);
        let _try_catch = rt::guard(&raw mut try_catch);
        TryCatch::SetVerbose(&raw mut try_catch, true);
        while Self::is_running(this)
            && PumpMessageLoop(*g_default_platform.p(), (*this).isolate_, message_loop_behavior::kWaitForWork)
        {
            if TryCatch::HasCaught(&raw const try_catch) {
                return;
            }
            if Self::is_running(this) {
                MicrotasksScope::PerformCheckpoint((*this).isolate_);
            }
        }
    }

    // static
    pub unsafe fn SetCurrentWorker(worker: *mut Self) {
        rt::check!((*current_worker_.p()).is_null(), V8_Fatal, c"(current_worker_) == nullptr");
        *current_worker_.p() = worker;
    }
}

// This tag value has been picked arbitrarily between 0 and
// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const kWorkerTag: u16 = 8;

impl Worker {
    // static
    pub unsafe fn GetCurrentWorker() -> *mut Self { *current_worker_.p() }

    pub unsafe fn ExecuteInThread(this: *mut Self) {
        rt::large!(create_params, Isolate_CreateParams);
        GetDefaultIsolateCreateParams(create_params);
        let _create_params = rt::guard(create_params);
        (*this).isolate_ = Isolate::New(create_params);
        // Make the Worker instance available to the whole thread.
        Self::SetCurrentWorker(this);
        shared_ptr_TaskRunner::op_assign(
            &raw mut (*this).task_runner_,
            &mut rt::scoped(Platform::GetForegroundTaskRunner(*g_default_platform.p(), (*this).isolate_)).0,
        );
        (*this).task_manager_ = crate::src::execution::isolate::Isolate::cancelable_task_manager(
            (*this).isolate_ as *mut crate::src::execution::isolate::Isolate,
        );
        let mut expected: Worker_State = worker_state::kPrepareRunning;
        rt::check!(
            __atomic_base_State_0::compare_exchange_strong(
                &raw mut (*this).state_.base,
                &raw mut expected,
                worker_state::kRunning,
                memory_order_seq_cst
            ),
            V8_Fatal,
            c"state_.compare_exchange_strong(expected, State::kRunning)"
        );
        // The Worker is now ready to receive messages.
        Semaphore::Signal(&raw mut (*this).started_semaphore_.base);
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new((*this).isolate_));
            let console = MakeGarbageCollected_D8Console_Isolate_ptr_ref(
                CppHeap::GetAllocationHandle(Isolate::GetCppHeap((*this).isolate_)),
                &raw mut (*this).isolate_,
            );
            Shell::Initialize((*this).isolate_, console, false);
            rt::large!(data, PerIsolateData);
            PerIsolateData::ctor(data, (*this).isolate_);
            let _data = rt::guard(data);
            rt::check!((*this).context_.base.base.IsEmpty(), V8_Fatal, c"context_.IsEmpty()");
            {
                let _scope = rt::scoped(HandleScope::new((*this).isolate_));
                let mut context = Local_Context::new();
                if MaybeLocal_Context::ToLocal_Context(
                    &Shell::CreateEvaluationContext((*this).isolate_),
                    &raw mut context,
                ) {
                    PersistentBase_Context::Reset_Context(
                        &raw mut (*this).context_.base,
                        (*this).isolate_,
                        &raw const context,
                    );
                    rt::check!(!(*this).context_.base.base.IsEmpty(), V8_Fatal, c"!context_.IsEmpty()");
                }
            }
            if !(*this).context_.base.base.IsEmpty() {
                {
                    let mut success = false;
                    let mut realm_scope = rt::room!(PerIsolateData_RealmScope);
                    PerIsolateData_RealmScope::ctor(
                        &raw mut realm_scope,
                        (*this).isolate_,
                        &raw const (*this).context_,
                    );
                    let _realm_scope = rt::guard(&raw mut realm_scope);
                    {
                        let _scope_2 = rt::scoped(HandleScope::new((*this).isolate_));
                        let mut context =
                            PersistentBase_Context::Get(&raw const (*this).context_.base, (*this).isolate_);
                        let mut context_scope = rt::room!(Context_Scope);
                        Context_Scope::ctor(&raw mut context_scope, context);
                        let _context_scope = rt::guard(&raw mut context_scope);
                        let global = Context::Global(Local_Context::op_arrow(&raw const context));
                        let this_value = Local_Value::new_External(External::New(
                            (*this).isolate_,
                            this as *mut rt::c_void,
                            kWorkerTag,
                        ));
                        let postmessage_fun_template = FunctionTemplate::New(
                            (*this).isolate_,
                            Some(Self::PostMessageOut),
                            Local_Data::new_Value(this_value),
                            Local_Signature::new(),
                            0,
                            constructor_behavior::kAllow,
                            side_effect_type::kHasSideEffect,
                            std::ptr::null::<CFunction>(),
                            0,
                            0,
                            0,
                        );
                        let mut postmessage_fun = Local_Function::new();
                        if MaybeLocal_Function::ToLocal_Function(
                            &FunctionTemplate::GetFunction(
                                Local_FunctionTemplate::op_arrow(&raw const postmessage_fun_template),
                                context,
                            ),
                            &raw mut postmessage_fun,
                        ) {
                            Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                                Local_Object::op_arrow(&raw const global),
                                context,
                                Local_Value::new_String_(String_::NewFromUtf8Literal_12(
                                    (*this).isolate_,
                                    c"postMessage".as_ptr() as *const [i8; 12],
                                    new_string_type::kInternalized,
                                )),
                                Local_Value::new_Function(postmessage_fun),
                            ));
                        }
                        let close_fun_template = FunctionTemplate::New(
                            (*this).isolate_,
                            Some(Self::Close),
                            Local_Data::new_Value(this_value),
                            Local_Signature::new(),
                            0,
                            constructor_behavior::kAllow,
                            side_effect_type::kHasSideEffect,
                            std::ptr::null::<CFunction>(),
                            0,
                            0,
                            0,
                        );
                        let mut close_fun = Local_Function::new();
                        if MaybeLocal_Function::ToLocal_Function(
                            &FunctionTemplate::GetFunction(
                                Local_FunctionTemplate::op_arrow(&raw const close_fun_template),
                                context,
                            ),
                            &raw mut close_fun,
                        ) {
                            Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                                Local_Object::op_arrow(&raw const global),
                                context,
                                Local_Value::new_String_(String_::NewFromUtf8Literal_6(
                                    (*this).isolate_,
                                    c"close".as_ptr() as *const [i8; 6],
                                    new_string_type::kInternalized,
                                )),
                                Local_Value::new_Function(close_fun),
                            ));
                        }
                        let importScripts_fun_template = FunctionTemplate::New(
                            (*this).isolate_,
                            Some(Self::ImportScripts),
                            Local_Data::new_Value(this_value),
                            Local_Signature::new(),
                            0,
                            constructor_behavior::kAllow,
                            side_effect_type::kHasSideEffect,
                            std::ptr::null::<CFunction>(),
                            0,
                            0,
                            0,
                        );
                        let mut importScripts_fun = Local_Function::new();
                        if MaybeLocal_Function::ToLocal_Function(
                            &FunctionTemplate::GetFunction(
                                Local_FunctionTemplate::op_arrow(&raw const importScripts_fun_template),
                                context,
                            ),
                            &raw mut importScripts_fun,
                        ) {
                            Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                                Local_Object::op_arrow(&raw const global),
                                context,
                                Local_Value::new_String_(String_::NewFromUtf8Literal_14(
                                    (*this).isolate_,
                                    c"importScripts".as_ptr() as *const [i8; 14],
                                    new_string_type::kInternalized,
                                )),
                                Local_Value::new_Function(importScripts_fun),
                            ));
                        }
                        // First run the script
                        let file_name = String_::NewFromUtf8Literal_8(
                            (*this).isolate_,
                            c"unnamed".as_ptr() as *const [i8; 8],
                            new_string_type::kNormal,
                        );
                        let source = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                            (*this).isolate_,
                            (*this).script_,
                            new_string_type::kNormal,
                            -1,
                        ));
                        success = Shell::ExecuteSource(
                            (*this).isolate_,
                            &Shell_Source::FromString(source),
                            file_name,
                            Shell::kReportExceptions,
                            std::ptr::null_mut::<Global_Value>(),
                        );
                    }
                    if !Shell::FinishExecuting((*this).isolate_, &raw const (*this).context_) {
                        success = false;
                    }
                    if success {
                        let mut handler_present = false;
                        {
                            let _scope_3 = rt::scoped(HandleScope::new((*this).isolate_));
                            let mut context =
                                PersistentBase_Context::Get(&raw const (*this).context_.base, (*this).isolate_);
                            let mut context_scope = rt::room!(Context_Scope);
                            Context_Scope::ctor(&raw mut context_scope, context);
                            let _context_scope_2 = rt::guard(&raw mut context_scope);
                            let global = Context::Global(Local_Context::op_arrow(&raw const context));
                            // Check that there's a message handler
                            let maybe_onmessage = Object::Get_Local_Context_Local_Value(
                                Local_Object::op_arrow(&raw const global),
                                context,
                                Local_Value::new_String_(String_::NewFromUtf8Literal_10(
                                    (*this).isolate_,
                                    c"onmessage".as_ptr() as *const [i8; 10],
                                    new_string_type::kInternalized,
                                )),
                            );
                            let mut onmessage = Local_Value::new();
                            handler_present =
                                MaybeLocal_Value::ToLocal_Value(&raw const maybe_onmessage, &raw mut onmessage)
                                    && Value::IsFunction(Local_Value::op_arrow(&raw const onmessage));
                        }
                        if handler_present {
                            // Now wait for messages.
                            Self::ProcessMessages(this);
                        }
                    }
                }
                Shell::CollectGarbage((*this).isolate_);
            }
            Self::EnterTerminatedState(this);
            Shell::ResetOnProfileEndListener((*this).isolate_);
            PersistentBase_Context::Reset(&raw mut (*this).context_.base);
            NotifyIsolateShutdown(*g_default_platform.p(), (*this).isolate_);
        }
        Isolate::Dispose((*this).isolate_);
        (*this).isolate_ = std::ptr::null_mut::<Isolate>();
        // Post nullptr to wake the thread waiting on GetMessage() if there is one.
        SerializationDataQueue::Enqueue(
            &raw mut (*this).out_queue_,
            unique_ptr_SerializationData::new_1875(std::ptr::null_mut::<rt::c_void>()),
        );
        Semaphore::Signal(&raw mut (*this).out_semaphore_.base);
        // Also post an cleanup task to the parent isolate, so that it sees that this
        // worker is terminated and can clean it up in a thread-safe way.
        {
            rt::temp!(t_3, shared_ptr_Worker);
            rt::temp!(t_4, unique_ptr_CleanUpWorkerTask);
            TaskRunner::PostTask(
                (*this).parent_task_runner_.op_arrow(),
                __Cr_unique_ptr_Task_abff1::new_dc5c({
                    let p_1 = &raw mut (*this).parent_isolate_;
                    *t_3.p() =
                        enable_shared_from_this_Worker::shared_from_this(this as *mut enable_shared_from_this_Worker);
                    let a_2 = t_3.live();
                    *t_4.p() = make_unique_848e(*p_1, a_2);
                    t_4.live()
                }),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2ce2a.p() }),
            );
        }
    }

    pub unsafe fn PostMessageOut(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo_Value::Length(info) < 1 {
            ThrowError_17(isolate, c"Invalid argument".as_ptr() as *const [i8; 17]);
            return;
        }
        let message = FunctionCallbackInfo_Value::op_index(info, 0);
        let transfer: Local_Value = if FunctionCallbackInfo_Value::Length(info) >= 2 {
            FunctionCallbackInfo_Value::op_index(info, 1)
        } else {
            Undefined(isolate).As_Value()
        };
        let mut data = Shell::SerializeValue(isolate, message, transfer);
        let _data = rt::guard(&raw mut data);
        if data.to_bool() {
            let this_value: Local_External = FunctionCallbackInfo_Value::DataV2(info).As_External();
            let worker = External::Value(Local_External::op_arrow(&raw const this_value), kWorkerTag) as *mut Self;
            SerializationDataQueue::Enqueue(
                &raw mut (*worker).out_queue_,
                unique_ptr_SerializationData::new(&raw mut data),
            );
            Semaphore::Signal(&raw mut (*worker).out_semaphore_.base);
            {
                rt::temp!(t_3, shared_ptr_Worker);
                rt::temp!(t_4, unique_ptr_CheckMessageFromWorkerTask);
                TaskRunner::PostTask(
                    (*worker).parent_task_runner_.op_arrow(),
                    __Cr_unique_ptr_Task_abff1::new_49fd({
                        let p_1 = &raw mut (*worker).parent_isolate_;
                        *t_3.p() = enable_shared_from_this_Worker::shared_from_this(
                            worker as *mut enable_shared_from_this_Worker,
                        );
                        let a_2 = t_3.live();
                        *t_4.p() = make_unique_29ac(*p_1, a_2);
                        t_4.live()
                    }),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ad189.p() }),
                );
            }
        }
    }

    pub unsafe fn ImportScripts(info: *const FunctionCallbackInfo_Value) { Shell::ExecuteFile(info); }

    pub unsafe fn Close(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let this_value: Local_External = FunctionCallbackInfo_Value::DataV2(info).As_External();
        let worker = External::Value(Local_External::op_arrow(&raw const this_value), kWorkerTag) as *mut Self;
        Self::Terminate(worker);
    }
}

// Match `arg` against `flag`, normalizing '_' to '-' and accepting both '-'
// and '--' for long flags (as well as "--nofoo" for "--no-foo"), matching
// FlagList::SetFlagsFromCommandLine. Returns a pointer to the remainder of
// `arg` after the matched flag name, or nullptr on mismatch.
pub unsafe fn MatchFlagPrefix(mut arg: *mut i8, mut flag: *const i8) -> *mut i8 {
    if arg.is_null() || *arg.add(0) as u8 != b'-' {
        return std::ptr::null_mut::<i8>();
    }
    flag = flag.add(1);
    arg = arg.add(1);
    let normalize_char = MatchFlagPrefix_Lambda { _empty: 0 };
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
            if MatchFlagPrefix_Lambda::call(&raw const normalize_char, *arg) as u8 == b'-' {
                arg = arg.add(1);
            }
        }
    }
    // Match the remaining characters, normalizing '_' in `arg` to '-'.
    while *flag != 0 {
        if MatchFlagPrefix_Lambda::call(&raw const normalize_char, *arg) != *flag {
            return std::ptr::null_mut::<i8>();
        }
        flag = flag.add(1);
        arg = arg.add(1);
    }
    arg
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchFlagPrefix_Lambda {
    pub _empty: u8,
}

impl MatchFlagPrefix_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, ch: i8) -> i8 { if ch as u8 == b'_' { b'-' as i8 } else { ch } }
}

pub unsafe fn FlagMatches(flag: *const i8, arg: *mut *mut i8, keep_flag: KeepFlag) -> bool {
    let rest = MatchFlagPrefix(*arg, flag) as *const i8;
    if !rest.is_null() && *rest == 0 {
        if !*KeepFlag::to_bool_ref(&raw const keep_flag) {
            *arg = std::ptr::null_mut::<i8>();
        }
        return true;
    }
    false
}

pub unsafe fn FlagWithArgMatches(
    flag: *const i8,
    flag_value: *mut *mut i8,
    argc: i32,
    argv: *mut *mut i8,
    i: *mut i32,
    keep_flag: KeepFlag,
) -> bool {
    let rest = MatchFlagPrefix(*argv.offset(*i as isize), flag);
    if !rest.is_null() {
        // Match against --flag=value
        if *rest as u8 == b'=' {
            *flag_value = rest.add(1);
            if !*KeepFlag::to_bool_ref(&raw const keep_flag) {
                *argv.offset(*i as isize) = std::ptr::null_mut::<i8>();
            }
            return true;
        }
        // Match against --flag value
        if *rest == 0 {
            let _cmp = CmpLTImpl_i32_i32(*i, argc.wrapping_sub(1));
            rt::check!(_cmp, V8_Fatal, c"*i < argc - 1");
            if !*KeepFlag::to_bool_ref(&raw const keep_flag) {
                *argv.offset(*i as isize) = std::ptr::null_mut::<i8>();
            }
            *i = (*i).wrapping_add(1);
            *flag_value = *argv.offset(*i as isize);
            if !*KeepFlag::to_bool_ref(&raw const keep_flag) {
                *argv.offset(*i as isize) = std::ptr::null_mut::<i8>();
            }
            return true;
        }
    }
    *flag_value = std::ptr::null_mut::<i8>();
    false
}

pub unsafe fn ReportFlagWarning(format: *const i8, va_: rt::Varargs) {
    OS::PrintError(c"Warning: ".as_ptr(), rt::va!());
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    OS::VPrintError(format, &raw mut args as *mut __va_list_tag);
    OS::PrintError(c"\n".as_ptr(), rt::va!());
}

impl Shell {
    pub unsafe fn SetOptions(mut argc: i32, argv: *mut *mut i8) -> bool {
        FlagValue_const_i8_ptr::Overwrite(&raw mut (*v8_flags.p()).flag_processing_mode, c"abort-on-error".as_ptr());
        ShellOptions_DisallowReassignment_const_i8_ptr_0::op_assign(
            &raw mut (*Shell_options.p()).d8_path,
            *argv.add(0),
        );
        let mut disallow_unsafe_flags: bool = false;
        let mut disallow_developer_only_features: bool = false;
        let mut flag_processing_mode_explicitly_set: bool = false;
        let mut i: i32 = 0;
        'outer: while i < argc {
            'next: {
                let mut flag_value: *mut i8 = std::ptr::null_mut::<i8>();
                if FlagMatches(c"--".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    i = i.wrapping_add(1);
                    while i < argc {
                        vector_const_i8_ptr::__Cr_push_back_i8_ptr_ref_6571c(
                            &raw mut (*Shell_options.p()).arguments,
                            argv.offset(i as isize) as *const *const i8,
                        );
                        *argv.offset(i as isize) = std::ptr::null_mut::<i8>();
                        i = i.wrapping_add(1);
                    }
                    break 'outer;
                } else if FlagMatches(c"--no-arguments".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).include_arguments,
                        false,
                    );
                } else if FlagMatches(c"--simulate-errors".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).simulate_errors,
                        true,
                    );
                } else if FlagWithArgMatches(
                    c"--flag-processing-mode".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    KeepFlag::new(true),
                ) {
                    if !flag_processing_mode_explicitly_set {
                        flag_processing_mode_explicitly_set = true;
                        if strcmp(flag_value, c"exit-on-error".as_ptr()) == 0 {
                            *check_d8_flag_contradictions.p() = true;
                            *exit_on_flag_contradictions.p() = true;
                        } else if strcmp(flag_value, c"ignore-contradictions".as_ptr()) == 0 {
                            *check_d8_flag_contradictions.p() = false;
                            *exit_on_flag_contradictions.p() = false;
                        } else if strcmp(flag_value, c"abort-on-error".as_ptr()) == 0 {
                            *check_d8_flag_contradictions.p() = true;
                            *exit_on_flag_contradictions.p() = false;
                        }
                    }
                } else if FlagMatches(c"--fuzzing".as_ptr(), argv.offset(i as isize), KeepFlag::new(true))
                    || FlagMatches(c"--sandbox-fuzzing".as_ptr(), argv.offset(i as isize), KeepFlag::new(true))
                    || FlagMatches(c"--sandbox-trap-fuzzing".as_ptr(), argv.offset(i as isize), KeepFlag::new(true))
                    || FlagMatches(
                        c"--allow-natives-for-differential-fuzzing".as_ptr(),
                        argv.offset(i as isize),
                        KeepFlag::new(true),
                    )
                {
                    // Match --fuzzing and all V8 flags that imply --fuzzing. V8 flag
                    // implications are only processed later in V8::Initialize(), so we need
                    // to manually mirror those implications (including --fuzzing implying
                    // --disallow-unsafe-flags) here for d8 option processing.
                    FlagValue_bool::Set(&raw mut (*v8_flags.p()).fuzzing, true);
                    disallow_unsafe_flags = true;
                    if !flag_processing_mode_explicitly_set {
                        *check_d8_flag_contradictions.p() = false;
                    }
                } else if FlagMatches(c"--run-as-security-poc".as_ptr(), argv.offset(i as isize), KeepFlag::new(true))
                    || FlagMatches(
                        c"--run-as-sandbox-security-poc".as_ptr(),
                        argv.offset(i as isize),
                        KeepFlag::new(true),
                    )
                {
                    // Setting the security poc flag automatically also sets the flag
                    // processing mode. We cannot use a regular implication on V8 flags here
                    // as we want to prevent --fuzzing or other --flag-processing-mode to
                    // override any behavior here.
                    flag_processing_mode_explicitly_set = true;
                    *check_d8_flag_contradictions.p() = true;
                    *exit_on_flag_contradictions.p() = true;
                    // Flag implications are only processed much later, so we need to manually
                    // establish this link here.
                    disallow_unsafe_flags = true;
                    disallow_developer_only_features = true;
                    FlagValue_const_i8_ptr::Set(
                        &raw mut (*v8_flags.p()).flag_processing_mode,
                        c"exit-on-error".as_ptr(),
                    );
                    // We require `--run-as-security-poc`or `--run-as-sandbox-security-poc` as
                    // first parameter to set the flag processing modes properly. The
                    // configuration then consistently bails out with exit(-1) for flag
                    // contradictions.
                    if i != 1 {
                        ReportFlagError(c"Flag '%s' must be the first parameter.".as_ptr(), *argv.offset(i as isize));
                    }
                } else if FlagMatches(c"--disallow-unsafe-flags".as_ptr(), argv.offset(i as isize), KeepFlag::new(true))
                {
                    disallow_unsafe_flags = true;
                } else if FlagMatches(
                    c"--disallow-developer-only-features".as_ptr(),
                    argv.offset(i as isize),
                    KeepFlag::new(true),
                ) {
                    disallow_developer_only_features = true;
                } else if FlagMatches(c"--version".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    rt::printf(
                        c"V8 version %s\n".as_ptr(),
                        rt::va!(crate::include::v8_initialization::V8::GetVersion()),
                    );
                    OS::ExitProcess(0);
                } else if FlagMatches(c"--shell".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).interactive_shell,
                        true,
                    );
                } else if FlagMatches(c"--test".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    (*Shell_options.p()).test_shell = true;
                } else if FlagMatches(c"--no-test".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    (*Shell_options.p()).test_shell = false;
                } else if FlagMatches(
                    c"--send-idle-notification".as_ptr(),
                    argv.offset(i as isize),
                    KeepFlag::new(false),
                ) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).send_idle_notification,
                        true,
                    );
                } else if FlagMatches(
                    c"--invoke-weak-callbacks".as_ptr(),
                    argv.offset(i as isize),
                    KeepFlag::new(false),
                ) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).invoke_weak_callbacks,
                        true,
                    );
                    // TODO(v8:3351): Invoking weak callbacks does not always collect all
                    // available garbage.
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).send_idle_notification,
                        true,
                    );
                } else if FlagMatches(c"--omit-quit".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(&raw mut (*Shell_options.p()).omit_quit, true);
                } else if FlagMatches(
                    c"--no-wait-for-background-tasks".as_ptr(),
                    argv.offset(i as isize),
                    KeepFlag::new(false),
                ) {
                    // TODO(herhut) Remove this flag once wasm compilation is fully
                    // isolate-independent.
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).wait_for_background_tasks,
                        false,
                    );
                } else if FlagMatches(c"-f".as_ptr(), argv.offset(i as isize), KeepFlag::new(true)) {
                    // Ignore any -f flags for compatibility with other stand-alone
                    // JavaScript engines.
                    break 'next;
                } else if FlagWithArgMatches(
                    c"-C".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    KeepFlag::new(true),
                ) {
                    if ShellOptions_DisallowReassignment_string_0::WasSpecified(&raw const (*Shell_options.p()).cwd) {
                        rt::fatal!(V8_Fatal, c"Only one -C option is allowed.");
                    }
                    {
                        rt::temp!(t_1, string);
                        string::ctor_0(t_1.p(), flag_value, rt::zeroed!(allocator_i8));
                        ShellOptions_DisallowReassignment_string_0::op_assign(
                            &raw mut (*Shell_options.p()).cwd,
                            t_1.live(),
                        )
                    };
                    if flag_value == *argv.offset(i as isize) {
                        // Clear the separate path arg to simplify late -C checks.
                        *argv.offset(i as isize) = std::ptr::null_mut::<i8>();
                    }
                } else if FlagMatches(
                    c"--ignore-unhandled-promises".as_ptr(),
                    argv.offset(i as isize),
                    KeepFlag::new(false),
                ) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).ignore_unhandled_promises,
                        true,
                    );
                } else if FlagMatches(c"--throws".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).expected_to_throw,
                        true,
                    );
                } else if FlagMatches(c"--no-fail".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(&raw mut (*Shell_options.p()).no_fail, true);
                } else if FlagMatches(c"--dump-counters".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).dump_counters,
                        true,
                    );
                } else if FlagMatches(c"--dump-counters-nvp".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).dump_counters_nvp,
                        true,
                    );
                } else if FlagMatches(
                    c"--dump-system-memory-stats".as_ptr(),
                    argv.offset(i as isize),
                    KeepFlag::new(false),
                ) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).dump_system_memory_stats,
                        true,
                    );
                } else if FlagWithArgMatches(
                    c"--icu-data-file".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    KeepFlag::new(false),
                ) {
                    ShellOptions_DisallowReassignment_const_i8_ptr_0::op_assign(
                        &raw mut (*Shell_options.p()).icu_data_file,
                        flag_value,
                    );
                } else if FlagWithArgMatches(
                    c"--icu-locale".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    KeepFlag::new(false),
                ) {
                    ShellOptions_DisallowReassignment_const_i8_ptr_0::op_assign(
                        &raw mut (*Shell_options.p()).icu_locale,
                        flag_value,
                    );
                } else if FlagWithArgMatches(
                    c"--snapshot-blob".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    KeepFlag::new(false),
                ) {
                    ShellOptions_DisallowReassignment_const_i8_ptr_0::op_assign(
                        &raw mut (*Shell_options.p()).snapshot_blob,
                        flag_value,
                    );
                } else if FlagMatches(c"--cache".as_ptr(), argv.offset(i as isize), KeepFlag::new(false))
                    || FlagWithArgMatches(
                        c"--cache".as_ptr(),
                        &raw mut flag_value,
                        argc,
                        argv,
                        &raw mut i,
                        KeepFlag::new(false),
                    )
                {
                    if flag_value.is_null() || strcmp(flag_value, c"code".as_ptr()) == 0 {
                        ShellOptions_DisallowReassignment_CompileOptions_1::op_assign(
                            &raw mut (*Shell_options.p()).compile_options,
                            ScriptCompiler::kNoCompileOptions,
                        );
                        ShellOptions_DisallowReassignment_CodeCacheOptions_1::op_assign(
                            &raw mut (*Shell_options.p()).code_cache_options,
                            ShellOptions::kProduceCache,
                        );
                    } else if strcmp(flag_value, c"none".as_ptr()) == 0 {
                        ShellOptions_DisallowReassignment_CompileOptions_1::op_assign(
                            &raw mut (*Shell_options.p()).compile_options,
                            ScriptCompiler::kNoCompileOptions,
                        );
                        ShellOptions_DisallowReassignment_CodeCacheOptions_1::op_assign(
                            &raw mut (*Shell_options.p()).code_cache_options,
                            ShellOptions::kNoProduceCache,
                        );
                    } else if strcmp(flag_value, c"after-execute".as_ptr()) == 0 {
                        ShellOptions_DisallowReassignment_CompileOptions_1::op_assign(
                            &raw mut (*Shell_options.p()).compile_options,
                            ScriptCompiler::kNoCompileOptions,
                        );
                        ShellOptions_DisallowReassignment_CodeCacheOptions_1::op_assign(
                            &raw mut (*Shell_options.p()).code_cache_options,
                            ShellOptions::kProduceCacheAfterExecute,
                        );
                    } else if strcmp(flag_value, c"full-code-cache".as_ptr()) == 0 {
                        ShellOptions_DisallowReassignment_CompileOptions_1::op_assign(
                            &raw mut (*Shell_options.p()).compile_options,
                            ScriptCompiler::kEagerCompile,
                        );
                        ShellOptions_DisallowReassignment_CodeCacheOptions_1::op_assign(
                            &raw mut (*Shell_options.p()).code_cache_options,
                            ShellOptions::kProduceCache,
                        );
                    } else {
                        rt::fprintf(*stderr.p(), c"Unknown option to --cache.\n".as_ptr(), rt::va!());
                        return false;
                    }
                } else if FlagMatches(c"--streaming-compile".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).streaming_compile,
                        true,
                    );
                } else if FlagMatches(c"--no-streaming-compile".as_ptr(), argv.offset(i as isize), KeepFlag::new(false))
                {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).streaming_compile,
                        false,
                    );
                } else if FlagMatches(c"--enable-tracing".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).trace_enabled,
                        true,
                    );
                } else if FlagWithArgMatches(
                    c"--trace-path".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    KeepFlag::new(false),
                ) {
                    ShellOptions_DisallowReassignment_const_i8_ptr_0::op_assign(
                        &raw mut (*Shell_options.p()).trace_path,
                        flag_value,
                    );
                } else if FlagWithArgMatches(
                    c"--trace-config".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    KeepFlag::new(false),
                ) {
                    ShellOptions_DisallowReassignment_const_i8_ptr_0::op_assign(
                        &raw mut (*Shell_options.p()).trace_config,
                        flag_value,
                    );
                } else if FlagMatches(c"--enable-inspector".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    rt::fprintf(*stderr.p(), c"Warning: --enable-inspector is deprecated (see http://crbug.com/573042262).\nPlease use inspector tests (test/inspector/) instead.\n".as_ptr(), rt::va!());
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).enable_inspector,
                        true,
                    );
                } else if FlagWithArgMatches(
                    c"--lcov".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    KeepFlag::new(false),
                ) {
                    ShellOptions_DisallowReassignment_const_i8_ptr_0::op_assign(
                        &raw mut (*Shell_options.p()).lcov_file,
                        flag_value,
                    );
                } else if FlagMatches(
                    c"--scope-linux-perf-to-mark-measure".as_ptr(),
                    argv.offset(i as isize),
                    KeepFlag::new(false),
                ) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).scope_linux_perf_to_mark_measure,
                        true,
                    );
                } else if FlagWithArgMatches(
                    c"--perf-ctl-fd".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    KeepFlag::new(false),
                ) {
                    ShellOptions_DisallowReassignment_i32_0::op_assign(
                        &raw mut (*Shell_options.p()).perf_ctl_fd,
                        atoi(flag_value),
                    );
                } else if FlagWithArgMatches(
                    c"--perf-ack-fd".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    KeepFlag::new(false),
                ) {
                    ShellOptions_DisallowReassignment_i32_0::op_assign(
                        &raw mut (*Shell_options.p()).perf_ack_fd,
                        atoi(flag_value),
                    );
                } else if FlagMatches(
                    c"--disable-in-process-stack-traces".as_ptr(),
                    argv.offset(i as isize),
                    KeepFlag::new(false),
                ) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).disable_in_process_stack_traces,
                        true,
                    );
                } else if FlagWithArgMatches(
                    c"--read-from-tcp-port".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    KeepFlag::new(false),
                ) {
                    ShellOptions_DisallowReassignment_i32_0::op_assign(
                        &raw mut (*Shell_options.p()).read_from_tcp_port,
                        atoi(flag_value),
                    );
                } else if FlagMatches(c"--enable-os-system".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).enable_os_system,
                        true,
                    );
                } else if FlagMatches(c"--no-apply-priority".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).apply_priority,
                        false,
                    );
                } else if FlagWithArgMatches(
                    c"--thread-pool-size".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    KeepFlag::new(false),
                ) {
                    let requested_size = atoi(flag_value);
                    let clamped_size: i32 = rt::clamp(requested_size, 0i32, 16i32);
                    if clamped_size != requested_size {
                        ReportFlagWarning(
                            c"clamping --thread-pool-size from %d to %d".as_ptr(),
                            rt::va!(requested_size, clamped_size),
                        );
                    }
                    ShellOptions_DisallowReassignment_i32_0::op_assign(
                        &raw mut (*Shell_options.p()).thread_pool_size,
                        clamped_size,
                    );
                } else if FlagMatches(c"--no-can-block".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(&raw mut (*Shell_options.p()).can_block, false);
                } else if FlagMatches(c"--stress-delay-tasks".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    // Delay execution of tasks by 0-100ms randomly (based on --random-seed).
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).stress_delay_tasks,
                        true,
                    );
                } else if FlagMatches(c"--cpu-profiler".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).cpu_profiler,
                        true,
                    );
                } else if FlagMatches(c"--cpu-profiler-print".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).cpu_profiler,
                        true,
                    );
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).cpu_profiler_print,
                        true,
                    );
                } else if FlagMatches(c"--stress-deserialize".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).stress_deserialize,
                        true,
                    );
                } else if FlagMatches(c"--compile-only".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).compile_only,
                        true,
                    );
                } else if FlagWithArgMatches(
                    c"--repeat-compile".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    KeepFlag::new(false),
                ) {
                    ShellOptions_DisallowReassignment_i32_0::op_assign(
                        &raw mut (*Shell_options.p()).repeat_compile,
                        atoi(flag_value),
                    );
                } else if FlagWithArgMatches(
                    c"--max-serializer-memory".as_ptr(),
                    &raw mut flag_value,
                    argc,
                    argv,
                    &raw mut i,
                    KeepFlag::new(false),
                ) {
                    // Value is expressed in MB.
                    ShellOptions_DisallowReassignment_usize_0::op_assign(
                        &raw mut (*Shell_options.p()).max_serializer_memory,
                        atoi(flag_value).wrapping_mul(MB) as usize,
                    );
                } else if FlagMatches(c"--bundle".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(&raw mut (*Shell_options.p()).bundle, true);
                } else if FlagMatches(c"--bundle-reprl".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).bundle_reprl,
                        true,
                    );
                } else if FlagMatches(
                    c"--no-fuzzy-module-file-extensions".as_ptr(),
                    argv.offset(i as isize),
                    KeepFlag::new(false),
                ) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).fuzzy_module_file_extensions,
                        false,
                    );
                } else if FlagMatches(c"--wasm-trap-handler".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).wasm_trap_handler,
                        true,
                    );
                } else if FlagMatches(c"--no-wasm-trap-handler".as_ptr(), argv.offset(i as isize), KeepFlag::new(false))
                {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).wasm_trap_handler,
                        false,
                    );
                } else if FlagMatches(c"--expose-fast-api".as_ptr(), argv.offset(i as isize), KeepFlag::new(false)) {
                    ShellOptions_DisallowReassignment_bool_1::op_assign(
                        &raw mut (*Shell_options.p()).expose_fast_api,
                        true,
                    );
                }
            }
            i = i.wrapping_add(1);
        }
        let usage: *const i8 = c"Synopsis:\n  shell [options] [--shell] [<file>...]\n  d8 [options] [-e <string>] [--shell] [--module|] <file>...]\n\n  -e        execute a string in V8\n  --shell   run an interactive JavaScript shell\n  --module  execute a file as a JavaScript module\n  --version print V8 version and exit\n  -C        set the current working directory before executing subsequent files\n".as_ptr();
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).is_standalone_d8_shell, true);
        FlagList::SetFlagsFromCommandLine(
            &raw mut argc,
            argv,
            true,
            FlagList_HelpOptions::new(FlagList_HelpOptions::kExit, usage),
        );
        FlagList::ResolveContradictionsWhenFuzzing();
        let handle_unsafe_d8_flag =
            Shell_SetOptions_Lambda_7522 { disallow_unsafe_flags: &raw mut disallow_unsafe_flags };
        // The flags below represent known unsafe configurations. They are blocked by
        // --disallow-unsafe-flags or marked as test_only_unsafe to mitigate spurious
        // reports due to invalid flag combinations/values. To prevent AI agents
        // and/or fuzzers from using a new unsafe flag, add it to the list below.
        Shell_SetOptions_Lambda_7522::call_DisallowReassignment_bool_1(
            &raw const handle_unsafe_d8_flag,
            &raw mut (*Shell_options.p()).trace_enabled,
        );
        Shell_SetOptions_Lambda_7522::call_201f(
            &raw const handle_unsafe_d8_flag,
            &raw mut (*Shell_options.p()).trace_config,
        );
        Shell_SetOptions_Lambda_7522::call_201f(
            &raw const handle_unsafe_d8_flag,
            &raw mut (*Shell_options.p()).trace_path,
        );
        // Inspector security bugs must be shown through the embedder (i.e. Chrome,
        // or content_shell).
        Shell_SetOptions_Lambda_7522::call_DisallowReassignment_bool_1(
            &raw const handle_unsafe_d8_flag,
            &raw mut (*Shell_options.p()).enable_inspector,
        );
        Shell_SetOptions_Lambda_7522::call_201f(
            &raw const handle_unsafe_d8_flag,
            &raw mut (*Shell_options.p()).lcov_file,
        );
        Shell_SetOptions_Lambda_7522::call_DisallowReassignment_bool_1(
            &raw const handle_unsafe_d8_flag,
            &raw mut (*Shell_options.p()).enable_os_system,
        );
        Shell_SetOptions_Lambda_7522::call_201f(
            &raw const handle_unsafe_d8_flag,
            &raw mut (*Shell_options.p()).snapshot_blob,
        );
        Shell_SetOptions_Lambda_7522::call_201f(
            &raw const handle_unsafe_d8_flag,
            &raw mut (*Shell_options.p()).icu_data_file,
        );
        Shell_SetOptions_Lambda_7522::call_DisallowReassignment_i32_0(
            &raw const handle_unsafe_d8_flag,
            &raw mut (*Shell_options.p()).perf_ctl_fd,
        );
        Shell_SetOptions_Lambda_7522::call_DisallowReassignment_i32_0(
            &raw const handle_unsafe_d8_flag,
            &raw mut (*Shell_options.p()).perf_ack_fd,
        );
        Shell_SetOptions_Lambda_7522::call_DisallowReassignment_bool_1(
            &raw const handle_unsafe_d8_flag,
            &raw mut (*Shell_options.p()).scope_linux_perf_to_mark_measure,
        );
        let handle_developer_only_d8_flag = Shell_SetOptions_Lambda_7574 {
            disallow_developer_only_features: &raw mut disallow_developer_only_features,
        };
        // Handle d8-only developer-only flags.
        Shell_SetOptions_Lambda_7574::call_DisallowReassignment_bool_1(
            &raw const handle_developer_only_d8_flag,
            &raw mut (*Shell_options.p()).dump_counters,
        );
        Shell_SetOptions_Lambda_7574::call_DisallowReassignment_bool_1(
            &raw const handle_developer_only_d8_flag,
            &raw mut (*Shell_options.p()).dump_counters_nvp,
        );
        Shell_SetOptions_Lambda_7574::call_DisallowReassignment_bool_1(
            &raw const handle_developer_only_d8_flag,
            &raw mut (*Shell_options.p()).dump_system_memory_stats,
        );
        Shell_SetOptions_Lambda_7574::call_DisallowReassignment_bool_1(
            &raw const handle_developer_only_d8_flag,
            &raw mut (*Shell_options.p()).simulate_errors,
        );
        if (*Shell_options.p()).scope_linux_perf_to_mark_measure.to_bool() {
            if ShellOptions_DisallowReassignment_i32_0::to_i32(&raw const (*Shell_options.p()).perf_ctl_fd) == -1
                || ShellOptions_DisallowReassignment_i32_0::to_i32(&raw const (*Shell_options.p()).perf_ack_fd) == -1
            {
                rt::fprintf(
                    *stderr.p(),
                    c"Flag --scope-linux-perf-to-mark-measure requires both --perf-ctl-fd and --perf-ack-fd\n".as_ptr(),
                    rt::va!(),
                );
                return false;
            }
            if !SendPerfControlCommand(c"disable".as_ptr()) {
                rt::fprintf(*stderr.p(), c"Failed to initially disable perf control\n".as_ptr(), rt::va!());
                return false;
            }
        }
        if (*Shell_options.p()).compile_only.to_bool()
            && ShellOptions_DisallowReassignment_CodeCacheOptions_1::to_CodeCacheOptions(
                &raw const (*Shell_options.p()).code_cache_options,
            ) as i32
                == ShellOptions::kProduceCacheAfterExecute as i32
        {
            rt::fprintf(*stderr.p(), c"Flag --compile-only is incompatible with --cache=after-execute:\n  --compile-only: Only parse and compile; do not execute.\n  --cache=after-execute: Execute first, then serialize and cache the post-execution state.\n".as_ptr(), rt::va!());
            return false;
        }
        if (*v8_flags.p()).stress_snapshot.to_bool()
            && (*Shell_options.p()).expose_fast_api.to_bool()
            && *check_d8_flag_contradictions.p()
        {
            rt::fatal!(V8_Fatal, c"Flag --expose-fast-api is incompatible with --stress-snapshot.");
        }
        if (*Shell_options.p()).trace_enabled.to_bool() && (*v8_flags.p()).predictable.to_bool() {
            if *check_d8_flag_contradictions.p() {
                rt::fatal!(V8_Fatal, c"Flag --enable-tracing is incompatible with --predictable.");
            } else {
                ReportFlagWarning(c"disabling flag --enable-tracing due to conflicting flags".as_ptr(), rt::va!());
                ShellOptions_DisallowReassignment_bool_1::op_assign(&raw mut (*Shell_options.p()).trace_enabled, false);
            }
        }
        // Set up isolated source groups.
        (*Shell_options.p()).num_isolates = 1;
        let mut i: i32 = 1;
        while i < argc {
            if !(*argv.offset(i as isize)).is_null() && strcmp(*argv.offset(i as isize), c"--isolate".as_ptr()) == 0 {
                let p_2 = &raw mut (*Shell_options.p()).num_isolates;
                *p_2 = (*p_2).wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        if (*Shell_options.p()).bundle_reprl.to_bool() && (*Shell_options.p()).num_isolates > 1 {
            rt::printf(c"Error: --bundle-reprl does not support --isolate\n".as_ptr(), rt::va!());
            return false;
        }
        let n_3 = (*Shell_options.p()).num_isolates as usize;
        let p_4 = rt::start_array::<SourceGroup, _>(
            rt::operator_new(rt::array_size::<SourceGroup>(n_3, rt::array_cookie::<SourceGroup>())),
            n_3,
        );
        rt::construct_array(p_4, n_3, |e_5| SourceGroup::ctor(e_5));
        ShellOptions_DisallowReassignment_SourceGroup_ptr_0::op_assign(
            &raw mut (*Shell_options.p()).isolate_sources,
            p_4,
        );
        *g_num_isolates_for_testing.p() = (*Shell_options.p()).num_isolates;
        let mut current = ShellOptions_DisallowReassignment_SourceGroup_ptr_0::to_SourceGroup_ptr(
            &raw const (*Shell_options.p()).isolate_sources,
        );
        SourceGroup::Begin(current, argv, 1);
        let mut i: i32 = 1;
        while i < argc {
            let str_ = *argv.offset(i as isize) as *const i8;
            if strcmp(str_, c"-C".as_ptr()) == 0 || strncmp(str_, c"-C=".as_ptr(), 3) == 0 {
                (*Shell_options.p()).post_filtering_cwd_index = i;
            } else if strcmp(str_, c"--isolate".as_ptr()) == 0 {
                SourceGroup::End(current, i);
                current = current.add(1);
                SourceGroup::Begin(current, argv, i.wrapping_add(1));
            } else if !(strcmp(str_, c"--module".as_ptr()) == 0 || strcmp(str_, c"--json".as_ptr()) == 0) {
                if strncmp(str_, c"--".as_ptr(), 2) == 0 {
                    if !(*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
                        ReportFlagWarning(c"unknown flag %s.\nTry --help for options".as_ptr(), rt::va!(str_));
                    }
                } else if strcmp(str_, c"-e".as_ptr()) == 0 && i.wrapping_add(1) < argc {
                    Self::set_script_executed();
                } else if strncmp(str_, c"-".as_ptr(), 1) != 0 {
                    // Not a flag, so it must be a script to execute.
                    Self::set_script_executed();
                }
            }
            i = i.wrapping_add(1);
        }
        SourceGroup::End(current, argc);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell_SetOptions_Lambda_7522 {
    pub disallow_unsafe_flags: *mut bool,
}

impl Shell_SetOptions_Lambda_7522 {
    #[inline]
    pub unsafe fn call_DisallowReassignment_bool_1(
        this: *const Self,
        flag: *mut ShellOptions_DisallowReassignment_bool_1,
    ) {
        if !(*flag).WasSpecified() {
            return;
        }
        if *(*this).disallow_unsafe_flags {
            if *check_d8_flag_contradictions.p() {
                ReportFlagError(
                    c"Command-line provided flag --%s is prohibited by --disallow-unsafe-flags".as_ptr(),
                    (*flag).name(),
                );
            } else {
                ReportFlagWarning(
                    c"resetting d8 flag --%s due to --disallow-unsafe-flags".as_ptr(),
                    rt::va!((*flag).name()),
                );
                ShellOptions_DisallowReassignment_bool_1::Reset(flag);
            }
        } else {
            FlagValue_bool::Set(&raw mut (*v8_flags.p()).test_only_unsafe, true);
        }
    }

    #[inline]
    pub unsafe fn call_201f(this: *const Self, flag: *mut ShellOptions_DisallowReassignment_const_i8_ptr_0) {
        if !ShellOptions_DisallowReassignment_const_i8_ptr_0::WasSpecified(flag) {
            return;
        }
        if *(*this).disallow_unsafe_flags {
            if *check_d8_flag_contradictions.p() {
                ReportFlagError(
                    c"Command-line provided flag --%s is prohibited by --disallow-unsafe-flags".as_ptr(),
                    ShellOptions_DisallowReassignment_const_i8_ptr_0::name(flag),
                );
            } else {
                ReportFlagWarning(
                    c"resetting d8 flag --%s due to --disallow-unsafe-flags".as_ptr(),
                    rt::va!(ShellOptions_DisallowReassignment_const_i8_ptr_0::name(flag)),
                );
                ShellOptions_DisallowReassignment_const_i8_ptr_0::Reset(flag);
            }
        } else {
            FlagValue_bool::Set(&raw mut (*v8_flags.p()).test_only_unsafe, true);
        }
    }

    #[inline]
    pub unsafe fn call_DisallowReassignment_i32_0(
        this: *const Self,
        flag: *mut ShellOptions_DisallowReassignment_i32_0,
    ) {
        if !ShellOptions_DisallowReassignment_i32_0::WasSpecified(flag) {
            return;
        }
        if *(*this).disallow_unsafe_flags {
            if *check_d8_flag_contradictions.p() {
                ReportFlagError(
                    c"Command-line provided flag --%s is prohibited by --disallow-unsafe-flags".as_ptr(),
                    ShellOptions_DisallowReassignment_i32_0::name(flag),
                );
            } else {
                ReportFlagWarning(
                    c"resetting d8 flag --%s due to --disallow-unsafe-flags".as_ptr(),
                    rt::va!(ShellOptions_DisallowReassignment_i32_0::name(flag)),
                );
                ShellOptions_DisallowReassignment_i32_0::Reset(flag);
            }
        } else {
            FlagValue_bool::Set(&raw mut (*v8_flags.p()).test_only_unsafe, true);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell_SetOptions_Lambda_7574 {
    pub disallow_developer_only_features: *mut bool,
}

impl Shell_SetOptions_Lambda_7574 {
    #[inline]
    pub unsafe fn call_DisallowReassignment_bool_1(
        this: *const Self,
        flag: *mut ShellOptions_DisallowReassignment_bool_1,
    ) {
        if !(*flag).WasSpecified() {
            return;
        }
        if *(*this).disallow_developer_only_features {
            if *check_d8_flag_contradictions.p() {
                ReportFlagError(
                    c"Command-line provided flag --%s is prohibited by --disallow-developer-only-features".as_ptr(),
                    (*flag).name(),
                );
            } else {
                ReportFlagWarning(
                    c"resetting d8 flag --%s due to --disallow-developer-only-features".as_ptr(),
                    rt::va!((*flag).name()),
                );
                ShellOptions_DisallowReassignment_bool_1::Reset(flag);
            }
        } else {
            FlagValue_bool::Set(&raw mut (*v8_flags.p()).developer_only_features, true);
        }
    }
}

pub unsafe fn WaitForAllWorkerAndIsolateThreads(isolate: *mut Isolate) {
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_6693b(
        crate::src::execution::isolate::Isolate::main_thread_local_heap(i_isolate),
        WaitForAllWorkerAndIsolateThreads_Lambda { _empty: 0 },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WaitForAllWorkerAndIsolateThreads_Lambda {
    pub _empty: u8,
}

impl WaitForAllWorkerAndIsolateThreads_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        let mut i: i32 = 1;
        while i < (*Shell_options.p()).num_isolates {
            if !(*Shell_options.p()).bundle.to_bool() {
                SourceGroup::WaitForThread(
                    ShellOptions_DisallowReassignment_SourceGroup_ptr_0::to_SourceGroup_ptr(
                        &raw const (*Shell_options.p()).isolate_sources,
                    )
                    .offset(i as isize),
                    parked,
                );
            }
            i = i.wrapping_add(1);
        }
        Shell::WaitForRunningWorkers(parked);
    }
}

pub unsafe fn JoinAllWorkerAndIsolateThreads(isolate: *mut Isolate) {
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_25da7(
        crate::src::execution::isolate::Isolate::main_thread_local_heap(i_isolate),
        JoinAllWorkerAndIsolateThreads_Lambda { _empty: 0 },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JoinAllWorkerAndIsolateThreads_Lambda {
    pub _empty: u8,
}

impl JoinAllWorkerAndIsolateThreads_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        let mut i: i32 = 1;
        while i < (*Shell_options.p()).num_isolates {
            if !(*Shell_options.p()).bundle.to_bool() {
                SourceGroup::JoinThread(
                    ShellOptions_DisallowReassignment_SourceGroup_ptr_0::to_SourceGroup_ptr(
                        &raw const (*Shell_options.p()).isolate_sources,
                    )
                    .offset(i as isize),
                    parked,
                );
            }
            i = i.wrapping_add(1);
        }
        Shell::WaitForRunningWorkers(parked);
    }
}

impl Shell {
    pub unsafe fn RunMain(isolate: *mut Isolate, last_run: bool, reprl_script: optional_string_view) -> i32 {
        let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
        let mut i: i32 = 1;
        while i < (*Shell_options.p()).num_isolates {
            if !(*Shell_options.p()).bundle.to_bool() {
                SourceGroup::StartExecuteInThread(
                    ShellOptions_DisallowReassignment_SourceGroup_ptr_0::to_SourceGroup_ptr(
                        &raw const (*Shell_options.p()).isolate_sources,
                    )
                    .offset(i as isize),
                );
            }
            i = i.wrapping_add(1);
        }
        // The Context object, created inside RunMainIsolate, is used after the method
        // returns in some situations:
        let keep_context_alive: bool =
            last_run && (Self::use_interactive_shell() || (*v8_flags.p()).stress_snapshot.to_bool());
        let mut success = Self::RunMainIsolate(isolate, keep_context_alive, reprl_script);
        Self::CollectGarbage(isolate);
        // Park the main thread here to prevent deadlocks in shared GCs when
        // waiting in JoinThread.
        if last_run {
            JoinAllWorkerAndIsolateThreads(isolate);
        } else {
            WaitForAllWorkerAndIsolateThreads(isolate);
        }
        // Workers created by the bundles have terminated, so no more bundle modules
        // are needed.
        {
            let mut lock_guard = rt::room!(ParkedMutexGuard);
            ParkedMutexGuard::ctor_LocalIsolate_ptr(
                &raw mut lock_guard,
                crate::src::execution::isolate::Isolate::main_thread_local_isolate(i_isolate),
                LazyMutex::Pointer(bundle_module_files_mutex.p()),
            );
            let _lock_guard = rt::guard(&raw mut lock_guard);
            unordered_map_string_string::clear(bundle_module_files.p());
        }
        *bundle_anon_module_counter.p() = 0;
        // Other threads have terminated, we can now run the artificial
        // serialize-deserialize pass (which destructively mutates heap state).
        if success && last_run && (*v8_flags.p()).stress_snapshot.to_bool() {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let context = Local_Context::New_PersistentBase_Context_ref(
                isolate,
                Shell_evaluation_context_.p() as *const PersistentBase_Context,
            );
            let i_context = DirectHandle_Context::new_NativeContext_DirectHandle_NativeContext(
                Utils::OpenDirectHandle_Context_ptr(Local_Context::op_deref(&raw const context), false),
            );
            // Stop concurrent compiles before mutating the heap.
            if crate::src::execution::isolate::Isolate::concurrent_recompilation_enabled(i_isolate) {
                OptimizingCompileDispatcher::StartTearDown(
                    crate::src::execution::isolate::Isolate::optimizing_compile_dispatcher(i_isolate),
                );
                OptimizingCompileDispatcher::FinishTearDown(
                    crate::src::execution::isolate::Isolate::optimizing_compile_dispatcher(i_isolate),
                );
            }
            if MaglevConcurrentDispatcher::is_enabled(
                crate::src::execution::isolate::Isolate::maglev_concurrent_dispatcher(i_isolate),
            ) {
                MaglevConcurrentDispatcher::AwaitCompileJobs(
                    crate::src::execution::isolate::Isolate::maglev_concurrent_dispatcher(i_isolate),
                );
            }
            // TODO(jgruber,v8:10500): Don't deoptimize once we support serialization
            // of optimized code.
            Deoptimizer::DeoptimizeAll(i_isolate);
            // Trigger GC to better align with production code. Also needed by
            // ClearReconstructableDataForSerialization to not look into dead objects.
            Heap::CollectAllAvailableGarbage(
                crate::src::execution::isolate::Isolate::heap(i_isolate),
                garbage_collection_reason::kSnapshotCreator,
            );
            Snapshot::ClearReconstructableDataForSerialization(i_isolate, Shell_RunMain_kClearRecompilableData);
            Snapshot::SerializeDeserializeAndVerifyForTesting(i_isolate, i_context);
        }
        if __atomic_base_i32_0::load(
            &raw const (*Shell_unhandled_promise_rejections_.p()).base.base,
            memory_order_seq_cst,
        ) > 0
        {
            rt::printf(
                c"%i pending unhandled Promise rejection(s) detected.\n".as_ptr(),
                rt::va!(__atomic_base_i32_0::load(
                    &raw const (*Shell_unhandled_promise_rejections_.p()).base.base,
                    memory_order_seq_cst
                )),
            );
            success = false;
            // RunMain may be executed multiple times, e.g. in REPRL mode, so we have to
            // reset this counter.
            __atomic_base_i32_0::store(
                &raw mut (*Shell_unhandled_promise_rejections_.p()).base.base,
                0,
                memory_order_seq_cst,
            );
        }
        // In order to finish successfully, success must be != expected_to_throw.
        if (*Shell_options.p()).no_fail.to_bool() {
            return 0;
        }
        // Fuzzers aren't expected to use --throws, but may pick it up from testcases.
        // In that case, just ignore the flag.
        if (*v8_flags.p()).fuzzing.to_bool() && (*Shell_options.p()).expected_to_throw.to_bool() {
            return 0;
        }
        if success == (*Shell_options.p()).expected_to_throw.to_bool() { 1 } else { 0 }
    }
}

pub const Shell_RunMain_kClearRecompilableData: bool = true;

impl Shell {
    // Runs each script part of a bundle in the same way as the REPRL loop of a
    // fuzzer runs one testcase: reset the isolate state, then run the part in a new
    // context. Thus a crash that occurs only after the earlier testcases of a REPRL
    // session can be reproduced from one file. Returns the result of the last part.
    pub unsafe fn RunBundleReprl(isolate: *mut Isolate) -> i32 {
        let mut scripts = vector_string::__Cr_new_5aa64();
        let _scripts = rt::guard(&raw mut scripts);
        let read_ok = SourceGroup::ReadBundleReprlScripts(
            ShellOptions_DisallowReassignment_SourceGroup_ptr_0::to_SourceGroup_ptr(
                &raw const (*Shell_options.p()).isolate_sources,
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
            vector_string::__Cr_begin_03773(&raw mut scripts).__i_,
            vector_string::__Cr_end_a9b74(&raw mut scripts).__i_,
        ) {
            Self::ResetIsolateStateForReprl(isolate);
            result = Self::RunMain(isolate, true, optional_string_view::new_string_ref_0(script));
        }
        result
    }

    // Runs one script part of a --bundle-reprl bundle in the same way as the REPRL
    // branch of SourceGroup::Execute runs one testcase.
    pub unsafe fn ExecuteReprlScript(isolate: *mut Isolate, script: string_view) -> bool {
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if script.__Cr_size_const_ed89c() > String_::kMaxLength as usize {
            rt::printf(c"Error: bundle part too large (%zu bytes)\n".as_ptr(), rt::va!(script.__Cr_size_const_ed89c()));
            return false;
        }
        let file_name = String_::NewFromUtf8Literal_12(
            isolate,
            c"fuzzcode.js".as_ptr() as *const [i8; 12],
            new_string_type::kNormal,
        );
        let source = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            script.__Cr_data_const_6cc5d(),
            new_string_type::kNormal,
            script.__Cr_size_const_ed89c() as i32,
        ));
        Self::set_script_executed();
        Self::ExecuteSource(
            isolate,
            &Shell_Source::FromString(source),
            file_name,
            Self::kReportExceptions,
            std::ptr::null_mut::<Global_Value>(),
        )
    }

    pub unsafe fn RunMainIsolate(
        isolate: *mut Isolate,
        keep_context_alive: bool,
        mut reprl_script: optional_string_view,
    ) -> bool {
        if !ShellOptions_DisallowReassignment_const_i8_ptr_0::to_i8_ptr(&raw const (*Shell_options.p()).lcov_file)
            .is_null()
        {
            Coverage::SelectMode(isolate, coverage_mode::kBlockCount);
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut global_context = Global_Context::new();
        let _global_context = rt::guard(&raw mut global_context);
        let mut context = Local_Context::new();
        if !MaybeLocal_Context::ToLocal_Context(&Self::CreateEvaluationContext(isolate), &raw mut context) {
            return true;
        }
        PersistentBase_Context::Reset_Context(&raw mut global_context.base, isolate, &raw const context);
        if keep_context_alive {
            PersistentBase_Context::Reset_Context(
                Shell_evaluation_context_.p() as *mut PersistentBase_Context,
                isolate,
                &raw const context,
            );
        }
        let mut realm_scope = rt::room!(PerIsolateData_RealmScope);
        PerIsolateData_RealmScope::ctor(&raw mut realm_scope, isolate, &raw const global_context);
        let _realm_scope = rt::guard(&raw mut realm_scope);
        let mut inspector_client = rt::room!(InspectorClient);
        InspectorClient::ctor(
            &raw mut inspector_client,
            isolate,
            &raw const global_context,
            (*Shell_options.p()).enable_inspector.to_bool(),
        );
        let _inspector_client = rt::guard(&raw mut inspector_client);
        let mut success: bool = true;
        // We cannot use a Context::Scope here, as it keeps a local handle to the
        // context and SourceGroup::Execute may execute a non-nestable task, e.g. a
        // stackless GC.
        Context::Enter(Local_Context::op_arrow(&PersistentBase_Context::Get(&raw const global_context.base, isolate)));
        if __optional_storage_base_string_view::has_value(&raw const reprl_script.base.base.base.base.base) {
            if !Self::ExecuteReprlScript(isolate, *optional_string_view::op_deref(&raw mut reprl_script)) {
                success = false;
            }
        } else if !SourceGroup::Execute(
            ShellOptions_DisallowReassignment_SourceGroup_ptr_0::to_SourceGroup_ptr(
                &raw const (*Shell_options.p()).isolate_sources,
            )
            .add(0),
            isolate,
        ) {
            success = false;
        }
        Context::Exit(Local_Context::op_arrow(&PersistentBase_Context::Get(&raw const global_context.base, isolate)));
        if !Self::FinishExecuting(isolate, &raw const global_context) {
            success = false;
        }
        Self::WriteLcovData(
            isolate,
            ShellOptions_DisallowReassignment_const_i8_ptr_0::to_i8_ptr(&raw const (*Shell_options.p()).lcov_file),
        );
        success
    }

    pub unsafe fn CollectGarbage(isolate: *mut Isolate) {
        if (*Shell_options.p()).send_idle_notification.to_bool() {
            Isolate::ContextDisposedNotification_ContextDependants(isolate, context_dependants::kSomeDependants);
        }
        if (*Shell_options.p()).invoke_weak_callbacks.to_bool() {
            // By sending a low memory notifications, we will try hard to collect all
            // garbage and will therefore also invoke all weak callbacks of actually
            // unreachable persistent handles.
            Isolate::LowMemoryNotification(isolate);
        }
    }
}

// Concurrent compilation doesn't post a task when a job finishes; instead it
// requests an interrupt which finalizes the job the next time JavaScript runs.
// Since we might not run any JavaScript any more, wait for the jobs and install
// their code explicitly. Returns true if any job was finalized.
pub unsafe fn FinalizeBackgroundCompilationJobs(i_isolate: *mut crate::src::execution::isolate::Isolate) -> bool {
    crate::src::execution::isolate::Isolate::WaitForConcurrentOptimizationJobs(i_isolate);
    // Note that we must not handle the interrupts instead: we're not running
    // JavaScript and there's no current context, which the handlers of the other
    // interrupts (e.g. the API interrupt the inspector uses for pausing) rely on.
    let stack_guard = crate::src::execution::isolate::Isolate::stack_guard(i_isolate);
    let mut has_finished_jobs: bool = false;
    if StackGuard::CheckInstallCode(stack_guard) {
        StackGuard::ClearInstallCode(stack_guard);
        OptimizingCompileDispatcher::InstallOptimizedFunctions(
            crate::src::execution::isolate::Isolate::optimizing_compile_dispatcher(i_isolate),
        );
        has_finished_jobs = true;
    }
    if StackGuard::CheckInstallMaglevCode(stack_guard) {
        StackGuard::ClearInstallMaglevCode(stack_guard);
        MaglevConcurrentDispatcher::FinalizeFinishedJobs(
            crate::src::execution::isolate::Isolate::maglev_concurrent_dispatcher(i_isolate),
        );
        has_finished_jobs = true;
    }
    has_finished_jobs
}

pub unsafe fn ProcessMessages(
    isolate: *mut Isolate,
    behavior: *const function_fn,
    wait_for_background_tasks: bool,
) -> bool {
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    let mut saved_context = rt::room!(SaveAndSwitchContext);
    SaveAndSwitchContext::ctor(&raw mut saved_context, i_isolate, Tagged_Context::new());
    let _saved_context = rt::guard(&raw mut saved_context);
    let mut shs = rt::room!(SealHandleScope);
    SealHandleScope::ctor(&raw mut shs, isolate);
    let _shs = rt::guard(&raw mut shs);
    if Isolate::IsExecutionTerminating(isolate) {
        return true;
    }
    let mut try_catch = rt::room!(TryCatch);
    TryCatch::ctor(&raw mut try_catch, isolate);
    let _try_catch = rt::guard(&raw mut try_catch);
    TryCatch::SetVerbose(&raw mut try_catch, true);
    let mut exit_with_success: bool = true;
    loop {
        let mut ran_a_task = PumpMessageLoop(*g_default_platform.p(), isolate, function_fn::call(behavior));
        if Isolate::IsExecutionTerminating(isolate) {
            return exit_with_success;
        }
        if TryCatch::HasCaught(&raw const try_catch) {
            exit_with_success = false;
            TryCatch::Reset(&raw mut try_catch);
        }
        if ran_a_task {
            MicrotasksScope::PerformCheckpoint(isolate);
        }
        if Isolate::IsExecutionTerminating(isolate) {
            return exit_with_success;
        }
        // In predictable mode we push all background tasks into the foreground
        // task queue of the {kProcessGlobalPredictablePlatformWorkerTaskQueue}
        // isolate. We execute all background tasks after running one foreground
        // task.
        if (*v8_flags.p()).predictable.to_bool() {
            let mut inner_try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut inner_try_catch, isolate);
            let _inner_try_catch = rt::guard(&raw mut inner_try_catch);
            TryCatch::SetVerbose(&raw mut inner_try_catch, true);
            while PumpMessageLoop(
                *g_default_platform.p(),
                *kProcessGlobalPredictablePlatformWorkerTaskQueue.p(),
                message_loop_behavior::kDoNotWait,
            ) {
                ran_a_task = true;
                if TryCatch::HasCaught(&raw const inner_try_catch) {
                    return false;
                }
                if Isolate::IsExecutionTerminating(isolate) {
                    return exit_with_success;
                }
            }
        }
        if !ran_a_task {
            if !wait_for_background_tasks {
                break;
            }
            if !FinalizeBackgroundCompilationJobs(i_isolate) {
                break;
            }
            if Isolate::IsExecutionTerminating(isolate) {
                return exit_with_success;
            }
        }
    }
    let this_1 = *g_default_platform.p();
    if ((**(this_1 as *const *const Platform_vtable)).IdleTasksEnabled)(this_1, isolate) {
        RunIdleTasks(*g_default_platform.p(), isolate, 50.0 / TimeConstants::kMillisecondsPerSecond as f64);
        if TryCatch::HasCaught(&raw const try_catch) {
            return false;
        }
        if Isolate::IsExecutionTerminating(isolate) {
            return exit_with_success;
        }
    }
    exit_with_success
}

impl Shell {
    pub unsafe fn CompleteMessageLoop(isolate: *mut Isolate) -> bool {
        let get_waiting_behaviour = Shell_CompleteMessageLoop_Lambda_7983 { isolate };
        if (*v8_flags.p()).predictable.to_bool() {
            let ran_tasks: bool = {
                rt::large_temp!(t_1, function_fn);
                function_fn::__Cr_ctor_Lambda_void_Lambda_647_72063(
                    t_1.p(),
                    Shell_CompleteMessageLoop_Lambda_7995 { _empty: 0 },
                );
                ProcessMessages(isolate, t_1.live(), false)
            };
            if Shell_CompleteMessageLoop_Lambda_7983::call(&raw const get_waiting_behaviour)
                == message_loop_behavior::kWaitForWork
            {
                rt::fatal!(
                    V8_Fatal,
                    c"There is outstanding work after executing all tasks in predictable mode -- this would deadlock."
                );
            }
            return ran_tasks;
        }
        {
            rt::large_temp!(t_2, function_fn);
            function_fn::__Cr_ctor_Lambda_void_Lambda_647_7d446(t_2.p(), get_waiting_behaviour);
            ProcessMessages(isolate, t_2.live(), (*Shell_options.p()).wait_for_background_tasks.to_bool())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell_CompleteMessageLoop_Lambda_7983 {
    pub isolate: *mut Isolate,
}

impl Shell_CompleteMessageLoop_Lambda_7983 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> MessageLoopBehavior {
        if (*Shell_options.p()).wait_for_background_tasks.to_bool()
            && Isolate::HasPendingBackgroundTasks((*this).isolate)
        {
            return message_loop_behavior::kWaitForWork;
        }
        if PerIsolateData::HasRunningSubscribedWorkers(PerIsolateData::Get((*this).isolate)) {
            return message_loop_behavior::kWaitForWork;
        }
        message_loop_behavior::kDoNotWait
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell_CompleteMessageLoop_Lambda_7995 {
    pub _empty: u8,
}

impl Shell_CompleteMessageLoop_Lambda_7995 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> MessageLoopBehavior { message_loop_behavior::kDoNotWait }
}

impl Shell {
    pub unsafe fn FinishExecuting(isolate: *mut Isolate, context: *const Global_Context) -> bool {
        if !Self::CompleteMessageLoop(isolate) {
            return false;
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        // We cannot use a Context::Scope here, as it keeps a local handle to the
        // context and HandleUnhandledPromiseRejections may execute a non-nestable
        // task, e.g. a stackless GC.
        Context::Enter(Local_Context::op_arrow(&PersistentBase_Context::Get(
            context as *const PersistentBase_Context,
            isolate,
        )));
        let result = Self::HandleUnhandledPromiseRejections(isolate);
        Context::Exit(Local_Context::op_arrow(&PersistentBase_Context::Get(
            context as *const PersistentBase_Context,
            isolate,
        )));
        result
    }

    pub unsafe fn EmptyMessageQueues(isolate: *mut Isolate) -> bool {
        rt::large_temp!(t_1, function_fn);
        function_fn::__Cr_ctor_Lambda_void_Lambda_647_f3eec(t_1.p(), Shell_EmptyMessageQueues_Lambda { _empty: 0 });
        ProcessMessages(isolate, t_1.live(), false)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell_EmptyMessageQueues_Lambda {
    pub _empty: u8,
}

impl Shell_EmptyMessageQueues_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> MessageLoopBehavior { message_loop_behavior::kDoNotWait }
}

impl Shell {
    pub unsafe fn HandleUnhandledPromiseRejections(isolate: *mut Isolate) -> bool {
        if (*Shell_options.p()).ignore_unhandled_promises.to_bool() {
            return true;
        }
        let data = PerIsolateData::Get(isolate);
        let count = PerIsolateData::HandleUnhandledPromiseRejections(data);
        __atomic_base_i32_0::store(
            &raw mut (*Shell_unhandled_promise_rejections_.p()).base.base,
            __atomic_base_i32_0::load(
                &raw const (*Shell_unhandled_promise_rejections_.p()).base.base,
                memory_order_seq_cst,
            )
            .wrapping_add(count),
            memory_order_seq_cst,
        );
        count == 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Serializer {
    pub base: ValueSerializer_Delegate,
    // This must come before ValueSerializer as it caches this value.
    pub isolate_: *mut Isolate,
    pub serializer_: ValueSerializer,
    pub data_: unique_ptr_SerializationData,
    pub array_buffers_: vector_Global_ArrayBuffer,
    pub shared_array_buffers_: vector_Global_SharedArrayBuffer,
    pub wasm_modules_: vector_Global_WasmModuleObject,
    pub backing_stores_: __Cr_vector_shared_ptr_BackingStore_3182a,
    pub current_memory_usage_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Serializer_vtable {
    pub destroy: unsafe fn(*mut Serializer),
    pub delete: unsafe fn(*mut Serializer),
    pub ThrowDataCloneError: unsafe fn(*mut Serializer, usize),
    pub HasCustomHostObject: unsafe fn(*mut Serializer, *mut Isolate) -> bool,
    pub IsHostObject: unsafe fn(*mut Serializer, *mut Isolate, usize) -> Maybe_bool,
    pub WriteHostObject: unsafe fn(*mut Serializer, *mut Isolate, usize) -> Maybe_bool,
    pub GetSharedArrayBufferId: unsafe fn(*mut Serializer, *mut Isolate, usize) -> Maybe_u32,
    pub GetWasmModuleTransferId: unsafe fn(*mut Serializer, *mut Isolate, usize) -> Maybe_u32,
    pub AdoptSharedValueConveyor: unsafe fn(*mut Serializer, *mut Isolate, *mut SharedValueConveyor) -> bool,
    pub ReallocateBufferMemory: unsafe fn(*mut Serializer, *mut rt::c_void, usize, *mut usize) -> *mut rt::c_void,
    pub FreeBufferMemory: unsafe fn(*mut Serializer, *mut rt::c_void),
}

impl rt::Destroy for Serializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Serializer) { Serializer::dtor(this) }
}

pub static Serializer_VTABLE: rt::Const<(rt::VTable<Serializer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Serializer_vtable {
        destroy: Serializer::dtor,
        delete: |p0| unsafe {
            Serializer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        ThrowDataCloneError: |p0, p1| unsafe { Serializer::ThrowDataCloneError(p0, rt::same_bytes(p1)) },
        HasCustomHostObject: |p0, p1| unsafe {
            ValueSerializer_Delegate::HasCustomHostObject(p0 as *mut ValueSerializer_Delegate, p1)
        },
        IsHostObject: |p0, p1, p2| unsafe {
            ValueSerializer_Delegate::IsHostObject(p0 as *mut ValueSerializer_Delegate, p1, rt::same_bytes(p2))
        },
        WriteHostObject: |p0, p1, p2| unsafe {
            ValueSerializer_Delegate::WriteHostObject(p0 as *mut ValueSerializer_Delegate, p1, rt::same_bytes(p2))
        },
        GetSharedArrayBufferId: |p0, p1, p2| unsafe { Serializer::GetSharedArrayBufferId(p0, p1, rt::same_bytes(p2)) },
        GetWasmModuleTransferId: |p0, p1, p2| unsafe {
            Serializer::GetWasmModuleTransferId(p0, p1, rt::same_bytes(p2))
        },
        AdoptSharedValueConveyor: Serializer::AdoptSharedValueConveyor,
        ReallocateBufferMemory: Serializer::ReallocateBufferMemory,
        FreeBufferMemory: Serializer::FreeBufferMemory,
    },
},));

impl Serializer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const Serializer_VTABLE.0.0.slots as *const rt::Table;
        __Cr_vector_shared_ptr_BackingStore_3182a::dtor(&raw mut (*this).backing_stores_);
        vector_Global_WasmModuleObject::dtor(&raw mut (*this).wasm_modules_);
        vector_Global_SharedArrayBuffer::dtor(&raw mut (*this).shared_array_buffers_);
        vector_Global_ArrayBuffer::dtor(&raw mut (*this).array_buffers_);
        unique_ptr_SerializationData::dtor(&raw mut (*this).data_);
        ValueSerializer::dtor(&raw mut (*this).serializer_);
        ValueSerializer_Delegate::dtor(this as *mut ValueSerializer_Delegate);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        *(this as *mut ValueSerializer_Delegate) = ValueSerializer_Delegate::new();
        (*this).base.vptr = &raw const Serializer_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        ValueSerializer::ctor_Delegate_ptr(
            &raw mut (*this).serializer_,
            isolate,
            this as *mut ValueSerializer_Delegate,
            value_serializer_shared_immutable_array_buffer_mode::kEnabled,
        );
        (*this).data_ = unique_ptr_SerializationData::new_1528();
        (*this).array_buffers_ = vector_Global_ArrayBuffer::new();
        (*this).shared_array_buffers_ = vector_Global_SharedArrayBuffer::new();
        (*this).wasm_modules_ = vector_Global_WasmModuleObject::new();
        (*this).backing_stores_ = __Cr_vector_shared_ptr_BackingStore_3182a::new();
        (*this).current_memory_usage_ = 0;
    }

    #[inline]
    pub unsafe fn WriteValue(
        this: *mut Self,
        context: Local_Context,
        value: Local_Value,
        transfer: Local_Value,
    ) -> Maybe_bool {
        let mut ok = false;
        unique_ptr_SerializationData::reset(
            &raw mut (*this).data_,
            rt::new_at(
                rt::operator_new(size_of::<SerializationData>()) as *mut SerializationData,
                SerializationData::new(),
            ),
        );
        if !Maybe_bool::To(&Self::PrepareTransfer(this, context, transfer), &raw mut ok) {
            return Nothing_bool();
        }
        ValueSerializer::WriteHeader(&raw mut (*this).serializer_);
        if !Maybe_bool::To(&ValueSerializer::WriteValue(&raw mut (*this).serializer_, context, value), &raw mut ok) {
            unique_ptr_SerializationData::reset(&raw mut (*this).data_, std::ptr::null_mut::<SerializationData>());
            return Nothing_bool();
        }
        if !Maybe_bool::To(&Self::FinalizeTransfer(this), &raw mut ok) {
            return Nothing_bool();
        }
        let pair = ValueSerializer::Release(&raw mut (*this).serializer_);
        unique_ptr_u8_DataDeleter::reset(&raw mut (*(*this).data_.op_arrow()).data_, pair.first);
        (*(*this).data_.op_arrow()).size_ = pair.second;
        {
            rt::temp!(t_2, __Cr_vector_shared_ptr_BackingStore_3182a);
            ValueSerializer::ReleaseSharedImmutableBackingStores(t_2.p(), &raw mut (*this).serializer_);
            let a_3 = t_2.live();
            __Cr_vector_shared_ptr_BackingStore_3182a::op_assign(
                &raw mut (*(*this).data_.op_arrow()).shared_immutable_backing_stores_,
                a_3,
            )
        };
        Just_bool_148(true)
    }

    #[inline]
    pub unsafe fn Release(this: *mut Self) -> unique_ptr_SerializationData {
        unique_ptr_SerializationData::new(&raw mut (*this).data_)
    }

    // Implements ValueSerializer::Delegate.
    #[inline]
    pub unsafe fn ThrowDataCloneError(this: *mut Self, message: Local_String_) {
        ThrowException((*this).isolate_, Exception::Error(message, Local_Value::new()));
    }

    #[inline]
    pub unsafe fn GetSharedArrayBufferId(
        this: *mut Self,
        isolate: *mut Isolate,
        mut shared_array_buffer: Local_SharedArrayBuffer,
    ) -> Maybe_u32 {
        for index in 0..vector_Global_SharedArrayBuffer::size(&raw const (*this).shared_array_buffers_) {
            if PersistentBase_SharedArrayBuffer::op_eq_SharedArrayBuffer(
                vector_Global_SharedArrayBuffer::op_index(&raw mut (*this).shared_array_buffers_, index)
                    as *const PersistentBase_SharedArrayBuffer,
                &raw const shared_array_buffer,
            ) {
                return Just_u32_148(index as u32);
            }
        }
        let index = vector_Global_SharedArrayBuffer::size(&raw const (*this).shared_array_buffers_);
        vector_Global_SharedArrayBuffer::emplace_back_Isolate_ptr_ref_9da1(
            &raw mut (*this).shared_array_buffers_,
            &raw mut (*this).isolate_,
            &raw mut shared_array_buffer,
        );
        __Cr_vector_shared_ptr_BackingStore_3182a::push_back(
            &raw mut (*(*this).data_.op_arrow()).sab_backing_stores_,
            &mut rt::scoped(ArrayBufferBase::GetBackingStore(Local_SharedArrayBuffer::op_arrow(
                &raw const shared_array_buffer,
            ) as *mut ArrayBufferBase))
            .0,
        );
        Just_u32_148(index as u32)
    }

    #[inline]
    pub unsafe fn GetWasmModuleTransferId(
        this: *mut Self,
        isolate: *mut Isolate,
        mut module: Local_WasmModuleObject,
    ) -> Maybe_u32 {
        for index in 0..vector_Global_WasmModuleObject::size(&raw const (*this).wasm_modules_) {
            if PersistentBase_WasmModuleObject::op_eq_WasmModuleObject(
                vector_Global_WasmModuleObject::op_index(&raw mut (*this).wasm_modules_, index)
                    as *const PersistentBase_WasmModuleObject,
                &raw const module,
            ) {
                return Just_u32_148(index as u32);
            }
        }
        let index = vector_Global_WasmModuleObject::size(&raw const (*this).wasm_modules_);
        vector_Global_WasmModuleObject::emplace_back_Isolate_ptr_ref_e5fa(
            &raw mut (*this).wasm_modules_,
            &raw mut (*this).isolate_,
            &raw mut module,
        );
        {
            rt::temp!(t_1, CompiledWasmModule);
            vector_CompiledWasmModule::push_back(&raw mut (*(*this).data_.op_arrow()).compiled_wasm_modules_, {
                WasmModuleObject::GetCompiledModule(t_1.p(), Local_WasmModuleObject::op_arrow(&raw const module));
                t_1.live()
            });
        }
        Just_u32_148(index as u32)
    }

    #[inline]
    pub unsafe fn ReallocateBufferMemory(
        this: *mut Self,
        old_buffer: *mut rt::c_void,
        size: usize,
        actual_size: *mut usize,
    ) -> *mut rt::c_void {
        // Not accurate, because we don't take into account reallocated buffers,
        // but this is fine for testing.
        (*this).current_memory_usage_ = (*this).current_memory_usage_.wrapping_add(size);
        if (*this).current_memory_usage_
            > ShellOptions_DisallowReassignment_usize_0::to_usize(&raw const (*Shell_options.p()).max_serializer_memory)
        {
            return std::ptr::null_mut::<rt::c_void>();
        }
        let result = Realloc(old_buffer, size);
        *actual_size = if !result.is_null() { size } else { 0 };
        result
    }

    #[inline]
    pub unsafe fn FreeBufferMemory(this: *mut Self, buffer: *mut rt::c_void) { Free(buffer); }

    #[inline]
    pub unsafe fn AdoptSharedValueConveyor(
        this: *mut Self,
        isolate: *mut Isolate,
        conveyor: *mut SharedValueConveyor,
    ) -> bool {
        optional_SharedValueConveyor::emplace_SharedValueConveyor_0(
            &raw mut (*(*this).data_.op_arrow()).shared_value_conveyor_,
            conveyor,
        );
        true
    }

    #[inline]
    pub unsafe fn PrepareTransfer(this: *mut Self, context: Local_Context, transfer: Local_Value) -> Maybe_bool {
        if Value::IsArray(Local_Value::op_arrow(&raw const transfer)) {
            let transfer_array: Local_Array = transfer.As_Array();
            let length = Array::Length(Local_Array::op_arrow(&raw const transfer_array));
            for i in 0..length {
                let mut element = Local_Value::new();
                if MaybeLocal_Value::ToLocal_Value(
                    &Object::Get(Local_Array::op_arrow(&raw const transfer_array) as *mut Object, context, i),
                    &raw mut element,
                ) {
                    if !Value::IsArrayBuffer(Local_Value::op_arrow(&raw const element)) {
                        ThrowError_47(
                            (*this).isolate_,
                            c"Transfer array elements must be an ArrayBuffer".as_ptr() as *const [i8; 47],
                        );
                        return Nothing_bool();
                    }
                    let mut array_buffer: Local_ArrayBuffer = element.As_ArrayBuffer();
                    if !op_eq___wrap_iter_Global_ArrayBuffer_ptr_ref(
                        find_bb27(
                            vector_Global_ArrayBuffer::begin(&raw mut (*this).array_buffers_),
                            vector_Global_ArrayBuffer::end(&raw mut (*this).array_buffers_),
                            &raw const array_buffer,
                        ),
                        vector_Global_ArrayBuffer::end(&raw mut (*this).array_buffers_),
                    ) {
                        ThrowError_56(
                            (*this).isolate_,
                            c"ArrayBuffer occurs in the transfer array more than once".as_ptr() as *const [i8; 56],
                        );
                        return Nothing_bool();
                    }
                    ValueSerializer::TransferArrayBuffer(
                        &raw mut (*this).serializer_,
                        vector_Global_ArrayBuffer::size(&raw const (*this).array_buffers_) as u32,
                        array_buffer,
                    );
                    vector_Global_ArrayBuffer::emplace_back_Isolate_ptr_ref_e6c0(
                        &raw mut (*this).array_buffers_,
                        &raw mut (*this).isolate_,
                        &raw mut array_buffer,
                    );
                } else {
                    return Nothing_bool();
                }
            }
            Just_bool_148(true)
        } else if Value::IsUndefined(Local_Value::op_arrow(&raw const transfer)) {
            Just_bool_148(true)
        } else {
            ThrowError_44((*this).isolate_, c"Transfer list must be an Array or undefined".as_ptr() as *const [i8; 44]);
            Nothing_bool()
        }
    }

    #[inline]
    pub unsafe fn FinalizeTransfer(this: *mut Self) -> Maybe_bool {
        for global_array_buffer in rt::each(
            vector_Global_ArrayBuffer::begin(&raw mut (*this).array_buffers_).__i_,
            vector_Global_ArrayBuffer::end(&raw mut (*this).array_buffers_).__i_,
        ) {
            let array_buffer = Local_ArrayBuffer::New_PersistentBase_ArrayBuffer_ref(
                (*this).isolate_,
                global_array_buffer as *const PersistentBase_ArrayBuffer,
            );
            if !ArrayBufferBase::IsDetachable(
                Local_ArrayBuffer::op_arrow(&raw const array_buffer) as *const ArrayBufferBase
            ) {
                ThrowError_59(
                    (*this).isolate_,
                    c"ArrayBuffer is not detachable and could not be transferred".as_ptr() as *const [i8; 59],
                );
                return Nothing_bool();
            }
            let mut backing_store = ArrayBufferBase::GetBackingStore(Local_ArrayBuffer::op_arrow(
                &raw const array_buffer,
            ) as *mut ArrayBufferBase);
            let _backing_store = rt::guard(&raw mut backing_store);
            __Cr_vector_shared_ptr_BackingStore_3182a::push_back(
                &raw mut (*(*this).data_.op_arrow()).backing_stores_,
                &raw mut backing_store,
            );
            if ArrayBuffer::Detach_Local_Value(Local_ArrayBuffer::op_arrow(&raw const array_buffer), Local_Value::new())
                .IsNothing()
            {
                return Nothing_bool();
            }
        }
        Just_bool_148(true)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deserializer {
    pub base: ValueDeserializer_Delegate,
    pub isolate_: *mut Isolate,
    pub deserializer_: ValueDeserializer,
    pub data_: unique_ptr_SerializationData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deserializer_vtable {
    pub destroy: unsafe fn(*mut Deserializer),
    pub delete: unsafe fn(*mut Deserializer),
    pub ReadHostObject: unsafe fn(*mut Deserializer, *mut Isolate) -> MaybeLocal_Object,
    pub GetWasmModuleFromId: unsafe fn(*mut Deserializer, *mut Isolate, u32) -> MaybeLocal_WasmModuleObject,
    pub GetSharedArrayBufferFromId: unsafe fn(*mut Deserializer, *mut Isolate, u32) -> MaybeLocal_SharedArrayBuffer,
    pub GetSharedValueConveyor: unsafe fn(*mut Deserializer, *mut Isolate) -> *const SharedValueConveyor,
}

impl rt::Destroy for Deserializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Deserializer) { Deserializer::dtor(this) }
}

pub static Deserializer_VTABLE: rt::Const<(rt::VTable<Deserializer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Deserializer_vtable {
        destroy: Deserializer::dtor,
        delete: |p0| unsafe {
            Deserializer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        ReadHostObject: |p0, p1| unsafe {
            ValueDeserializer_Delegate::ReadHostObject(p0 as *mut ValueDeserializer_Delegate, p1)
        },
        GetWasmModuleFromId: Deserializer::GetWasmModuleFromId,
        GetSharedArrayBufferFromId: Deserializer::GetSharedArrayBufferFromId,
        GetSharedValueConveyor: Deserializer::GetSharedValueConveyor,
    },
},));

impl Deserializer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const Deserializer_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_SerializationData::dtor(&raw mut (*this).data_);
        ValueDeserializer::dtor(&raw mut (*this).deserializer_);
        ValueDeserializer_Delegate::dtor(this as *mut ValueDeserializer_Delegate);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, mut data: unique_ptr_SerializationData) {
        let _data = rt::guard(&raw mut data);
        *(this as *mut ValueDeserializer_Delegate) = ValueDeserializer_Delegate::new();
        (*this).base.vptr = &raw const Deserializer_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        ValueDeserializer::ctor_Delegate_ptr(
            &raw mut (*this).deserializer_,
            isolate,
            SerializationData::data(data.op_arrow()),
            SerializationData::size(data.op_arrow()),
            this as *mut ValueDeserializer_Delegate,
        );
        (*this).data_ = unique_ptr_SerializationData::new(&raw mut data);
        ValueDeserializer::SetSupportsLegacyWireFormat(&raw mut (*this).deserializer_, true);
        {
            rt::temp!(t_1, __Cr_vector_shared_ptr_BackingStore_3182a);
            __Cr_vector_shared_ptr_BackingStore_3182a::ctor(
                t_1.p(),
                SerializationData::shared_immutable_backing_stores((*this).data_.op_arrow()),
            );
            ValueDeserializer::SetSharedImmutableBackingStores(&raw mut (*this).deserializer_, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn ReadValue(this: *mut Self, context: Local_Context) -> MaybeLocal_Value {
        let mut read_header = false;
        if !Maybe_bool::To(
            &ValueDeserializer::ReadHeader(&raw mut (*this).deserializer_, context),
            &raw mut read_header,
        ) {
            return MaybeLocal_Value::new();
        }
        let mut index: u32 = 0;
        let range_1: *const __Cr_vector_shared_ptr_BackingStore_3182a =
            SerializationData::backing_stores((*this).data_.op_arrow());
        for backing_store in rt::each(
            __Cr_vector_shared_ptr_BackingStore_3182a::begin_const(range_1).__i_,
            __Cr_vector_shared_ptr_BackingStore_3182a::end_const(range_1).__i_,
        ) {
            let array_buffer = ArrayBuffer::New(
                (*this).isolate_,
                __Cr_shared_ptr_BackingStore_e6e27::__Cr_new_shared_ptr_BackingStore_ref_b2002(*backing_store),
            );
            ValueDeserializer::TransferArrayBuffer(&raw mut (*this).deserializer_, index, array_buffer);
            index = index.wrapping_add(1);
        }
        ValueDeserializer::ReadValue(&raw mut (*this).deserializer_, context)
    }

    #[inline]
    pub unsafe fn GetSharedArrayBufferFromId(
        this: *mut Self,
        isolate: *mut Isolate,
        clone_id: u32,
    ) -> MaybeLocal_SharedArrayBuffer {
        if (clone_id as usize)
            < __Cr_vector_shared_ptr_BackingStore_3182a::size(SerializationData::sab_backing_stores(
                (*this).data_.op_arrow(),
            ))
        {
            return MaybeLocal_SharedArrayBuffer::new_SharedArrayBuffer(SharedArrayBuffer::New(
                (*this).isolate_,
                __Cr_shared_ptr_BackingStore_e6e27::__Cr_new_shared_ptr_BackingStore_ref_b2002(
                    *__Cr_vector_shared_ptr_BackingStore_3182a::at(
                        SerializationData::sab_backing_stores((*this).data_.op_arrow()),
                        clone_id as usize,
                    ),
                ),
            ));
        }
        MaybeLocal_SharedArrayBuffer::new()
    }

    #[inline]
    pub unsafe fn GetWasmModuleFromId(
        this: *mut Self,
        isolate: *mut Isolate,
        transfer_id: u32,
    ) -> MaybeLocal_WasmModuleObject {
        if transfer_id as usize
            >= vector_CompiledWasmModule::size(SerializationData::compiled_wasm_modules((*this).data_.op_arrow()))
        {
            return MaybeLocal_WasmModuleObject::new();
        }
        WasmModuleObject::FromCompiledModule(
            (*this).isolate_,
            vector_CompiledWasmModule::at_const(
                SerializationData::compiled_wasm_modules((*this).data_.op_arrow()),
                transfer_id as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn GetSharedValueConveyor(this: *mut Self, isolate: *mut Isolate) -> *const SharedValueConveyor {
        if optional_SharedValueConveyor::to_bool(SerializationData::shared_value_conveyor((*this).data_.op_arrow())) {
            return optional_SharedValueConveyor::value(SerializationData::shared_value_conveyor(
                (*this).data_.op_arrow(),
            ));
        }
        std::ptr::null::<SharedValueConveyor>()
    }
}

impl Shell {
    pub unsafe fn SerializeValue(
        isolate: *mut Isolate,
        value: Local_Value,
        transfer: Local_Value,
    ) -> unique_ptr_SerializationData {
        let mut ok = false;
        let context = Isolate::GetCurrentContext(isolate);
        rt::large!(serializer, Serializer);
        Serializer::ctor(serializer, isolate);
        let _serializer = rt::guard(serializer);
        let mut data = unique_ptr_SerializationData::new_1528();
        let _data = rt::guard(&raw mut data);
        if Maybe_bool::To(&Serializer::WriteValue(serializer, context, value, transfer), &raw mut ok) {
            unique_ptr_SerializationData::op_assign(&raw mut data, &mut rt::scoped(Serializer::Release(serializer)).0);
        }
        _data.forget();
        data
    }

    pub unsafe fn DeserializeValue(isolate: *mut Isolate, mut data: unique_ptr_SerializationData) -> MaybeLocal_Value {
        let _data = rt::guard(&raw mut data);
        let context = Isolate::GetCurrentContext(isolate);
        let mut deserializer = rt::room!(Deserializer);
        Deserializer::ctor(&raw mut deserializer, isolate, unique_ptr_SerializationData::new(&raw mut data));
        let _deserializer = rt::guard(&raw mut deserializer);
        Deserializer::ReadValue(&raw mut deserializer, context)
    }

    pub unsafe fn AddRunningWorker(mut worker: shared_ptr_Worker) {
        let _worker = rt::guard(&raw mut worker);
        Mutex::AssertHeld(LazyMutex::Pointer(Shell_workers_mutex_.p()));
        unordered_set_shared_ptr_Worker::insert(Shell_running_workers_.p(), &raw const worker);
    }

    pub unsafe fn RemoveRunningWorker(mut worker: shared_ptr_Worker) {
        let _worker = rt::guard(&raw mut worker);
        let _lock_guard = rt::scoped(MutexGuard::new(LazyMutex::Pointer(Shell_workers_mutex_.p())));
        unordered_set_shared_ptr_Worker::erase(Shell_running_workers_.p(), &raw const worker);
        // Drop the caller's reference while still holding the workers_mutex_. If this
        // was the last reference, the Worker is destroyed here on the worker thread.
        // Doing this under the mutex ensures that the destruction (including freeing
        // any ArrayBuffer backing stores still held in its message queues) happens
        // before WaitForRunningWorkers() acquires the mutex on the main thread, and
        // therefore before V8 is disposed. Otherwise, the worker would no longer be
        // in running_workers_, so the main thread would not join its thread, and the
        // destruction could race with V8::Dispose().
        shared_ptr_Worker::reset(&raw mut worker);
    }

    pub unsafe fn WaitForRunningWorkers(parked: *const ParkedScope) {
        // Make a copy of running_workers_, because we don't want to call
        // Worker::Terminate while holding the workers_mutex_ lock. Otherwise, if a
        // worker is about to create a new Worker, it would deadlock.
        let mut workers_copy = unordered_set_shared_ptr_Worker::new();
        let _workers_copy = rt::guard(&raw mut workers_copy);
        {
            let _lock_guard = rt::scoped(MutexGuard::new(LazyMutex::Pointer(Shell_workers_mutex_.p())));
            *Shell_allow_new_workers_.p() = false;
            unordered_set_shared_ptr_Worker::swap(&raw mut workers_copy, Shell_running_workers_.p());
        }
        let mut begin_1 = unordered_set_shared_ptr_Worker::begin(&raw mut workers_copy);
        let end_1 = unordered_set_shared_ptr_Worker::end(&raw mut workers_copy);
        while op_ne___hash_const_iterator_9eb6_ref(begin_1, end_1) {
            let worker: *const shared_ptr_Worker = begin_1.op_deref();
            Worker::TerminateAndWaitForThread((*worker).op_arrow(), parked);
            __hash_const_iterator_9eb6::op_inc(&raw mut begin_1);
        }
        // Now that all workers are terminated, we can re-enable Worker creation.
        let _lock_guard_2 = rt::scoped(MutexGuard::new(LazyMutex::Pointer(Shell_workers_mutex_.p())));
        *Shell_allow_new_workers_.p() = true;
    }
}

pub unsafe fn d8_sigterm_handler(signal: i32, info: *mut siginfo_t, context: *mut rt::c_void) {
    // Dump stacktraces when terminating d8 instances with SIGTERM.
    // SIGKILL is not intercepted.
    if signal == 15 {
        rt::fatal!(V8_Fatal, c"d8: Received SIGTERM signal (likely due to a TIMEOUT)\n")
    } else {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub unsafe fn d8_install_sigterm_handler() {
    rt::check!(!(*v8_flags.p()).fuzzing.to_bool(), V8_Fatal, c"!i::v8_flags.fuzzing");
    rt::large!(sa, sigaction);
    *(*sa).__sigaction_handler.sa_sigaction() =
        rt::c_callback(Some(d8_sigterm_handler as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
    sigemptyset(&raw mut (*sa).sa_mask);
    (*sa).sa_flags = 0;
    if rt::sigaction(15i32, sa as *const rt::c_void, std::ptr::null_mut::<rt::c_void>()) == -1 {
        rt::fatal!(V8_Fatal, c"Could not install SIGTERM handler");
    }
}

pub unsafe fn ConfigurePartitionAllocIfEnabled() {
    ConfigurePartitionsForTesting();
    EnableThreadCacheIfSupported(crate::imports::Allocator(kDefaultPartitionIndex));
    // Use the same limits Chrome uses for the foreground mode.
    SetLargestCachedSize(ConfigurePartitionAllocIfEnabled_kThreadCacheLargeSizeThreshold);
    // Adjust slot span ring size to 1024. Keep it aligned with constants in
    // partition_alloc_constants.h
    AdjustSlotSpanRing(
        crate::imports::Allocator(kDefaultPartitionIndex),
        ConfigurePartitionAllocIfEnabled_kSlotSpanRingSize as i16,
        ConfigurePartitionAllocIfEnabled_kForegroundMaxEmptySlotSpansDirtyBytesShift,
    );
}

// Use the same limits Chrome uses for the foreground mode.
pub const ConfigurePartitionAllocIfEnabled_kThreadCacheLargeSizeThreshold: usize = 1 << 15;

// Adjust slot span ring size to 1024. Keep it aligned with constants in
// partition_alloc_constants.h
pub const ConfigurePartitionAllocIfEnabled_kForegroundMaxEmptySlotSpansDirtyBytesShift: i32 = 2;

pub const ConfigurePartitionAllocIfEnabled_kSlotSpanRingSize: i32 = 1 << 10;

impl Shell {
    pub unsafe fn Main(argc: i32, argv: *mut *mut i8) -> i32 {
        ConfigurePartitionAllocIfEnabled();
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).sandbox_prohibit_insecure_mode, true);
        if !Self::SetOptions(argc, argv) {
            return 1;
        }
        if !(*v8_flags.p()).fuzzing.to_bool() {
            d8_install_sigterm_handler();
        }
        if !crate::include::v8_initialization::V8::InitializeICUDefaultLocation(
            *argv.add(0),
            ShellOptions_DisallowReassignment_const_i8_ptr_0::to_i8_ptr(&raw const (*Shell_options.p()).icu_data_file),
        ) {
            rt::fprintf(*stderr.p(), c"%s: Failed to initialize ICU\n".as_ptr(), rt::va!(*argv.add(0)));
            return 1;
        }
        if !ShellOptions_DisallowReassignment_const_i8_ptr_0::to_i8_ptr(&raw const (*Shell_options.p()).icu_locale)
            .is_null()
        {
            rt::large!(locale, Locale);
            ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
                locale,
                ShellOptions_DisallowReassignment_const_i8_ptr_0::to_i8_ptr(&raw const (*Shell_options.p()).icu_locale),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
            );
            let _locale = rt::guard(locale);
            let mut error_code: UErrorCode = U_ZERO_ERROR;
            setDefault(locale, &raw mut error_code);
        }
        let in_process_stack_dumping: InProcessStackDumping =
            if (*Shell_options.p()).disable_in_process_stack_traces.to_bool() {
                in_process_stack_dumping::kDisabled
            } else {
                in_process_stack_dumping::kEnabled
            };
        rt::large!(trace_file, ofstream);
        ofstream::ctor(trace_file);
        let _trace_file = rt::guard(trace_file);
        let mut tracing = __Cr_unique_ptr_TracingController_8df68::new_b1f6();
        let _tracing = rt::guard(&raw mut tracing);
        if (*Shell_options.p()).trace_enabled.to_bool() && !(*v8_flags.p()).predictable.to_bool() {
            __Cr_unique_ptr_TracingController_8df68::op_assign(
                &raw mut tracing,
                &mut rt::scoped(make_unique_TracingController_0()).0,
            );
            if !(*Shell_options.p()).enable_etw_stack_walking.to_bool() {
                let trace_path: *const i8 = if !ShellOptions_DisallowReassignment_const_i8_ptr_0::to_i8_ptr(
                    &raw const (*Shell_options.p()).trace_path,
                )
                .is_null()
                {
                    ShellOptions_DisallowReassignment_const_i8_ptr_0::to_i8_ptr(
                        &raw const (*Shell_options.p()).trace_path,
                    )
                } else {
                    c"v8_trace.json".as_ptr()
                };
                ofstream::open(trace_file, trace_path, ios_base::out);
                if !ios::good(rt::virtual_base_const::<ofstream, ios>(trace_file, -3)) {
                    rt::printf(
                        c"Cannot open trace file '%s' for writing: %s.\n".as_ptr(),
                        rt::va!(trace_path, strerror(*__errno_location())),
                    );
                    return 1;
                }
            }
            let mut trace_buffer: *mut TraceBuffer = std::ptr::null_mut::<TraceBuffer>();
            if trace_buffer.is_null() {
                trace_buffer = TraceBuffer::CreateTraceBufferRingBuffer(
                    TraceBuffer::kRingBufferChunks,
                    TraceWriter::CreateJSONTraceWriter(trace_file as *mut ostream),
                );
            }
            TracingController::Initialize(tracing.op_arrow(), trace_buffer);
        }
        SandboxHardwareSupport::InitializeBeforeThreadCreation();
        let tracing_controller: *mut TracingController = tracing.get();
        if (*v8_flags.p()).single_threaded.to_bool() {
            __Cr_unique_ptr_Platform_41566::op_assign(
                g_platform.p(),
                &mut rt::scoped(NewSingleThreadedDefaultPlatform(
                    idle_task_support::kEnabled,
                    in_process_stack_dumping,
                    __Cr_unique_ptr_TracingController_f7ec3::new_0d57(&raw mut tracing),
                ))
                .0,
            );
        } else {
            __Cr_unique_ptr_Platform_41566::op_assign(
                g_platform.p(),
                &mut rt::scoped(NewDefaultPlatform(
                    ShellOptions_DisallowReassignment_i32_0::to_i32(&raw const (*Shell_options.p()).thread_pool_size),
                    idle_task_support::kEnabled,
                    in_process_stack_dumping,
                    __Cr_unique_ptr_TracingController_f7ec3::new_0d57(&raw mut tracing),
                    if (*Shell_options.p()).apply_priority.to_bool() {
                        priority_mode::kApply
                    } else {
                        priority_mode::kDontApply
                    },
                ))
                .0,
            );
        }
        *g_default_platform.p() = (*g_platform.p()).get();
        if (*v8_flags.p()).predictable.to_bool() {
            __Cr_unique_ptr_Platform_41566::op_assign(
                g_platform.p(),
                &mut rt::scoped(MakePredictablePlatform(__Cr_unique_ptr_Platform_41566::new(g_platform.p()))).0,
            );
        }
        if (*Shell_options.p()).stress_delay_tasks.to_bool() {
            let mut random_seed = (*v8_flags.p()).fuzzer_random_seed.to_i32() as isize;
            if random_seed == 0 {
                random_seed = (*v8_flags.p()).random_seed.to_i32() as isize;
            }
            // If random_seed is still 0 here, the {DelayedTasksPlatform} will choose a
            // random seed.
            __Cr_unique_ptr_Platform_41566::op_assign(
                g_platform.p(),
                &mut rt::scoped(MakeDelayedTasksPlatform(
                    __Cr_unique_ptr_Platform_41566::new(g_platform.p()),
                    random_seed,
                ))
                .0,
            );
        }
        crate::include::v8_initialization::V8::InitializePlatform((*g_platform.p()).get());
        // Disable flag freezing if we are producing a code cache, because for that we
        // modify v8_flags.hash_seed (below).
        if ShellOptions_DisallowReassignment_CodeCacheOptions_1::to_CodeCacheOptions(
            &raw const (*Shell_options.p()).code_cache_options,
        ) as i32
            != ShellOptions::kNoProduceCache as i32
        {
            FlagValue_bool::Set(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        }
        crate::include::v8_initialization::V8::Initialize();
        if !ShellOptions_DisallowReassignment_const_i8_ptr_0::to_i8_ptr(&raw const (*Shell_options.p()).snapshot_blob)
            .is_null()
        {
            crate::include::v8_initialization::V8::InitializeExternalStartupDataFromFile(
                ShellOptions_DisallowReassignment_const_i8_ptr_0::to_i8_ptr(
                    &raw const (*Shell_options.p()).snapshot_blob,
                ),
            );
        } else {
            crate::include::v8_initialization::V8::InitializeExternalStartupData(*argv.add(0));
        }
        crate::include::v8_initialization::V8::SetInSandboxAllocator(
            __Cr_shared_ptr_Allocator_aebb4::new_PAInSandboxAllocator_0(
                &mut rt::scoped(make_shared_ca0d(&mut Sandbox::current())).0,
            ),
        );
        let mut result: i32 = 0;
        rt::large!(create_params, Isolate_CreateParams);
        GetDefaultIsolateCreateParams(create_params);
        let _create_params = rt::guard(create_params);
        let mut default_allocator = unique_ptr_Allocator::new_default_delete_Allocator_0_Allocator_ptr(
            ArrayBuffer_Allocator::NewDefaultAllocator(),
        );
        let _default_allocator = rt::guard(&raw mut default_allocator);
        let mut mock_arraybuffer_allocator = MockArrayBufferAllocator::new(default_allocator.get());
        let memory_limit: usize = (*v8_flags.p())
            .mock_arraybuffer_allocator_limit
            .to_usize()
            .wrapping_mul((*Shell_options.p()).num_isolates as usize);
        let mut mock_arraybuffer_allocator_with_limit = MockArrayBufferAllocatorWithLimit::new(
            default_allocator.get(),
            if memory_limit >= (*v8_flags.p()).mock_arraybuffer_allocator_limit.to_usize() {
                memory_limit
            } else {
                usize::MAX
            },
        );
        let mut multi_mapped_mock_allocator = rt::room!(MultiMappedAllocator);
        MultiMappedAllocator::ctor(&raw mut multi_mapped_mock_allocator, default_allocator.get());
        let _multi_mapped_mock_allocator = rt::guard(&raw mut multi_mapped_mock_allocator);
        if (*v8_flags.p()).mock_arraybuffer_allocator.to_bool() {
            if memory_limit != 0 {
                *Shell_array_buffer_allocator.p() = &raw mut mock_arraybuffer_allocator_with_limit.base.base;
            } else {
                *Shell_array_buffer_allocator.p() = &raw mut mock_arraybuffer_allocator as *mut ArrayBuffer_Allocator;
            }
        } else if (*v8_flags.p()).multi_mapped_mock_allocator.to_bool() {
            *Shell_array_buffer_allocator.p() = &raw mut multi_mapped_mock_allocator as *mut ArrayBuffer_Allocator;
        } else {
            *Shell_array_buffer_allocator.p() = default_allocator.get();
        }
        (*create_params).array_buffer_allocator = *Shell_array_buffer_allocator.p();
        *Shell_counter_map_.p() = rt::new_at(
            rt::operator_new(size_of::<unordered_map_string_Counter_ptr>()) as *mut unordered_map_string_Counter_ptr,
            unordered_map_string_Counter_ptr::new(),
        );
        if (*Shell_options.p()).dump_counters.to_bool()
            || (*Shell_options.p()).dump_counters_nvp.to_bool()
            || (*v8_flags.p()).trace_number_string_cache.to_bool()
            || TracingFlags::is_gc_stats_enabled()
            || *(*v8_flags.p()).map_counters.to_i8_ptr().add(0) != 0
        {
            (*create_params).counter_lookup_callback = Some(Self::LookupCounter);
            (*create_params).create_histogram_callback = Some(Self::CreateHistogram);
            (*create_params).add_histogram_sample_callback = Some(Self::AddHistogramSample);
        }
        // TODO(429173713): currently we need to disable the trap handler if hardware
        // sandboxing is active and the kernel version is too old.
        if !HardwareSandboxingDisabledOrSupportsSignalDeliveryInSandbox() {
            rt::fprintf(*stderr.p(), c"Disabling Wasm trap handler as the kernel is too old\n".as_ptr(), rt::va!());
            ShellOptions_DisallowReassignment_bool_1::op_assign(&raw mut (*Shell_options.p()).wasm_trap_handler, false);
        }
        if (*Shell_options.p()).wasm_trap_handler.to_bool() {
            let kUseDefaultTrapHandler: bool = true;
            if !crate::include::v8_initialization::V8::EnableWebAssemblyTrapHandler(kUseDefaultTrapHandler) {
                rt::fatal!(V8_Fatal, c"Could not register trap handler");
            }
        }
        if (*v8_flags.p()).experimental.to_bool() {
            // This message is printed to stderr so that it is also visible in
            // Clusterfuzz reports.
            rt::fprintf(
                *stderr.p(),
                c"V8 is running with experimental features enabled. Stability and security will suffer.\n".as_ptr(),
                rt::va!(),
            );
        }
        if (*v8_flags.p()).test_only_unsafe.to_bool() {
            rt::fprintf(*stderr.p(), c"V8 is running with an unsupported configuration. Important subsystems are mocked or disabled, or unsupported features / modes are enabled. Bugs reported under this configuration will be considered invalid.\n".as_ptr(), rt::va!());
        }
        if (*v8_flags.p()).developer_only_features.to_bool() {
            rt::fprintf(
                *stderr.p(),
                c"V8 is running with developer-only features enabled. Stability and security will suffer.\n".as_ptr(),
                rt::va!(),
            );
        }
        let mut isolate = Isolate::New(create_params);
        {
            let _scope = rt::scoped(Isolate_Scope::new(isolate));
            let console = MakeGarbageCollected_D8Console_Isolate_ptr_ref(
                CppHeap::GetAllocationHandle(Isolate::GetCppHeap(isolate)),
                &raw mut isolate,
            );
            Self::Initialize(isolate, console, true);
            rt::large!(data, PerIsolateData);
            PerIsolateData::ctor(data, isolate);
            let _data = rt::guard(data);
            if (*v8_flags.p()).sandbox_trap_fuzzing.to_bool() {
                rt::printf(c"Trap-based sandbox fuzzing is not available on this platform.".as_ptr(), rt::va!());
                OS::ExitProcess(1);
            }
            // Fuzzilli REPRL = read-eval-print-loop
            loop {
                result = 0;
                if (*Shell_options.p()).trace_enabled.to_bool() {
                    let mut trace_config = std::ptr::null_mut::<TraceConfig>();
                    if !ShellOptions_DisallowReassignment_const_i8_ptr_0::to_i8_ptr(
                        &raw const (*Shell_options.p()).trace_config,
                    )
                    .is_null()
                    {
                        let mut trace_config_json_str = rt::room!(optional_UniqueArray_i8);
                        Self::ReadChars(
                            &raw mut trace_config_json_str,
                            ShellOptions_DisallowReassignment_const_i8_ptr_0::to_i8_ptr(
                                &raw const (*Shell_options.p()).trace_config,
                            ),
                        );
                        let _trace_config_json_str = rt::guard(&raw mut trace_config_json_str);
                        if !optional_UniqueArray_i8::to_bool(&raw const trace_config_json_str) {
                            rt::printf(
                                c"Failed to read trace config from '%s'\n".as_ptr(),
                                rt::va!(ShellOptions_DisallowReassignment_const_i8_ptr_0::get(
                                    &raw const (*Shell_options.p()).trace_config
                                )),
                            );
                            OS::ExitProcess(1);
                        }
                        trace_config = CreateTraceConfigFromJSON(
                            isolate,
                            Vector_i8::new_i8_18446744073709551615(UniqueArray_i8::as_span(
                                optional_UniqueArray_i8::op_arrow(&raw mut trace_config_json_str),
                            )),
                        );
                    } else {
                        trace_config = TraceConfig::CreateDefaultTraceConfig();
                        if (*Shell_options.p()).enable_system_instrumentation.to_bool() {
                            TraceConfig::AddIncludedCategory(trace_config, c"disabled-by-default-v8.compile".as_ptr());
                        }
                    }
                    TracingController::StartTracing(tracing_controller, trace_config);
                }
                let mut cpu_profiler = std::ptr::null_mut::<CpuProfiler>();
                if (*Shell_options.p()).cpu_profiler.to_bool() {
                    cpu_profiler = CpuProfiler::New(isolate, kDebugNaming, kLazyLogging);
                    {
                        rt::temp!(t_2, CpuProfilingOptions);
                        CpuProfiler::StartProfiling_CpuProfilingOptions(
                            cpu_profiler,
                            String_::Empty(isolate),
                            {
                                CpuProfilingOptions::ctor_CpuProfilingMode(
                                    t_2.p(),
                                    kLeafNodeLineNumbers,
                                    CpuProfilingOptions::kNoSampleLimit,
                                    0,
                                    MaybeLocal_Context::new(),
                                    cpu_profile_source::kUnspecified,
                                );
                                t_2.live()
                            },
                            unique_ptr_DiscardedSamplesDelegate::new_a231(std::ptr::null_mut::<rt::c_void>()),
                        )
                    };
                }
                if (*v8_flags.p()).stress_runs.to_i32() > 0 {
                    ShellOptions_DisallowReassignment_i32_0::op_assign(
                        &raw mut (*Shell_options.p()).stress_runs,
                        (*v8_flags.p()).stress_runs.to_i32(),
                    );
                    let mut i: i32 = 0;
                    while i < ShellOptions_DisallowReassignment_i32_0::to_i32(
                        &raw const (*Shell_options.p()).stress_runs,
                    ) {
                        rt::printf(
                            c"============ Run %d/%d ============\n".as_ptr(),
                            rt::va!(
                                i.wrapping_add(1),
                                ShellOptions_DisallowReassignment_i32_0::get(
                                    &raw const (*Shell_options.p()).stress_runs
                                )
                            ),
                        );
                        let is_last_run: bool = i
                            == ShellOptions_DisallowReassignment_i32_0::to_i32(
                                &raw const (*Shell_options.p()).stress_runs,
                            )
                            .wrapping_sub(1);
                        let this_result =
                            Self::RunMain(isolate, is_last_run, optional_string_view::new_nullopt_t(nullopt));
                        if this_result != 0 {
                            result = this_result;
                            if !is_last_run {
                                JoinAllWorkerAndIsolateThreads(isolate);
                            }
                            break;
                        }
                        i = i.wrapping_add(1);
                    }
                } else if ShellOptions_DisallowReassignment_CodeCacheOptions_1::to_CodeCacheOptions(
                    &raw const (*Shell_options.p()).code_cache_options,
                ) as i32
                    != ShellOptions::kNoProduceCache as i32
                {
                    // Park the main thread here in case the new isolate wants to perform
                    // a shared GC to prevent a deadlock.
                    LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_3f852(
                        crate::src::execution::isolate::Isolate::main_thread_local_isolate(
                            isolate as *mut crate::src::execution::isolate::Isolate,
                        ),
                        Shell_Main_Lambda { result: &raw mut result },
                    );
                    ShellOptions_DisallowReassignment_CompileOptions_1::Overwrite(
                        &raw mut (*Shell_options.p()).compile_options,
                        ScriptCompiler::kConsumeCodeCache,
                    );
                    ShellOptions_DisallowReassignment_CodeCacheOptions_1::Overwrite(
                        &raw mut (*Shell_options.p()).code_cache_options,
                        ShellOptions::kNoProduceCache,
                    );
                    rt::printf(c"============ Run: Consume code cache ============\n".as_ptr(), rt::va!());
                    // Second run to consume the cache in current isolate
                    result = Self::RunMain(isolate, true, optional_string_view::new_nullopt_t(nullopt));
                    ShellOptions_DisallowReassignment_CompileOptions_1::Overwrite(
                        &raw mut (*Shell_options.p()).compile_options,
                        ScriptCompiler::kNoCompileOptions,
                    );
                } else if (*Shell_options.p()).bundle_reprl.to_bool() && !*fuzzilli_reprl.p() {
                    result = Self::RunBundleReprl(isolate);
                } else {
                    result = Self::RunMain(isolate, true, optional_string_view::new_nullopt_t(nullopt));
                }
                // Run interactive shell if explicitly requested or if no script has been
                // executed, but never on --test
                if Self::use_interactive_shell() {
                    Self::RunShell(isolate);
                }
                if (*Shell_options.p()).cpu_profiler.to_bool() {
                    let profile = CpuProfiler::StopProfiling(cpu_profiler, String_::Empty(isolate));
                    if (*Shell_options.p()).cpu_profiler_print.to_bool() {
                        let root = CpuProfile::GetTopDownRoot(profile) as *const ProfileNode;
                        ProfileNode::Print(root, 0);
                    }
                    CpuProfile::Delete(profile);
                    CpuProfiler::Dispose(cpu_profiler);
                }
                if !*fuzzilli_reprl.p() {
                    break;
                }
            }
            // Shut down contexts and collect garbage.
            map_6c33::clear(Shell_cached_code_map_.p());
            PersistentBase_Context::Reset(Shell_evaluation_context_.p() as *mut PersistentBase_Context);
            PersistentBase_Function::Reset(Shell_stringify_function_.p() as *mut PersistentBase_Function);
            Self::ResetOnProfileEndListener(isolate);
            Self::CollectGarbage(isolate);
        }
        Self::OnExit(isolate, true);
        // Delete the platform explicitly here to write the tracing output to the
        // tracing file.
        if (*Shell_options.p()).trace_enabled.to_bool() {
            TracingController::StopTracing(tracing_controller);
        }
        *g_default_platform.p() = std::ptr::null_mut::<Platform>();
        __Cr_unique_ptr_Platform_41566::reset(g_platform.p(), std::ptr::null_mut::<Platform>());
        *Shell_array_buffer_allocator.p() = std::ptr::null_mut::<ArrayBuffer_Allocator>();
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell_Main_Lambda {
    pub result: *mut i32,
}

impl Shell_Main_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::printf(c"============ Run: Produce code cache ============\n".as_ptr(), rt::va!());
        // First run to produce the cache
        rt::large!(create_params2, Isolate_CreateParams);
        GetDefaultIsolateCreateParams(create_params2);
        let _create_params2 = rt::guard(create_params2);
        // Use a different hash seed.
        FlagValue_usize::Overwrite(&raw mut (*v8_flags.p()).hash_seed, (*v8_flags.p()).hash_seed.to_usize() ^ 1337);
        let mut isolate2 = Isolate::New(create_params2);
        // Restore old hash seed.
        FlagValue_usize::Overwrite(&raw mut (*v8_flags.p()).hash_seed, (*v8_flags.p()).hash_seed.to_usize() ^ 1337);
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate2));
            let console2 = MakeGarbageCollected_D8Console_Isolate_ptr_ref(
                CppHeap::GetAllocationHandle(Isolate::GetCppHeap(isolate2)),
                &raw mut isolate2,
            );
            Shell::Initialize(isolate2, console2, true);
            rt::large!(data2, PerIsolateData);
            PerIsolateData::ctor(data2, isolate2);
            let _data2 = rt::guard(data2);
            *(*this).result = Shell::RunMain(isolate2, false, optional_string_view::new_nullopt_t(nullopt));
            Shell::ResetOnProfileEndListener(isolate2);
        }
        // D8WasmAsyncResolvePromiseTask may be still in the runner at
        // this point. We need to terminate the task runners before the
        // Isolate to avoid retaining stray tasks with v8::Global pointing
        // into a reclaimed Isolate.
        NotifyIsolateShutdown(*g_default_platform.p(), isolate2);
        Isolate::Dispose(isolate2);
    }
}

pub unsafe fn main_(argc: i32, argv: *mut *mut i8) -> i32 { Shell::Main(argc, argv) }

#[inline]
pub unsafe fn ThrowError_17(isolate: *mut Isolate, message: *const [i8; 17]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_17(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_19(isolate: *mut Isolate, message: *const [i8; 19]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_19(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_20(isolate: *mut Isolate, message: *const [i8; 20]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_20(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_21(isolate: *mut Isolate, message: *const [i8; 21]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_21(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_22(isolate: *mut Isolate, message: *const [i8; 22]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_22(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_23(isolate: *mut Isolate, message: *const [i8; 23]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_23(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_24(isolate: *mut Isolate, message: *const [i8; 24]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_24(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_25(isolate: *mut Isolate, message: *const [i8; 25]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_25(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_27(isolate: *mut Isolate, message: *const [i8; 27]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_27(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_28(isolate: *mut Isolate, message: *const [i8; 28]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_28(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_29(isolate: *mut Isolate, message: *const [i8; 29]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_29(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_30(isolate: *mut Isolate, message: *const [i8; 30]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_30(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_31(isolate: *mut Isolate, message: *const [i8; 31]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_31(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_33(isolate: *mut Isolate, message: *const [i8; 33]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_33(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_35(isolate: *mut Isolate, message: *const [i8; 35]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_35(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_36(isolate: *mut Isolate, message: *const [i8; 36]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_36(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_37(isolate: *mut Isolate, message: *const [i8; 37]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_37(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_38(isolate: *mut Isolate, message: *const [i8; 38]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_38(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_39(isolate: *mut Isolate, message: *const [i8; 39]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_39(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_40(isolate: *mut Isolate, message: *const [i8; 40]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_40(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_41(isolate: *mut Isolate, message: *const [i8; 41]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_41(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_42(isolate: *mut Isolate, message: *const [i8; 42]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_42(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_43(isolate: *mut Isolate, message: *const [i8; 43]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_43(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_44(isolate: *mut Isolate, message: *const [i8; 44]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_44(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_47(isolate: *mut Isolate, message: *const [i8; 47]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_47(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_48(isolate: *mut Isolate, message: *const [i8; 48]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_48(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_49(isolate: *mut Isolate, message: *const [i8; 49]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_49(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_50(isolate: *mut Isolate, message: *const [i8; 50]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_50(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_53(isolate: *mut Isolate, message: *const [i8; 53]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_53(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_56(isolate: *mut Isolate, message: *const [i8; 56]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_56(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_59(isolate: *mut Isolate, message: *const [i8; 59]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_59(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_67(isolate: *mut Isolate, message: *const [i8; 67]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_67(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_71(isolate: *mut Isolate, message: *const [i8; 71]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_71(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_76(isolate: *mut Isolate, message: *const [i8; 76]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_76(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_97(isolate: *mut Isolate, message: *const [i8; 97]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_97(isolate, message)
}

#[inline]
pub unsafe fn ThrowError_999(isolate: *mut Isolate, message: *const [i8; 999]) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError_999(isolate, message)
}

#[inline]
pub unsafe fn TruncateForError_string_view(message: string_view) -> string_view {
    let kMaxErrorMessageLength: usize = 1024;
    message.__Cr_substr_usize_usize_const_620df(0, kMaxErrorMessageLength)
}

#[inline]
pub unsafe fn TruncateForError(message: *const i8) -> string_view {
    let kMaxErrorMessageLength: usize = 1024;
    let end = char_traits_i8::__Cr_find_i8_ptr_usize_i8_ref_e4922(message, kMaxErrorMessageLength, 0);
    let length: usize = if !end.is_null() { rt::ptr_diff(end, message) as usize } else { kMaxErrorMessageLength };
    string_view::new_i8_ptr_usize(message, length)
}

#[inline]
pub unsafe fn ThrowError(isolate: *mut Isolate, mut message: string_view) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    message = TruncateForError_string_view(message);
    let exception = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
        isolate,
        message.__Cr_data_const_6cc5d(),
        new_string_type::kNormal,
        message.length() as i32,
    ));
    Isolate::ThrowError(isolate, exception)
}

#[inline]
pub unsafe fn ThrowError_Local_String_(isolate: *mut Isolate, message: Local_String_) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowError(isolate, message)
}

#[inline]
pub unsafe fn ThrowException(isolate: *mut Isolate, exception: Local_Value) -> Local_Value {
    if Isolate::IsExecutionTerminating(isolate) {
        return Local_Value::new_Primitive(Undefined(isolate));
    }
    Isolate::ThrowException(isolate, exception)
}

// Converts a v8::Value to a UTF-8 string safely.
// Unlike v8::String::Utf8Value, this does not swallow user exceptions or
// terminate silently on string conversion failure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafeUtf8Value {
    pub str_: Local_String_,
    pub utf8_: optional_Utf8Value,
}

impl rt::Destroy for SafeUtf8Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut SafeUtf8Value) { SafeUtf8Value::dtor(this) }
}

impl SafeUtf8Value {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { optional_Utf8Value::dtor(&raw mut (*this).utf8_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, value: Local_Value) {
        Self::ctor_Local_Context(this, isolate, Isolate::GetCurrentContext(isolate), value);
    }

    #[inline]
    pub unsafe fn ctor_Local_Context(
        this: *mut Self,
        mut isolate: *mut Isolate,
        context: Local_Context,
        value: Local_Value,
    ) {
        (*this).str_ = Local_String_::new();
        (*this).utf8_ = optional_Utf8Value::new();
        if value.base.base.IsEmpty() {
            return;
        }
        if MaybeLocal_String_::ToLocal_String_(
            &Value::ToString(Local_Value::op_arrow(&raw const value), context),
            &raw mut (*this).str_,
        ) {
            optional_Utf8Value::emplace_Isolate_ptr_ref_d4cd(
                &raw mut (*this).utf8_,
                &raw mut isolate,
                &raw mut (*this).str_,
            );
        }
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self) -> bool {
        __optional_storage_base_Utf8Value::has_value(&raw const (*this).utf8_.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { Self::is_valid(this) }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut i8 {
        if Self::is_valid(this) {
            String__Utf8Value::op_deref(optional_Utf8Value::op_deref(&raw mut (*this).utf8_))
        } else {
            std::ptr::null_mut::<i8>()
        }
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize {
        if Self::is_valid(this) {
            String__Utf8Value::length(optional_Utf8Value::op_arrow(&raw const (*this).utf8_))
        } else {
            0
        }
    }

    #[inline]
    pub unsafe fn string(this: *const Self) -> Local_String_ { (*this).str_ }
}

pub type ModuleType = i32;
pub mod module_type {
    pub const kJavaScript: i32 = 0;
    pub const kJSON: i32 = 1;
    pub const kWebAssembly: i32 = 2;
    pub const kText: i32 = 3;
    pub const kBytes: i32 = 4;
    pub const kInvalid: i32 = 5;
}

// A single counter in a counter collection.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Counter {
    pub count_: atomic_i32,
    pub sample_total_: atomic_i32,
    pub is_histogram_: bool,
    pub name_: [i8; 64],
}

impl Counter {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { count_: atomic_i32::new(), sample_total_: atomic_i32::new(), is_histogram_: false, name_: [0; 64] }
    }

    pub const kMaxNameSize: i32 = 64;

    // TODO(12482): Return pointer to an atomic.
    #[inline]
    pub unsafe fn ptr(this: *mut Self) -> *mut i32 { &raw mut (*this).count_ as *mut i32 }

    #[inline]
    pub unsafe fn count(this: *const Self) -> i32 {
        __atomic_base_i32_0::load(&raw const (*this).count_.base.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn sample_total(this: *const Self) -> i32 {
        __atomic_base_i32_0::load(&raw const (*this).sample_total_.base.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn is_histogram(this: *const Self) -> bool { (*this).is_histogram_ }
}

// A set of counters and associated information.  An instance of this
// class is stored directly in the memory-mapped counters file if
// the --map-counters options is used
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CounterCollection {
    pub magic_number_: u32,
    pub max_counters_: u32,
    pub max_name_size_: u32,
    pub counters_in_use_: u32,
    pub counters_: [Counter; 512],
}

impl CounterCollection {
    pub const kMaxCounters: u32 = 512;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceGroup {
    pub next_semaphore_: ParkingSemaphore,
    pub done_semaphore_: ParkingSemaphore,
    pub thread_: *mut Thread,
    pub terminate_: atomic_bool,
    pub argv_: *mut *const i8,
    pub begin_offset_: i32,
    pub end_offset_: i32,
}

impl rt::Destroy for SourceGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourceGroup) { SourceGroup::dtor(this) }
}

impl SourceGroup {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ParkingSemaphore::ctor(&raw mut (*this).next_semaphore_, 0);
        ParkingSemaphore::ctor(&raw mut (*this).done_semaphore_, 0);
        (*this).thread_ = std::ptr::null_mut::<Thread>();
        (*this).terminate_ = atomic_bool::new_bool(false);
        (*this).argv_ = std::ptr::null_mut::<*const i8>();
        (*this).begin_offset_ = 0;
        (*this).end_offset_ = 0;
    }

    #[inline]
    pub unsafe fn Begin(this: *mut Self, argv: *mut *mut i8, offset: i32) {
        (*this).argv_ = argv as *mut *const i8;
        (*this).begin_offset_ = offset;
    }

    #[inline]
    pub unsafe fn End(this: *mut Self, offset: i32) { (*this).end_offset_ = offset; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceGroup_IsolateThread {
    pub base: Thread,
    pub group_: *mut SourceGroup,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceGroup_IsolateThread_vtable {
    pub destroy: unsafe fn(*mut SourceGroup_IsolateThread),
    pub delete: unsafe fn(*mut SourceGroup_IsolateThread),
    pub Run: unsafe fn(*mut SourceGroup_IsolateThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut SourceGroup_IsolateThread),
    pub Dispatch: unsafe fn(*mut SourceGroup_IsolateThread),
}

pub static SourceGroup_IsolateThread_VTABLE: rt::Const<(rt::VTable<SourceGroup_IsolateThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SourceGroup_IsolateThread_vtable {
            destroy: SourceGroup_IsolateThread::dtor,
            delete: |p0| unsafe {
                SourceGroup_IsolateThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: SourceGroup_IsolateThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl SourceGroup_IsolateThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn Run(this: *mut Self) { SourceGroup::ExecuteInThread((*this).group_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializationData {
    pub data_: unique_ptr_u8_DataDeleter,
    pub size_: usize,
    pub backing_stores_: __Cr_vector_shared_ptr_BackingStore_3182a,
    pub sab_backing_stores_: __Cr_vector_shared_ptr_BackingStore_3182a,
    pub shared_immutable_backing_stores_: __Cr_vector_shared_ptr_BackingStore_3182a,
    pub compiled_wasm_modules_: vector_CompiledWasmModule,
    pub shared_value_conveyor_: optional_SharedValueConveyor,
}

impl SerializationData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_SharedValueConveyor::dtor(&raw mut (*this).shared_value_conveyor_);
        vector_CompiledWasmModule::dtor(&raw mut (*this).compiled_wasm_modules_);
        __Cr_vector_shared_ptr_BackingStore_3182a::dtor(&raw mut (*this).shared_immutable_backing_stores_);
        __Cr_vector_shared_ptr_BackingStore_3182a::dtor(&raw mut (*this).sab_backing_stores_);
        __Cr_vector_shared_ptr_BackingStore_3182a::dtor(&raw mut (*this).backing_stores_);
        unique_ptr_u8_DataDeleter::dtor(&raw mut (*this).data_);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            data_: unique_ptr_u8_DataDeleter::new_DataDeleter_0(),
            size_: 0,
            backing_stores_: __Cr_vector_shared_ptr_BackingStore_3182a::new(),
            sab_backing_stores_: __Cr_vector_shared_ptr_BackingStore_3182a::new(),
            shared_immutable_backing_stores_: __Cr_vector_shared_ptr_BackingStore_3182a::new(),
            compiled_wasm_modules_: vector_CompiledWasmModule::new(),
            shared_value_conveyor_: optional_SharedValueConveyor::new(),
        }
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u8 { (*this).data_.get() }

    #[inline]
    pub unsafe fn size(this: *mut Self) -> usize { (*this).size_ }

    #[inline]
    pub unsafe fn backing_stores(this: *mut Self) -> *const __Cr_vector_shared_ptr_BackingStore_3182a {
        &raw const (*this).backing_stores_
    }

    #[inline]
    pub unsafe fn sab_backing_stores(this: *mut Self) -> *const __Cr_vector_shared_ptr_BackingStore_3182a {
        &raw const (*this).sab_backing_stores_
    }

    #[inline]
    pub unsafe fn compiled_wasm_modules(this: *mut Self) -> *const vector_CompiledWasmModule {
        &raw const (*this).compiled_wasm_modules_
    }

    #[inline]
    pub unsafe fn shared_immutable_backing_stores(this: *mut Self) -> *const __Cr_vector_shared_ptr_BackingStore_3182a {
        &raw const (*this).shared_immutable_backing_stores_
    }

    #[inline]
    pub unsafe fn shared_value_conveyor(this: *mut Self) -> *const optional_SharedValueConveyor {
        &raw const (*this).shared_value_conveyor_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializationData_DataDeleter {
    pub _empty: u8,
}

impl SerializationData_DataDeleter {
    #[inline]
    pub unsafe fn call(self, p: *mut u8) { Free(p as *mut rt::c_void); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializationDataQueue {
    pub mutex_: Mutex,
    pub data_: vector_unique_ptr_SerializationData,
}

impl SerializationDataQueue {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).data_ = vector_unique_ptr_SerializationData::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_unique_ptr_SerializationData::dtor(&raw mut (*this).data_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worker {
    pub base: enable_shared_from_this_Worker,
    pub out_semaphore_: ParkingSemaphore,
    pub out_queue_: SerializationDataQueue,
    pub thread_: *mut Thread,
    pub script_: *mut i8,
    pub state_: atomic_State,
    pub is_joined_: bool,
    // For signalling that the worker has started.
    pub started_semaphore_: ParkingSemaphore,
    // For posting tasks to the worker
    pub task_runner_: shared_ptr_TaskRunner,
    pub task_manager_: *mut CancelableTaskManager,
    // Protects reading / writing task_runner_. (The TaskRunner itself doesn't
    // need locking, but accessing the Worker's data member does.)
    pub worker_mutex_: Mutex,
    // The isolate should only be accessed by the worker itself, or when holding
    // the worker_mutex_ and after checking the worker state.
    pub isolate_: *mut Isolate,
    pub parent_isolate_: *mut Isolate,
    pub parent_task_runner_: shared_ptr_TaskRunner,
    // Only accessed by the worker thread.
    pub context_: Global_Context,
}

impl Worker {
    pub const kTypeID: ManagedTypeId = managed_type_id::kD8Worker;
}

pub type Worker_State = i32;
pub mod worker_state {
    pub const kReady: i32 = 0;
    pub const kPrepareRunning: i32 = 1;
    pub const kRunning: i32 = 2;
    pub const kTerminating: i32 = 3;
    pub const kTerminated: i32 = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worker_WorkerThread {
    pub base: SandboxableThread,
    pub worker_: shared_ptr_Worker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worker_WorkerThread_vtable {
    pub destroy: unsafe fn(*mut Worker_WorkerThread),
    pub delete: unsafe fn(*mut Worker_WorkerThread),
    pub Run: unsafe fn(*mut Worker_WorkerThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut Worker_WorkerThread),
    pub Dispatch: unsafe fn(*mut Worker_WorkerThread),
}

pub static Worker_WorkerThread_VTABLE: rt::Const<(rt::VTable<Worker_WorkerThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Worker_WorkerThread_vtable {
            destroy: Worker_WorkerThread::dtor,
            delete: |p0| unsafe {
                Worker_WorkerThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: Worker_WorkerThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
        },
    },));

impl Worker_WorkerThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const Worker_WorkerThread_VTABLE.0.0.slots as *const rt::Table;
        shared_ptr_Worker::dtor(&raw mut (*this).worker_);
        SandboxableThread::dtor(this as *mut SandboxableThread);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut worker: shared_ptr_Worker, priority: Thread_Priority) {
        let _worker = rt::guard(&raw mut worker);
        SandboxableThread::ctor(
            this as *mut SandboxableThread,
            &Thread_Options::new_i8_ptr_Priority_i32(c"WorkerThread".as_ptr(), priority, 0),
        );
        (*this).base.base.vptr = &raw const Worker_WorkerThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).worker_ = shared_ptr_Worker::__Cr_new_shared_ptr_Worker_ref_850fd(&raw mut worker);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Realm {
    pub context: Global_Context,
}

impl Realm {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Global_Context::ctor(&raw mut (*this).context, &raw mut (*p1).context);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Global_Context::dtor(&raw mut (*this).context); }

    #[inline]
    pub unsafe fn new_Global_Context_ref(isolate: *mut Isolate, ctx: *const Global_Context) -> Self {
        Self {
            context: Global_Context::new_Context_PersistentBase_Context_ref(
                isolate,
                ctx as *const PersistentBase_Context,
            ),
        }
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, ctx: Local_Context) -> Self {
        Self { context: Global_Context::new_Context(isolate, ctx) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerIsolateData {
    pub isolate_: *mut Isolate,
    pub realm_current_: i32,
    pub realm_switch_: i32,
    pub realms_: vector_Realm,
    pub realm_shared_: Global_Value,
    pub ignore_unhandled_promises_: bool,
    pub unhandled_promises_: vector_3df2,
    pub realm_stack_: vector_i32,
    pub async_hooks_wrapper_: *mut AsyncHooks,
    pub import_data_: unordered_set_DynamicImportData_ptr,
    pub test_api_object_ctor_: Global_FunctionTemplate,
    pub dom_node_ctor_: Global_FunctionTemplate,
    // See Shell::GetOrCreateLeafInterfaceTypeTemplate.
    pub leaf_interface_type_template_: Global_FunctionTemplate,
    // The template of the global object of all contexts that d8 creates in this
    // isolate, see Shell::GetOrCreateGlobalTemplate.
    pub global_template_: Global_ObjectTemplate,
    // Track workers and their callbacks separately, so that we know both which
    // workers are still registered, and which of them have callbacks. We can't
    // rely on Shell::running_workers_ or worker.IsTerminated(), because these are
    // set concurrently and may race with callback subscription.
    pub registered_workers_: set_shared_ptr_Worker,
    pub worker_message_callbacks_: map_fd8b,
    pub performance_mark_map_: unordered_map_string_f64,
}

impl rt::Destroy for PerIsolateData {
    #[inline(always)]
    unsafe fn destroy(this: *mut PerIsolateData) { PerIsolateData::dtor(this) }
}

impl PerIsolateData {
    #[inline]
    pub unsafe fn Get(isolate: *mut Isolate) -> *mut Self { Isolate::GetData(isolate, 0) as *mut Self }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerIsolateData_RealmScope {
    pub data_: *mut PerIsolateData,
}

impl rt::Destroy for PerIsolateData_RealmScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PerIsolateData_RealmScope) { PerIsolateData_RealmScope::dtor(this) }
}

// Contrary to RealmScope (which creates a new Realm), ExplicitRealmScope
// allows for entering an existing Realm, as specified by its index.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerIsolateData_ExplicitRealmScope {
    pub data_: *mut PerIsolateData,
    pub realm_: Local_Context,
    pub index_: i32,
    pub previous_index_: i32,
}

impl rt::Destroy for PerIsolateData_ExplicitRealmScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PerIsolateData_ExplicitRealmScope) { PerIsolateData_ExplicitRealmScope::dtor(this) }
}

impl PerIsolateData {
    #[inline]
    pub unsafe fn GetAsyncHooks(this: *mut Self) -> *mut AsyncHooks { (*this).async_hooks_wrapper_ }

    pub const kMainRealmIndex: i32 = 0;
}

#[inline]
pub unsafe fn ReportFlagError(format: *const i8, name: *const i8) {
    if *exit_on_flag_contradictions.p() {
        OS::PrintError(format, rt::va!(name));
        OS::PrintError(c"\n".as_ptr(), rt::va!());
        OS::ExitProcess(-1)
    } else {
        V8_Fatal(format, rt::va!(name))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellOptions {
    pub can_block: ShellOptions_DisallowReassignment_bool_1,
    pub d8_path: ShellOptions_DisallowReassignment_const_i8_ptr_0,
    pub cwd: ShellOptions_DisallowReassignment_string_0,
    pub post_filtering_cwd_index: i32,
    pub fuzzilli_coverage_statistics: ShellOptions_DisallowReassignment_bool_1,
    pub fuzzilli_enable_builtins_coverage: ShellOptions_DisallowReassignment_bool_1,
    pub send_idle_notification: ShellOptions_DisallowReassignment_bool_1,
    pub invoke_weak_callbacks: ShellOptions_DisallowReassignment_bool_1,
    pub omit_quit: ShellOptions_DisallowReassignment_bool_1,
    pub wait_for_background_tasks: ShellOptions_DisallowReassignment_bool_1,
    pub simulate_errors: ShellOptions_DisallowReassignment_bool_1,
    pub stress_runs: ShellOptions_DisallowReassignment_i32_0,
    pub interactive_shell: ShellOptions_DisallowReassignment_bool_1,
    pub test_shell: bool,
    pub expected_to_throw: ShellOptions_DisallowReassignment_bool_1,
    pub no_fail: ShellOptions_DisallowReassignment_bool_1,
    pub dump_counters: ShellOptions_DisallowReassignment_bool_1,
    pub dump_counters_nvp: ShellOptions_DisallowReassignment_bool_1,
    pub dump_system_memory_stats: ShellOptions_DisallowReassignment_bool_1,
    pub ignore_unhandled_promises: ShellOptions_DisallowReassignment_bool_1,
    // This flag enables a bare-bones InspectorClient implementation in the shell.
    // It is only a harness for basic tests in `test/debugger`, and not shipped
    // in production. `test/inspector` uses the `inspector-test` binary instead.
    pub enable_inspector: ShellOptions_DisallowReassignment_bool_1,
    pub num_isolates: i32,
    pub compile_options: ShellOptions_DisallowReassignment_CompileOptions_1,
    pub code_cache_options: ShellOptions_DisallowReassignment_CodeCacheOptions_1,
    pub streaming_compile: ShellOptions_DisallowReassignment_bool_1,
    pub isolate_sources: ShellOptions_DisallowReassignment_SourceGroup_ptr_0,
    pub icu_data_file: ShellOptions_DisallowReassignment_const_i8_ptr_0,
    pub icu_locale: ShellOptions_DisallowReassignment_const_i8_ptr_0,
    pub snapshot_blob: ShellOptions_DisallowReassignment_const_i8_ptr_0,
    pub trace_enabled: ShellOptions_DisallowReassignment_bool_1,
    pub trace_path: ShellOptions_DisallowReassignment_const_i8_ptr_0,
    pub trace_config: ShellOptions_DisallowReassignment_const_i8_ptr_0,
    pub lcov_file: ShellOptions_DisallowReassignment_const_i8_ptr_0,
    // Allow linux perf to be started and stopped by performance.mark and
    // performance.measure, respectively.
    pub scope_linux_perf_to_mark_measure: ShellOptions_DisallowReassignment_bool_1,
    pub perf_ctl_fd: ShellOptions_DisallowReassignment_i32_0,
    pub perf_ack_fd: ShellOptions_DisallowReassignment_i32_0,
    pub disable_in_process_stack_traces: ShellOptions_DisallowReassignment_bool_1,
    pub read_from_tcp_port: ShellOptions_DisallowReassignment_i32_0,
    pub enable_os_system: ShellOptions_DisallowReassignment_bool_1,
    pub apply_priority: ShellOptions_DisallowReassignment_bool_1,
    pub thread_pool_size: ShellOptions_DisallowReassignment_i32_0,
    pub stress_delay_tasks: ShellOptions_DisallowReassignment_bool_1,
    pub arguments: vector_const_i8_ptr,
    pub include_arguments: ShellOptions_DisallowReassignment_bool_1,
    pub cpu_profiler: ShellOptions_DisallowReassignment_bool_1,
    pub cpu_profiler_print: ShellOptions_DisallowReassignment_bool_1,
    pub fuzzy_module_file_extensions: ShellOptions_DisallowReassignment_bool_1,
    pub enable_system_instrumentation: ShellOptions_DisallowReassignment_bool_1,
    pub enable_etw_stack_walking: ShellOptions_DisallowReassignment_bool_1,
    // Applies to JSON deserialization.
    pub stress_deserialize: ShellOptions_DisallowReassignment_bool_1,
    pub compile_only: ShellOptions_DisallowReassignment_bool_1,
    pub repeat_compile: ShellOptions_DisallowReassignment_i32_0,
    pub wasm_trap_handler: ShellOptions_DisallowReassignment_bool_1,
    pub expose_fast_api: ShellOptions_DisallowReassignment_bool_1,
    pub max_serializer_memory: ShellOptions_DisallowReassignment_usize_0,
    pub bundle: ShellOptions_DisallowReassignment_bool_1,
    pub bundle_reprl: ShellOptions_DisallowReassignment_bool_1,
}

impl rt::Destroy for ShellOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShellOptions) { ShellOptions::dtor(this) }
}

impl ShellOptions {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).can_block = ShellOptions_DisallowReassignment_bool_1::new(c"can_block".as_ptr(), true);
        (*this).d8_path =
            ShellOptions_DisallowReassignment_const_i8_ptr_0::new(c"d8-path".as_ptr(), rt::EMPTY.as_ptr());
        {
            rt::temp!(t_1, string);
            ShellOptions_DisallowReassignment_string_0::ctor(&raw mut (*this).cwd, c"C".as_ptr(), {
                string::ctor_0(t_1.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        (*this).post_filtering_cwd_index = -1;
        (*this).fuzzilli_coverage_statistics =
            ShellOptions_DisallowReassignment_bool_1::new(c"fuzzilli-coverage-statistics".as_ptr(), false);
        (*this).fuzzilli_enable_builtins_coverage =
            ShellOptions_DisallowReassignment_bool_1::new(c"fuzzilli-enable-builtins-coverage".as_ptr(), false);
        (*this).send_idle_notification =
            ShellOptions_DisallowReassignment_bool_1::new(c"send-idle-notification".as_ptr(), false);
        (*this).invoke_weak_callbacks =
            ShellOptions_DisallowReassignment_bool_1::new(c"invoke-weak-callbacks".as_ptr(), false);
        (*this).omit_quit = ShellOptions_DisallowReassignment_bool_1::new(c"omit-quit".as_ptr(), false);
        (*this).wait_for_background_tasks =
            ShellOptions_DisallowReassignment_bool_1::new(c"wait-for-background-tasks".as_ptr(), true);
        (*this).simulate_errors = ShellOptions_DisallowReassignment_bool_1::new(c"simulate-errors".as_ptr(), false);
        (*this).stress_runs = ShellOptions_DisallowReassignment_i32_0::new(c"stress-runs".as_ptr(), 1);
        (*this).interactive_shell = ShellOptions_DisallowReassignment_bool_1::new(c"shell".as_ptr(), false);
        (*this).test_shell = false;
        (*this).expected_to_throw = ShellOptions_DisallowReassignment_bool_1::new(c"throws".as_ptr(), false);
        (*this).no_fail = ShellOptions_DisallowReassignment_bool_1::new(c"no-fail".as_ptr(), false);
        (*this).dump_counters = ShellOptions_DisallowReassignment_bool_1::new(c"dump-counters".as_ptr(), false);
        (*this).dump_counters_nvp = ShellOptions_DisallowReassignment_bool_1::new(c"dump-counters-nvp".as_ptr(), false);
        (*this).dump_system_memory_stats =
            ShellOptions_DisallowReassignment_bool_1::new(c"dump-system-memory-stats".as_ptr(), false);
        (*this).ignore_unhandled_promises =
            ShellOptions_DisallowReassignment_bool_1::new(c"ignore-unhandled-promises".as_ptr(), false);
        (*this).enable_inspector = ShellOptions_DisallowReassignment_bool_1::new(c"enable-inspector".as_ptr(), false);
        (*this).num_isolates = 1;
        (*this).compile_options = ShellOptions_DisallowReassignment_CompileOptions_1::new(
            c"cache".as_ptr(),
            ScriptCompiler::kNoCompileOptions,
        );
        (*this).code_cache_options =
            ShellOptions_DisallowReassignment_CodeCacheOptions_1::new(c"cache".as_ptr(), Self::kNoProduceCache);
        (*this).streaming_compile = ShellOptions_DisallowReassignment_bool_1::new(c"streaming-compile".as_ptr(), false);
        (*this).isolate_sources = ShellOptions_DisallowReassignment_SourceGroup_ptr_0::new(
            c"isolate-sources".as_ptr(),
            std::ptr::null_mut::<SourceGroup>(),
        );
        (*this).icu_data_file =
            ShellOptions_DisallowReassignment_const_i8_ptr_0::new(c"icu-data-file".as_ptr(), std::ptr::null::<i8>());
        (*this).icu_locale =
            ShellOptions_DisallowReassignment_const_i8_ptr_0::new(c"icu-locale".as_ptr(), std::ptr::null::<i8>());
        (*this).snapshot_blob =
            ShellOptions_DisallowReassignment_const_i8_ptr_0::new(c"snapshot_blob".as_ptr(), std::ptr::null::<i8>());
        (*this).trace_enabled = ShellOptions_DisallowReassignment_bool_1::new(c"trace-enabled".as_ptr(), false);
        (*this).trace_path =
            ShellOptions_DisallowReassignment_const_i8_ptr_0::new(c"trace-path".as_ptr(), std::ptr::null::<i8>());
        (*this).trace_config =
            ShellOptions_DisallowReassignment_const_i8_ptr_0::new(c"trace-config".as_ptr(), std::ptr::null::<i8>());
        (*this).lcov_file =
            ShellOptions_DisallowReassignment_const_i8_ptr_0::new(c"lcov".as_ptr(), std::ptr::null::<i8>());
        (*this).scope_linux_perf_to_mark_measure =
            ShellOptions_DisallowReassignment_bool_1::new(c"scope-linux-perf-to-mark-measure".as_ptr(), false);
        (*this).perf_ctl_fd = ShellOptions_DisallowReassignment_i32_0::new(c"perf-ctl-fd".as_ptr(), -1);
        (*this).perf_ack_fd = ShellOptions_DisallowReassignment_i32_0::new(c"perf-ack-fd".as_ptr(), -1);
        (*this).disable_in_process_stack_traces =
            ShellOptions_DisallowReassignment_bool_1::new(c"disable-in-process-stack-traces".as_ptr(), false);
        (*this).read_from_tcp_port = ShellOptions_DisallowReassignment_i32_0::new(c"read-from-tcp-port".as_ptr(), -1);
        (*this).enable_os_system = ShellOptions_DisallowReassignment_bool_1::new(c"enable-os-system".as_ptr(), false);
        (*this).apply_priority = ShellOptions_DisallowReassignment_bool_1::new(c"apply-priority".as_ptr(), true);
        (*this).thread_pool_size = ShellOptions_DisallowReassignment_i32_0::new(c"thread-pool-size".as_ptr(), 0);
        (*this).stress_delay_tasks =
            ShellOptions_DisallowReassignment_bool_1::new(c"stress-delay-tasks".as_ptr(), false);
        (*this).arguments = vector_const_i8_ptr::new();
        (*this).include_arguments = ShellOptions_DisallowReassignment_bool_1::new(c"arguments".as_ptr(), true);
        (*this).cpu_profiler = ShellOptions_DisallowReassignment_bool_1::new(c"cpu-profiler".as_ptr(), false);
        (*this).cpu_profiler_print =
            ShellOptions_DisallowReassignment_bool_1::new(c"cpu-profiler-print".as_ptr(), false);
        (*this).fuzzy_module_file_extensions =
            ShellOptions_DisallowReassignment_bool_1::new(c"fuzzy-module-file-extensions".as_ptr(), true);
        (*this).enable_system_instrumentation =
            ShellOptions_DisallowReassignment_bool_1::new(c"enable-system-instrumentation".as_ptr(), false);
        (*this).enable_etw_stack_walking =
            ShellOptions_DisallowReassignment_bool_1::new(c"enable-etw-stack-walking".as_ptr(), false);
        (*this).stress_deserialize =
            ShellOptions_DisallowReassignment_bool_1::new(c"stress-deserialize".as_ptr(), false);
        (*this).compile_only = ShellOptions_DisallowReassignment_bool_1::new(c"compile-only".as_ptr(), false);
        (*this).repeat_compile = ShellOptions_DisallowReassignment_i32_0::new(c"repeat-compile".as_ptr(), 1);
        (*this).wasm_trap_handler = ShellOptions_DisallowReassignment_bool_1::new(c"wasm-trap-handler".as_ptr(), true);
        (*this).expose_fast_api = ShellOptions_DisallowReassignment_bool_1::new(c"expose-fast-api".as_ptr(), false);
        (*this).max_serializer_memory =
            ShellOptions_DisallowReassignment_usize_0::new(c"max-serializer-memory".as_ptr(), (1 * MB) as usize);
        (*this).bundle = ShellOptions_DisallowReassignment_bool_1::new(c"bundle".as_ptr(), false);
        (*this).bundle_reprl = ShellOptions_DisallowReassignment_bool_1::new(c"bundle-reprl".as_ptr(), false);
    }
}

pub type ShellOptions_CodeCacheOptions = u32;
impl ShellOptions {
    pub const kNoProduceCache: ShellOptions_CodeCacheOptions = 0;
    pub const kProduceCache: ShellOptions_CodeCacheOptions = 1;
    pub const kProduceCacheAfterExecute: ShellOptions_CodeCacheOptions = 2;

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let p_1 =
            ShellOptions_DisallowReassignment_SourceGroup_ptr_0::to_SourceGroup_ptr(&raw const (*this).isolate_sources);
        if !p_1.is_null() {
            let n_2 = rt::array_count(p_1);
            rt::destroy_array(p_1, n_2);
            rt::operator_delete(rt::array_room(p_1));
        }
        vector_const_i8_ptr::dtor(&raw mut (*this).arguments);
        ShellOptions_DisallowReassignment_string_0::dtor(&raw mut (*this).cwd);
    }
}

// In analogy to Flag::CheckFlagChange() in src/flags/flag.cc, only allow
// repeated flags for identical boolean values. We allow exceptions for flags
// with enum-like arguments since their conflicts can also be specified
// completely.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellOptions_DisallowReassignment_bool_1 {
    pub name_: *const i8,
    pub value_: bool,
    pub default_value_: bool,
    pub specified_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellOptions_DisallowReassignment_const_i8_ptr_0 {
    pub name_: *const i8,
    pub value_: *const i8,
    pub default_value_: *const i8,
    pub specified_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellOptions_DisallowReassignment_i32_0 {
    pub name_: *const i8,
    pub value_: i32,
    pub default_value_: i32,
    pub specified_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellOptions_DisallowReassignment_string_0 {
    pub name_: *const i8,
    pub value_: string,
    pub default_value_: string,
    pub specified_: bool,
}

impl ShellOptions_DisallowReassignment_string_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).default_value_);
        string::dtor(&raw mut (*this).value_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellOptions_DisallowReassignment_usize_0 {
    pub name_: *const i8,
    pub value_: usize,
    pub default_value_: usize,
    pub specified_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellOptions_DisallowReassignment_CompileOptions_1 {
    pub name_: *const i8,
    pub value_: ScriptCompiler_CompileOptions,
    pub default_value_: ScriptCompiler_CompileOptions,
    pub specified_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellOptions_DisallowReassignment_CodeCacheOptions_1 {
    pub name_: *const i8,
    pub value_: ShellOptions_CodeCacheOptions,
    pub default_value_: ShellOptions_CodeCacheOptions,
    pub specified_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellOptions_DisallowReassignment_SourceGroup_ptr_0 {
    pub name_: *const i8,
    pub value_: *mut SourceGroup,
    pub default_value_: *mut SourceGroup,
    pub specified_: bool,
}

impl ShellOptions_DisallowReassignment_bool_1 {
    #[inline]
    pub unsafe fn new(name: *const i8, value: bool) -> Self {
        Self { name_: name, value_: value, default_value_: value, specified_: false }
    }
}

impl ShellOptions_DisallowReassignment_const_i8_ptr_0 {
    #[inline]
    pub unsafe fn new(name: *const i8, value: *const i8) -> Self {
        Self { name_: name, value_: value, default_value_: value, specified_: false }
    }
}

impl ShellOptions_DisallowReassignment_i32_0 {
    #[inline]
    pub unsafe fn new(name: *const i8, value: i32) -> Self {
        Self { name_: name, value_: value, default_value_: value, specified_: false }
    }
}

impl ShellOptions_DisallowReassignment_string_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, name: *const i8, value: *mut string) {
        (*this).name_ = name;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).value_, value);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).default_value_, value);
        (*this).specified_ = false;
    }
}

impl ShellOptions_DisallowReassignment_usize_0 {
    #[inline]
    pub unsafe fn new(name: *const i8, value: usize) -> Self {
        Self { name_: name, value_: value, default_value_: value, specified_: false }
    }
}

impl ShellOptions_DisallowReassignment_CompileOptions_1 {
    #[inline]
    pub unsafe fn new(name: *const i8, value: ScriptCompiler_CompileOptions) -> Self {
        Self { name_: name, value_: value, default_value_: value, specified_: false }
    }
}

impl ShellOptions_DisallowReassignment_CodeCacheOptions_1 {
    #[inline]
    pub unsafe fn new(name: *const i8, value: ShellOptions_CodeCacheOptions) -> Self {
        Self { name_: name, value_: value, default_value_: value, specified_: false }
    }
}

impl ShellOptions_DisallowReassignment_SourceGroup_ptr_0 {
    #[inline]
    pub unsafe fn new(name: *const i8, value: *mut SourceGroup) -> Self {
        Self { name_: name, value_: value, default_value_: value, specified_: false }
    }
}

impl ShellOptions_DisallowReassignment_bool_1 {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.value_ }
}

impl ShellOptions_DisallowReassignment_const_i8_ptr_0 {
    #[inline]
    pub unsafe fn to_i8_ptr(this: *const Self) -> *const i8 { (*this).value_ }
}

impl ShellOptions_DisallowReassignment_i32_0 {
    #[inline]
    pub unsafe fn to_i32(this: *const Self) -> i32 { (*this).value_ }
}

impl ShellOptions_DisallowReassignment_string_0 {
    #[inline]
    pub unsafe fn to_string(ret: *mut string, this: *const Self) {
        string::__Cr_ctor_string_ref_366d5(ret, &raw const (*this).value_);
    }
}

impl ShellOptions_DisallowReassignment_usize_0 {
    #[inline]
    pub unsafe fn to_usize(this: *const Self) -> usize { (*this).value_ }
}

impl ShellOptions_DisallowReassignment_CompileOptions_1 {
    #[inline]
    pub unsafe fn to_CompileOptions(this: *const Self) -> ScriptCompiler_CompileOptions { (*this).value_ }
}

impl ShellOptions_DisallowReassignment_CodeCacheOptions_1 {
    #[inline]
    pub unsafe fn to_CodeCacheOptions(this: *const Self) -> ShellOptions_CodeCacheOptions { (*this).value_ }
}

impl ShellOptions_DisallowReassignment_SourceGroup_ptr_0 {
    #[inline]
    pub unsafe fn to_SourceGroup_ptr(this: *const Self) -> *mut SourceGroup { (*this).value_ }
}

impl ShellOptions_DisallowReassignment_const_i8_ptr_0 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *const i8 { (*this).value_ }
}

impl ShellOptions_DisallowReassignment_i32_0 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> i32 { (*this).value_ }
}

impl ShellOptions_DisallowReassignment_bool_1 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: bool) -> *mut Self {
        if *check_d8_flag_contradictions.p() {
            if (*this).specified_ && (*this).value_ != value {
                ReportFlagError(c"Contradictory values for d8 flag --%s".as_ptr(), (*this).name_);
            }
        }
        (*this).value_ = value;
        (*this).specified_ = true;
        this
    }
}

impl ShellOptions_DisallowReassignment_const_i8_ptr_0 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: *const i8) -> *mut Self {
        if *check_d8_flag_contradictions.p() {
            if (*this).specified_ {
                ReportFlagError(c"Repeated specification of d8 flag --%s".as_ptr(), (*this).name_);
            }
        }
        (*this).value_ = value;
        (*this).specified_ = true;
        this
    }
}

impl ShellOptions_DisallowReassignment_i32_0 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: i32) -> *mut Self {
        if *check_d8_flag_contradictions.p() {
            if (*this).specified_ {
                ReportFlagError(c"Repeated specification of d8 flag --%s".as_ptr(), (*this).name_);
            }
        }
        (*this).value_ = value;
        (*this).specified_ = true;
        this
    }
}

impl ShellOptions_DisallowReassignment_string_0 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: *mut string) -> *mut Self {
        if *check_d8_flag_contradictions.p() {
            if (*this).specified_ {
                ReportFlagError(c"Repeated specification of d8 flag --%s".as_ptr(), (*this).name_);
            }
        }
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).value_, value);
        (*this).specified_ = true;
        this
    }
}

impl ShellOptions_DisallowReassignment_usize_0 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: usize) -> *mut Self {
        if *check_d8_flag_contradictions.p() {
            if (*this).specified_ {
                ReportFlagError(c"Repeated specification of d8 flag --%s".as_ptr(), (*this).name_);
            }
        }
        (*this).value_ = value;
        (*this).specified_ = true;
        this
    }
}

impl ShellOptions_DisallowReassignment_CompileOptions_1 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: ScriptCompiler_CompileOptions) -> *mut Self {
        if *check_d8_flag_contradictions.p() {
            if (*this).specified_ && (*this).value_ as i32 != value as i32 {
                ReportFlagError(c"Contradictory values for d8 flag --%s".as_ptr(), (*this).name_);
            }
        }
        (*this).value_ = value;
        (*this).specified_ = true;
        this
    }
}

impl ShellOptions_DisallowReassignment_CodeCacheOptions_1 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: ShellOptions_CodeCacheOptions) -> *mut Self {
        if *check_d8_flag_contradictions.p() {
            if (*this).specified_ && (*this).value_ as i32 != value as i32 {
                ReportFlagError(c"Contradictory values for d8 flag --%s".as_ptr(), (*this).name_);
            }
        }
        (*this).value_ = value;
        (*this).specified_ = true;
        this
    }
}

impl ShellOptions_DisallowReassignment_SourceGroup_ptr_0 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: *mut SourceGroup) -> *mut Self {
        if *check_d8_flag_contradictions.p() {
            if (*this).specified_ {
                ReportFlagError(c"Repeated specification of d8 flag --%s".as_ptr(), (*this).name_);
            }
        }
        (*this).value_ = value;
        (*this).specified_ = true;
        this
    }
}

impl ShellOptions_DisallowReassignment_i32_0 {
    #[inline]
    pub unsafe fn Overwrite(this: *mut Self, value: i32) { (*this).value_ = value; }
}

impl ShellOptions_DisallowReassignment_CompileOptions_1 {
    #[inline]
    pub unsafe fn Overwrite(this: *mut Self, value: ScriptCompiler_CompileOptions) { (*this).value_ = value; }
}

impl ShellOptions_DisallowReassignment_CodeCacheOptions_1 {
    #[inline]
    pub unsafe fn Overwrite(this: *mut Self, value: ShellOptions_CodeCacheOptions) { (*this).value_ = value; }
}

impl ShellOptions_DisallowReassignment_bool_1 {
    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        (*this).value_ = (*this).default_value_;
        (*this).specified_ = false;
    }
}

impl ShellOptions_DisallowReassignment_const_i8_ptr_0 {
    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        (*this).value_ = (*this).default_value_;
        (*this).specified_ = false;
    }
}

impl ShellOptions_DisallowReassignment_i32_0 {
    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        (*this).value_ = (*this).default_value_;
        (*this).specified_ = false;
    }
}

impl ShellOptions_DisallowReassignment_bool_1 {
    #[inline]
    pub unsafe fn WasSpecified(self) -> bool { self.specified_ }
}

impl ShellOptions_DisallowReassignment_const_i8_ptr_0 {
    #[inline]
    pub unsafe fn WasSpecified(this: *const Self) -> bool { (*this).specified_ }
}

impl ShellOptions_DisallowReassignment_i32_0 {
    #[inline]
    pub unsafe fn WasSpecified(this: *const Self) -> bool { (*this).specified_ }
}

impl ShellOptions_DisallowReassignment_string_0 {
    #[inline]
    pub unsafe fn WasSpecified(this: *const Self) -> bool { (*this).specified_ }
}

impl ShellOptions_DisallowReassignment_bool_1 {
    #[inline]
    pub unsafe fn name(self) -> *const i8 { self.name_ }
}

impl ShellOptions_DisallowReassignment_const_i8_ptr_0 {
    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { (*this).name_ }
}

impl ShellOptions_DisallowReassignment_i32_0 {
    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { (*this).name_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell {
    pub _empty: u8,
}

pub type Shell_ReportExceptions = bool;
impl Shell {
    pub const kReportExceptions: Shell_ReportExceptions = true;
    pub const kNoReportExceptions: Shell_ReportExceptions = false;
}

pub type Shell_CodeType = i32;
pub mod shell_code_type {
    pub const kFileName: i32 = 0;
    pub const kString: i32 = 1;
    pub const kFunction: i32 = 2;
    pub const kInvalid: i32 = 3;
    pub const kNone: i32 = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell_Source {
    pub type_: Shell_Source_Type,
    pub string_: Local_String_,
    pub filename_: *const i8,
}

pub type Shell_Source_Type = i32;
pub mod shell_source_type {
    pub const kString: i32 = 0;
    pub const kFile: i32 = 1;
}

impl Shell_Source {
    #[inline]
    pub unsafe fn FromString(string: Local_String_) -> Self {
        Self::new(shell_source_type::kString, string, std::ptr::null::<i8>())
    }

    #[inline]
    pub unsafe fn FromFile(filename: *const i8) -> Self {
        Self::new(shell_source_type::kFile, Local_String_::new(), filename)
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> Shell_Source_Type { (*this).type_ }

    #[inline]
    pub unsafe fn string(this: *const Self) -> Local_String_ { (*this).string_ }

    #[inline]
    pub unsafe fn filename(this: *const Self) -> *const i8 { (*this).filename_ }

    #[inline]
    pub unsafe fn new(type_: Shell_Source_Type, string: Local_String_, filename: *const i8) -> Self {
        Self { type_, string_: string, filename_: filename }
    }
}

impl Shell {
    pub unsafe fn DoHostImportModuleDynamically_plain(p0: usize) {
        Self::DoHostImportModuleDynamically(rt::same_bytes(p0))
    }

    #[inline]
    pub unsafe fn set_script_executed() {
        __atomic_base_bool_0::store(
            Shell_script_executed_.p() as *mut __atomic_base_bool_0,
            true,
            memory_order_seq_cst,
        );
    }

    #[inline]
    pub unsafe fn use_interactive_shell() -> bool {
        ((*Shell_options.p()).interactive_shell.to_bool()
            || !__atomic_base_bool_0::load(
                Shell_script_executed_.p() as *const __atomic_base_bool_0,
                memory_order_seq_cst,
            ))
            && !(*Shell_options.p()).test_shell
    }

    #[inline]
    pub unsafe fn update_script_size(size: i32) {
        if size > 0 {
            __atomic_base_bool_0::store(
                Shell_valid_fuzz_script_.p() as *mut __atomic_base_bool_0,
                true,
                memory_order_seq_cst,
            );
        }
    }

    #[inline]
    pub unsafe fn is_valid_fuzz_script() -> bool {
        __atomic_base_bool_0::load(Shell_valid_fuzz_script_.p() as *const __atomic_base_bool_0, memory_order_seq_cst)
    }

    #[inline]
    pub unsafe fn DeserializationRunCount() -> i32 {
        if (*Shell_options.p()).stress_deserialize.to_bool() { 1000 } else { 1 }
    }

    pub unsafe fn JSONModuleEvaluationSteps_plain(p0: usize, p1: usize) -> MaybeLocal_Promise {
        Self::JSONModuleEvaluationSteps(rt::same_bytes(p0), rt::same_bytes(p1))
    }

    pub unsafe fn TextModuleEvaluationSteps_plain(p0: usize, p1: usize) -> MaybeLocal_Promise {
        Self::TextModuleEvaluationSteps(rt::same_bytes(p0), rt::same_bytes(p1))
    }

    pub unsafe fn BytesModuleEvaluationSteps_plain(p0: usize, p1: usize) -> MaybeLocal_Promise {
        Self::BytesModuleEvaluationSteps(rt::same_bytes(p0), rt::same_bytes(p1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzerMonitor {
    pub _empty: u8,
}
