// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/isolate-inl.h, src/execution/isolate.cc, src/execution/isolate.h

use crate::builtin::__va_list_tag;
use crate::builtin_definitions::builtin;
use crate::imports::{
    fopen, fputs, icu_78_ctor_d8abf, icu_78_getName_const_1aa0f, stderr, stdout, strcmp,
    v8_Default_embedded_blob_code_, v8_Default_embedded_blob_code_size_, v8_Default_embedded_blob_data_,
    v8_Default_embedded_blob_data_size_,
};
use crate::include::cppgc::persistent::{
    BasicPersistent_ConsoleDelegate_0828, BasicPersistent_MicrotaskQueue_1c92, BasicPersistent_MicrotaskQueue_8722,
};
use crate::include::v8_array_buffer::{ArrayBuffer_Allocator, ArrayBuffer_Allocator_vtable};
use crate::include::v8_callbacks::{
    ACCESS_HAS, AccessType, CrashKeySize, ModifyCodeGenerationFromStringsResult, ModuleImportPhase, OOMDetails,
    WasmAsyncSuccess, crash_key_size, module_import_phase, wasm_async_success,
};
use crate::include::v8_context::Context_BackupIncumbentScope;
use crate::include::v8_data::Data;
use crate::include::v8_debug::{StackTrace, StackTrace_StackTraceOptions};
use crate::include::v8_exception::{ExceptionContext, ExceptionPropagationMessage, TryCatch, exception_context};
use crate::include::v8_external_memory_accounter::ExternalMemoryAccounter;
use crate::include::v8_function_callback::{FunctionCallbackInfo_Value, PropertyCallbackInfo_Value};
use crate::include::v8_inspector::V8Inspector;
use crate::include::v8_internal::{
    HandleScopeData, Internals, KB, MB, kHeapObjectTag, kNullAddress, kPtrComprCageReservationSize,
};
use crate::include::v8_isolate::{
    Isolate_Priority, Isolate_SuppressMicrotaskExecutionScope, Isolate_UseCounterFeature, isolate_priority,
};
use crate::include::v8_local_handle::{
    Local_Context, Local_Data, Local_Object, Local_Promise, Local_Resolver, Local_String_, Local_Value,
    MaybeLocal_Context, MaybeLocal_Promise, MaybeLocal_Resolver, MaybeLocal_Value,
};
use crate::include::v8_maybe::{
    Just_DebugAsyncActionType, Just_ShouldThrow_148, Maybe_DebugAsyncActionType, Maybe_bool, Maybe_string,
    Nothing_DebugAsyncActionType, kNullMaybe,
};
use crate::include::v8_message::Message;
use crate::include::v8_metrics::{LongTaskStats, Recorder_ContextId};
use crate::include::v8_microtask::microtasks_policy;
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_persistent_handle::PersistentBase_Context;
use crate::include::v8_platform::{Allocator, Allocator_vtable, PageAllocator, Platform_vtable};
use crate::include::v8_profiler::HeapProfiler_SamplingFlags;
use crate::include::v8_promise::{
    Promise, PromiseHookType, PromiseRejectEvent, PromiseRejectMessage, Promise_Resolver, promise_hook_type,
};
use crate::include::v8_snapshot::StartupData;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_unwinder::{IDLE, IDLE_EXTERNAL, MemoryRange, StateTag};
use crate::include::v8_weak_callback_info::{WeakCallbackInfo_void, weak_callback_type};
use crate::lib::__algorithm::merge::merge_af03;
use crate::lib::__atomic::atomic::{
    __atomic_base_bool_0, __atomic_base_i32_0, __atomic_base_i32_1, __atomic_base_u32_0, __atomic_base_u32_1,
    atomic_bool, atomic_i32, atomic_u32,
};
use crate::lib::__atomic::memory_order::{
    memory_order_acquire, memory_order_relaxed, memory_order_release, memory_order_seq_cst,
};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::{
    __Cr_shared_ptr_Allocator_b4011, __Cr_shared_ptr_Recorder_807f7, make_shared_Counters_Isolate_ptr_0,
    make_shared_Recorder_0, op_eq_CompilationStatistics, shared_ptr_CompilationStatistics, shared_ptr_Counters,
    shared_ptr_TaskRunner, shared_ptr_UMemory, shared_ptr_bool,
};
use crate::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__tuple::ignore::{__ignore_type, ignore_};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::fstream::ofstream;
use crate::lib::ios::{dec, hex, ios_base};
use crate::lib::source_location::{
    __Cr_source_location___impl_value_056df, __Cr_source_location___impl_value_8046c, source_location,
};
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::x86_64_linux_gnu::bits::stdio2::vsnprintf;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::opaque::{PerIsolateCompilerCache, UnicodeCache};
use crate::src::api::api::{ToApiHandle_Context, ToApiHandle_FixedArray, ToCData_fn_78, Utils};
use crate::src::api::api_arguments::{FunctionCallbackArguments, PropertyCallbackArguments};
use crate::src::ast::ast_value_factory::AstStringConstants;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bit_field::{
    BitField_bool_0_1, BitField_bool_1_1, BitField_bool_2_1, BitField_bool_3_1, BitField_bool_4_1,
};
use crate::src::base::build_config::kMinimumOSPageSize;
use crate::src::base::hashing::hash_combine;
use crate::src::base::lazy_instance::LazyMutex;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpEQImpl_i32_i32, CmpEQImpl_usize_usize, FatalNoSecurityImpact, V8_Fatal,
};
use crate::src::base::macros::IsAligned_usize_usize;
use crate::src::base::numerics::safe_conversions::checked_cast_i32_CheckOnFailure_u32;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::memory::{AlignedAlloc, AlignedFree};
use crate::src::base::platform::mutex::{Mutex, MutexGuard, RecursiveMutex};
use crate::src::base::platform::platform::{OS, Stack, Stack_PreventNonDefaultParameters};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::platform::wrappers::Fclose;
use crate::src::base::small_vector::SmallVector_FrameSummary_3;
use crate::src::base::strong_alias::{AllowAllocation, JSDispatchHandle, SafeHeapObjectSize, SharedFlag};
use crate::src::base::thread_id::ThreadId;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{VectorOf_UseCounterFeature, VectorOf_const_i8, Vector_const_UseCounterFeature};
use crate::src::baseline::baseline_batch_compiler::BaselineBatchCompiler;
use crate::src::bigint::bigint::{Platform, Processor};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::builtins_effects_analyzer::BuiltinsEffectsAnalyzer;
use crate::src::builtins::builtins_promise::PromiseBuiltins;
use crate::src::builtins::constants_table_builder::BuiltinsConstantsTableBuilder;
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::codegen::handler_table::{HandlerTable, HandlerTable_CatchPrediction};
use crate::src::codegen::x64::constants_x64::kMaxPCRelativeCodeRangeInMB;
use crate::src::common::assert_scope::{DisallowGarbageCollection, DisallowJavascriptExecution};
use crate::src::common::globals::{
    AllocationHint, BlockingBehavior, PtrComprCageBase, USE_DEFAULT_MINIMUM_CAPACITY, allocation_type,
    blocking_behavior, garbage_collection_reason, is_strict, isolate_execution_mode_flag, kAcquireLoad, kDontThrow,
    kIsolateDataAlignment, kNullJSDispatchHandle, kPlatformRequiresCodeRange, kRelaxedLoad,
    kShortBuiltinCallsOldSpaceSizeThreshold, kSystemPointerSize, kTaggedSize, kThrowOnError, new_js_object_type,
    store_origin, thread_kind,
};
use crate::src::common::message_template::message_template;
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, PtrComprCageAccessScope, V8HeapCompressionScheme};
use crate::src::compiler::node_observer::NodeObserver;
use crate::src::compiler::turboshaft::wasm_revec_phase::WasmRevecVerifier;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher;
use crate::src::copies::base::flags::{Flags_63e2, op_and_Flags_63e2_ref_IsolateExecutionModeFlag};
use crate::src::copies::base::hashing::{
    hash_combine_u32_usize, hash_combine_usize_bool, hash_combine_usize_i32, hash_combine_usize_u32,
};
use crate::src::copies::base::iterator::{Reversed_SmallVector_FrameSummary_3, Reversed_vector_Handle_SharedFunctionInfo};
use crate::src::copies::base::logging::{
    CmpEQImpl_1908, CmpEQImpl_CodeKind_CodeKind, CmpEQImpl_StackState_StackState, CmpEQImpl_const_u8_ptr_const_u8_ptr,
    CmpEQImpl_da7e, CmpEQImpl_i32_u32, CmpGEImpl_i32_i32, CmpLTImpl_usize_i32, CmpNEImpl_StackMemory_ptr_mutrtcvoid,
    CmpNEImpl_Type_Type, CmpNEImpl_u32_i32,
};
use crate::src::copies::base::platform::mutex::RecursiveMutexGuard;
use crate::src::copies::include::v8_internal::WrappedIterator_a9e6;
use crate::src::copies::lib::__algorithm::copy::copy_const_usize_ptr_usize_ptr;
use crate::src::copies::lib::__algorithm::find::find___wrap_iter_fn_ptr_fn;
use crate::src::copies::lib::__algorithm::remove_if::remove_if_5896;
use crate::src::copies::lib::__atomic::atomic::{
    __atomic_base_CoverageMode_0, __atomic_base_EntryStackItem_ptr_0, __atomic_base_Priority_0,
    __atomic_base_ThreadId_0, __atomic_base_const_u8_ptr_0, __atomic_base_vector_MemoryRange_ptr_0,
    atomic_CoverageMode, atomic_EntryStackItem_ptr, atomic_Priority, atomic_const_u8_ptr,
    atomic_vector_MemoryRange_ptr,
};
use crate::src::copies::lib::__functional::function::{
    __Cr_function_fn_52fc4, __Cr_function_fn_ab8d8, __Cr_function_fn_e4756,
};
use crate::src::copies::lib::__functional::hash::{__hash_impl_i32, hash_i32};
use crate::src::copies::lib::__hash_table::{
    __hash_const_iterator___hash_node_i32_ptr_void_ptr_ptr,
    op_ne___hash_const_iterator___hash_node_i32_ptr_void_ptr_ptr_ref,
};
use crate::src::copies::lib::__iterator::back_insert_iterator::back_inserter_vector_MemoryRange;
use crate::src::copies::lib::__iterator::reverse_iterator::{
    op_ne_1c7e, op_ne_FrameSummary_ptr_ac80, reverse_iterator_80b1, reverse_iterator_FrameSummary_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_0ecf, __wrap_iter_const_fn_ptr, op_eq___wrap_iter_fn_ptr_ref,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CppHeap_ec652, make_unique_37f4, make_unique_PersistentHandles_Isolate_ptr_0,
    make_unique_StringTable_Isolate_ptr_0, make_unique_dbf5, unique_ptr_LazyCompileDispatcher, unique_ptr_LocalIsolate,
    unique_ptr_PersistentHandles, unique_ptr_PersistentHandlesList, unique_ptr_StackMemory,
    unique_ptr_StringForwardingTable, unique_ptr_StringTable, unique_ptr_TracingCpuProfilerImpl,
};
use crate::src::copies::lib::__optional::optional::{
    __optional_destruct_base_Isolate_ptr_1, optional_DisallowSandboxAccess, optional_Isolate_ptr,
    optional_RecursiveMutexGuard, optional_Tagged_GcSafeCode, optional_Tagged_NativeContext, optional_Tagged_Object,
    optional_bool,
};
use crate::src::copies::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::src::copies::lib::__utility::exchange::exchange_3904;
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_77475, make_pair_ThreadId_ref_a18e, pair_const_ThreadId_3104,
};
use crate::src::copies::lib::__vector::vector::{
    vector_Handle_HeapObject, vector_Handle_SharedFunctionInfo, vector_MemoryRange, vector_Tagged_Object, vector_fc75,
    vector_fn, vector_i32, vector_unique_ptr_StackMemory,
};
use crate::src::copies::lib::array::array_u32_1032;
use crate::src::copies::lib::initializer_list::{initializer_list_UseCounterFeature, initializer_list_void_ptr};
use crate::src::copies::lib::map::{
    __map_const_iterator_5659, map_string_pair_usize_usize, op_ne___map_const_iterator_5659_ref,
};
use crate::src::copies::lib::queue::queue_pair_fn_void_ptr;
use crate::src::copies::lib::span::{span_ScriptData, span_ScriptIdAndContext};
use crate::src::copies::lib::tuple::{
    __Cr_forward_as_tuple_usize_ref_usize_ref_1154_cf5c6, forward_as_tuple_Isolate_ptr_Local_Context,
};
use crate::src::copies::lib::unordered_map::{
    __hash_map_iterator_40d1, op_eq___hash_map_iterator_40d1_ref, op_eq___hash_map_iterator_91d1_ref,
    unordered_map_ThreadId_76b7, unordered_map_usize_Global_Context,
};
use crate::src::copies::lib::unordered_set::unordered_set_i32_ptr;
use crate::src::date::date::{DateCache, DateCache_vtable};
use crate::src::debug::debug::Debug;
use crate::src::debug::debug_interface::{AsyncEventDelegate, AsyncEventDelegate_vtable};
use crate::src::debug::interface_types::{
    ConsoleDelegate, CoverageMode, coverage_mode, kDebugAwait, kDebugDidHandle, kDebugPromiseCatch,
    kDebugPromiseFinally, kDebugPromiseThen, kDebugStackTraceCaptured, kDebugWillHandle,
};
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::deoptimizer::materialized_object_store::MaterializedObjectStore;
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfiler;
use crate::src::diagnostics::code_tracer::CodeTracer;
use crate::src::diagnostics::compilation_statistics::{AsPrintableStatistics, CompilationStatistics, op_shl};
use crate::src::execution::embedder_state::EmbedderState;
use crate::src::execution::frame_constants::{CommonFrameConstants, ExitFrameConstants, UnoptimizedFrameConstants};
use crate::src::execution::frames::{
    ApiAccessorExitFrame, ApiCallbackExitFrame, ApiNamedAccessorExitFrame, BaselineFrame, BuiltinFrame, CommonFrame,
    CommonFrameWithJSLinkage, CommonFrameWithJSLinkage_vtable, CommonFrame_vtable, DebuggableStackFrameIterator,
    FrameSummaries, FrameSummary, FrameSummary_BuiltinFrameSummary, FrameSummary_JavaScriptFrameSummary,
    FrameSummary_WasmFrameSummary, FrameSummary_WasmInlinedFrameSummary, InnerPointerToCodeCache, InterpretedFrame,
    JavaScriptBuiltinContinuationFrame, JavaScriptBuiltinContinuationWithCatchFrame, JavaScriptFrame,
    JavaScriptStackFrameIterator, OptimizedJSFrame, StackFrame, StackFrameIterator, StackFrameIteratorBase,
    StackFrame_PrintMode, StackFrame_Type, StackFrame_vtable, StackHandler, StackHandlerConstants, StubFrame,
    UnoptimizedJSFrame, UnoptimizedJSFrame_vtable, WasmFrame,
};
use crate::src::execution::futex_emulation::{FutexEmulation, FutexWaitListNode};
use crate::src::execution::isolate_data::{IsolateData, JSBuiltinDispatchHandleRoot, JSBuiltinDispatchHandleRoot_Idx};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::{
    ErrorUtils, FrameSkipMode, MessageFormatter, MessageHandler, MessageLocation, SKIP_FIRST, SKIP_NONE,
    SKIP_UNTIL_SEEN, error_utils_stack_trace_collection,
};
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::execution::protectors::Protectors;
use crate::src::execution::simulator::SimulatorStack;
use crate::src::execution::stack_guard::{StackGuard, StackGuard_InterruptLevel, stack_guard_interrupt_level};
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::execution::tiering_manager::TieringManager;
use crate::src::execution::v8threads::{ThreadManager, ThreadState, ThreadVisitor, ThreadVisitor_vtable};
use crate::src::execution::vm_state::{ExternalCallbackScope, VMState_6};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::gen_::intl_wasm::static_roots::{StaticReadOnlyRoot, StaticReadOnlyRootsPointerTable};
use crate::src::handles::global_handles::{EternalHandles, GlobalHandles};
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
use crate::src::handles::handles::{
    DirectHandleVector_FeedbackVector, DirectHandle_1ba2, DirectHandle_9770, DirectHandle_AbstractCode,
    DirectHandle_AsyncGeneratorRequest, DirectHandle_BytecodeArray, DirectHandle_CallSiteInfo, DirectHandle_Code,
    DirectHandle_Context, DirectHandle_FeedbackVector, DirectHandle_FixedArray, DirectHandle_FunctionTemplateInfo,
    DirectHandle_HeapObject, DirectHandle_JSAny, DirectHandle_JSArray, DirectHandle_JSFunction,
    DirectHandle_JSGeneratorObject, DirectHandle_JSGlobalProxy, DirectHandle_JSMessageObject, DirectHandle_JSObject,
    DirectHandle_JSPromise, DirectHandle_JSPrototype, DirectHandle_JSReceiver, DirectHandle_Map,
    DirectHandle_Microtask, DirectHandle_Name, DirectHandle_NativeContext, DirectHandle_Object,
    DirectHandle_PromiseCapability, DirectHandle_PromiseReaction, DirectHandle_ScopeInfo, DirectHandle_Script,
    DirectHandle_SharedFunctionInfo, DirectHandle_Smi, DirectHandle_SourceTextModule, DirectHandle_StackFrameInfo,
    DirectHandle_StackTraceInfo, DirectHandle_StringSet, DirectHandle_String_, DirectHandle_Symbol,
    DirectHandle_Undefined, DirectHandle_Union_FunctionTemplateInfo_Null, DirectHandle_Union_SharedFunctionInfo_Script,
    DirectHandle_Union_Smi_JSFunction, DirectHandle_WasmMemoryObject, DirectHandle_WasmSuspenderObject,
    DirectHandle_WeakArrayList, DirectHandle_f31b, HandleScope, Handle_BytecodeArray, Handle_Context,
    Handle_EphemeronHashTable, Handle_FixedArray, Handle_HeapObject, Handle_JSFunction, Handle_JSGeneratorObject,
    Handle_JSGlobalObject, Handle_JSGlobalProxy, Handle_JSMessageObject, Handle_JSObject, Handle_Map,
    Handle_NativeContext, Handle_Object, Handle_RegExpMatchInfo, Handle_Script, Handle_SharedFunctionInfo,
    Handle_StackTraceInfo, Handle_String_, Handle_Union_Undefined_FixedArray, direct_handle_FixedArray,
    direct_handle_JSGlobalObject, direct_handle_JSPromise, direct_handle_JSReceiver, direct_handle_NativeContext,
    direct_handle_Object, direct_handle_Script_Tagged_Script_Isolate_ptr_140, direct_handle_Smi,
    direct_handle_Union_JSReceiver_Undefined, direct_handle_Union_Smi_PromiseReaction,
    direct_handle_WasmSuspenderObject, handle_BytecodeArray, handle_Code, handle_EphemeronHashTable, handle_FixedArray,
    handle_JSGeneratorObject, handle_JSGlobalObject, handle_JSGlobalProxy, handle_NativeContext, handle_Object,
    handle_Script, handle_SharedFunctionInfo, handle_StackTraceInfo, handle_Union_Code_BytecodeArray,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_AllocationSite, MaybeDirectHandle_FixedArray, MaybeDirectHandle_JSObject,
    MaybeDirectHandle_JSPromise, MaybeDirectHandle_NativeContext, MaybeDirectHandle_Object, MaybeDirectHandle_Script,
    MaybeDirectHandle_String_, MaybeDirectHandle_WasmSuspenderObject, MaybeHandle_JSGeneratorObject,
    MaybeHandle_JSObject, MaybeHandle_Script, MaybeObjectDirectHandle, kNullMaybeHandle,
};
use crate::src::handles::persistent_handles::PersistentHandlesList;
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::base::stack::StackVisitor;
use crate::src::heap::code_range::CodeRange;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::gc_tracer::GCTracer;
use crate::src::heap::heap::{AlwaysAllocateScope, Heap, HeapObjectIterator, IgnoreLocalGCRequests, leave_heap_state};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::local_heap::{LocalHeap, SetCurrentLocalHeapScope};
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::read_only_spaces::{ReadOnlyArtifacts, ReadOnlySpace};
use crate::src::heap::safepoint::{GlobalSafepoint, IsolateSafepoint};
use crate::src::heap::spaces::Space;
use crate::src::ic::stub_cache::StubCache;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::setup_isolate::{SetupIsolateDelegate, SetupIsolateDelegate_vtable};
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::{Bytecodes, bytecode};
use crate::src::interpreter::interpreter::{Interpreter, Interpreter_vtable};
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::Logger;
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::logging::log::{V8FileLogger, V8FileLogger_vtable};
use crate::src::logging::metrics::Recorder;
use crate::src::maglev::maglev_concurrent_dispatcher::MaglevConcurrentDispatcher;
use crate::src::numbers::conversions::FastD2IChecked;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::allocation_site::AllocationSiteCache;
use crate::src::objects::api_callbacks::AccessCheckInfo;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::call_site_info::{CallSiteInfo, SerializeCallSiteInfo};
use crate::src::objects::casting::{
    Cast_010a, Cast_0593, Cast_0c53, Cast_23c6, Cast_2f25, Cast_3497, Cast_3da2, Cast_4e3e, Cast_605f, Cast_60e4,
    Cast_65ef, Cast_AsyncResumeTask_Object_Handle, Cast_CallSiteInfo_Object_Tagged, Cast_Context_Object_Tagged,
    Cast_ErrorStackData_Object_Handle, Cast_FeedbackVector_HeapObject_Tagged, Cast_FixedArray_5c84,
    Cast_FixedArray_Object_Handle, Cast_JSFunction_5224, Cast_JSFunction_HeapObject_Tagged,
    Cast_JSFunction_Object_Tagged, Cast_JSFunction_d281, Cast_JSFunction_ef8e, Cast_JSGlobalProxy_JSObject_Handle,
    Cast_JSGlobalProxy_JSObject_Tagged, Cast_JSMessageObject_Object_Tagged, Cast_JSObject_Object_DirectHandle,
    Cast_JSPromise_660c, Cast_JSPromise_737f, Cast_JSPromise_9add, Cast_JSPromise_HeapObject_Handle,
    Cast_JSPromise_JSPromise_Tagged, Cast_JSPromise_Object_DirectHandle, Cast_JSPromise_Object_Tagged,
    Cast_JSReceiver_6bbe, Cast_JSReceiver_Object_DirectHandle, Cast_JSReceiver_Object_Tagged, Cast_JSReceiver_b762,
    Cast_Map_Object_Tagged, Cast_Microtask_HeapObject_Tagged, Cast_Module_e928, Cast_NativeContext_d24b,
    Cast_Number_Object_Tagged, Cast_PromiseCapability_Object_Tagged, Cast_PromiseReaction_479f,
    Cast_PromiseReaction_Object_Tagged, Cast_Script_Object_Handle, Cast_Script_Object_Tagged,
    Cast_SharedFunctionInfo_Object_Tagged, Cast_Smi_Object_Tagged, Cast_StringSet_Object_Tagged,
    Cast_String__Object_DirectHandle, Cast_String__Object_Handle, Cast_String__Object_Tagged, Cast_String__c240,
    Cast_Symbol_Object_Tagged, Cast_TheHole_Object_Tagged, Cast_b2ff, Cast_c04e, Cast_c845, Cast_cc4e, Cast_d483,
    Cast_d7d1, Cast_f40d, Cast_fc44, Is_JSFunction_Object, TrustedCast_Code_GcSafeCode_Tagged, TrustedCast_b5fc,
    TryCast_BytecodeArray_1b36, TryCast_BytecodeArray_6141, TryCast_Code_30ca, TryCast_JSPromise_Object_DirectHandle,
    TryCast_Script_Object_Tagged, TryCast_Tuple2_Object_Tagged,
};
use crate::src::objects::code::{Code, GcSafeCode};
use crate::src::objects::code_kind::{CodeKind, CodeKindCanDeoptimize, code_kind};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::debug_objects::{
    DebugInfo, DebugInfo_ExecutionMode, ErrorStackData, StackFrameInfo, StackTraceInfo,
};
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{ArrayList, FixedArray, TaggedArrayBase_FixedArray_Object, WeakArrayList};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::IsAsyncFunction;
use crate::src::objects::hash_table::{HashTable_0777, HashTable_c424, ObjectHashTableBase_9f5f, RegisteredSymbolTable};
use crate::src::objects::heap_object::{
    HeapObject, IsAsyncResumeTask, IsErrorStackData, IsFeedbackVector_Tagged_HeapObject, IsFixedArray,
    IsFunctionTemplateInfo, IsJSAsyncFunctionObject, IsJSError, IsJSFunction_Tagged_HeapObject,
    IsJSGeneratorObject_Tagged_HeapObject, IsJSGlobalProxy_Tagged_HeapObject, IsJSObject,
    IsJSPrimitiveWrapper_Tagged_HeapObject, IsJSPromise, IsJSPromise_Tagged_HeapObject, IsJSReceiver, IsMap,
    IsNativeContext_Tagged_HeapObject, IsPromiseCapability_Tagged_HeapObject, IsPromiseReaction,
    IsPromiseReactionJobTask, IsPromiseReactionJobTask_Tagged_HeapObject, IsPromiseResolveThenableJobTask,
    IsPromiseResolveThenableJobTask_Tagged_HeapObject, IsScript, IsSharedFunctionInfo,
    IsSharedFunctionInfo_Tagged_HeapObject, IsString,
};
use crate::src::objects::instance_type::{
    IsAccessCheckInfo, IsAccessCheckInfo_InstanceType, IsAccessorInfo, IsAccessorInfo_InstanceType, IsAccessorPair,
    IsAccessorPair_InstanceType, IsAliasedArgumentsEntry, IsAliasedArgumentsEntry_InstanceType, IsAllocationSite,
    IsAllocationSite_InstanceType, IsArrayBoilerplateDescription, IsArrayBoilerplateDescription_InstanceType,
    IsArrayList, IsArrayList_InstanceType, IsAsyncGeneratorRequest, IsAsyncGeneratorRequest_InstanceType,
    IsAsyncResumeTask_InstanceType, IsAtomRegExpData, IsAtomRegExpData_InstanceType, IsAwaitContext,
    IsAwaitContext_InstanceType, IsBigInt, IsBigIntBase, IsBigIntBase_InstanceType, IsBigInt_InstanceType,
    IsBigint64TypedArrayConstructor, IsBigint64TypedArrayConstructor_InstanceType, IsBiguint64TypedArrayConstructor,
    IsBiguint64TypedArrayConstructor_InstanceType, IsBlockContext, IsBlockContext_InstanceType, IsBreakPoint,
    IsBreakPointInfo, IsBreakPointInfo_InstanceType, IsBreakPoint_InstanceType, IsByteArray, IsByteArray_InstanceType,
    IsBytecodeArray, IsBytecodeArray_InstanceType, IsBytecodeWrapper, IsBytecodeWrapper_InstanceType, IsCallSiteInfo,
    IsCallSiteInfo_InstanceType, IsCallableJSFunction, IsCallableJSFunction_InstanceType, IsCallableTask,
    IsCallableTask_InstanceType, IsCallbackTask, IsCallbackTask_InstanceType, IsCatchContext,
    IsCatchContext_InstanceType, IsCell, IsCell_InstanceType, IsClassBoilerplate, IsClassBoilerplate_InstanceType,
    IsClassPositions, IsClassPositions_InstanceType, IsClosureFeedbackCellArray,
    IsClosureFeedbackCellArray_InstanceType, IsCode, IsCodeWrapper, IsCodeWrapper_InstanceType, IsCode_InstanceType,
    IsConsString, IsConsString_InstanceType, IsContext, IsContextCell, IsContextCell_InstanceType,
    IsContext_InstanceType, IsCoverageInfo, IsCoverageInfo_InstanceType, IsCppGCManagedBase,
    IsCppGCManagedBase_InstanceType, IsCppHeapExternalObject, IsCppHeapExternalObject_InstanceType, IsDataHandler,
    IsDataHandler_InstanceType, IsDebugEvaluateContext, IsDebugEvaluateContext_InstanceType, IsDebugInfo,
    IsDebugInfo_InstanceType, IsDebugScriptScopeInfo, IsDebugScriptScopeInfo_InstanceType, IsDescriptorArray,
    IsDescriptorArray_InstanceType, IsDictionaryTemplateInfo, IsDictionaryTemplateInfo_InstanceType,
    IsDoubleStringCache, IsDoubleStringCache_InstanceType, IsEmbedderDataArray, IsEmbedderDataArray_InstanceType,
    IsEnumCache, IsEnumCache_InstanceType, IsEphemeronHashTable, IsEphemeronHashTable_InstanceType,
    IsErrorStackData_InstanceType, IsEvalContext, IsEvalContext_InstanceType, IsExposedTrustedObject,
    IsExposedTrustedObject_InstanceType, IsExternalString, IsExternalString_InstanceType, IsFeedbackCell,
    IsFeedbackCell_InstanceType, IsFeedbackMetadata, IsFeedbackMetadata_InstanceType, IsFeedbackVector,
    IsFeedbackVector_InstanceType, IsFiller, IsFiller_InstanceType, IsFixedArrayBase, IsFixedArrayBase_InstanceType,
    IsFixedArrayExact, IsFixedArrayExact_InstanceType, IsFixedArray_InstanceType, IsFixedDoubleArray,
    IsFixedDoubleArray_InstanceType, IsFloat16TypedArrayConstructor, IsFloat16TypedArrayConstructor_InstanceType,
    IsFloat32TypedArrayConstructor, IsFloat32TypedArrayConstructor_InstanceType, IsFloat64TypedArrayConstructor,
    IsFloat64TypedArrayConstructor_InstanceType, IsForInEnumeratorHolder, IsForInEnumeratorHolder_InstanceType,
    IsForeign, IsForeign_InstanceType, IsFreeSpace, IsFreeSpace_InstanceType, IsFunctionContext,
    IsFunctionContext_InstanceType, IsFunctionTemplateInfo_InstanceType, IsFunctionTemplateRareData,
    IsFunctionTemplateRareData_InstanceType, IsGlobalDictionary, IsGlobalDictionary_InstanceType, IsHashSeedWrapper,
    IsHashSeedWrapper_InstanceType, IsHashTable, IsHashTable_InstanceType, IsHeapNumber, IsHeapNumber_InstanceType,
    IsHole, IsHole_InstanceType, IsInstructionStream, IsInstructionStream_InstanceType, IsInt16TypedArrayConstructor,
    IsInt16TypedArrayConstructor_InstanceType, IsInt32TypedArrayConstructor, IsInt32TypedArrayConstructor_InstanceType,
    IsInt8TypedArrayConstructor, IsInt8TypedArrayConstructor_InstanceType, IsInterceptorInfo,
    IsInterceptorInfo_InstanceType, IsInternalizedString, IsInternalizedString_InstanceType, IsInterpreterData,
    IsInterpreterData_InstanceType, IsIrRegExpData, IsIrRegExpData_InstanceType, IsJSAPIObjectWithEmbedderSlots,
    IsJSAPIObjectWithEmbedderSlots_InstanceType, IsJSApiObject, IsJSApiObject_InstanceType, IsJSArgumentsObject,
    IsJSArgumentsObject_InstanceType, IsJSArray, IsJSArrayBuffer, IsJSArrayBufferView,
    IsJSArrayBufferView_InstanceType, IsJSArrayBuffer_InstanceType, IsJSArrayConstructor,
    IsJSArrayConstructor_InstanceType, IsJSArrayIterator, IsJSArrayIteratorPrototype,
    IsJSArrayIteratorPrototype_InstanceType, IsJSArrayIterator_InstanceType, IsJSArray_InstanceType,
    IsJSAsyncDisposableStack, IsJSAsyncDisposableStack_InstanceType, IsJSAsyncFromSyncIterator,
    IsJSAsyncFromSyncIterator_InstanceType, IsJSAsyncFunctionObject_InstanceType, IsJSAsyncGeneratorObject,
    IsJSAsyncGeneratorObject_InstanceType, IsJSBoundFunction, IsJSBoundFunction_InstanceType, IsJSClassConstructor,
    IsJSClassConstructor_InstanceType, IsJSCollator, IsJSCollator_InstanceType, IsJSCollection, IsJSCollectionIterator,
    IsJSCollectionIterator_InstanceType, IsJSCollection_InstanceType, IsJSContextExtensionObject,
    IsJSContextExtensionObject_InstanceType, IsJSCustomElementsObject, IsJSCustomElementsObject_InstanceType,
    IsJSDataView, IsJSDataViewOrRabGsabDataView, IsJSDataViewOrRabGsabDataView_InstanceType, IsJSDataView_InstanceType,
    IsJSDate, IsJSDateTimeFormat, IsJSDateTimeFormat_InstanceType, IsJSDate_InstanceType, IsJSDeferredModuleNamespace,
    IsJSDeferredModuleNamespace_InstanceType, IsJSDetachedTypedArray, IsJSDetachedTypedArray_InstanceType,
    IsJSDisplayNames, IsJSDisplayNames_InstanceType, IsJSDisposableStackBase, IsJSDisposableStackBase_InstanceType,
    IsJSDurationFormat, IsJSDurationFormat_InstanceType, IsJSError_InstanceType, IsJSExternalObject,
    IsJSExternalObject_InstanceType, IsJSFinalizationRegistry, IsJSFinalizationRegistry_InstanceType, IsJSFunction,
    IsJSFunctionOrBoundFunctionOrWrappedFunction, IsJSFunctionOrBoundFunctionOrWrappedFunction_InstanceType,
    IsJSFunctionWithPrototype, IsJSFunctionWithPrototype_InstanceType, IsJSFunctionWithoutPrototype,
    IsJSFunctionWithoutPrototype_InstanceType, IsJSFunction_InstanceType, IsJSGeneratorObject,
    IsJSGeneratorObject_InstanceType, IsJSGlobalObject, IsJSGlobalObject_InstanceType, IsJSGlobalProxy,
    IsJSGlobalProxy_InstanceType, IsJSInternalPrototypeBase, IsJSInternalPrototypeBase_InstanceType,
    IsJSIteratorConcatHelper, IsJSIteratorConcatHelper_InstanceType, IsJSIteratorDropHelper,
    IsJSIteratorDropHelper_InstanceType, IsJSIteratorFilterHelper, IsJSIteratorFilterHelper_InstanceType,
    IsJSIteratorFlatMapHelper, IsJSIteratorFlatMapHelper_InstanceType, IsJSIteratorHelper, IsJSIteratorHelperSimple,
    IsJSIteratorHelperSimple_InstanceType, IsJSIteratorHelper_InstanceType, IsJSIteratorMapHelper,
    IsJSIteratorMapHelper_InstanceType, IsJSIteratorPrototype, IsJSIteratorPrototype_InstanceType,
    IsJSIteratorTakeHelper, IsJSIteratorTakeHelper_InstanceType, IsJSIteratorZipHelper,
    IsJSIteratorZipHelper_InstanceType, IsJSIteratorZipKeyedHelper, IsJSIteratorZipKeyedHelper_InstanceType,
    IsJSLastDummyApiObject, IsJSLastDummyApiObject_InstanceType, IsJSListFormat, IsJSListFormat_InstanceType,
    IsJSLocale, IsJSLocale_InstanceType, IsJSMap, IsJSMapIterator, IsJSMapIteratorPrototype,
    IsJSMapIteratorPrototype_InstanceType, IsJSMapIterator_InstanceType, IsJSMapKeyIterator,
    IsJSMapKeyIterator_InstanceType, IsJSMapKeyValueIterator, IsJSMapKeyValueIterator_InstanceType,
    IsJSMapValueIterator, IsJSMapValueIterator_InstanceType, IsJSMap_InstanceType, IsJSMessageObject,
    IsJSMessageObject_InstanceType, IsJSModuleNamespace, IsJSModuleNamespace_InstanceType, IsJSNumberFormat,
    IsJSNumberFormat_InstanceType, IsJSObjectExact, IsJSObjectExact_InstanceType, IsJSObjectPrototype,
    IsJSObjectPrototype_InstanceType, IsJSObjectWithEmbedderSlots, IsJSObjectWithEmbedderSlots_InstanceType,
    IsJSObject_InstanceType, IsJSPluralRules, IsJSPluralRules_InstanceType, IsJSPrimitiveWrapper,
    IsJSPrimitiveWrapper_InstanceType, IsJSPromiseConstructor, IsJSPromiseConstructor_InstanceType,
    IsJSPromisePrototype, IsJSPromisePrototype_InstanceType, IsJSPromise_InstanceType, IsJSProxy,
    IsJSProxy_InstanceType, IsJSRabGsabDataView, IsJSRabGsabDataView_InstanceType, IsJSRawJson,
    IsJSRawJson_InstanceType, IsJSReceiver_InstanceType, IsJSRegExp, IsJSRegExpConstructor,
    IsJSRegExpConstructor_InstanceType, IsJSRegExpPrototype, IsJSRegExpPrototype_InstanceType,
    IsJSRegExpStringIterator, IsJSRegExpStringIterator_InstanceType, IsJSRegExp_InstanceType, IsJSRelativeTimeFormat,
    IsJSRelativeTimeFormat_InstanceType, IsJSSegmentIterator, IsJSSegmentIterator_InstanceType, IsJSSegmenter,
    IsJSSegmenter_InstanceType, IsJSSegments, IsJSSegments_InstanceType, IsJSSet, IsJSSetIterator,
    IsJSSetIteratorPrototype, IsJSSetIteratorPrototype_InstanceType, IsJSSetIterator_InstanceType,
    IsJSSetKeyValueIterator, IsJSSetKeyValueIterator_InstanceType, IsJSSetPrototype, IsJSSetPrototype_InstanceType,
    IsJSSetValueIterator, IsJSSetValueIterator_InstanceType, IsJSSet_InstanceType, IsJSShadowRealm,
    IsJSShadowRealm_InstanceType, IsJSSpecialApiObject, IsJSSpecialApiObject_InstanceType, IsJSSpecialObject,
    IsJSSpecialObject_InstanceType, IsJSStringIterator, IsJSStringIteratorPrototype,
    IsJSStringIteratorPrototype_InstanceType, IsJSStringIterator_InstanceType, IsJSSyncDisposableStack,
    IsJSSyncDisposableStack_InstanceType, IsJSTemporalDuration, IsJSTemporalDuration_InstanceType, IsJSTemporalInstant,
    IsJSTemporalInstant_InstanceType, IsJSTemporalPlainDate, IsJSTemporalPlainDateTime,
    IsJSTemporalPlainDateTime_InstanceType, IsJSTemporalPlainDate_InstanceType, IsJSTemporalPlainMonthDay,
    IsJSTemporalPlainMonthDay_InstanceType, IsJSTemporalPlainTime, IsJSTemporalPlainTime_InstanceType,
    IsJSTemporalPlainYearMonth, IsJSTemporalPlainYearMonth_InstanceType, IsJSTemporalZonedDateTime,
    IsJSTemporalZonedDateTime_InstanceType, IsJSTypedArray, IsJSTypedArrayPrototype,
    IsJSTypedArrayPrototype_InstanceType, IsJSTypedArray_InstanceType, IsJSV8BreakIterator,
    IsJSV8BreakIterator_InstanceType, IsJSValidIteratorWrapper, IsJSValidIteratorWrapper_InstanceType,
    IsJSWeakCollection, IsJSWeakCollection_InstanceType, IsJSWeakMap, IsJSWeakMap_InstanceType, IsJSWeakRef,
    IsJSWeakRef_InstanceType, IsJSWeakSet, IsJSWeakSet_InstanceType, IsJSWrappedFunction,
    IsJSWrappedFunction_InstanceType, IsLoadHandler, IsLoadHandler_InstanceType, IsMap_InstanceType, IsMegaDomHandler,
    IsMegaDomHandler_InstanceType, IsMicrotask, IsMicrotask_InstanceType, IsModule, IsModuleContext,
    IsModuleContext_InstanceType, IsModuleRequest, IsModuleRequest_InstanceType, IsModule_InstanceType, IsName,
    IsNameDictionary, IsNameDictionary_InstanceType, IsNameToIndexHashTable, IsNameToIndexHashTable_InstanceType,
    IsName_InstanceType, IsNativeContext, IsNativeContext_InstanceType, IsNumberDictionary,
    IsNumberDictionary_InstanceType, IsObjectBoilerplateDescription, IsObjectBoilerplateDescription_InstanceType,
    IsObjectTemplateInfo, IsObjectTemplateInfo_InstanceType, IsOddball, IsOddball_InstanceType,
    IsOnHeapBasicBlockProfilerData, IsOnHeapBasicBlockProfilerData_InstanceType, IsOneByteString,
    IsOneByteString_InstanceType, IsOrderedHashMap, IsOrderedHashMap_InstanceType, IsOrderedHashSet,
    IsOrderedHashSet_InstanceType, IsOrderedNameDictionary, IsOrderedNameDictionary_InstanceType, IsPreparseData,
    IsPreparseData_InstanceType, IsPrimitiveHeapObject, IsPrimitiveHeapObject_InstanceType, IsPromiseCapability,
    IsPromiseCapability_InstanceType, IsPromiseFulfillReactionJobTask, IsPromiseFulfillReactionJobTask_InstanceType,
    IsPromiseReactionJobTask_InstanceType, IsPromiseReaction_InstanceType, IsPromiseRejectReactionJobTask,
    IsPromiseRejectReactionJobTask_InstanceType, IsPromiseResolveThenableJobTask_InstanceType, IsPropertyArray,
    IsPropertyArray_InstanceType, IsPropertyCell, IsPropertyCell_InstanceType, IsPropertyDescriptorObject,
    IsPropertyDescriptorObject_InstanceType, IsProtectedFixedArray, IsProtectedFixedArray_InstanceType,
    IsProtectedWeakFixedArray, IsProtectedWeakFixedArray_InstanceType, IsPrototypeInfo, IsPrototypeInfo_InstanceType,
    IsPrototypeSharedClosureInfo, IsPrototypeSharedClosureInfo_InstanceType, IsRegExpBoilerplateDescription,
    IsRegExpBoilerplateDescription_InstanceType, IsRegExpData, IsRegExpDataWrapper, IsRegExpDataWrapper_InstanceType,
    IsRegExpData_InstanceType, IsRegExpMatchInfo, IsRegExpMatchInfo_InstanceType, IsRegisteredSymbolTable,
    IsRegisteredSymbolTable_InstanceType, IsScopeInfo, IsScopeInfo_InstanceType, IsScriptContext, IsScriptContextTable,
    IsScriptContextTable_InstanceType, IsScriptContext_InstanceType, IsScriptOrModule, IsScriptOrModule_InstanceType,
    IsScript_InstanceType, IsSeqString, IsSeqString_InstanceType, IsSharedFunctionInfoWrapper,
    IsSharedFunctionInfoWrapper_InstanceType, IsSharedFunctionInfo_InstanceType, IsSharedString,
    IsSharedString_InstanceType, IsSimpleNameDictionary, IsSimpleNameDictionary_InstanceType, IsSimpleNumberDictionary,
    IsSimpleNumberDictionary_InstanceType, IsSlicedString, IsSlicedString_InstanceType, IsSloppyArgumentsElements,
    IsSloppyArgumentsElements_InstanceType, IsSmallOrderedHashMap, IsSmallOrderedHashMap_InstanceType,
    IsSmallOrderedHashSet, IsSmallOrderedHashSet_InstanceType, IsSmallOrderedHashTable,
    IsSmallOrderedHashTable_InstanceType, IsSmallOrderedNameDictionary, IsSmallOrderedNameDictionary_InstanceType,
    IsSortState, IsSortState_InstanceType, IsSourceTextModule, IsSourceTextModuleInfoEntry,
    IsSourceTextModuleInfoEntry_InstanceType, IsSourceTextModule_InstanceType, IsStackFrameInfo,
    IsStackFrameInfo_InstanceType, IsStackTraceInfo, IsStackTraceInfo_InstanceType, IsStoreHandler,
    IsStoreHandler_InstanceType, IsString_InstanceType, IsStruct, IsStruct_InstanceType, IsSwissNameDictionary,
    IsSwissNameDictionary_InstanceType, IsSymbol, IsSymbol_InstanceType, IsSyntheticModule,
    IsSyntheticModule_InstanceType, IsTemplateInfo, IsTemplateInfoWithProperties,
    IsTemplateInfoWithProperties_InstanceType, IsTemplateInfo_InstanceType, IsTemplateObjectDescription,
    IsTemplateObjectDescription_InstanceType, IsThinString, IsThinString_InstanceType, IsTransitionArray,
    IsTransitionArray_InstanceType, IsTrustedByteArray, IsTrustedByteArray_InstanceType, IsTrustedFixedArray,
    IsTrustedFixedArrayBase, IsTrustedFixedArrayBase_InstanceType, IsTrustedFixedArray_InstanceType, IsTrustedForeign,
    IsTrustedForeign_InstanceType, IsTrustedObject, IsTrustedObject_InstanceType, IsTrustedWeakFixedArray,
    IsTrustedWeakFixedArray_InstanceType, IsTuple2, IsTuple2_InstanceType, IsTurbofanBitsetType,
    IsTurbofanBitsetType_InstanceType, IsTurbofanHeapConstantType, IsTurbofanHeapConstantType_InstanceType,
    IsTurbofanOtherNumberConstantType, IsTurbofanOtherNumberConstantType_InstanceType, IsTurbofanRangeType,
    IsTurbofanRangeType_InstanceType, IsTurbofanType, IsTurbofanType_InstanceType, IsTurbofanUnionType,
    IsTurbofanUnionType_InstanceType, IsTurboshaftFloat64RangeType, IsTurboshaftFloat64RangeType_InstanceType,
    IsTurboshaftFloat64SetType, IsTurboshaftFloat64SetType_InstanceType, IsTurboshaftFloat64Type,
    IsTurboshaftFloat64Type_InstanceType, IsTurboshaftType, IsTurboshaftType_InstanceType, IsTurboshaftWord32RangeType,
    IsTurboshaftWord32RangeType_InstanceType, IsTurboshaftWord32SetType, IsTurboshaftWord32SetType_InstanceType,
    IsTurboshaftWord32Type, IsTurboshaftWord32Type_InstanceType, IsTurboshaftWord64RangeType,
    IsTurboshaftWord64RangeType_InstanceType, IsTurboshaftWord64SetType, IsTurboshaftWord64SetType_InstanceType,
    IsTurboshaftWord64Type, IsTurboshaftWord64Type_InstanceType, IsTwoByteString, IsTwoByteString_InstanceType,
    IsTypedArrayConstructor, IsTypedArrayConstructor_InstanceType, IsUint16TypedArrayConstructor,
    IsUint16TypedArrayConstructor_InstanceType, IsUint32TypedArrayConstructor,
    IsUint32TypedArrayConstructor_InstanceType, IsUint8ClampedTypedArrayConstructor,
    IsUint8ClampedTypedArrayConstructor_InstanceType, IsUint8TypedArrayConstructor,
    IsUint8TypedArrayConstructor_InstanceType, IsUncachedExternalString, IsUncachedExternalString_InstanceType,
    IsUncompiledData, IsUncompiledDataWithPreparseData, IsUncompiledDataWithPreparseDataAndJob,
    IsUncompiledDataWithPreparseDataAndJob_InstanceType, IsUncompiledDataWithPreparseData_InstanceType,
    IsUncompiledDataWithoutPreparseData, IsUncompiledDataWithoutPreparseDataWithJob,
    IsUncompiledDataWithoutPreparseDataWithJob_InstanceType, IsUncompiledDataWithoutPreparseData_InstanceType,
    IsUncompiledData_InstanceType, IsUninitializedHeapNumber, IsUninitializedHeapNumber_InstanceType, IsWasmArray,
    IsWasmArray_InstanceType, IsWasmCapiFunctionData, IsWasmCapiFunctionData_InstanceType, IsWasmContinuationObject,
    IsWasmContinuationObject_InstanceType, IsWasmCustomMap, IsWasmCustomMapWrapper,
    IsWasmCustomMapWrapper_InstanceType, IsWasmCustomMap_InstanceType, IsWasmDispatchTable,
    IsWasmDispatchTableForImports, IsWasmDispatchTableForImports_InstanceType, IsWasmDispatchTable_InstanceType,
    IsWasmExceptionPackage, IsWasmExceptionPackage_InstanceType, IsWasmExceptionTag, IsWasmExceptionTag_InstanceType,
    IsWasmExportedFunctionData, IsWasmExportedFunctionData_InstanceType, IsWasmFastApiCallData,
    IsWasmFastApiCallData_InstanceType, IsWasmFuncRef, IsWasmFuncRef_InstanceType, IsWasmFunctionData,
    IsWasmFunctionData_InstanceType, IsWasmGlobalObject, IsWasmGlobalObject_InstanceType, IsWasmImportData,
    IsWasmImportData_InstanceType, IsWasmInstanceObject, IsWasmInstanceObject_InstanceType, IsWasmInternalFunction,
    IsWasmInternalFunction_InstanceType, IsWasmMemoryObject, IsWasmMemoryObject_InstanceType, IsWasmModuleObject,
    IsWasmModuleObject_InstanceType, IsWasmObject, IsWasmObject_InstanceType, IsWasmResumeData,
    IsWasmResumeData_InstanceType, IsWasmStackObject, IsWasmStackObject_InstanceType, IsWasmStringViewIter,
    IsWasmStringViewIter_InstanceType, IsWasmStruct, IsWasmStruct_InstanceType, IsWasmSuspenderObject,
    IsWasmSuspenderObject_InstanceType, IsWasmSuspendingObject, IsWasmSuspendingObject_InstanceType, IsWasmTableObject,
    IsWasmTableObject_InstanceType, IsWasmTagObject, IsWasmTagObject_InstanceType, IsWasmTrustedInstanceData,
    IsWasmTrustedInstanceData_InstanceType, IsWasmTypeInfo, IsWasmTypeInfo_InstanceType, IsWasmValueObject,
    IsWasmValueObject_InstanceType, IsWeakArrayList, IsWeakArrayList_InstanceType, IsWeakCell, IsWeakCell_InstanceType,
    IsWeakFixedArray, IsWeakFixedArray_InstanceType, IsWeakHomomorphicFixedArray,
    IsWeakHomomorphicFixedArray_InstanceType, IsWithContext, IsWithContext_InstanceType,
};
use crate::src::objects::instance_type_checker::kNonJsReceiverMapLimit;
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{
    AsyncGeneratorRequest, JSAsyncFunctionObject, JSAsyncGeneratorObject, JSGeneratorObject,
};
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSMessageObject, JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::keys::{KeyAccumulator, get_keys_conversion, key_collection_mode};
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::lookup_cache::DescriptorLookupCache;
use crate::src::objects::managed::ManagedPtrDestructor;
use crate::src::objects::map::Map;
use crate::src::objects::microtask::AsyncResumeTask;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::object_predicates::{IsNumber, IsSmi_Tagged_Object};
use crate::src::objects::objects::{
    IsConstructor_Tagged_HeapObject, IsStringSet, IsStringWrapper, IsStringWrapper_Tagged_HeapObject, Object, Print,
    Relocatable, UPDATE_WRITE_BARRIER,
};
use crate::src::objects::oddball_predicates::{
    IsNullOrUndefined, IsTdzHole, IsTheHole, IsTheHole_Tagged_HeapObject, IsUndefined, IsUndefined_Tagged_HeapObject,
};
use crate::src::objects::promise::{
    PromiseCapability, PromiseReaction, PromiseReactionJobTask, PromiseResolveThenableJobTask,
};
use crate::src::objects::property_details::{DONT_ENUM, ENUMERABLE_STRINGS, NONE};
use crate::src::objects::script::{Script, Script_PositionInfo, script_offset_flag};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::String_;
use crate::src::objects::string_forwarding_table::StringForwardingTable;
use crate::src::objects::string_table::StringTable;
use crate::src::objects::struct_::Tuple2;
use crate::src::objects::tagged::{
    MakeWeak_WasmMemoryObject, Tagged_BytecodeArray, Tagged_Code, Tagged_Context, Tagged_FunctionTemplateInfo,
    Tagged_HeapObject, Tagged_JSArray, Tagged_JSGeneratorObject, Tagged_JSObject, Tagged_MaybeObject,
    Tagged_NativeContext, Tagged_Object, Tagged_ScopeInfo, Tagged_Script, Tagged_SharedFunctionInfo, Tagged_Smi,
    Tagged_String_, Tagged_Tuple2, Tagged_Union_String__Undefined, Tagged_Union_TheHole_StringSet,
};
use crate::src::objects::tagged_impl::TaggedImpl_1_usize;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::visitors::{RootVisitor, RootVisitor_vtable, root};
use crate::src::profiler::heap_profiler::HeapProfiler;
use crate::src::profiler::tracing_cpu_profiler::TracingCpuProfilerImpl;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable, op_inc, root_index};
use crate::src::runtime::runtime::RuntimeState;
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTable;
use crate::src::sandbox::external_entity_table::{
    ExternalEntityTable_3b21, ExternalEntityTable_3b21_Space, ExternalEntityTable_787a, ExternalEntityTable_787a_Space,
    ExternalEntityTable_JSDispatchEntry_536870912, ExternalEntityTable_JSDispatchEntry_536870912_Space,
    ExternalEntityTable_cae5, ExternalEntityTable_cae5_Space,
};
use crate::src::sandbox::external_pointer_table::{
    ExternalPointerTable, ExternalPointerTable_ManagedResource, ExternalPointerTable_Space,
};
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::sandbox::segmented_table::SegmentedTableBase_UnsealReadOnlySegmentScope;
use crate::src::sandbox::trusted_pointer_scope::TrustedPointerPublishingScope;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTable;
use crate::src::snapshot::embedded::embedded_data::{EmbeddedData, OffHeapInstructionStream};
use crate::src::snapshot::embedded::embedded_file_writer_interface::{
    EmbeddedFileWriterInterface, EmbeddedFileWriterInterface_vtable,
};
use crate::src::snapshot::shared_heap_deserializer::SharedHeapDeserializer;
use crate::src::snapshot::snapshot::Snapshot;
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::snapshot::startup_deserializer::StartupDeserializer;
use crate::src::strings::string_stream::{FixedStringAllocator, HeapStringAllocator, StringAllocator, StringStream};
use crate::src::tasks::cancelable_task::CancelableTaskManager;
use crate::src::trap_handler::handler_outside::SetLandingPad;
use crate::src::utils::address_map::{AddressToIndexHashMap, HeapObjectToIndexHashMap};
use crate::src::utils::allocation::{Malloced, VirtualMemoryCage};
use crate::src::utils::memcopy::MemCopy;
use crate::src::utils::ostreams::{OFStream, StdoutStream};
use crate::src::utils::utils::{GetCurrentStackPosition, PrintF, PrintF__IO_FILE_ptr, PrintIsolate};
use crate::src::wasm::stacks::{JumpBuffer, StackMemory, StackPool};
use crate::src::wasm::wasm_code_manager::{WasmCode, WasmCodeLookupCache, WasmCodeManager, WasmCodeRefScope};
use crate::src::wasm::wasm_engine::{GetWasmCodeManager, GetWasmEngine, WasmEngine, WasmOrphanedGlobalHandle};
use crate::src::wasm::wasm_objects::{WasmResumeData, WasmSuspenderObject};
use crate::src::zone::accounting_allocator::{AccountingAllocator, AccountingAllocator_vtable, TracingAccountingAllocator};
use crate::src::zone::zone::Zone;
use std::mem::offset_of;

impl Isolate {
    #[inline(always)]
    pub unsafe fn CurrentPerIsolateThreadData() -> *mut Isolate_PerIsolateThreadData {
        *g_current_per_isolate_thread_data_.p()
    }

    #[inline]
    pub unsafe fn IsCurrent(this: *const Self) -> bool { this == Self::TryGetCurrent() as *const Self }

    #[inline]
    pub unsafe fn set_context(this: *mut Self, context: Tagged_Context) {
        (*Self::thread_local_top(this)).context_ = context;
    }

    #[inline]
    pub unsafe fn native_context(this: *mut Self) -> Handle_NativeContext {
        handle_NativeContext(Context::native_context(Self::context(this).op_arrow()), this)
    }

    #[inline]
    pub unsafe fn raw_native_context(this: *mut Self) -> Tagged_NativeContext {
        Context::native_context(Self::context(this).op_arrow())
    }

    #[inline]
    pub unsafe fn set_topmost_script_having_context(this: *mut Self, context: Tagged_Context) {
        (*Self::thread_local_top(this)).topmost_script_having_context_ = context;
    }

    #[inline]
    pub unsafe fn clear_topmost_script_having_context(this: *mut Self) {
        (*Self::thread_local_top(this)).topmost_script_having_context_ = Tagged_Context::new();
    }

    #[inline]
    pub unsafe fn GetIncumbentContext(this: *mut Self) -> DirectHandle_NativeContext {
        let maybe_topmost_script_having_context = Self::topmost_script_having_context(this);
        if !maybe_topmost_script_having_context.base.is_null() {
            let incumbent_context = Context::native_context(maybe_topmost_script_having_context.op_arrow());
            return direct_handle_NativeContext(incumbent_context, this);
        }
        Self::GetIncumbentContextSlow(this)
    }

    #[inline]
    pub unsafe fn set_pending_message(this: *mut Self, message_obj: Tagged_Object) {
        (*Self::thread_local_top(this)).pending_message_ = message_obj;
    }

    #[inline]
    pub unsafe fn pending_message(this: *mut Self) -> Tagged_Object { (*Self::thread_local_top(this)).pending_message_ }

    #[inline]
    pub unsafe fn clear_pending_message(this: *mut Self) {
        Self::set_pending_message(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(this).the_hole_value().base.base.base),
        );
    }

    #[inline]
    pub unsafe fn has_pending_message(this: *mut Self) -> bool { !IsTheHole(Self::pending_message(this)) }

    #[inline]
    pub unsafe fn exception(this: *mut Self) -> Tagged_Object {
        rt::check!(Self::has_exception(this), V8_Fatal, c"has_exception()");
        (*Self::thread_local_top(this)).exception_
    }

    #[inline]
    pub unsafe fn set_exception(this: *mut Self, exception_obj: Tagged_Object) {
        (*Self::thread_local_top(this)).exception_ = exception_obj;
    }

    #[inline]
    pub unsafe fn clear_internal_exception(this: *mut Self) {
        Tagged_Object::op_assign(
            &raw mut (*Self::thread_local_top(this)).exception_,
            ReadOnlyRoots::new_Isolate_ptr(this).the_hole_value().base.base.base,
        );
    }

    #[inline]
    pub unsafe fn clear_exception(this: *mut Self) {
        Self::clear_internal_exception(this);
        if !Self::try_catch_handler(this).is_null() {
            TryCatch::Reset(Self::try_catch_handler(this));
        }
    }

    #[inline]
    pub unsafe fn has_exception(this: *mut Self) -> bool {
        let top = Self::thread_local_top(this);
        !IsTheHole((*top).exception_)
    }

    #[inline]
    pub unsafe fn is_execution_terminating(this: *mut Self) -> bool {
        (*Self::thread_local_top(this))
            .exception_
            .base
            .op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(this).termination_exception().base.base.base)
    }

    #[inline]
    pub unsafe fn is_javascript_execution_allowed(this: *const Self) -> bool {
        Self::javascript_execution_assert(this)
            && Self::javascript_execution_throws(this)
            && Self::javascript_execution_dump(this)
    }

    #[inline]
    pub unsafe fn is_catchable_by_javascript(this: *mut Self, exception: Tagged_Object) -> bool {
        exception.base.op_ne_1_usize(ReadOnlyRoots::new(Self::heap(this)).termination_exception().base.base.base)
    }

    #[inline]
    pub unsafe fn is_catchable_by_wasm(this: *mut Self, exception: Tagged_Object) -> bool {
        if !Self::is_catchable_by_javascript(this, exception) {
            return false;
        }
        if !IsJSObject(exception) {
            return true;
        }
        !LookupIterator::HasInternalMarkerProperty(
            this,
            Cast_JSReceiver_Object_Tagged(exception, SourceLocation::CurrentIfDebug()),
            DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::wasm_uncatchable_symbol(
                Self::factory(this) as *mut FactoryBase_Factory
            )),
        )
    }

    #[inline]
    pub unsafe fn FireBeforeCallEnteredCallback(this: *mut Self) {
        for callback in rt::each(
            vector_fn::begin(&raw mut (*this).before_call_entered_callbacks_).__i_,
            vector_fn::end(&raw mut (*this).before_call_entered_callbacks_).__i_,
        ) {
            rt::known(*callback)(this as *mut crate::include::v8_isolate::Isolate);
        }
    }

    #[inline]
    pub unsafe fn default_microtask_queue(this: *const Self) -> *mut MicrotaskQueue {
        BasicPersistent_MicrotaskQueue_8722::to_MicrotaskQueue_ptr(&raw const (*this).default_microtask_queue_)
    }

    #[inline]
    pub unsafe fn set_default_microtask_queue(this: *mut Self, value: *mut MicrotaskQueue) {
        BasicPersistent_MicrotaskQueue_8722::op_assign_MicrotaskQueue_ptr(
            &raw mut (*this).default_microtask_queue_,
            value,
        );
    }

    #[inline]
    pub unsafe fn global_object(this: *mut Self) -> Handle_JSGlobalObject {
        handle_JSGlobalObject(Context::global_object(Self::context(this).op_arrow()), this)
    }

    #[inline]
    pub unsafe fn global_proxy(this: *mut Self) -> Handle_JSGlobalProxy {
        handle_JSGlobalProxy(Context::global_proxy(Self::context(this).op_arrow()), this)
    }
}

impl Isolate_ExceptionScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { isolate_: isolate, exception_: rt::room!(Handle_Object) };
        this.exception_ =
            Handle_Object::new_Tagged_Object_Isolate_ptr(Isolate::exception(this.isolate_), this.isolate_);
        Isolate::clear_internal_exception(this.isolate_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Do not interrupt termination.
        if Isolate::is_execution_terminating((*this).isolate_) {
            return;
        }
        Isolate::set_exception((*this).isolate_, (*this).exception_.op_deref());
    }
}

impl Isolate {
    #[inline]
    pub unsafe fn IsInitialArrayPrototype(this: *mut Self, array: Tagged_JSArray) -> bool {
        Self::IsInCreationContext(this, Tagged_JSObject::new_JSArray(array), Context::INITIAL_ARRAY_PROTOTYPE_INDEX)
    }

    #[inline]
    pub unsafe fn accessor_property_descriptor_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::accessor_property_descriptor_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn aggregate_error_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::aggregate_error_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn array_buffer_fun(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::array_buffer_fun(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn array_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::array_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn async_function_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::async_function_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn async_function_with_name_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::async_function_with_name_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn bigint_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::bigint_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn block_context_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::block_context_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn boolean_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::boolean_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn bound_function_with_constructor_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::bound_function_with_constructor_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn bound_function_without_constructor_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::bound_function_without_constructor_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn callsite_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::callsite_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn catch_context_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::catch_context_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn class_function_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::class_function_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn context_extension_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::context_extension_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn data_property_descriptor_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::data_property_descriptor_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn date_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::date_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn debug_evaluate_context_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::debug_evaluate_context_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn empty_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::empty_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn error_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::error_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn error_to_string(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::error_to_string(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn eval_context_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::eval_context_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn eval_error_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::eval_error_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn function_context_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::function_context_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn function_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::function_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn function_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::function_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn function_prototype_apply(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::function_prototype_apply(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn function_to_string(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::function_to_string(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn function_with_name_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::function_with_name_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn function_with_readonly_prototype_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::function_with_readonly_prototype_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn function_without_prototype_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::function_without_prototype_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn global_parse_float_fun(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::global_parse_float_fun(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn global_parse_int_fun(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::global_parse_int_fun(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn initial_array_prototype(this: *mut Self) -> Handle_JSObject {
        Handle_JSObject::new_Tagged_JSObject_Isolate_ptr(
            Context::initial_array_prototype(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn initial_object_prototype(this: *mut Self) -> Handle_JSObject {
        Handle_JSObject::new_Tagged_JSObject_Isolate_ptr(
            Context::initial_object_prototype(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn intl_date_time_format_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::intl_date_time_format_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn intl_number_format_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::intl_number_format_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn js_deferred_module_namespace_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::js_deferred_module_namespace_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn js_module_namespace_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::js_module_namespace_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn js_raw_json_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::js_raw_json_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn map_delete(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::map_delete(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn map_get(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::map_get(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn map_has(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::map_has(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn map_set(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::map_set(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn meta_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::meta_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn module_context_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::module_context_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn number_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::number_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn object_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::object_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn object_function_prototype(this: *mut Self) -> Handle_JSObject {
        Handle_JSObject::new_Tagged_JSObject_Isolate_ptr(
            Context::object_function_prototype(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn object_function_prototype_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::object_function_prototype_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn object_to_string(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::object_to_string(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn perform_promise_then(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::perform_promise_then(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn promise_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::promise_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn promise_resolve(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::promise_resolve(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn proxy_callable_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::proxy_callable_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn proxy_constructor_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::proxy_constructor_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn proxy_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::proxy_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn range_error_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::range_error_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn reference_error_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::reference_error_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn regexp_exec_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::regexp_exec_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn regexp_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::regexp_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn regexp_last_match_info(this: *mut Self) -> Handle_RegExpMatchInfo {
        Handle_RegExpMatchInfo::new_Tagged_RegExpMatchInfo(
            Context::regexp_last_match_info(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn regexp_prototype_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::regexp_prototype_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn regexp_result_indices_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::regexp_result_indices_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn set_add(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::set_add(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn set_delete(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::set_delete(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn set_has(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::set_has(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn shared_array_buffer_fun(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::shared_array_buffer_fun(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn sloppy_arguments_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::sloppy_arguments_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn slow_object_with_null_prototype_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::slow_object_with_null_prototype_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn slow_object_with_object_prototype_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::slow_object_with_object_prototype_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn strict_arguments_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::strict_arguments_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn string_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::string_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn syntax_error_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::syntax_error_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn type_error_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::type_error_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn typed_array_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::typed_array_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn typed_array_prototype(this: *mut Self) -> Handle_JSObject {
        Handle_JSObject::new_Tagged_JSObject_Isolate_ptr(
            Context::typed_array_prototype(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn uri_error_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::uri_error_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn wasm_compile_error_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::wasm_compile_error_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn wasm_debug_maps(this: *mut Self) -> Handle_FixedArray {
        Handle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            Context::wasm_debug_maps(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn wasm_exported_function_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::wasm_exported_function_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn wasm_link_error_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::wasm_link_error_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn wasm_module_constructor(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::wasm_module_constructor(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn wasm_runtime_error_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::wasm_runtime_error_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn wasm_suspend_error_function(this: *mut Self) -> Handle_JSFunction {
        Handle_JSFunction::new_Tagged_JSFunction(
            Context::wasm_suspend_error_function(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn with_context_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_Tagged_Map_Isolate_ptr(
            Context::with_context_map(Self::raw_native_context(this).op_arrow() as *const Context),
            this,
        )
    }
}

impl SetCurrentIsolateScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        _ = PtrComprCageAccessScope::new(isolate);
        let this = Self { previous_isolate_: Isolate::TryGetCurrent() };
        Isolate::SetCurrent(isolate);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Isolate::SetCurrent((*this).previous_isolate_); }
}

pub unsafe fn DefaultEmbeddedBlobCode() -> *const u8 { v8_Default_embedded_blob_code_.p() as *const u8 }

pub unsafe fn DefaultEmbeddedBlobCodeSize() -> u32 { *v8_Default_embedded_blob_code_size_.p() }

pub unsafe fn DefaultEmbeddedBlobData() -> *const u8 { v8_Default_embedded_blob_data_.p() as *const u8 }

pub unsafe fn DefaultEmbeddedBlobDataSize() -> u32 { *v8_Default_embedded_blob_data_size_.p() }

pub static current_embedded_blob_code_: rt::Global<atomic_const_u8_ptr> = rt::Global::zeroed();

pub static current_embedded_blob_code_size_: rt::Global<atomic_u32> = rt::Global::zeroed();

pub static current_embedded_blob_data_: rt::Global<atomic_const_u8_ptr> = rt::Global::zeroed();

pub static current_embedded_blob_data_size_: rt::Global<atomic_u32> = rt::Global::zeroed();

// This mutex protects access to the following variables:
// - sticky_embedded_blob_code_
// - sticky_embedded_blob_code_size_
// - sticky_embedded_blob_data_
// - sticky_embedded_blob_data_size_
// - enable_embedded_blob_refcounting_
// - current_embedded_blob_refs_
pub static current_embedded_blob_refcount_mutex_: rt::Global<LazyMutex> = rt::Global::zeroed();

pub static sticky_embedded_blob_code_: rt::Global<*const u8> = rt::Global::new(std::ptr::null::<u8>());

pub static sticky_embedded_blob_code_size_: rt::Global<u32> = rt::Global::new(0);

pub static sticky_embedded_blob_data_: rt::Global<*const u8> = rt::Global::new(std::ptr::null::<u8>());

pub static sticky_embedded_blob_data_size_: rt::Global<u32> = rt::Global::new(0);

pub static enable_embedded_blob_refcounting_: rt::Global<bool> = rt::Global::new(true);

pub static current_embedded_blob_refs_: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn StickyEmbeddedBlobCode() -> *const u8 { *sticky_embedded_blob_code_.p() }

pub unsafe fn StickyEmbeddedBlobCodeSize() -> u32 { *sticky_embedded_blob_code_size_.p() }

pub unsafe fn StickyEmbeddedBlobData() -> *const u8 { *sticky_embedded_blob_data_.p() }

pub unsafe fn StickyEmbeddedBlobDataSize() -> u32 { *sticky_embedded_blob_data_size_.p() }

pub unsafe fn SetStickyEmbeddedBlob(code: *const u8, code_size: u32, data: *const u8, data_size: u32) {
    *sticky_embedded_blob_code_.p() = code;
    *sticky_embedded_blob_code_size_.p() = code_size;
    *sticky_embedded_blob_data_.p() = data;
    *sticky_embedded_blob_data_size_.p() = data_size;
}

pub unsafe fn DisableEmbeddedBlobRefcounting() {
    let _guard = rt::scoped(MutexGuard::new(LazyMutex::Pointer(current_embedded_blob_refcount_mutex_.p())));
    *enable_embedded_blob_refcounting_.p() = false;
}

pub unsafe fn FreeCurrentEmbeddedBlob() {
    rt::check!(!*enable_embedded_blob_refcounting_.p(), V8_Fatal, c"!enable_embedded_blob_refcounting_");
    let _guard = rt::scoped(MutexGuard::new(LazyMutex::Pointer(current_embedded_blob_refcount_mutex_.p())));
    if StickyEmbeddedBlobCode().is_null() {
        return;
    }
    let _cmp = CmpEQImpl_const_u8_ptr_const_u8_ptr(StickyEmbeddedBlobCode(), Isolate::CurrentEmbeddedBlobCode());
    rt::check!(_cmp, V8_Fatal, c"StickyEmbeddedBlobCode() == Isolate::CurrentEmbeddedBlobCode()");
    let _cmp = CmpEQImpl_const_u8_ptr_const_u8_ptr(StickyEmbeddedBlobData(), Isolate::CurrentEmbeddedBlobData());
    rt::check!(_cmp, V8_Fatal, c"StickyEmbeddedBlobData() == Isolate::CurrentEmbeddedBlobData()");
    OffHeapInstructionStream::FreeOffHeapOffHeapInstructionStream(
        Isolate::CurrentEmbeddedBlobCode() as *mut u8,
        Isolate::CurrentEmbeddedBlobCodeSize(),
        Isolate::CurrentEmbeddedBlobData() as *mut u8,
        Isolate::CurrentEmbeddedBlobDataSize(),
    );
    __atomic_base_const_u8_ptr_0::store(
        current_embedded_blob_code_.p() as *mut __atomic_base_const_u8_ptr_0,
        std::ptr::null::<u8>(),
        memory_order_relaxed,
    );
    __atomic_base_u32_0::store(&raw mut (*current_embedded_blob_code_size_.p()).base.base, 0, memory_order_relaxed);
    __atomic_base_const_u8_ptr_0::store(
        current_embedded_blob_data_.p() as *mut __atomic_base_const_u8_ptr_0,
        std::ptr::null::<u8>(),
        memory_order_relaxed,
    );
    __atomic_base_u32_0::store(&raw mut (*current_embedded_blob_data_size_.p()).base.base, 0, memory_order_relaxed);
    *sticky_embedded_blob_code_.p() = std::ptr::null::<u8>();
    *sticky_embedded_blob_code_size_.p() = 0;
    *sticky_embedded_blob_data_.p() = std::ptr::null::<u8>();
    *sticky_embedded_blob_data_size_.p() = 0;
}

impl Isolate {
    // static
    pub unsafe fn CurrentEmbeddedBlobIsBinaryEmbedded() -> bool {
        // In some situations, we must be able to rely on the embedded blob being
        // immortal immovable. This is the case if the blob is binary-embedded.
        // See blob lifecycle controls above for descriptions of when the current
        // embedded blob may change (e.g. in tests or mksnapshot). If the blob is
        // binary-embedded, it is immortal immovable.
        let code = __atomic_base_const_u8_ptr_0::load(
            current_embedded_blob_code_.p() as *const __atomic_base_const_u8_ptr_0,
            memory_order_relaxed,
        );
        if code.is_null() {
            return false;
        }
        code == DefaultEmbeddedBlobCode()
    }

    pub unsafe fn SetEmbeddedBlob(this: *mut Self, code: *const u8, code_size: u32, data: *const u8, data_size: u32) {
        rt::check!(!code.is_null(), V8_Fatal, c"(code) != nullptr");
        rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
        (*this).embedded_blob_code_ = code;
        (*this).embedded_blob_code_size_ = code_size;
        (*this).embedded_blob_data_ = data;
        (*this).embedded_blob_data_size_ = data_size;
        __atomic_base_const_u8_ptr_0::store(
            current_embedded_blob_code_.p() as *mut __atomic_base_const_u8_ptr_0,
            code,
            memory_order_relaxed,
        );
        __atomic_base_u32_0::store(
            &raw mut (*current_embedded_blob_code_size_.p()).base.base,
            code_size,
            memory_order_relaxed,
        );
        __atomic_base_const_u8_ptr_0::store(
            current_embedded_blob_data_.p() as *mut __atomic_base_const_u8_ptr_0,
            data,
            memory_order_relaxed,
        );
        __atomic_base_u32_0::store(
            &raw mut (*current_embedded_blob_data_size_.p()).base.base,
            data_size,
            memory_order_relaxed,
        );
    }

    pub unsafe fn ClearEmbeddedBlob(this: *mut Self) {
        rt::check!(*enable_embedded_blob_refcounting_.p(), V8_Fatal, c"enable_embedded_blob_refcounting_");
        let _cmp = CmpEQImpl_const_u8_ptr_const_u8_ptr((*this).embedded_blob_code_, Self::CurrentEmbeddedBlobCode());
        rt::check!(_cmp, V8_Fatal, c"embedded_blob_code_ == CurrentEmbeddedBlobCode()");
        let _cmp = CmpEQImpl_const_u8_ptr_const_u8_ptr((*this).embedded_blob_code_, StickyEmbeddedBlobCode());
        rt::check!(_cmp, V8_Fatal, c"embedded_blob_code_ == StickyEmbeddedBlobCode()");
        let _cmp = CmpEQImpl_const_u8_ptr_const_u8_ptr((*this).embedded_blob_data_, Self::CurrentEmbeddedBlobData());
        rt::check!(_cmp, V8_Fatal, c"embedded_blob_data_ == CurrentEmbeddedBlobData()");
        let _cmp = CmpEQImpl_const_u8_ptr_const_u8_ptr((*this).embedded_blob_data_, StickyEmbeddedBlobData());
        rt::check!(_cmp, V8_Fatal, c"embedded_blob_data_ == StickyEmbeddedBlobData()");
        (*this).embedded_blob_code_ = std::ptr::null::<u8>();
        (*this).embedded_blob_code_size_ = 0;
        (*this).embedded_blob_data_ = std::ptr::null::<u8>();
        (*this).embedded_blob_data_size_ = 0;
        __atomic_base_const_u8_ptr_0::store(
            current_embedded_blob_code_.p() as *mut __atomic_base_const_u8_ptr_0,
            std::ptr::null::<u8>(),
            memory_order_relaxed,
        );
        __atomic_base_u32_0::store(&raw mut (*current_embedded_blob_code_size_.p()).base.base, 0, memory_order_relaxed);
        __atomic_base_const_u8_ptr_0::store(
            current_embedded_blob_data_.p() as *mut __atomic_base_const_u8_ptr_0,
            std::ptr::null::<u8>(),
            memory_order_relaxed,
        );
        __atomic_base_u32_0::store(&raw mut (*current_embedded_blob_data_size_.p()).base.base, 0, memory_order_relaxed);
        *sticky_embedded_blob_code_.p() = std::ptr::null::<u8>();
        *sticky_embedded_blob_code_size_.p() = 0;
        *sticky_embedded_blob_data_.p() = std::ptr::null::<u8>();
        *sticky_embedded_blob_data_size_.p() = 0;
    }

    pub unsafe fn embedded_blob_code(this: *const Self) -> *const u8 { (*this).embedded_blob_code_ }

    pub unsafe fn embedded_blob_code_size(this: *const Self) -> u32 { (*this).embedded_blob_code_size_ }

    pub unsafe fn embedded_blob_data(this: *const Self) -> *const u8 { (*this).embedded_blob_data_ }

    pub unsafe fn embedded_blob_data_size(this: *const Self) -> u32 { (*this).embedded_blob_data_size_ }

    // static
    pub unsafe fn CurrentEmbeddedBlobCode() -> *const u8 {
        __atomic_base_const_u8_ptr_0::load(
            current_embedded_blob_code_.p() as *const __atomic_base_const_u8_ptr_0,
            memory_order_relaxed,
        )
    }

    // static
    pub unsafe fn CurrentEmbeddedBlobCodeSize() -> u32 {
        __atomic_base_u32_0::load(&raw const (*current_embedded_blob_code_size_.p()).base.base, memory_order_relaxed)
    }

    // static
    pub unsafe fn CurrentEmbeddedBlobData() -> *const u8 {
        __atomic_base_const_u8_ptr_0::load(
            current_embedded_blob_data_.p() as *const __atomic_base_const_u8_ptr_0,
            memory_order_relaxed,
        )
    }

    // static
    pub unsafe fn CurrentEmbeddedBlobDataSize() -> u32 {
        __atomic_base_u32_0::load(&raw const (*current_embedded_blob_data_size_.p()).base.base, memory_order_relaxed)
    }

    // static
    pub unsafe fn GetShortBuiltinsCallRegion() -> AddressRegion {
        // Update calculations below if the assert fails.
        if kMaxPCRelativeCodeRangeInMB == 0 {
            // Return empty region if pc-relative calls/jumps are not supported.
            return AddressRegion::new_usize(kNullAddress, 0);
        }
        let max_size: usize = usize::MAX;
        if kMaxPCRelativeCodeRangeInMB * MB as usize > max_size {
            // The whole addressable space is reachable with pc-relative calls/jumps.
            return AddressRegion::new_usize(kNullAddress, max_size);
        }
        let radius: usize = kMaxPCRelativeCodeRangeInMB * MB as usize;
        let embedded_blob_code_start = Self::CurrentEmbeddedBlobCode() as usize;
        if embedded_blob_code_start == kNullAddress {
            // Return empty region if there's no embedded blob.
            return AddressRegion::new_usize(kNullAddress, 0);
        }
        let embedded_blob_code_end: usize =
            embedded_blob_code_start.wrapping_add(Self::CurrentEmbeddedBlobCodeSize() as usize);
        let region_start: usize =
            if embedded_blob_code_end > radius { embedded_blob_code_end.wrapping_sub(radius) } else { 0 };
        let mut region_end: usize = embedded_blob_code_start.wrapping_add(radius);
        if region_end < embedded_blob_code_start {
            region_end = usize::MAX;
        }
        AddressRegion::new_usize(region_start, region_end.wrapping_sub(region_start))
    }

    pub unsafe fn HashIsolateForEmbeddedBlob(this: *mut Self) -> usize {
        let mut hash: usize = Isolate_HashIsolateForEmbeddedBlob_kSeed;
        // Hash static entries of the roots table.
        hash = hash_combine_usize_bool(hash, &true);
        hash = hash_combine_usize_i32(hash, &(root_index::kReadOnlyRootsCount as i32));
        let mut i: RootIndex = root_index::kFirstReadOnlyRoot;
        for ptr in rt::values(
            array_u32_1032::begin(StaticReadOnlyRootsPointerTable.p()).__i_,
            array_u32_1032::end(StaticReadOnlyRootsPointerTable.p()).__i_,
        ) {
            hash = hash_combine_u32_usize(ptr, &raw const hash);
            op_inc(&raw mut i);
        }
        // Hash data sections of builtin code objects.
        let mut builtin: Builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            let code = Builtins::code(Self::builtins(this), builtin);
            let code_ptr = code.base.address() as *mut u8;
            // These static asserts ensure we don't miss relevant fields. We don't hash
            // instruction_start, but other data fields must remain the same.
            // Hash Code::flags field ignoring the Code::IsDisabledBuiltinField bit.
            // This bit is set for certain builtins during RO heap deserialization
            // and thus might differ from the default state.
            let mut flags = Code::flags(code.op_arrow(), kRelaxedLoad);
            flags &= !BitField_bool_4_1::kMask;
            hash = hash_combine_usize_u32(hash, &raw const flags);
            // Proceed past the flags field.
            for j in Isolate_HashIsolateForEmbeddedBlob_kStartOffset..Code::kUnalignedSize as i32 {
                hash = hash_combine(hash, *code_ptr.offset(j as isize) as usize);
            }
            crate::src::builtins::builtins::op_inc(&raw mut builtin);
        }
        // The builtins constants table is also tightly tied to embedded builtins.
        hash = hash_combine_usize_u32(
            hash,
            SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*Heap::builtins_constants_table(&raw mut (*this).heap_).op_arrow()).base.base,
            )),
        );
        hash
    }
}

pub const Isolate_HashIsolateForEmbeddedBlob_kSeed: usize = 0;

// Proceed past the flags field.
pub const Isolate_HashIsolateForEmbeddedBlob_kStartOffset: i32 = Code::kInstructionSizeOffset as i32;

rt::thread_local! { pub static g_current_per_isolate_thread_data_: *mut Isolate_PerIsolateThreadData; }

rt::thread_local! { pub static g_current_isolate_: *mut Isolate; }

impl Isolate {
    // static
    pub unsafe fn SetCurrent(isolate: *mut Self) { *g_current_isolate_.p() = isolate; }
}

// A global counter for all generated Isolates, might overflow.
pub static isolate_counter: rt::Global<atomic_i32> = rt::Global::zeroed();

impl Isolate {
    pub unsafe fn FindOrAllocatePerThreadDataForThisThread(this: *mut Self) -> *mut Isolate_PerIsolateThreadData {
        let thread_id = ThreadId::Current();
        let mut per_thread: *mut Isolate_PerIsolateThreadData = std::ptr::null_mut::<Isolate_PerIsolateThreadData>();
        {
            let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).thread_data_table_mutex_));
            per_thread = Isolate_ThreadDataTable::Lookup(&raw mut (*this).thread_data_table_, thread_id);
            if per_thread.is_null() {
                if (*v8_flags.p()).adjust_os_scheduling_parameters.to_bool() {
                    OS::AdjustSchedulingParams();
                }
                per_thread = rt::new_at(
                    rt::operator_new(size_of::<Isolate_PerIsolateThreadData>()) as *mut Isolate_PerIsolateThreadData,
                    Isolate_PerIsolateThreadData::new(this, thread_id),
                );
                Isolate_ThreadDataTable::Insert(&raw mut (*this).thread_data_table_, per_thread);
            }
        }
        per_thread
    }

    pub unsafe fn DiscardPerThreadDataForThisThread(this: *mut Self) {
        let thread_id = ThreadId::TryGetCurrent();
        if thread_id.IsValid() {
            let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).thread_data_table_mutex_));
            let per_thread = Isolate_ThreadDataTable::Lookup(&raw mut (*this).thread_data_table_, thread_id);
            if !per_thread.is_null() {
                Isolate_ThreadDataTable::Remove(&raw mut (*this).thread_data_table_, per_thread);
            }
        }
    }

    pub unsafe fn FindPerThreadDataForThisThread(this: *mut Self) -> *mut Isolate_PerIsolateThreadData {
        let thread_id = ThreadId::Current();
        Self::FindPerThreadDataForThread(this, thread_id)
    }

    pub unsafe fn FindPerThreadDataForThread(
        this: *mut Self,
        thread_id: ThreadId,
    ) -> *mut Isolate_PerIsolateThreadData {
        let mut per_thread: *mut Isolate_PerIsolateThreadData = std::ptr::null_mut::<Isolate_PerIsolateThreadData>();
        {
            let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).thread_data_table_mutex_));
            per_thread = Isolate_ThreadDataTable::Lookup(&raw mut (*this).thread_data_table_, thread_id);
        }
        per_thread
    }

    pub unsafe fn InitializeOncePerProcess() { Heap::InitializeOncePerProcess(); }

    pub unsafe fn Iterate_i8_ptr(this: *mut Self, v: *mut RootVisitor, thread_storage: *mut i8) -> *mut i8 {
        let thread = thread_storage as *mut ThreadLocalTop;
        Self::Iterate_ThreadLocalTop_ptr(this, v, thread);
        // Normally, ThreadLocalTop::topmost_script_having_context_ is visited weakly
        // but in order to simplify handling of frozen threads we just clear it.
        // Otherwise, we'd need to traverse the thread_storage again just to find this
        // one field.
        (*thread).topmost_script_having_context_ = Tagged_Context::new();
        thread_storage.add(size_of::<ThreadLocalTop>())
    }

    pub unsafe fn IterateThread(this: *mut Self, v: *mut ThreadVisitor, t: *mut i8) {
        let thread = t as *mut ThreadLocalTop;
        ((**(v as *const *const ThreadVisitor_vtable)).VisitThread)(v, this, thread);
    }

    pub unsafe fn Iterate_ThreadLocalTop_ptr(this: *mut Self, v: *mut RootVisitor, thread: *mut ThreadLocalTop) {
        // Visit the roots from the top for a given thread.
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(
                &raw mut (*thread).exception_ as *mut TaggedImpl_1_usize,
            )),
        );
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(
                &raw mut (*thread).pending_message_ as *mut TaggedImpl_1_usize,
            )),
        );
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut (*thread).context_.base.base)),
        );
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(
                &raw mut (*thread).last_entered_context_.base.base,
            )),
        );
        let mut block = (*thread).try_catch_handler_;
        while !block.is_null() {
            // TODO(3770): Make TryCatch::exception_ an Address (and message_obj_ too).
            ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
                v,
                root::kStackRoots,
                std::ptr::null::<i8>(),
                rt::same_bytes(FullObjectSlot::new_usize(&raw mut (*block).exception_ as usize)),
            );
            ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
                v,
                root::kStackRoots,
                std::ptr::null::<i8>(),
                rt::same_bytes(FullObjectSlot::new_usize(&raw mut (*block).message_obj_ as usize)),
            );
            block = (*block).next_;
        }
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_usize(Self::continuation_preserved_embedder_data_address(this))),
        );
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(
                &raw mut (*Self::isolate_data(this)).active_suspender_.base.base,
            )),
        );
        // Iterate over pointers on native execution stack.
        let mut wasm_code_ref_scope = rt::room!(WasmCodeRefScope);
        WasmCodeRefScope::ctor(&raw mut wasm_code_ref_scope);
        let _wasm_code_ref_scope = rt::guard(&raw mut wasm_code_ref_scope);
        for stack in rt::each(
            vector_unique_ptr_StackMemory::begin(&raw mut (*this).wasm_stacks_).__i_,
            vector_unique_ptr_StackMemory::end(&raw mut (*this).wasm_stacks_).__i_,
        ) {
            StackMemory::Iterate((*stack).op_arrow(), v, this, thread);
        }
    }

    pub unsafe fn Iterate(this: *mut Self, v: *mut RootVisitor) {
        let current_t = Self::thread_local_top(this);
        Self::Iterate_ThreadLocalTop_ptr(this, v, current_t);
    }

    pub unsafe fn RegisterTryCatchHandler(this: *mut Self, that: *mut TryCatch) {
        (*Self::thread_local_top(this)).try_catch_handler_ = that;
    }

    pub unsafe fn UnregisterTryCatchHandler(this: *mut Self, that: *mut TryCatch) {
        (*Self::thread_local_top(this)).try_catch_handler_ = (*that).next_;
    }

    pub unsafe fn MarkTryCatchInternal(that: *mut TryCatch) { TryCatch::SetIsInternal(that, true); }

    pub unsafe fn IsInternalTryCatch(that: *mut TryCatch) -> bool { TryCatch::IsInternal(that) }

    pub unsafe fn StackTraceString(this: *mut Self) -> DirectHandle_String_ {
        if (*this).stack_trace_nesting_level_ == 0 {
            (*this).stack_trace_nesting_level_ = (*this).stack_trace_nesting_level_.wrapping_add(1);
            let mut allocator = HeapStringAllocator::new();
            let _allocator = rt::guard(&raw mut allocator);
            StringStream::ClearMentionedObjectCache(this);
            let mut accumulator =
                StringStream::new(&raw mut allocator as *mut StringAllocator, StringStream::kPrintObjectVerbose);
            (*this).incomplete_message_ = &raw mut accumulator;
            Self::PrintStack_StringStream_ptr(
                this,
                &raw mut accumulator,
                Self::kPrintStackVerbose,
                AllowAllocation::new(true),
            );
            let stack_trace = StringStream::ToString(&raw mut accumulator, this);
            (*this).incomplete_message_ = std::ptr::null_mut::<StringStream>();
            (*this).stack_trace_nesting_level_ = 0;
            stack_trace
        } else if (*this).stack_trace_nesting_level_ == 1 {
            (*this).stack_trace_nesting_level_ = (*this).stack_trace_nesting_level_.wrapping_add(1);
            OS::PrintError(c"\n\nAttempt to print stack while printing stack (double fault)\n".as_ptr(), rt::va!());
            OS::PrintError(c"If you are lucky you may find a partial stack dump on stdout.\n\n".as_ptr(), rt::va!());
            StringStream::OutputToStdOut((*this).incomplete_message_);
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                Self::factory(this) as *mut FactoryBase_Factory
            ))
        } else {
            OS::Abort()
        }
    }

    #[inline(never)]
    pub unsafe fn PushStackTraceAndDie(
        this: *mut Self,
        reason: *const i8,
        ptr1: *mut rt::c_void,
        ptr2: *mut rt::c_void,
        ptr3: *mut rt::c_void,
        ptr4: *mut rt::c_void,
        ptr5: *mut rt::c_void,
        ptr6: *mut rt::c_void,
    ) -> ! {
        if __atomic_base_bool_0::exchange(
            Isolate_PushStackTraceAndDie_recursive.p() as *mut __atomic_base_bool_0,
            true,
            memory_order_seq_cst,
        ) {
            Isolate_PushStackTraceAndDie_Lambda::call(&Isolate_PushStackTraceAndDie_Lambda { _empty: 0 });
            rt::unreachable();
        }
        rt::check!(
            LocalHeap::is_main_thread(LocalHeap::Current()),
            V8_Fatal,
            c"LocalHeap::Current()->is_main_thread()"
        );
        rt::large!(message, StackTraceFailureMessage);
        StackTraceFailureMessage::ctor(
            message,
            this,
            StackTraceFailureMessage::kIncludeStackTrace,
            initializer_list_void_ptr {
                __begin_: &[ptr1, ptr2, ptr3, ptr4, ptr5, ptr6] as *const [*mut rt::c_void; 6]
                    as *const *mut rt::c_void,
                __size_: 6,
            },
        );
        StackTraceFailureMessage::Print(message);
        // Print an error message similar to hitting V8_Fatal under
        // `v8::base::ControlledCrashesAreHarmless()`, for fuzzers / Clusterfuzz but
        // also humans investigating externally reported crashes.
        OS::PrintError(
            c"\n\n#\n# Safely terminating process due to hitting Isolate::PushStackTraceAndDie\n#\n".as_ptr(),
            rt::va!(),
        );
        // Give the embedder a chance to handle the fatal error.
        let callback = Self::exception_behavior(this);
        if callback.is_some() {
            rt::known(callback)(c"Isolate::PushStackTraceAndDie".as_ptr(), reason);
        }
        OS::Abort()
    }
}

pub static Isolate_PushStackTraceAndDie_recursive: rt::Global<atomic_bool> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate_PushStackTraceAndDie_Lambda {
    pub _empty: u8,
}

impl Isolate_PushStackTraceAndDie_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::debug_break();
        rt::trap();
    }
}

impl Isolate {
    #[inline(never)]
    pub unsafe fn PushParamsAndDie(
        this: *mut Self,
        reason: *const i8,
        ptr1: *mut rt::c_void,
        ptr2: *mut rt::c_void,
        ptr3: *mut rt::c_void,
        ptr4: *mut rt::c_void,
        ptr5: *mut rt::c_void,
        ptr6: *mut rt::c_void,
    ) -> ! {
        rt::large!(message, StackTraceFailureMessage);
        StackTraceFailureMessage::ctor(
            message,
            this,
            StackTraceFailureMessage::kDontIncludeStackTrace,
            initializer_list_void_ptr {
                __begin_: &[ptr1, ptr2, ptr3, ptr4, ptr5, ptr6] as *const [*mut rt::c_void; 6]
                    as *const *mut rt::c_void,
                __size_: 6,
            },
        );
        StackTraceFailureMessage::Print(message);
        // Print an error message similar to hitting V8_Fatal under
        // `v8::base::ControlledCrashesAreHarmless()`, for fuzzers / Clusterfuzz but
        // also humans investigating externally reported crashes.
        OS::PrintError(
            c"\n\n#\n# Safely terminating process due to hitting Isolate::PushParamsAndDie\n#\n".as_ptr(),
            rt::va!(),
        );
        // Give the embedder a chance to handle the fatal error.
        let callback = Self::exception_behavior(this);
        if callback.is_some() {
            rt::known(callback)(c"Isolate::PushParamsAndDie".as_ptr(), reason);
        }
        OS::Abort()
    }

    #[inline(never)]
    pub unsafe fn PushStackTraceAndContinue(
        this: *mut Self,
        ptr1: *mut rt::c_void,
        ptr2: *mut rt::c_void,
        ptr3: *mut rt::c_void,
        ptr4: *mut rt::c_void,
        ptr5: *mut rt::c_void,
        ptr6: *mut rt::c_void,
    ) {
        rt::large!(message, StackTraceFailureMessage);
        StackTraceFailureMessage::ctor(
            message,
            this,
            StackTraceFailureMessage::kIncludeStackTrace,
            initializer_list_void_ptr {
                __begin_: &[ptr1, ptr2, ptr3, ptr4, ptr5, ptr6] as *const [*mut rt::c_void; 6]
                    as *const *mut rt::c_void,
                __size_: 6,
            },
        );
        StackTraceFailureMessage::Print(message);
        let this_1 = V8::GetCurrentPlatform();
        ((**(this_1 as *const *const Platform_vtable)).DumpWithoutCrashing)(this_1);
    }

    #[inline(never)]
    pub unsafe fn PushParamsAndContinue(
        this: *mut Self,
        ptr1: *mut rt::c_void,
        ptr2: *mut rt::c_void,
        ptr3: *mut rt::c_void,
        ptr4: *mut rt::c_void,
        ptr5: *mut rt::c_void,
        ptr6: *mut rt::c_void,
    ) {
        rt::large!(message, StackTraceFailureMessage);
        StackTraceFailureMessage::ctor(
            message,
            this,
            StackTraceFailureMessage::kDontIncludeStackTrace,
            initializer_list_void_ptr {
                __begin_: &[ptr1, ptr2, ptr3, ptr4, ptr5, ptr6] as *const [*mut rt::c_void; 6]
                    as *const *mut rt::c_void,
                __size_: 6,
            },
        );
        StackTraceFailureMessage::Print(message);
        let this_1 = V8::GetCurrentPlatform();
        ((**(this_1 as *const *const Platform_vtable)).DumpWithoutCrashing)(this_1);
    }
}

impl StackTraceFailureMessage {
    #[inline(never)]
    pub unsafe fn Print(this: *mut Self) {
        // Print the details of this failure message object, including its own address
        // to force stack allocation.
        OS::PrintError(c"Stacktrace:\n    ptr0=%p\n    ptr1=%p\n    ptr2=%p\n    ptr3=%p\n    ptr4=%p\n    ptr5=%p\n    failure_message_object=%p\n%s".as_ptr(), rt::va!(rt::load_volatile(&raw mut (*this).ptrs_[0]) as *mut rt::c_void, rt::load_volatile(&raw mut (*this).ptrs_[1]) as *mut rt::c_void, rt::load_volatile(&raw mut (*this).ptrs_[2]) as *mut rt::c_void, rt::load_volatile(&raw mut (*this).ptrs_[3]) as *mut rt::c_void, rt::load_volatile(&raw mut (*this).ptrs_[4]) as *mut rt::c_void, rt::load_volatile(&raw mut (*this).ptrs_[5]) as *mut rt::c_void, this, &raw mut (*this).js_stack_trace_[0]));
    }

    pub unsafe fn ctor_usize_ptr(
        this: *mut Self,
        isolate: *mut Isolate,
        mode: StackTraceFailureMessage_StackTraceMode,
        ptrs: *const usize,
        ptrs_count: usize,
    ) {
        (*this).start_marker_ = Self::kStartMarker;
        (*this).isolate_ = isolate;
        (*this).ptrs_ = [0; 64];
        (*this).middle_marker_ = Self::kMiddleMarker;
        (*this).code_objects_ = [0; 4];
        (*this).js_stack_trace_ = [0; 32768];
        (*this).end_marker_ = Self::kEndMarker;
        let ptrs_size: usize = size_of::<[i8; 64]>().min(ptrs_count);
        copy_const_usize_ptr_usize_ptr(ptrs, ptrs.add(ptrs_size), &raw mut (*this).ptrs_[0]);
        if mode as i32 == Self::kIncludeStackTrace as i32 {
            // Write a stracktrace into the {js_stack_trace_} buffer.
            let buffer_length: usize = size_of::<[i8; 32768]>();
            let mut fixed =
                FixedStringAllocator::new(&raw mut (*this).js_stack_trace_[0], buffer_length.wrapping_sub(1) as u32);
            let mut accumulator =
                StringStream::new(&raw mut fixed as *mut StringAllocator, StringStream::kPrintObjectConcise);
            Isolate::PrintStack_StringStream_ptr(
                (*this).isolate_,
                &raw mut accumulator,
                Isolate::kPrintStackVerbose,
                AllowAllocation::new(false),
            );
            // Keeping a reference to the last code objects to increase likelihood that
            // they get included in the minidump.
            let code_objects_length: usize = size_of::<[i8; 4]>();
            let mut i: usize = 0;
            let mut it = rt::room!(StackFrameIterator);
            StackFrameIterator::ctor(&raw mut it, (*this).isolate_);
            while !StackFrameIteratorBase::done(&raw const it.base) && i < code_objects_length {
                let this_1 = StackFrameIterator::frame(&raw const it) as *const StackFrame;
                *(&raw mut (*this).code_objects_ as *mut usize).add({
                    let v_2 = i;
                    i = v_2.wrapping_add(1);
                    v_2
                }) = ((**(this_1 as *const *const StackFrame_vtable)).unchecked_code)(this_1).base.ptr();
                StackFrameIterator::Advance(&raw mut it);
            }
        }
    }
}

pub unsafe fn IsBuiltinFunction(isolate: *mut Isolate, object: Tagged_HeapObject, builtin: Builtin) -> bool {
    if !IsJSFunction_Tagged_HeapObject(object) {
        return false;
    }
    let function = Cast_JSFunction_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug());
    // Currently we have to use full pointer comparison here as builtin Code
    // objects are still inside the sandbox while runtime-generated Code objects
    // are in trusted space.
    JSFunction::code(function.op_arrow(), IsolateForSandbox::new_Isolate(isolate))
        .base
        .base
        .SafeEquals_1(Builtins::code(Isolate::builtins(isolate), builtin).base.base)
}

// Check if the function is one of the known async function or
// async generator fulfill handlers.
pub unsafe fn IsBuiltinAsyncFulfillHandler(isolate: *mut Isolate, object: Tagged_HeapObject) -> bool {
    IsBuiltinFunction(isolate, object, builtin::AsyncFunctionAwaitResolveClosure)
        || IsBuiltinFunction(isolate, object, builtin::AsyncGeneratorAwaitResolveClosure)
        || IsBuiltinFunction(isolate, object, builtin::AsyncGeneratorYieldWithAwaitResolveClosure)
}

// Check if the function is one of the known async function or
// async generator fulfill handlers.
pub unsafe fn IsBuiltinAsyncRejectHandler(isolate: *mut Isolate, object: Tagged_HeapObject) -> bool {
    IsBuiltinFunction(isolate, object, builtin::AsyncFunctionAwaitRejectClosure)
        || IsBuiltinFunction(isolate, object, builtin::AsyncGeneratorAwaitRejectClosure)
}

// Check if the function is one of the known builtin rejection handlers that
// rethrows the exception instead of catching it.
pub unsafe fn IsBuiltinForwardingRejectHandler(isolate: *mut Isolate, object: Tagged_HeapObject) -> bool {
    if IsBuiltinFunction(isolate, object, builtin::PromiseCatchFinally)
        || IsBuiltinFunction(isolate, object, builtin::AsyncFromSyncIteratorCloseSyncAndRethrow)
    {
        return true;
    }
    if IsBuiltinFunction(isolate, object, builtin::WasmReject) {
        return true;
    }
    false
}

pub unsafe fn TryGetAsyncGenerator(
    isolate: *mut Isolate,
    reaction: DirectHandle_PromiseReaction,
) -> MaybeHandle_JSGeneratorObject {
    let fulfill_handler = PromiseReaction::fulfill_handler(reaction.op_arrow().op_arrow().op_arrow()).base;
    if IsJSGeneratorObject_Tagged_HeapObject(fulfill_handler) {
        return MaybeHandle_JSGeneratorObject::new_JSGeneratorObject(handle_JSGeneratorObject(
            Cast_65ef(fulfill_handler, SourceLocation::CurrentIfDebug()),
            isolate,
        ));
    }
    // Check if the {reaction} has one of the known async function or
    // async generator continuations as its fulfill handler.
    if IsBuiltinAsyncFulfillHandler(isolate, fulfill_handler) {
        // Now peek into the handlers' AwaitContext to get to
        // the JSGeneratorObject for the async function.
        let context = JSFunction::context(
            Cast_JSFunction_HeapObject_Tagged(fulfill_handler, SourceLocation::CurrentIfDebug()).op_arrow(),
        );
        let generator_object = Handle_JSGeneratorObject::new_Tagged_JSGeneratorObject(
            Cast_65ef(Context::extension(context.op_arrow()), SourceLocation::CurrentIfDebug()),
            isolate,
        );
        return MaybeHandle_JSGeneratorObject::new_JSGeneratorObject(generator_object);
    }
    MaybeHandle_JSGeneratorObject::new()
}

pub unsafe fn TryGetWasmSuspender(
    isolate: *mut Isolate,
    handler: Tagged_HeapObject,
) -> MaybeDirectHandle_WasmSuspenderObject {
    // Check if the {handler} is WasmResume.
    if IsBuiltinFunction(isolate, handler, builtin::WasmResume) {
        // Now peek into the handlers' AwaitContext to get to
        // the JSGeneratorObject for the async function.
        let shared =
            JSFunction::shared(Cast_JSFunction_HeapObject_Tagged(handler, SourceLocation::CurrentIfDebug()).op_arrow());
        if SharedFunctionInfo::HasWasmResumeData(shared.op_arrow()) {
            return MaybeDirectHandle_WasmSuspenderObject::new_WasmSuspenderObject(direct_handle_WasmSuspenderObject(
                TrustedCast_b5fc(
                    WasmResumeData::trusted_suspender(
                        SharedFunctionInfo::wasm_resume_data(shared.op_arrow()).op_arrow(),
                        IsolateForSandbox::new_Isolate(isolate),
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ));
        }
    }
    MaybeDirectHandle_WasmSuspenderObject::new()
}

pub unsafe fn GetGeneratorBytecodeOffset(generator_object: DirectHandle_JSGeneratorObject) -> i32 {
    // The stored bytecode offset is relative to a different base than what
    // is used in the source position table, hence the subtraction.
    Smi::ToInt(JSGeneratorObject::input_or_debug_pos(generator_object.op_arrow().op_arrow().op_arrow()))
        .wrapping_sub(BytecodeArray::kHeaderSize - kHeapObjectTag)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallSiteBuilder {
    pub isolate_: *mut Isolate,
    pub mode_: FrameSkipMode,
    pub index_: u32,
    pub limit_: u32,
    pub caller_: Handle_Object,
    pub skip_next_frame_: bool,
    pub skipped_prev_frame_: bool,
    pub encountered_strict_function_: bool,
    pub elements_: Handle_FixedArray,
}

impl CallSiteBuilder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, mode: FrameSkipMode, limit: u32, caller: Handle_Object) {
        (*this).isolate_ = isolate;
        (*this).mode_ = mode;
        (*this).index_ = 0;
        (*this).limit_ = limit;
        (*this).caller_ = caller;
        (*this).skip_next_frame_ = mode as i32 != SKIP_NONE as i32;
        (*this).skipped_prev_frame_ = false;
        (*this).encountered_strict_function_ = false;
        (*this).elements_ = Handle_FixedArray::new();
        // Modern web applications are usually built with multiple layers of
        // framework and library code, and stack depth tends to be more than
        // a dozen frames, so we over-allocate a bit here to avoid growing
        // the elements array in the common case.
        (*this).elements_ = FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            CallSiteInfo::kCount.wrapping_mul((*this).limit_.min(64)),
            allocation_type::kYoung,
            AllocationHint::new(),
        );
    }

    #[inline]
    pub unsafe fn SetPrevFrameAsConstructCall(this: *mut Self) {
        if (*this).skipped_prev_frame_ {
            return;
        }
        let base_index = (*this).index_.wrapping_sub(1).wrapping_mul(CallSiteInfo::kCount) as i32;
        let flags = Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            (*this).elements_.op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            base_index.wrapping_add(CallSiteInfo::kFlags as i32) as u32,
        ));
        if (flags as u32 & CallSiteInfo::kIsWasm) != 0 {
            return;
        }
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            (*this).elements_.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            base_index.wrapping_add(CallSiteInfo::kFlags as i32) as u32,
            Smi::FromInt((flags as u32 | CallSiteInfo::kIsConstructor) as i32),
        );
    }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, summary: *const FrameSummary) -> bool {
        if Self::Full(this) {
            return false;
        }
        if FrameSummary::IsWasm(summary) {
            Self::AppendWasmFrame(this, FrameSummary::AsWasm(summary));
            return true;
        }
        if FrameSummary::IsWasmInlined(summary) {
            Self::AppendWasmInlinedFrame(this, FrameSummary::AsWasmInlined(summary));
            return true;
        }
        if FrameSummary::IsBuiltin(summary) {
            Self::AppendBuiltinFrame(this, FrameSummary::AsBuiltin(summary));
            return true;
        }
        Self::AppendJavaScriptFrame(this, FrameSummary::AsJavaScript(summary));
        true
    }

    #[inline]
    pub unsafe fn AppendAsyncFrame(this: *mut Self, generator_object: DirectHandle_JSGeneratorObject) {
        let function = DirectHandle_JSFunction::new_Tagged_JSFunction(
            JSGeneratorObject::function(generator_object.op_arrow().op_arrow().op_arrow()),
            (*this).isolate_,
        );
        if !Self::IsVisibleInStackTrace(this, function) {
            (*this).skipped_prev_frame_ = true;
            return;
        }
        let mut flags = CallSiteInfo::kIsAsync as i32;
        if Self::IsStrictFrame(this, function) {
            flags |= CallSiteInfo::kIsStrict as i32;
        }
        let receiver = DirectHandle_JSAny::new_Tagged_JSAny(
            JSGeneratorObject::receiver(generator_object.op_arrow().op_arrow().op_arrow()),
            (*this).isolate_,
        );
        let code = DirectHandle_BytecodeArray::new_Tagged_BytecodeArray(
            SharedFunctionInfo::GetBytecodeArray_Isolate(
                JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
                (*this).isolate_,
            ),
            (*this).isolate_,
        );
        let offset = GetGeneratorBytecodeOffset(generator_object);
        Self::AppendFrame(
            this,
            DirectHandle_9770::new_JSAny(receiver),
            DirectHandle_Union_Smi_JSFunction::new_JSFunction(function),
            DirectHandle_1ba2::new_BytecodeArray_DirectHandle_BytecodeArray(code),
            offset,
            flags,
        );
    }

    #[inline]
    pub unsafe fn AppendPromiseCombinatorFrame(
        this: *mut Self,
        element_function: DirectHandle_JSFunction,
        combinator: DirectHandle_JSFunction,
    ) {
        if !Self::IsVisibleInStackTrace(this, combinator) {
            (*this).skipped_prev_frame_ = true;
            return;
        }
        let flags = (CallSiteInfo::kIsAsync | CallSiteInfo::kIsSourcePositionComputed) as i32;
        let receiver = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Context::promise_function(
                JSFunction::native_context(combinator.op_arrow().op_arrow().op_arrow()).op_arrow() as *const Context,
            ),
            (*this).isolate_,
        );
        let code = DirectHandle_Code::new_Tagged_Code_Isolate_ptr(
            JSFunction::code(
                combinator.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate((*this).isolate_),
            ),
            (*this).isolate_,
        );
        // We store the offset of the promise into the element function's
        // hash field for element callbacks.
        let promise_index: i32 = Smi::ToInt(JSReceiver::GetIdentityHash(
            Cast_JSReceiver_6bbe(element_function, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
        ))
        .wrapping_sub(1);
        Self::AppendFrame(
            this,
            DirectHandle_9770::new_JSFunction(receiver),
            DirectHandle_Union_Smi_JSFunction::new_JSFunction(combinator),
            DirectHandle_1ba2::new_Code_DirectHandle_Code(code),
            promise_index,
            flags,
        );
    }

    #[inline]
    pub unsafe fn AppendJavaScriptFrame(this: *mut Self, summary: *const FrameSummary_JavaScriptFrameSummary) {
        // Filter out internal frames that we do not want to show.
        if !Self::IsVisibleInStackTrace(
            this,
            DirectHandle_JSFunction::new_JSFunction(FrameSummary_JavaScriptFrameSummary::function(summary)),
        ) {
            (*this).skipped_prev_frame_ = true;
            return;
        }
        let mut flags: i32 = 0;
        let function = DirectHandle_JSFunction::new_JSFunction(FrameSummary_JavaScriptFrameSummary::function(summary));
        if Self::IsStrictFrame(this, function) {
            flags |= CallSiteInfo::kIsStrict as i32;
        }
        if FrameSummary_JavaScriptFrameSummary::is_constructor(summary) {
            flags |= CallSiteInfo::kIsConstructor as i32;
        }
        Self::AppendFrame(
            this,
            DirectHandle_9770::new_2ef1(Cast_fc44(
                FrameSummary_JavaScriptFrameSummary::receiver(summary),
                SourceLocation::CurrentIfDebug(),
            )),
            DirectHandle_Union_Smi_JSFunction::new_JSFunction(function),
            DirectHandle_1ba2::new_Union_Code_BytecodeArray(handle_Union_Code_BytecodeArray(
                AbstractCode::ToUnionType(
                    FrameSummary_JavaScriptFrameSummary::abstract_code(summary).op_arrow().op_arrow(),
                ),
                (*this).isolate_,
            )),
            FrameSummary_JavaScriptFrameSummary::code_offset(summary),
            flags,
        );
    }

    #[inline]
    pub unsafe fn AppendWasmFrame(this: *mut Self, summary: *const FrameSummary_WasmFrameSummary) {
        if WasmCode::kind(FrameSummary_WasmFrameSummary::code(summary)) as i32 != WasmCode::kWasmFunction as i32 {
            return;
        }
        let instance = FrameSummary_WasmFrameSummary::wasm_instance(summary);
        let flags = CallSiteInfo::kIsWasm as i32;
        let code = DirectHandle_Undefined::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
            (*this).isolate_,
        )
            as *mut FactoryBase_Factory));
        Self::AppendFrame(
            this,
            DirectHandle_9770::new_WasmInstanceObject(instance),
            DirectHandle_Union_Smi_JSFunction::new_Smi(direct_handle_Smi(
                Smi::FromInt(FrameSummary_WasmFrameSummary::function_index(summary) as i32),
                (*this).isolate_,
            )),
            DirectHandle_1ba2::new_Undefined_DirectHandle_Undefined(code),
            FrameSummary_WasmFrameSummary::code_offset(summary),
            flags,
        );
    }

    #[inline]
    pub unsafe fn AppendWasmInlinedFrame(this: *mut Self, summary: *const FrameSummary_WasmInlinedFrameSummary) {
        let code = DirectHandle_Undefined::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
            (*this).isolate_,
        )
            as *mut FactoryBase_Factory));
        let flags = CallSiteInfo::kIsWasm as i32;
        Self::AppendFrame(
            this,
            DirectHandle_9770::new_WasmInstanceObject(FrameSummary_WasmInlinedFrameSummary::wasm_instance(summary)),
            DirectHandle_Union_Smi_JSFunction::new_Smi(direct_handle_Smi(
                Smi::FromInt(FrameSummary_WasmInlinedFrameSummary::function_index(summary) as i32),
                (*this).isolate_,
            )),
            DirectHandle_1ba2::new_Undefined_DirectHandle_Undefined(code),
            FrameSummary_WasmInlinedFrameSummary::code_offset(summary),
            flags,
        );
    }

    #[inline]
    pub unsafe fn AppendBuiltinFrame(this: *mut Self, summary: *const FrameSummary_BuiltinFrameSummary) {
        let builtin: Builtin = (*summary).builtin();
        let code = DirectHandle_Code::new_Code(Builtins::code_handle(Isolate::builtins((*this).isolate_), builtin));
        let function = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(builtin), (*this).isolate_);
        let flags = CallSiteInfo::kIsBuiltin as i32;
        Self::AppendFrame(
            this,
            DirectHandle_9770::new_2ef1(Cast_fc44(
                FrameSummary_BuiltinFrameSummary::receiver(summary),
                SourceLocation::CurrentIfDebug(),
            )),
            DirectHandle_Union_Smi_JSFunction::new_Smi(function),
            DirectHandle_1ba2::new_Code_DirectHandle_Code(code),
            (*summary).code_offset(),
            flags,
        );
    }

    #[inline]
    pub unsafe fn Full(this: *mut Self) -> bool { (*this).index_ >= (*this).limit_ }

    #[inline]
    pub unsafe fn Build(this: *mut Self) -> Handle_FixedArray {
        FixedArray::RightTrimOrEmpty_Handle(
            (*this).isolate_,
            (*this).elements_,
            CallSiteInfo::kCount.wrapping_mul((*this).index_),
        )
    }

    // Poison stack frames below the first strict mode frame.
    // The stack trace API should not expose receivers and function
    // objects on frames deeper than the top-most one with a strict mode
    // function.
    #[inline]
    pub unsafe fn IsStrictFrame(this: *mut Self, function: DirectHandle_JSFunction) -> bool {
        if !(*this).encountered_strict_function_ {
            (*this).encountered_strict_function_ = is_strict(SharedFunctionInfo::language_mode(
                JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
            )) || SharedFunctionInfo::IsApiFunction(
                JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
            );
        }
        (*this).encountered_strict_function_
    }

    // Determines whether the given stack frame should be displayed in a stack
    // trace.
    #[inline]
    pub unsafe fn IsVisibleInStackTrace(this: *mut Self, function: DirectHandle_JSFunction) -> bool {
        Self::ShouldIncludeFrame(this, function)
            && Self::IsNotHidden(this, function)
            && NativeContext::HasSameSecurityTokenAs(
                JSFunction::native_context(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
                Isolate::raw_native_context((*this).isolate_),
            )
    }

    // This mechanism excludes a number of uninteresting frames from the stack
    // trace. This can be be the first frame (which will be a builtin-exit frame
    // for the error constructor builtin) or every frame until encountering a
    // user-specified function.
    #[inline]
    pub unsafe fn ShouldIncludeFrame(this: *mut Self, function: DirectHandle_JSFunction) -> bool {
        match (*this).mode_ {
            SKIP_NONE => return true,
            SKIP_FIRST => {
                if !(*this).skip_next_frame_ {
                    return true;
                }
                (*this).skip_next_frame_ = false;
                return false;
            }
            SKIP_UNTIL_SEEN => {
                if (*this).skip_next_frame_
                    && function.op_deref().base.base.op_eq_1_usize((*this).caller_.op_deref().base)
                {
                    (*this).skip_next_frame_ = false;
                    return false;
                }
                return !(*this).skip_next_frame_;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn IsNotHidden(this: *mut Self, function: DirectHandle_JSFunction) -> bool {
        // TODO(szuend): Remove this check once the flag is enabled
        //               by default.
        if !(*v8_flags.p()).experimental_stack_trace_frames.to_bool()
            && SharedFunctionInfo::IsApiFunction(
                JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
            )
        {
            return false;
        }
        // Functions defined not in user scripts are not visible unless directly
        // exposed, in which case the native flag is set.
        // The --builtins-in-stack-traces command line flag allows including
        // internal call sites in the stack trace for debugging purposes.
        if !(*v8_flags.p()).builtins_in_stack_traces.to_bool()
            && !SharedFunctionInfo::IsUserJavaScript(
                JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
            )
        {
            return SharedFunctionInfo::native(
                JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ) || SharedFunctionInfo::IsApiFunction(
                JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
            );
        }
        true
    }

    // Store a deferred entry for a baseline frame.
    // Stores the Code + raw PC offset; bytecode offset resolution
    // happens lazily in ExpandDeferredFrames().
    #[inline]
    pub unsafe fn AppendDeferredFrame(this: *mut Self, frame: *mut JavaScriptFrame, deferred_flag: i32) -> bool {
        if Self::Full(this) {
            return false;
        }
        let function =
            DirectHandle_JSFunction::new_Tagged_JSFunction(JavaScriptFrame::function(frame), (*this).isolate_);
        if !Self::IsVisibleInStackTrace(this, function) {
            (*this).skipped_prev_frame_ = true;
            return true;
        }
        let mut flags = deferred_flag;
        if Self::IsStrictFrame(this, function) {
            flags |= CallSiteInfo::kIsStrict as i32;
        }
        if JavaScriptFrame::IsConstructor(frame) {
            flags |= CallSiteInfo::kIsConstructor as i32;
        }
        let code = StackFrame::LookupCode(frame as *const StackFrame);
        let pc_offset =
            StackFrame::pc(frame as *const StackFrame).wrapping_sub(Code::instruction_start(code.op_arrow())) as i32;
        Self::AppendFrame(
            this,
            DirectHandle_9770::new_2ef1(Cast_fc44(
                handle_Object(
                    CommonFrameWithJSLinkage::receiver(frame as *const CommonFrameWithJSLinkage),
                    (*this).isolate_,
                ),
                SourceLocation::CurrentIfDebug(),
            )),
            DirectHandle_Union_Smi_JSFunction::new_JSFunction(function),
            DirectHandle_1ba2::new_Code(handle_Code(code, (*this).isolate_)),
            pc_offset,
            flags,
        );
        true
    }

    #[inline]
    pub unsafe fn AppendFrame(
        this: *mut Self,
        mut receiver_or_instance: DirectHandle_9770,
        function: DirectHandle_Union_Smi_JSFunction,
        code_obj: DirectHandle_1ba2,
        offset: i32,
        flags: i32,
    ) {
        if IsTdzHole(receiver_or_instance.op_deref().base) {
            // TODO(jgruber): Fix all cases in which frames give us a hole value
            // (e.g. the receiver in RegExp constructor frames).
            receiver_or_instance = DirectHandle_9770::new_Undefined(FactoryBase_Factory::undefined_value(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
            ));
        }
        let base_index = (*this).index_.wrapping_mul(CallSiteInfo::kCount) as i32;
        // Set the last field first and grow the array if needed.
        (*this).elements_ = FixedArray::SetAndGrow_Handle(
            (*this).isolate_,
            (*this).elements_,
            base_index.wrapping_add(CallSiteInfo::kFlags as i32) as u32,
            Smi::FromInt(flags),
        );
        TaggedArrayBase_FixedArray_Object::set(
            (*this).elements_.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            base_index.wrapping_add(CallSiteInfo::kReceiver as i32) as u32,
            receiver_or_instance.op_deref().base,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::set(
            (*this).elements_.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            base_index.wrapping_add(CallSiteInfo::kFunction as i32) as u32,
            function.op_deref().base,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        let mut code = DirectHandle_Code::new();
        if TryCast_Code_30ca(code_obj, &raw mut code) {
            TaggedArrayBase_FixedArray_Object::set(
                (*this).elements_.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                base_index.wrapping_add(CallSiteInfo::kCode as i32) as u32,
                Tagged_Object::new_TaggedImpl_1_usize(Code::wrapper(code.op_arrow().op_arrow().op_arrow()).base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        } else {
            let mut bytecode = DirectHandle_BytecodeArray::new();
            if TryCast_BytecodeArray_6141(code_obj, &raw mut bytecode) {
                TaggedArrayBase_FixedArray_Object::set(
                    (*this).elements_.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    base_index.wrapping_add(CallSiteInfo::kCode as i32) as u32,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        BytecodeArray::wrapper(bytecode.op_arrow().op_arrow().op_arrow()).base.base,
                    ),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
            } else {
                TaggedArrayBase_FixedArray_Object::set(
                    (*this).elements_.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    base_index.wrapping_add(CallSiteInfo::kCode as i32) as u32,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        FactoryBase_Factory::undefined_value(
                            Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
            }
        }
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            (*this).elements_.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            base_index.wrapping_add(CallSiteInfo::kOffset as i32) as u32,
            Smi::FromInt(offset),
        );
        (*this).index_ = (*this).index_.wrapping_add(1);
        (*this).skipped_prev_frame_ = false;
    }
}

pub unsafe fn CaptureAsyncStackTrace_DirectHandle_JSPromise(
    isolate: *mut Isolate,
    mut promise: DirectHandle_JSPromise,
    builder: *mut CallSiteBuilder,
) {
    while !CallSiteBuilder::Full(builder) {
        // Check that the {promise} is not settled.
        if JSPromise::status(promise.op_arrow().op_arrow().op_arrow()) as i32 != Promise::kPending as i32 {
            return;
        }
        // Check that we have exactly one PromiseReaction on the {promise}.
        if !IsPromiseReaction(JSPromise::reactions(promise.op_arrow().op_arrow().op_arrow())) {
            return;
        }
        let reaction = DirectHandle_PromiseReaction::new(
            Cast_PromiseReaction_Object_Tagged(
                JSPromise::reactions(promise.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        if !IsSmi_Tagged_Object(PromiseReaction::next(reaction.op_arrow().op_arrow().op_arrow()).base) {
            return;
        }
        let mut generator_object = Handle_JSGeneratorObject::new();
        if TryGetAsyncGenerator(isolate, reaction).ToHandle_JSGeneratorObject(&raw mut generator_object) {
            rt::check!(
                JSGeneratorObject::is_suspended(generator_object.op_arrow().op_arrow()),
                V8_Fatal,
                c"generator_object->is_suspended()"
            );
            // Append async frame corresponding to the {generator_object}.
            CallSiteBuilder::AppendAsyncFrame(
                builder,
                DirectHandle_JSGeneratorObject::new_JSGeneratorObject(generator_object),
            );
            // Try to continue from here.
            if IsJSAsyncFunctionObject(generator_object.op_deref().base) {
                let async_function_object = Cast_cc4e(generator_object, SourceLocation::CurrentIfDebug());
                promise = direct_handle_JSPromise(
                    JSAsyncFunctionObject::promise(async_function_object.op_arrow().op_arrow()),
                    isolate,
                );
            } else {
                let async_generator_object = Cast_23c6(generator_object, SourceLocation::CurrentIfDebug());
                if IsUndefined_Tagged_HeapObject(
                    JSAsyncGeneratorObject::queue(async_generator_object.op_arrow().op_arrow()).base,
                ) {
                    return;
                }
                let async_generator_request = DirectHandle_AsyncGeneratorRequest::new(
                    Cast_2f25(
                        JSAsyncGeneratorObject::queue(async_generator_object.op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                promise = direct_handle_JSPromise(
                    Cast_JSPromise_JSPromise_Tagged(
                        AsyncGeneratorRequest::promise(async_generator_request.op_arrow().op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
            }
        } else if IsBuiltinFunction(
            isolate,
            PromiseReaction::fulfill_handler(reaction.op_arrow().op_arrow().op_arrow()).base,
            builtin::PromiseAllResolveElementClosure,
        ) {
            let function = DirectHandle_JSFunction::new_Tagged_JSFunction(
                Cast_JSFunction_5224(
                    PromiseReaction::fulfill_handler(reaction.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
                JSFunction::context(function.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            let combinator = DirectHandle_JSFunction::new_Tagged_JSFunction(
                Context::promise_all(
                    Context::native_context(context.op_arrow().op_arrow().op_arrow()).op_arrow() as *const Context
                ),
                isolate,
            );
            CallSiteBuilder::AppendPromiseCombinatorFrame(builder, function, combinator);
            if IsNativeContext_Tagged_HeapObject(context.op_deref().base) {
                // NativeContext is used as a marker that the closure was already
                // called. We can't access the reject element context any more.
                return;
            }
            // Now peek into the Promise.all() resolve element context to
            // find the promise capability that's being resolved when all
            // the concurrent promises resolve.
            let index = PromiseBuiltins::kPromiseAllResolveElementCapabilitySlot as i32;
            let capability = DirectHandle_PromiseCapability::new(
                Cast_PromiseCapability_Object_Tagged(
                    Context::GetNoCell(context.op_arrow().op_arrow().op_arrow(), index),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            if !IsJSPromise_Tagged_HeapObject(
                PromiseCapability::promise(capability.op_arrow().op_arrow().op_arrow()).base,
            ) {
                return;
            }
            promise = direct_handle_JSPromise(
                Cast_JSPromise_737f(
                    PromiseCapability::promise(capability.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
        } else if IsBuiltinFunction(
            isolate,
            PromiseReaction::fulfill_handler(reaction.op_arrow().op_arrow().op_arrow()).base,
            builtin::PromiseAllSettledResolveElementClosure,
        ) {
            let function = DirectHandle_JSFunction::new_Tagged_JSFunction(
                Cast_JSFunction_5224(
                    PromiseReaction::fulfill_handler(reaction.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
                JSFunction::context(function.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            let combinator = DirectHandle_JSFunction::new_Tagged_JSFunction(
                Context::promise_all_settled(
                    Context::native_context(context.op_arrow().op_arrow().op_arrow()).op_arrow() as *const Context,
                ),
                isolate,
            );
            CallSiteBuilder::AppendPromiseCombinatorFrame(builder, function, combinator);
            if IsNativeContext_Tagged_HeapObject(context.op_deref().base) {
                // NativeContext is used as a marker that the closure was already
                // called. We can't access the reject element context any more.
                return;
            }
            // Now peek into the Promise.allSettled() resolve element context to
            // find the promise capability that's being resolved when all
            // the concurrent promises resolve.
            let index = PromiseBuiltins::kPromiseAllResolveElementCapabilitySlot as i32;
            let capability = DirectHandle_PromiseCapability::new(
                Cast_PromiseCapability_Object_Tagged(
                    Context::GetNoCell(context.op_arrow().op_arrow().op_arrow(), index),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            if !IsJSPromise_Tagged_HeapObject(
                PromiseCapability::promise(capability.op_arrow().op_arrow().op_arrow()).base,
            ) {
                return;
            }
            promise = direct_handle_JSPromise(
                Cast_JSPromise_737f(
                    PromiseCapability::promise(capability.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
        } else if IsBuiltinFunction(
            isolate,
            PromiseReaction::reject_handler(reaction.op_arrow().op_arrow().op_arrow()).base,
            builtin::PromiseAnyRejectElementClosure,
        ) {
            let function = DirectHandle_JSFunction::new_Tagged_JSFunction(
                Cast_JSFunction_5224(
                    PromiseReaction::reject_handler(reaction.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
                JSFunction::context(function.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            let combinator = DirectHandle_JSFunction::new_Tagged_JSFunction(
                Context::promise_any(
                    Context::native_context(context.op_arrow().op_arrow().op_arrow()).op_arrow() as *const Context
                ),
                isolate,
            );
            CallSiteBuilder::AppendPromiseCombinatorFrame(builder, function, combinator);
            if IsNativeContext_Tagged_HeapObject(context.op_deref().base) {
                // NativeContext is used as a marker that the closure was already
                // called. We can't access the reject element context any more.
                return;
            }
            // Now peek into the Promise.any() reject element context to
            // find the promise capability that's being resolved when any of
            // the concurrent promises resolve.
            let index = PromiseBuiltins::kPromiseAnyRejectElementCapabilitySlot as i32;
            let capability = DirectHandle_PromiseCapability::new(
                Cast_PromiseCapability_Object_Tagged(
                    Context::GetNoCell(context.op_arrow().op_arrow().op_arrow(), index),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            if !IsJSPromise_Tagged_HeapObject(
                PromiseCapability::promise(capability.op_arrow().op_arrow().op_arrow()).base,
            ) {
                return;
            }
            promise = direct_handle_JSPromise(
                Cast_JSPromise_737f(
                    PromiseCapability::promise(capability.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
        } else if IsBuiltinFunction(
            isolate,
            PromiseReaction::fulfill_handler(reaction.op_arrow().op_arrow().op_arrow()).base,
            builtin::PromiseCapabilityDefaultResolve,
        ) {
            let function = DirectHandle_JSFunction::new_Tagged_JSFunction(
                Cast_JSFunction_5224(
                    PromiseReaction::fulfill_handler(reaction.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
                JSFunction::context(function.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            let promise_or_undefined = Context::GetNoCell(
                context.op_arrow().op_arrow().op_arrow(),
                PromiseBuiltins::kPromiseIfNotResolvedSlot as i32,
            );
            if !TryCast_JSPromise_Object_DirectHandle(
                direct_handle_Object(promise_or_undefined, isolate),
                &raw mut promise,
            ) {
                return;
            }
        } else {
            let mut suspender = DirectHandle_WasmSuspenderObject::new();
            if TryGetWasmSuspender(
                isolate,
                PromiseReaction::fulfill_handler(reaction.op_arrow().op_arrow().op_arrow()).base,
            )
            .ToHandle_WasmSuspenderObject(&raw mut suspender)
            {
                let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                    &raw mut no_sandbox_access,
                    c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                );
                let _cmp = CmpNEImpl_StackMemory_ptr_mutrtcvoid(
                    WasmSuspenderObject::stack(suspender.op_arrow().op_arrow().op_arrow()),
                    std::ptr::null_mut::<rt::c_void>(),
                );
                rt::check!(_cmp, V8_Fatal, c"suspender->stack() != nullptr");
                let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                    &raw mut no_sandbox_access,
                    c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                );
                let _cmp = CmpEQImpl_StackState_StackState(
                    (*StackMemory::jmpbuf(WasmSuspenderObject::stack(suspender.op_arrow().op_arrow().op_arrow())))
                        .state,
                    JumpBuffer::Suspended,
                );
                rt::check!(_cmp, V8_Fatal, c"suspender->stack()->jmpbuf()->state == wasm::JumpBuffer::Suspended");
                {
                    let mut it = rt::room!(StackFrameIterator);
                    StackFrameIterator::ctor_StackMemory_ptr(
                        &raw mut it,
                        isolate,
                        WasmSuspenderObject::stack(suspender.op_arrow().op_arrow().op_arrow()),
                    );
                    while !StackFrameIteratorBase::done(&raw const it.base) {
                        let frame = StackFrameIterator::frame(&raw const it);
                        if StackFrame::is_wasm(frame) {
                            rt::large!(summaries, FrameSummaries);
                            let this_1 = CommonFrame::cast(frame) as *const CommonFrame;
                            ((**(this_1 as *const *const CommonFrame_vtable)).Summarize)(
                                summaries,
                                this_1,
                                rt::same_bytes(AllowAllocation::new(true)),
                            );
                            let _summaries = rt::guard(summaries);
                            let range_1 = Reversed_SmallVector_FrameSummary_3(&raw mut (*summaries).frames);
                            let mut begin_1: reverse_iterator_FrameSummary_ptr = range_1.begin();
                            let end_1: reverse_iterator_FrameSummary_ptr = range_1.end();
                            while op_ne_FrameSummary_ptr_ac80(begin_1, end_1) {
                                'next: {
                                    let summary: *mut FrameSummary = begin_1.op_deref();
                                    if !NativeContext::HasSameSecurityTokenAs(
                                        FrameSummary::native_context(summary).op_arrow().op_arrow().op_arrow(),
                                        Isolate::raw_native_context(isolate),
                                    ) {
                                        break 'next;
                                    }
                                    if !CallSiteBuilder::Visit(builder, summary) {
                                        return;
                                    }
                                }
                                reverse_iterator_FrameSummary_ptr::op_inc(&raw mut begin_1);
                            }
                        }
                        StackFrameIterator::Advance(&raw mut it);
                    }
                }
                let promise_obj = Tagged_Object::new_TaggedImpl_1_usize(
                    WasmSuspenderObject::promise(suspender.op_arrow().op_arrow().op_arrow()).base.base,
                );
                if IsJSPromise(promise_obj) {
                    promise = direct_handle_JSPromise(
                        Cast_JSPromise_Object_Tagged(promise_obj, SourceLocation::CurrentIfDebug()),
                        isolate,
                    );
                } else {
                    return;
                }
            } else {
                // We have some generic promise chain here, so try to
                // continue with the chained promise on the reaction
                // (only works for native promise chains).
                let promise_or_capability = Handle_HeapObject::new_Tagged_HeapObject_Isolate_ptr(
                    PromiseReaction::promise_or_capability(reaction.op_arrow().op_arrow().op_arrow()).base,
                    isolate,
                );
                if IsJSPromise_Tagged_HeapObject(promise_or_capability.op_deref()) {
                    promise = DirectHandle_JSPromise::new_JSPromise(Cast_JSPromise_HeapObject_Handle(
                        promise_or_capability,
                        SourceLocation::CurrentIfDebug(),
                    ));
                } else if IsPromiseCapability_Tagged_HeapObject(promise_or_capability.op_deref()) {
                    let capability = Cast_b2ff(promise_or_capability, SourceLocation::CurrentIfDebug());
                    if !IsJSPromise_Tagged_HeapObject(PromiseCapability::promise(capability.op_arrow().op_arrow()).base)
                    {
                        return;
                    }
                    promise = direct_handle_JSPromise(
                        Cast_JSPromise_737f(
                            PromiseCapability::promise(capability.op_arrow().op_arrow()),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    );
                } else {
                    rt::check!(
                        IsUndefined_Tagged_HeapObject(promise_or_capability.op_deref()),
                        V8_Fatal,
                        c"IsUndefined(*promise_or_capability)"
                    );
                    return;
                }
            }
        }
    }
}

pub unsafe fn TryGetCurrentTaskPromise(isolate: *mut Isolate) -> MaybeDirectHandle_JSPromise {
    let current_microtask = Handle_Object::new_HeapObject(Factory::current_microtask(Isolate::factory(isolate)));
    if IsPromiseReactionJobTask(current_microtask.op_deref()) {
        let promise_reaction_job_task = Cast_f40d(current_microtask, SourceLocation::CurrentIfDebug());
        // Check if the {reaction} has one of the known async function or
        // async generator continuations as its fulfill handler.
        let mut generator_object = Tagged_JSGeneratorObject::new();
        if IsJSGeneratorObject_Tagged_HeapObject(
            PromiseReactionJobTask::handler(promise_reaction_job_task.op_arrow().op_arrow()).base,
        ) {
            generator_object = Cast_0c53(
                PromiseReactionJobTask::handler(promise_reaction_job_task.op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
        } else if IsBuiltinAsyncFulfillHandler(
            isolate,
            PromiseReactionJobTask::handler(promise_reaction_job_task.op_arrow().op_arrow()).base,
        ) || IsBuiltinAsyncRejectHandler(
            isolate,
            PromiseReactionJobTask::handler(promise_reaction_job_task.op_arrow().op_arrow()).base,
        ) {
            // Now peek into the handlers' AwaitContext to get to
            // the JSGeneratorObject for the async function.
            let context = JSFunction::context(
                Cast_JSFunction_ef8e(
                    PromiseReactionJobTask::handler(promise_reaction_job_task.op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
            generator_object = Cast_65ef(Context::extension(context.op_arrow()), SourceLocation::CurrentIfDebug());
        }
        if !generator_object.base.is_null() {
            if JSGeneratorObject::is_executing(generator_object.op_arrow()) {
                if IsJSAsyncFunctionObject(generator_object.base) {
                    let async_function_object = Cast_3da2(generator_object, SourceLocation::CurrentIfDebug());
                    let promise = DirectHandle_JSPromise::new_Tagged_JSPromise(
                        JSAsyncFunctionObject::promise(async_function_object.op_arrow()),
                        isolate,
                    );
                    return MaybeDirectHandle_JSPromise::new_JSPromise(promise);
                } else {
                    let async_generator_object = Cast_3497(generator_object, SourceLocation::CurrentIfDebug());
                    let queue = Tagged_Object::new_TaggedImpl_1_usize(
                        JSAsyncGeneratorObject::queue(async_generator_object.op_arrow()).base.base,
                    );
                    if !IsUndefined(queue) {
                        let async_generator_request = Cast_c845(queue, SourceLocation::CurrentIfDebug());
                        let promise = DirectHandle_JSPromise::new_Tagged_JSPromise(
                            Cast_JSPromise_JSPromise_Tagged(
                                AsyncGeneratorRequest::promise(async_generator_request.op_arrow()),
                                SourceLocation::CurrentIfDebug(),
                            ),
                            isolate,
                        );
                        return MaybeDirectHandle_JSPromise::new_JSPromise(promise);
                    }
                }
            }
        } else {
            let mut suspender = DirectHandle_WasmSuspenderObject::new();
            if TryGetWasmSuspender(
                isolate,
                PromiseReactionJobTask::handler(promise_reaction_job_task.op_arrow().op_arrow()).base,
            )
            .ToHandle_WasmSuspenderObject(&raw mut suspender)
            {
                // The {promise_reaction_job_task} belongs to a suspended Wasm stack
                return MaybeDirectHandle_JSPromise::new_JSPromise(direct_handle_JSPromise(
                    Cast_JSPromise_9add(
                        WasmSuspenderObject::promise(suspender.op_arrow().op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ));
            }
            // The {promise_reaction_job_task} doesn't belong to an await (or
            // yield inside an async generator) or a suspended Wasm stack,
            // but we might still be able to find an async frame if we follow
            // along the chain of promises on the {promise_reaction_job_task}.
            let promise_or_capability = DirectHandle_HeapObject::new_Tagged_HeapObject_Isolate_ptr(
                PromiseReactionJobTask::promise_or_capability(promise_reaction_job_task.op_arrow().op_arrow()).base,
                isolate,
            );
            if IsJSPromise_Tagged_HeapObject(promise_or_capability.op_deref()) {
                let promise = Cast_JSPromise_660c(promise_or_capability, SourceLocation::CurrentIfDebug());
                return MaybeDirectHandle_JSPromise::new_JSPromise(promise);
            }
        }
    } else if IsPromiseResolveThenableJobTask(current_microtask.op_deref()) {
        let promise_resolve_thenable_job_task = Cast_4e3e(current_microtask, SourceLocation::CurrentIfDebug());
        let promise = DirectHandle_JSPromise::new_Tagged_JSPromise(
            PromiseResolveThenableJobTask::promise_to_resolve(promise_resolve_thenable_job_task.op_arrow().op_arrow()),
            isolate,
        );
        return MaybeDirectHandle_JSPromise::new_JSPromise(promise);
    } else if IsAsyncResumeTask(current_microtask.op_deref()) {
        let async_resume_task = Cast_AsyncResumeTask_Object_Handle(current_microtask, SourceLocation::CurrentIfDebug());
        let mut generator_object = AsyncResumeTask::generator(async_resume_task.op_arrow().op_arrow());
        if JSGeneratorObject::is_executing(generator_object.op_arrow()) {
            let kind = AsyncResumeTask::kind(async_resume_task.op_arrow().op_arrow());
            if kind == AsyncResumeTask::kAsyncFunctionAwait as i32 {
                let async_function_object = Cast_3da2(generator_object, SourceLocation::CurrentIfDebug());
                let promise = DirectHandle_JSPromise::new_Tagged_JSPromise(
                    JSAsyncFunctionObject::promise(async_function_object.op_arrow()),
                    isolate,
                );
                return MaybeDirectHandle_JSPromise::new_JSPromise(promise);
            } else {
                let async_generator_object = Cast_3497(generator_object, SourceLocation::CurrentIfDebug());
                let queue = Tagged_Object::new_TaggedImpl_1_usize(
                    JSAsyncGeneratorObject::queue(async_generator_object.op_arrow()).base.base,
                );
                // The queue may legitimately be empty here. The kYield dispatch calls
                // AsyncGeneratorResolve (which pops the yield request) followed by
                // AsyncGeneratorResumeNext, which may immediately resume the generator
                // with a subsequent queued throw/return. That resumed execution pops
                // its own request via AsyncGeneratorReject/Resolve before RejectPromise
                // triggers this stack capture. V8 has no separate ~draining-queue~
                // state (spec sec-asyncgeneratorstart), so is_executing() remains true
                // throughout; the empty queue is the tell that we're in that phase.
                if IsUndefined(queue) {
                    return MaybeDirectHandle_JSPromise::new();
                }
                let async_generator_request = Cast_c845(queue, SourceLocation::CurrentIfDebug());
                let promise = DirectHandle_JSPromise::new_Tagged_JSPromise(
                    Cast_JSPromise_JSPromise_Tagged(
                        AsyncGeneratorRequest::promise(async_generator_request.op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                return MaybeDirectHandle_JSPromise::new_JSPromise(promise);
            }
        }
    }
    MaybeDirectHandle_JSPromise::new()
}

pub unsafe fn CaptureAsyncStackTrace(isolate: *mut Isolate, builder: *mut CallSiteBuilder) {
    let mut promise = DirectHandle_JSPromise::new();
    if TryGetCurrentTaskPromise(isolate).ToHandle_JSPromise(&raw mut promise) {
        CaptureAsyncStackTrace_DirectHandle_JSPromise(isolate, promise, builder);
    }
}

// Summarize a single frame and pass each logical frame to the visitor.
pub unsafe fn VisitStack_CurrentScriptDataStackVisitor(
    isolate: *mut Isolate,
    visitor: *mut CurrentScriptDataStackVisitor,
    options: StackTrace_StackTraceOptions,
    allow_allocation: AllowAllocation,
) {
    let mut no_js = rt::room!(DisallowJavascriptExecution);
    DisallowJavascriptExecution::ctor_Isolate_ptr(&raw mut no_js, isolate);
    let _no_js = rt::guard(&raw mut no_js);
    {
        let mut it = rt::room!(StackFrameIterator);
        StackFrameIterator::ctor(&raw mut it, isolate);
        while !StackFrameIteratorBase::done(&raw const it.base) {
            let frame = StackFrameIterator::frame(&raw const it);
            match ((**(frame as *const *const StackFrame_vtable)).type_)(frame) {
                StackFrame::BASELINE
                | StackFrame::API_CALLBACK_EXIT
                | StackFrame::API_CONSTRUCT_EXIT
                | StackFrame::BUILTIN_EXIT
                | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION
                | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH
                | StackFrame::TURBOFAN_JS
                | StackFrame::MAGLEV
                | StackFrame::INTERPRETED
                | StackFrame::BUILTIN
                | StackFrame::STUB
                | StackFrame::WASM => {
                    // A standard frame may include many summarized frames (due to
                    // inlining).
                    rt::large!(summaries, FrameSummaries);
                    let this_1 = CommonFrame::cast(frame) as *const CommonFrame;
                    ((**(this_1 as *const *const CommonFrame_vtable)).Summarize)(
                        summaries,
                        this_1,
                        rt::same_bytes(allow_allocation),
                    );
                    let _summaries = rt::guard(summaries);
                    let range_1 = Reversed_SmallVector_FrameSummary_3(&raw mut (*summaries).frames);
                    let mut begin_1: reverse_iterator_FrameSummary_ptr = range_1.begin();
                    let end_1: reverse_iterator_FrameSummary_ptr = range_1.end();
                    while op_ne_FrameSummary_ptr_ac80(begin_1, end_1) {
                        'next: {
                            let summary: *mut FrameSummary = begin_1.op_deref();
                            // Skip frames from other origins when asked to do so.
                            if (options as i32 & StackTrace::kExposeFramesAcrossSecurityOrigins as i32) == 0
                                && !NativeContext::HasSameSecurityTokenAs(
                                    FrameSummary::native_context(summary).op_arrow().op_arrow().op_arrow(),
                                    Isolate::raw_native_context(isolate),
                                )
                            {
                                break 'next;
                            }
                            if !CurrentScriptDataStackVisitor::Visit(visitor, summary) {
                                return;
                            }
                        }
                        reverse_iterator_FrameSummary_ptr::op_inc(&raw mut begin_1);
                    }
                }
                _ => {}
            }
            StackFrameIterator::Advance(&raw mut it);
        }
    }
}

pub unsafe fn VisitStack_CurrentScriptIdStackVisitor(
    isolate: *mut Isolate,
    visitor: *mut CurrentScriptIdStackVisitor,
    options: StackTrace_StackTraceOptions,
    allow_allocation: AllowAllocation,
) {
    let mut no_js = rt::room!(DisallowJavascriptExecution);
    DisallowJavascriptExecution::ctor_Isolate_ptr(&raw mut no_js, isolate);
    let _no_js = rt::guard(&raw mut no_js);
    {
        let mut it = rt::room!(StackFrameIterator);
        StackFrameIterator::ctor(&raw mut it, isolate);
        while !StackFrameIteratorBase::done(&raw const it.base) {
            let frame = StackFrameIterator::frame(&raw const it);
            match ((**(frame as *const *const StackFrame_vtable)).type_)(frame) {
                StackFrame::BASELINE
                | StackFrame::API_CALLBACK_EXIT
                | StackFrame::API_CONSTRUCT_EXIT
                | StackFrame::BUILTIN_EXIT
                | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION
                | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH
                | StackFrame::TURBOFAN_JS
                | StackFrame::MAGLEV
                | StackFrame::INTERPRETED
                | StackFrame::BUILTIN
                | StackFrame::STUB
                | StackFrame::WASM => {
                    // A standard frame may include many summarized frames (due to
                    // inlining).
                    rt::large!(summaries, FrameSummaries);
                    let this_1 = CommonFrame::cast(frame) as *const CommonFrame;
                    ((**(this_1 as *const *const CommonFrame_vtable)).Summarize)(
                        summaries,
                        this_1,
                        rt::same_bytes(allow_allocation),
                    );
                    let _summaries = rt::guard(summaries);
                    let range_1 = Reversed_SmallVector_FrameSummary_3(&raw mut (*summaries).frames);
                    let mut begin_1: reverse_iterator_FrameSummary_ptr = range_1.begin();
                    let end_1: reverse_iterator_FrameSummary_ptr = range_1.end();
                    while op_ne_FrameSummary_ptr_ac80(begin_1, end_1) {
                        'next: {
                            let summary: *mut FrameSummary = begin_1.op_deref();
                            // Skip frames from other origins when asked to do so.
                            if (options as i32 & StackTrace::kExposeFramesAcrossSecurityOrigins as i32) == 0
                                && !NativeContext::HasSameSecurityTokenAs(
                                    FrameSummary::native_context(summary).op_arrow().op_arrow().op_arrow(),
                                    Isolate::raw_native_context(isolate),
                                )
                            {
                                break 'next;
                            }
                            if !CurrentScriptIdStackVisitor::Visit(visitor, summary) {
                                return;
                            }
                        }
                        reverse_iterator_FrameSummary_ptr::op_inc(&raw mut begin_1);
                    }
                }
                _ => {}
            }
            StackFrameIterator::Advance(&raw mut it);
        }
    }
}

pub unsafe fn VisitStack_20df(
    isolate: *mut Isolate,
    visitor: *mut CurrentScriptIdsAndContextsStackVisitor,
    options: StackTrace_StackTraceOptions,
    allow_allocation: AllowAllocation,
) {
    let mut no_js = rt::room!(DisallowJavascriptExecution);
    DisallowJavascriptExecution::ctor_Isolate_ptr(&raw mut no_js, isolate);
    let _no_js = rt::guard(&raw mut no_js);
    {
        let mut it = rt::room!(StackFrameIterator);
        StackFrameIterator::ctor(&raw mut it, isolate);
        while !StackFrameIteratorBase::done(&raw const it.base) {
            let frame = StackFrameIterator::frame(&raw const it);
            match ((**(frame as *const *const StackFrame_vtable)).type_)(frame) {
                StackFrame::BASELINE
                | StackFrame::API_CALLBACK_EXIT
                | StackFrame::API_CONSTRUCT_EXIT
                | StackFrame::BUILTIN_EXIT
                | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION
                | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH
                | StackFrame::TURBOFAN_JS
                | StackFrame::MAGLEV
                | StackFrame::INTERPRETED
                | StackFrame::BUILTIN
                | StackFrame::STUB
                | StackFrame::WASM => {
                    // A standard frame may include many summarized frames (due to
                    // inlining).
                    rt::large!(summaries, FrameSummaries);
                    let this_1 = CommonFrame::cast(frame) as *const CommonFrame;
                    ((**(this_1 as *const *const CommonFrame_vtable)).Summarize)(
                        summaries,
                        this_1,
                        rt::same_bytes(allow_allocation),
                    );
                    let _summaries = rt::guard(summaries);
                    let range_1 = Reversed_SmallVector_FrameSummary_3(&raw mut (*summaries).frames);
                    let mut begin_1: reverse_iterator_FrameSummary_ptr = range_1.begin();
                    let end_1: reverse_iterator_FrameSummary_ptr = range_1.end();
                    while op_ne_FrameSummary_ptr_ac80(begin_1, end_1) {
                        'next: {
                            let summary: *mut FrameSummary = begin_1.op_deref();
                            // Skip frames from other origins when asked to do so.
                            if (options as i32 & StackTrace::kExposeFramesAcrossSecurityOrigins as i32) == 0
                                && !NativeContext::HasSameSecurityTokenAs(
                                    FrameSummary::native_context(summary).op_arrow().op_arrow().op_arrow(),
                                    Isolate::raw_native_context(isolate),
                                )
                            {
                                break 'next;
                            }
                            if !CurrentScriptIdsAndContextsStackVisitor::Visit(visitor, summary) {
                                return;
                            }
                        }
                        reverse_iterator_FrameSummary_ptr::op_inc(&raw mut begin_1);
                    }
                }
                _ => {}
            }
            StackFrameIterator::Advance(&raw mut it);
        }
    }
}

pub unsafe fn VisitStack_CurrentScriptNameStackVisitor(
    isolate: *mut Isolate,
    visitor: *mut CurrentScriptNameStackVisitor,
    options: StackTrace_StackTraceOptions,
    allow_allocation: AllowAllocation,
) {
    let mut no_js = rt::room!(DisallowJavascriptExecution);
    DisallowJavascriptExecution::ctor_Isolate_ptr(&raw mut no_js, isolate);
    let _no_js = rt::guard(&raw mut no_js);
    {
        let mut it = rt::room!(StackFrameIterator);
        StackFrameIterator::ctor(&raw mut it, isolate);
        while !StackFrameIteratorBase::done(&raw const it.base) {
            let frame = StackFrameIterator::frame(&raw const it);
            match ((**(frame as *const *const StackFrame_vtable)).type_)(frame) {
                StackFrame::BASELINE
                | StackFrame::API_CALLBACK_EXIT
                | StackFrame::API_CONSTRUCT_EXIT
                | StackFrame::BUILTIN_EXIT
                | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION
                | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH
                | StackFrame::TURBOFAN_JS
                | StackFrame::MAGLEV
                | StackFrame::INTERPRETED
                | StackFrame::BUILTIN
                | StackFrame::STUB
                | StackFrame::WASM => {
                    // A standard frame may include many summarized frames (due to
                    // inlining).
                    rt::large!(summaries, FrameSummaries);
                    let this_1 = CommonFrame::cast(frame) as *const CommonFrame;
                    ((**(this_1 as *const *const CommonFrame_vtable)).Summarize)(
                        summaries,
                        this_1,
                        rt::same_bytes(allow_allocation),
                    );
                    let _summaries = rt::guard(summaries);
                    let range_1 = Reversed_SmallVector_FrameSummary_3(&raw mut (*summaries).frames);
                    let mut begin_1: reverse_iterator_FrameSummary_ptr = range_1.begin();
                    let end_1: reverse_iterator_FrameSummary_ptr = range_1.end();
                    while op_ne_FrameSummary_ptr_ac80(begin_1, end_1) {
                        'next: {
                            let summary: *mut FrameSummary = begin_1.op_deref();
                            // Skip frames from other origins when asked to do so.
                            if (options as i32 & StackTrace::kExposeFramesAcrossSecurityOrigins as i32) == 0
                                && !NativeContext::HasSameSecurityTokenAs(
                                    FrameSummary::native_context(summary).op_arrow().op_arrow().op_arrow(),
                                    Isolate::raw_native_context(isolate),
                                )
                            {
                                break 'next;
                            }
                            if !CurrentScriptNameStackVisitor::Visit(visitor, summary) {
                                return;
                            }
                        }
                        reverse_iterator_FrameSummary_ptr::op_inc(&raw mut begin_1);
                    }
                }
                _ => {}
            }
            StackFrameIterator::Advance(&raw mut it);
        }
    }
}

pub unsafe fn VisitStack_CurrentScriptStackVisitor(
    isolate: *mut Isolate,
    visitor: *mut CurrentScriptStackVisitor,
    options: StackTrace_StackTraceOptions,
    allow_allocation: AllowAllocation,
) {
    let mut no_js = rt::room!(DisallowJavascriptExecution);
    DisallowJavascriptExecution::ctor_Isolate_ptr(&raw mut no_js, isolate);
    let _no_js = rt::guard(&raw mut no_js);
    {
        let mut it = rt::room!(StackFrameIterator);
        StackFrameIterator::ctor(&raw mut it, isolate);
        while !StackFrameIteratorBase::done(&raw const it.base) {
            let frame = StackFrameIterator::frame(&raw const it);
            match ((**(frame as *const *const StackFrame_vtable)).type_)(frame) {
                StackFrame::BASELINE
                | StackFrame::API_CALLBACK_EXIT
                | StackFrame::API_CONSTRUCT_EXIT
                | StackFrame::BUILTIN_EXIT
                | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION
                | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH
                | StackFrame::TURBOFAN_JS
                | StackFrame::MAGLEV
                | StackFrame::INTERPRETED
                | StackFrame::BUILTIN
                | StackFrame::STUB
                | StackFrame::WASM => {
                    // A standard frame may include many summarized frames (due to
                    // inlining).
                    rt::large!(summaries, FrameSummaries);
                    let this_1 = CommonFrame::cast(frame) as *const CommonFrame;
                    ((**(this_1 as *const *const CommonFrame_vtable)).Summarize)(
                        summaries,
                        this_1,
                        rt::same_bytes(allow_allocation),
                    );
                    let _summaries = rt::guard(summaries);
                    let range_1 = Reversed_SmallVector_FrameSummary_3(&raw mut (*summaries).frames);
                    let mut begin_1: reverse_iterator_FrameSummary_ptr = range_1.begin();
                    let end_1: reverse_iterator_FrameSummary_ptr = range_1.end();
                    while op_ne_FrameSummary_ptr_ac80(begin_1, end_1) {
                        'next: {
                            let summary: *mut FrameSummary = begin_1.op_deref();
                            // Skip frames from other origins when asked to do so.
                            if (options as i32 & StackTrace::kExposeFramesAcrossSecurityOrigins as i32) == 0
                                && !NativeContext::HasSameSecurityTokenAs(
                                    FrameSummary::native_context(summary).op_arrow().op_arrow().op_arrow(),
                                    Isolate::raw_native_context(isolate),
                                )
                            {
                                break 'next;
                            }
                            if !CurrentScriptStackVisitor::Visit(visitor, summary) {
                                return;
                            }
                        }
                        reverse_iterator_FrameSummary_ptr::op_inc(&raw mut begin_1);
                    }
                }
                _ => {}
            }
            StackFrameIterator::Advance(&raw mut it);
        }
    }
}

pub unsafe fn VisitStack_MinimalStackPrinter(
    isolate: *mut Isolate,
    visitor: *mut MinimalStackPrinter,
    options: StackTrace_StackTraceOptions,
    allow_allocation: AllowAllocation,
) {
    let mut no_js = rt::room!(DisallowJavascriptExecution);
    DisallowJavascriptExecution::ctor_Isolate_ptr(&raw mut no_js, isolate);
    let _no_js = rt::guard(&raw mut no_js);
    {
        let mut it = rt::room!(StackFrameIterator);
        StackFrameIterator::ctor(&raw mut it, isolate);
        while !StackFrameIteratorBase::done(&raw const it.base) {
            let frame = StackFrameIterator::frame(&raw const it);
            match ((**(frame as *const *const StackFrame_vtable)).type_)(frame) {
                StackFrame::BASELINE
                | StackFrame::API_CALLBACK_EXIT
                | StackFrame::API_CONSTRUCT_EXIT
                | StackFrame::BUILTIN_EXIT
                | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION
                | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH
                | StackFrame::TURBOFAN_JS
                | StackFrame::MAGLEV
                | StackFrame::INTERPRETED
                | StackFrame::BUILTIN
                | StackFrame::STUB
                | StackFrame::WASM => {
                    // A standard frame may include many summarized frames (due to
                    // inlining).
                    rt::large!(summaries, FrameSummaries);
                    let this_1 = CommonFrame::cast(frame) as *const CommonFrame;
                    ((**(this_1 as *const *const CommonFrame_vtable)).Summarize)(
                        summaries,
                        this_1,
                        rt::same_bytes(allow_allocation),
                    );
                    let _summaries = rt::guard(summaries);
                    let range_1 = Reversed_SmallVector_FrameSummary_3(&raw mut (*summaries).frames);
                    let mut begin_1: reverse_iterator_FrameSummary_ptr = range_1.begin();
                    let end_1: reverse_iterator_FrameSummary_ptr = range_1.end();
                    while op_ne_FrameSummary_ptr_ac80(begin_1, end_1) {
                        'next: {
                            let summary: *mut FrameSummary = begin_1.op_deref();
                            // Skip frames from other origins when asked to do so.
                            if (options as i32 & StackTrace::kExposeFramesAcrossSecurityOrigins as i32) == 0
                                && !NativeContext::HasSameSecurityTokenAs(
                                    FrameSummary::native_context(summary).op_arrow().op_arrow().op_arrow(),
                                    Isolate::raw_native_context(isolate),
                                )
                            {
                                break 'next;
                            }
                            if !MinimalStackPrinter::Visit(visitor, summary) {
                                return;
                            }
                        }
                        reverse_iterator_FrameSummary_ptr::op_inc(&raw mut begin_1);
                    }
                }
                _ => {}
            }
            StackFrameIterator::Advance(&raw mut it);
        }
    }
}

pub unsafe fn VisitStack_StackFrameBuilder(
    isolate: *mut Isolate,
    visitor: *mut StackFrameBuilder,
    options: StackTrace_StackTraceOptions,
    allow_allocation: AllowAllocation,
) {
    let mut no_js = rt::room!(DisallowJavascriptExecution);
    DisallowJavascriptExecution::ctor_Isolate_ptr(&raw mut no_js, isolate);
    let _no_js = rt::guard(&raw mut no_js);
    {
        let mut it = rt::room!(StackFrameIterator);
        StackFrameIterator::ctor(&raw mut it, isolate);
        while !StackFrameIteratorBase::done(&raw const it.base) {
            let frame = StackFrameIterator::frame(&raw const it);
            match ((**(frame as *const *const StackFrame_vtable)).type_)(frame) {
                StackFrame::BASELINE
                | StackFrame::API_CALLBACK_EXIT
                | StackFrame::API_CONSTRUCT_EXIT
                | StackFrame::BUILTIN_EXIT
                | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION
                | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH
                | StackFrame::TURBOFAN_JS
                | StackFrame::MAGLEV
                | StackFrame::INTERPRETED
                | StackFrame::BUILTIN
                | StackFrame::STUB
                | StackFrame::WASM => {
                    // A standard frame may include many summarized frames (due to
                    // inlining).
                    rt::large!(summaries, FrameSummaries);
                    let this_1 = CommonFrame::cast(frame) as *const CommonFrame;
                    ((**(this_1 as *const *const CommonFrame_vtable)).Summarize)(
                        summaries,
                        this_1,
                        rt::same_bytes(allow_allocation),
                    );
                    let _summaries = rt::guard(summaries);
                    let range_1 = Reversed_SmallVector_FrameSummary_3(&raw mut (*summaries).frames);
                    let mut begin_1: reverse_iterator_FrameSummary_ptr = range_1.begin();
                    let end_1: reverse_iterator_FrameSummary_ptr = range_1.end();
                    while op_ne_FrameSummary_ptr_ac80(begin_1, end_1) {
                        'next: {
                            let summary: *mut FrameSummary = begin_1.op_deref();
                            // Skip frames from other origins when asked to do so.
                            if (options as i32 & StackTrace::kExposeFramesAcrossSecurityOrigins as i32) == 0
                                && !NativeContext::HasSameSecurityTokenAs(
                                    FrameSummary::native_context(summary).op_arrow().op_arrow().op_arrow(),
                                    Isolate::raw_native_context(isolate),
                                )
                            {
                                break 'next;
                            }
                            if !StackFrameBuilder::Visit(visitor, summary) {
                                return;
                            }
                        }
                        reverse_iterator_FrameSummary_ptr::op_inc(&raw mut begin_1);
                    }
                }
                _ => {}
            }
            StackFrameIterator::Advance(&raw mut it);
        }
    }
}

// Specialized stack walk for CallSiteBuilder, handling deferred baseline
// frames and the construct-call flag on the previous frame.
pub unsafe fn VisitStack_ForCallSiteBuilder(isolate: *mut Isolate, visitor: *mut CallSiteBuilder) {
    let mut no_js = rt::room!(DisallowJavascriptExecution);
    DisallowJavascriptExecution::ctor_Isolate_ptr(&raw mut no_js, isolate);
    let _no_js = rt::guard(&raw mut no_js);
    // Track whether the last physical frame produced any visited summarized
    // frames. Used to correctly attribute construct-call flags.
    let mut skipped_last_frame: bool = true;
    {
        let mut it = rt::room!(StackFrameIterator);
        StackFrameIterator::ctor(&raw mut it, isolate);
        while !StackFrameIteratorBase::done(&raw const it.base) {
            let frame = StackFrameIterator::frame(&raw const it);
            match ((**(frame as *const *const StackFrame_vtable)).type_)(frame) {
                StackFrame::BASELINE => {
                    // Baseline frames are captured as deferred entries so they can be
                    // expanded later without blocking the stack capture path.
                    if !CallSiteBuilder::AppendDeferredFrame(
                        visitor,
                        JavaScriptFrame::cast(frame),
                        CallSiteInfo::kIsDeferredBaselineFrame as i32,
                    ) {
                        return;
                    }
                    // Visibility (incl. security origin) is tracked by skipped_prev_frame_
                    // in AppendDeferredFrame; count this frame as appended so the caller's
                    // inlined construct stub can still flag it.
                    skipped_last_frame = false;
                }
                StackFrame::API_CALLBACK_EXIT
                | StackFrame::API_CONSTRUCT_EXIT
                | StackFrame::BUILTIN_EXIT
                | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION
                | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH
                | StackFrame::TURBOFAN_JS
                | StackFrame::MAGLEV
                | StackFrame::INTERPRETED
                | StackFrame::BUILTIN
                | StackFrame::STUB
                | StackFrame::WASM => {
                    // A standard frame may include many summarized frames (due to
                    // inlining).
                    rt::large!(summaries, FrameSummaries);
                    let this_1 = CommonFrame::cast(frame) as *const CommonFrame;
                    ((**(this_1 as *const *const CommonFrame_vtable)).Summarize)(
                        summaries,
                        this_1,
                        rt::same_bytes(AllowAllocation::new(true)),
                    );
                    let _summaries = rt::guard(summaries);
                    if (*summaries).top_frame_is_construct_call && !skipped_last_frame {
                        CallSiteBuilder::SetPrevFrameAsConstructCall(visitor);
                    }
                    skipped_last_frame = true;
                    let range_1 = Reversed_SmallVector_FrameSummary_3(&raw mut (*summaries).frames);
                    let mut begin_1: reverse_iterator_FrameSummary_ptr = range_1.begin();
                    let end_1: reverse_iterator_FrameSummary_ptr = range_1.end();
                    while op_ne_FrameSummary_ptr_ac80(begin_1, end_1) {
                        'next: {
                            let summary: *mut FrameSummary = begin_1.op_deref();
                            // CaptureSimpleStackTrace uses kDetailed, which does not expose
                            // frames across security origins.
                            if !NativeContext::HasSameSecurityTokenAs(
                                FrameSummary::native_context(summary).op_arrow().op_arrow().op_arrow(),
                                Isolate::raw_native_context(isolate),
                            ) {
                                break 'next;
                            }
                            if !CallSiteBuilder::Visit(visitor, summary) {
                                return;
                            }
                            skipped_last_frame = false;
                        }
                        reverse_iterator_FrameSummary_ptr::op_inc(&raw mut begin_1);
                    }
                }
                _ => {}
            }
            StackFrameIterator::Advance(&raw mut it);
        }
    }
}

pub unsafe fn CaptureSimpleStackTrace(
    isolate: *mut Isolate,
    limit: i32,
    mode: FrameSkipMode,
    caller: Handle_Object,
) -> Handle_FixedArray {
    let mut code_ref_scope = rt::room!(WasmCodeRefScope);
    WasmCodeRefScope::ctor(&raw mut code_ref_scope);
    let _code_ref_scope = rt::guard(&raw mut code_ref_scope);
    let mut builder = rt::room!(CallSiteBuilder);
    CallSiteBuilder::ctor(&raw mut builder, isolate, mode, limit as u32, caller);
    VisitStack_ForCallSiteBuilder(isolate, &raw mut builder);
    // If --async-stack-traces are enabled and the "current microtask" is a
    // PromiseReactionJobTask, we try to enrich the stack trace with async
    // frames.
    if (*v8_flags.p()).async_stack_traces.to_bool() {
        CaptureAsyncStackTrace(isolate, &raw mut builder);
    }
    let stack_trace = CallSiteBuilder::Build(&raw mut builder);
    stack_trace
}

pub unsafe fn GetDetailedStackTraceFromCallSiteInfos(
    isolate: *mut Isolate,
    mut raw_data_for_call_site_infos: DirectHandle_FixedArray,
    limit: u32,
) -> DirectHandle_StackTraceInfo {
    let expanded = CallSiteInfo::ExpandDeferredFrames(
        isolate,
        handle_FixedArray(raw_data_for_call_site_infos.op_deref(), isolate),
    );
    raw_data_for_call_site_infos = DirectHandle_FixedArray::new_FixedArray(expanded);
    let call_site_infos_len: u32 = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*raw_data_for_call_site_infos.op_arrow().op_arrow().op_arrow()).base.base,
    )) / CallSiteInfo::kCount;
    let mut frames = FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        limit.min(call_site_infos_len),
        allocation_type::kYoung,
        AllocationHint::new(),
    );
    let mut index: u32 = 0;
    let mut i: u32 = 0;
    'outer: while i < call_site_infos_len && index < limit {
        'next: {
            let call_site_info = CallSiteInfo::ConstructFromRawData(isolate, raw_data_for_call_site_infos, i as i32);
            if CallSiteInfo::IsAsync(call_site_info.op_arrow().op_arrow().op_arrow()) {
                break 'outer;
            }
            let mut script = DirectHandle_Script::new();
            if !CallSiteInfo::GetScript_Isolate_ptr(isolate, call_site_info).ToHandle_Script(&raw mut script)
                || !Script::IsSubjectToDebugging(script.op_arrow().op_arrow().op_arrow())
            {
                break 'next;
            }
            let stack_frame_info = Factory::NewStackFrameInfo(
                Isolate::factory(isolate),
                DirectHandle_Union_SharedFunctionInfo_Script::new_Script_DirectHandle_Script(script),
                CallSiteInfo::GetSourcePosition(call_site_info),
                CallSiteInfo::GetFunctionDebugName(call_site_info),
                IsConstructor_Tagged_HeapObject(call_site_info.op_deref().base),
            );
            TaggedArrayBase_FixedArray_Object::set(
                frames.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                index,
                Tagged_Object::new_TaggedImpl_1_usize(stack_frame_info.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            index = index.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    frames = FixedArray::RightTrimOrEmpty_Handle(isolate, frames, index);
    DirectHandle_StackTraceInfo::new_StackTraceInfo(Factory::NewStackTraceInfo(
        Isolate::factory(isolate),
        DirectHandle_FixedArray::new_FixedArray(frames),
    ))
}

impl Isolate {
    pub unsafe fn CaptureAndSetErrorStack(
        this: *mut Self,
        error_object: DirectHandle_JSObject,
        mode: FrameSkipMode,
        caller: Handle_Object,
    ) -> MaybeDirectHandle_JSObject {
        let mut call_site_infos_or_formatted_stack = Handle_Union_Undefined_FixedArray::new_Undefined(
            FactoryBase_Factory::undefined_value(Self::factory(this) as *mut FactoryBase_Factory),
        );
        // Capture the "simple stack trace" for the error.stack property,
        // which can be disabled by setting Error.stackTraceLimit to a non
        // number value or simply deleting the property. If the inspector
        // is active, and requests more stack frames than the JavaScript
        // program itself, we collect up to the maximum.
        let mut stack_trace_limit: i32 = 0;
        if Self::GetStackTraceLimit(this, this, &raw mut stack_trace_limit) {
            let mut limit = stack_trace_limit;
            if (*this).capture_stack_trace_for_uncaught_exceptions_
                && ((*this).stack_trace_for_uncaught_exceptions_options_ as i32
                    & StackTrace::kExposeFramesAcrossSecurityOrigins as i32)
                    == 0
            {
                // Collect up to the maximum of what the JavaScript program and
                // the inspector want. There's a special case here where the API
                // can ask the stack traces to also include cross-origin frames,
                // in which case we collect a separate trace below. Note that
                // the inspector doesn't use this option, so we could as well
                // just deprecate this in the future.
                if limit < (*this).stack_trace_for_uncaught_exceptions_frame_limit_ {
                    limit = (*this).stack_trace_for_uncaught_exceptions_frame_limit_;
                }
            }
            call_site_infos_or_formatted_stack =
                Handle_Union_Undefined_FixedArray::new_FixedArray(CaptureSimpleStackTrace(this, limit, mode, caller));
        }
        let mut error_stack = DirectHandle_Object::new_Union_Undefined_FixedArray(call_site_infos_or_formatted_stack);
        // Next is the inspector part: Depending on whether we got a "simple
        // stack trace" above and whether that's usable (meaning the API
        // didn't request to include cross-origin frames), we remember the
        // cap for the stack trace (either a positive limit indicating that
        // the Error.stackTraceLimit value was below what was requested via
        // the API, or a negative limit to indicate the opposite), or we
        // collect a "detailed stack trace" eagerly and stash that away.
        if (*this).capture_stack_trace_for_uncaught_exceptions_ {
            let mut stack_trace = DirectHandle_StackTraceInfo::new();
            if IsUndefined_Tagged_HeapObject(call_site_infos_or_formatted_stack.op_deref().base)
                || ((*this).stack_trace_for_uncaught_exceptions_options_ as i32
                    & StackTrace::kExposeFramesAcrossSecurityOrigins as i32)
                    != 0
            {
                stack_trace = Self::CaptureDetailedStackTrace(
                    this,
                    (*this).stack_trace_for_uncaught_exceptions_frame_limit_,
                    (*this).stack_trace_for_uncaught_exceptions_options_,
                );
            } else {
                let raw_data_for_call_site_infos =
                    Cast_FixedArray_5c84(call_site_infos_or_formatted_stack, SourceLocation::CurrentIfDebug());
                stack_trace = GetDetailedStackTraceFromCallSiteInfos(
                    this,
                    DirectHandle_FixedArray::new_FixedArray(raw_data_for_call_site_infos),
                    (*this).stack_trace_for_uncaught_exceptions_frame_limit_ as u32,
                );
                // Compare in frames rather than raw slots to avoid overflowing for
                // large Error.stackTraceLimit values.
                let frame_count: u32 = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*raw_data_for_call_site_infos.op_arrow().op_arrow()).base.base,
                )) / CallSiteInfo::kCount;
                if (stack_trace_limit as u32) < frame_count {
                    call_site_infos_or_formatted_stack =
                        Handle_Union_Undefined_FixedArray::new_FixedArray(FixedArray::RightTrimOrEmpty_Handle(
                            this,
                            raw_data_for_call_site_infos,
                            (stack_trace_limit as u32).wrapping_mul(CallSiteInfo::kCount),
                        ));
                }
                // Notify the debugger.
                Self::OnStackTraceCaptured(this, stack_trace);
            }
            error_stack = DirectHandle_Object::new_ErrorStackData(Factory::NewErrorStackData(
                Self::factory(this),
                DirectHandle_f31b::new_Union_Undefined_FixedArray(call_site_infos_or_formatted_stack),
                stack_trace,
            ));
        }
        if Object::SetProperty_Isolate_ptr(
            this,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(error_object),
            DirectHandle_Name::new_Symbol(FactoryBase_Factory::error_stack_symbol(
                Self::factory(this) as *mut FactoryBase_Factory
            )),
            error_stack,
            store_origin::kMaybeKeyed,
            Just_ShouldThrow_148(kThrowOnError),
        )
        .IsEmpty()
        {
            return MaybeDirectHandle_JSObject::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle_JSObject::new_JSObject_DirectHandle_JSObject(error_object)
    }

    pub unsafe fn GetDetailedStackTrace(
        this: *mut Self,
        maybe_error_object: DirectHandle_JSReceiver,
    ) -> Handle_StackTraceInfo {
        let lookup = ErrorUtils::GetErrorStackProperty(this, maybe_error_object);
        if !IsErrorStackData(lookup.error_stack.op_deref()) {
            return Handle_StackTraceInfo::new();
        }
        handle_StackTraceInfo(
            ErrorStackData::stack_trace(
                Cast_ErrorStackData_Object_Handle(lookup.error_stack, SourceLocation::CurrentIfDebug())
                    .op_arrow()
                    .op_arrow(),
            ),
            this,
        )
    }

    pub unsafe fn GetSimpleStackTrace(
        this: *mut Self,
        maybe_error_object: DirectHandle_JSReceiver,
    ) -> Handle_FixedArray {
        let lookup = ErrorUtils::GetErrorStackProperty(this, maybe_error_object);
        let mut raw_data = Handle_FixedArray::new();
        if IsFixedArray(lookup.error_stack.op_deref()) {
            raw_data = Cast_FixedArray_Object_Handle(lookup.error_stack, SourceLocation::CurrentIfDebug());
        } else if IsErrorStackData(lookup.error_stack.op_deref()) {
            let error_stack_data =
                Cast_ErrorStackData_Object_Handle(lookup.error_stack, SourceLocation::CurrentIfDebug());
            if !ErrorStackData::HasRawDataForCallSiteInfos(error_stack_data.op_arrow().op_arrow()) {
                return FactoryBase_Factory::empty_fixed_array(Self::factory(this) as *mut FactoryBase_Factory);
            }
            raw_data = handle_FixedArray(
                ErrorStackData::raw_data_for_call_site_infos(error_stack_data.op_arrow().op_arrow()),
                this,
            );
        } else {
            return FactoryBase_Factory::empty_fixed_array(Self::factory(this) as *mut FactoryBase_Factory);
        }
        raw_data = CallSiteInfo::ExpandDeferredFrames(this, raw_data);
        let frame_count = (*SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*raw_data.op_arrow().op_arrow()).base.base,
        )) / CallSiteInfo::kCount) as i32;
        let call_site_infos = FactoryBase_Factory::NewFixedArray(
            Self::factory(this) as *mut FactoryBase_Factory,
            frame_count as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        );
        for i in 0..frame_count {
            let call_site_info =
                CallSiteInfo::ConstructFromRawData(this, DirectHandle_FixedArray::new_FixedArray(raw_data), i);
            TaggedArrayBase_FixedArray_Object::set(
                call_site_infos.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                Tagged_Object::new_TaggedImpl_1_usize(call_site_info.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        call_site_infos
    }

    pub unsafe fn GetAbstractPC(this: *mut Self, line: *mut i32, column: *mut i32) -> usize {
        let mut it = rt::room!(JavaScriptStackFrameIterator);
        JavaScriptStackFrameIterator::ctor(&raw mut it, this);
        if JavaScriptStackFrameIterator::done(&raw const it) {
            *line = -1;
            *column = -1;
            return kNullAddress;
        }
        let frame = JavaScriptStackFrameIterator::frame(&raw const it);
        let shared = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            JSFunction::shared(JavaScriptFrame::function(frame).op_arrow()),
            this,
        );
        SharedFunctionInfo::EnsureSourcePositionsAvailable(this, shared);
        let position: i32 = ((**(frame as *const *const CommonFrame_vtable)).position)(frame as *const CommonFrame);
        let maybe_script = Tagged_Object::new_TaggedImpl_1_usize(
            SharedFunctionInfo::script(JSFunction::shared(JavaScriptFrame::function(frame).op_arrow()).op_arrow()).base,
        );
        if IsScript(maybe_script) {
            let script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
                Cast_Script_Object_Tagged(maybe_script, SourceLocation::CurrentIfDebug()),
                this,
            );
            let mut info = Script_PositionInfo::new();
            Script::GetPositionInfo_DirectHandle_Script(
                script,
                position,
                &raw mut info,
                script_offset_flag::kWithOffset,
            );
            *line = info.line.wrapping_add(1);
            *column = info.column.wrapping_add(1);
        } else {
            *line = position;
            *column = -1;
        }
        if JavaScriptFrame::is_unoptimized(frame) {
            let iframe = frame as *mut UnoptimizedJSFrame;
            let bytecode_start =
                BytecodeArray::GetFirstBytecodeAddress(UnoptimizedJSFrame::GetBytecodeArray(iframe).op_arrow());
            return bytecode_start.wrapping_add(
                ((**(iframe as *const *const UnoptimizedJSFrame_vtable)).GetBytecodeOffset)(iframe) as usize
            );
        }
        StackFrame::pc(frame as *const StackFrame)
    }

    pub unsafe fn GetAbstractPCNoGC(
        this: *mut Self,
        line: *mut i32,
        column: *mut i32,
        no_gc: *mut DisallowGarbageCollection,
    ) -> usize {
        let mut it = rt::room!(JavaScriptStackFrameIterator);
        JavaScriptStackFrameIterator::ctor(&raw mut it, this);
        if JavaScriptStackFrameIterator::done(&raw const it) {
            *line = -1;
            *column = -1;
            return kNullAddress;
        }
        let frame = JavaScriptStackFrameIterator::frame(&raw const it);
        let position: i32 = ((**(frame as *const *const CommonFrame_vtable)).position)(frame as *const CommonFrame);
        let maybe_script = Tagged_Object::new_TaggedImpl_1_usize(
            SharedFunctionInfo::script(JSFunction::shared(JavaScriptFrame::function(frame).op_arrow()).op_arrow()).base,
        );
        let mut script = Tagged_Script::new();
        if TryCast_Script_Object_Tagged(maybe_script, &raw mut script) {
            let mut info = Script_PositionInfo::new();
            Script::GetPositionInfo(script.op_arrow(), position, &raw mut info, script_offset_flag::kWithOffset);
            *line = info.line.wrapping_add(1);
            *column = info.column.wrapping_add(1);
        } else {
            *line = position;
            *column = -1;
        }
        if JavaScriptFrame::is_unoptimized(frame) {
            let iframe = frame as *mut UnoptimizedJSFrame;
            let bytecode_start =
                BytecodeArray::GetFirstBytecodeAddress(UnoptimizedJSFrame::GetBytecodeArray(iframe).op_arrow());
            return bytecode_start.wrapping_add(
                ((**(iframe as *const *const UnoptimizedJSFrame_vtable)).GetBytecodeOffset)(iframe) as usize
            );
        }
        StackFrame::pc(frame as *const StackFrame)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameBuilder {
    pub isolate_: *mut Isolate,
    pub frames_: Handle_FixedArray,
    pub index_: u32,
    pub limit_: u32,
}

impl StackFrameBuilder {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, limit: i32) -> Self {
        let mut this = Self { isolate_: isolate, frames_: rt::room!(Handle_FixedArray), index_: 0, limit_: 0 };
        this.frames_ =
            FactoryBase_Factory::empty_fixed_array(Isolate::factory(this.isolate_) as *mut FactoryBase_Factory);
        this.index_ = 0;
        this.limit_ = limit as u32;
        this
    }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, summary: *mut FrameSummary) -> bool {
        // Check if we have enough capacity left.
        if (*this).index_ >= (*this).limit_ {
            return false;
        }
        // Skip frames that aren't subject to debugging.
        if !FrameSummary::is_subject_to_debugging(summary) {
            return true;
        }
        let frame = FrameSummary::CreateStackFrameInfo(summary);
        (*this).frames_ = FixedArray::SetAndGrow_Handle_DirectHandle_Object(
            (*this).isolate_,
            (*this).frames_,
            {
                let v_1 = (*this).index_;
                (*this).index_ = v_1.wrapping_add(1);
                v_1
            },
            DirectHandle_Object::new_StackFrameInfo(frame),
        );
        true
    }

    #[inline]
    pub unsafe fn Build(this: *mut Self) -> Handle_FixedArray {
        FixedArray::RightTrimOrEmpty_Handle((*this).isolate_, (*this).frames_, (*this).index_)
    }
}

impl Isolate {
    pub unsafe fn CaptureDetailedStackTrace(
        this: *mut Self,
        limit: i32,
        options: StackTrace_StackTraceOptions,
    ) -> DirectHandle_StackTraceInfo {
        let mut builder = StackFrameBuilder::new(this, limit);
        VisitStack_StackFrameBuilder(this, &raw mut builder, options, AllowAllocation::new(true));
        let frames = StackFrameBuilder::Build(&raw mut builder);
        let stack_trace =
            Factory::NewStackTraceInfo(Self::factory(this), DirectHandle_FixedArray::new_FixedArray(frames));
        Self::OnStackTraceCaptured(this, DirectHandle_StackTraceInfo::new_StackTraceInfo(stack_trace));
        DirectHandle_StackTraceInfo::new_StackTraceInfo(stack_trace)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentScriptNameStackVisitor {
    pub isolate_: *mut Isolate,
    pub name_or_url_: Handle_String_,
}

impl CurrentScriptNameStackVisitor {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { isolate_: isolate, name_or_url_: Handle_String_::new() } }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, summary: *mut FrameSummary) -> bool {
        // Skip frames that aren't subject to debugging. Keep this in sync with
        // StackFrameBuilder::Visit so both visitors visit the same frames.
        if !FrameSummary::is_subject_to_debugging(summary) {
            return true;
        }
        // Frames that are subject to debugging always have a valid script object.
        let script = Cast_Script_Object_Handle(FrameSummary::script(summary), SourceLocation::CurrentIfDebug());
        let name_or_url_obj = Handle_Object::new_Tagged_Object_Isolate_ptr(
            Script::GetNameOrSourceURL(script.op_arrow().op_arrow()),
            (*this).isolate_,
        );
        if !IsString(name_or_url_obj.op_deref()) {
            return true;
        }
        let name_or_url = Cast_String__Object_Handle(name_or_url_obj, SourceLocation::CurrentIfDebug());
        if String_::length(name_or_url.op_arrow().op_arrow()) == 0 {
            return true;
        }
        (*this).name_or_url_ = name_or_url;
        false
    }

    #[inline]
    pub unsafe fn CurrentScriptNameOrSourceURL(self) -> DirectHandle_String_ {
        DirectHandle_String_::new_String_(self.name_or_url_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentScriptIdStackVisitor {
    pub script_id_: i32,
}

impl CurrentScriptIdStackVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { script_id_: Message::kNoScriptIdInfo } }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, summary: *mut FrameSummary) -> bool {
        // Skip frames that aren't subject to debugging. Keep this in sync with
        // StackFrameBuilder::Visit so both visitors visit the same frames.
        if !FrameSummary::is_subject_to_debugging(summary) {
            return true;
        }
        // Frames that are subject to debugging always have a valid script object. A
        // valid script object should have a valid id.
        let script = Cast_Script_Object_Handle(FrameSummary::script(summary), SourceLocation::CurrentIfDebug());
        (*this).script_id_ = Script::id(script.op_arrow().op_arrow());
        false
    }

    #[inline]
    pub unsafe fn CurrentScriptId(self) -> i32 { self.script_id_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentScriptIdsAndContextsStackVisitor {
    pub isolate_: *mut Isolate,
    pub frame_data_: span_ScriptIdAndContext,
    pub cur_frame_: usize,
}

impl CurrentScriptIdsAndContextsStackVisitor {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, frame_data: span_ScriptIdAndContext) -> Self {
        Self { isolate_: isolate, frame_data_: frame_data, cur_frame_: 0 }
    }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, summary: *mut FrameSummary) -> bool {
        if !FrameSummary::is_subject_to_debugging(summary) {
            return true;
        }
        // Frames that are subject to debugging always have a valid script object. A
        // valid script object should have a valid id.
        let script_handle = Cast_Script_Object_Handle(FrameSummary::script(summary), SourceLocation::CurrentIfDebug());
        let script_id = Self::GetRootScriptId(this, script_handle.op_deref());
        let context = handle_NativeContext(
            Context::native_context(
                FrameSummary::native_context(summary).op_arrow().op_arrow().op_arrow() as *const Context
            ),
            (*this).isolate_,
        );
        if context.base.is_null() || script_id <= 0 {
            return true;
        }
        (*(*this).frame_data_.op_index((*this).cur_frame_)).context =
            Utils::ToLocal_Handle_NativeContext(context).As_Context();
        (*(*this).frame_data_.op_index((*this).cur_frame_)).id = script_id;
        (*this).cur_frame_ = (*this).cur_frame_.wrapping_add(1);
        (*this).cur_frame_ < (*this).frame_data_.size()
    }

    #[inline]
    pub unsafe fn FrameCount(this: *const Self) -> usize { (*this).cur_frame_ }

    #[inline]
    pub unsafe fn GetRootScriptId(this: *mut Self, script: Tagged_Script) -> i32 {
        let mut cur = script;
        while Script::has_eval_from_shared(cur.op_arrow()) {
            let maybe_sfi = Tagged_Object::new_TaggedImpl_1_usize(Script::eval_from_shared(cur.op_arrow()).base.base);
            if !IsSharedFunctionInfo(maybe_sfi) {
                break;
            }
            let maybe_script = Tagged_Object::new_TaggedImpl_1_usize(
                SharedFunctionInfo::script(
                    Cast_SharedFunctionInfo_Object_Tagged(maybe_sfi, SourceLocation::CurrentIfDebug()).op_arrow(),
                )
                .base,
            );
            if !IsScript(maybe_script) {
                break;
            }
            let eval_from_script = Cast_Script_Object_Tagged(maybe_script, SourceLocation::CurrentIfDebug());
            if !Script::IsUserJavaScript(eval_from_script.op_arrow()) {
                break;
            }
            cur = eval_from_script;
        }
        Script::id(cur.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentScriptDataStackVisitor {
    pub isolate_: *mut Isolate,
    pub frame_data_: span_ScriptData,
    pub cur_frame_: usize,
}

impl CurrentScriptDataStackVisitor {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, frame_data: span_ScriptData) -> Self {
        Self { isolate_: isolate, frame_data_: frame_data, cur_frame_: 0 }
    }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, summary: *mut FrameSummary) -> bool {
        if !FrameSummary::IsJavaScript(summary) {
            return true;
        }
        if !FrameSummary::is_subject_to_debugging(summary) {
            return true;
        }
        let script_handle = Cast_Script_Object_Handle(FrameSummary::script(summary), SourceLocation::CurrentIfDebug());
        let script_id = Self::GetRootScriptId(this, script_handle.op_deref());
        let context = DirectHandle_NativeContext::new_NativeContext(handle_NativeContext(
            Context::native_context(
                FrameSummary::native_context(summary).op_arrow().op_arrow().op_arrow() as *const Context
            ),
            (*this).isolate_,
        ));
        if context.is_null() || script_id <= 0 {
            return true;
        }
        (*(*this).frame_data_.op_index((*this).cur_frame_)).function = Utils::ToLocal_Handle_JSFunction(
            FrameSummary_JavaScriptFrameSummary::function(FrameSummary::AsJavaScript(summary)),
        );
        (*(*this).frame_data_.op_index((*this).cur_frame_)).context =
            Utils::ToLocal_DirectHandle_NativeContext(context).As_Context();
        (*(*this).frame_data_.op_index((*this).cur_frame_)).id = script_id;
        (*this).cur_frame_ = (*this).cur_frame_.wrapping_add(1);
        (*this).cur_frame_ < (*this).frame_data_.size()
    }

    #[inline]
    pub unsafe fn FrameCount(this: *const Self) -> usize { (*this).cur_frame_ }

    #[inline]
    pub unsafe fn GetRootScriptId(this: *mut Self, script: Tagged_Script) -> i32 {
        let mut cur = script;
        while Script::has_eval_from_shared(cur.op_arrow()) {
            let maybe_sfi = Tagged_Object::new_TaggedImpl_1_usize(Script::eval_from_shared(cur.op_arrow()).base.base);
            if !IsSharedFunctionInfo(maybe_sfi) {
                break;
            }
            let maybe_script = Tagged_Object::new_TaggedImpl_1_usize(
                SharedFunctionInfo::script(
                    Cast_SharedFunctionInfo_Object_Tagged(maybe_sfi, SourceLocation::CurrentIfDebug()).op_arrow(),
                )
                .base,
            );
            if !IsScript(maybe_script) {
                break;
            }
            let eval_from_script = Cast_Script_Object_Tagged(maybe_script, SourceLocation::CurrentIfDebug());
            if !Script::IsUserJavaScript(eval_from_script.op_arrow()) {
                break;
            }
            cur = eval_from_script;
        }
        Script::id(cur.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentScriptStackVisitor {
    pub current_script_: MaybeHandle_Script,
}

impl CurrentScriptStackVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { current_script_: MaybeHandle_Script::new() } }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, summary: *mut FrameSummary) -> bool {
        // Skip frames that aren't subject to debugging. Keep this in sync with
        // StackFrameBuilder::Visit so both visitors visit the same frames.
        if !FrameSummary::is_subject_to_debugging(summary) {
            return true;
        }
        // Frames that are subject to debugging always have a valid script object.
        (*this).current_script_ = MaybeHandle_Script::new_Script(Cast_Script_Object_Handle(
            FrameSummary::script(summary),
            SourceLocation::CurrentIfDebug(),
        ));
        false
    }

    #[inline]
    pub unsafe fn CurrentScript(self) -> MaybeDirectHandle_Script {
        MaybeDirectHandle_Script::new_Script_MaybeHandle_Script(self.current_script_)
    }
}

impl Isolate {
    pub unsafe fn CurrentScriptNameOrSourceURL(this: *mut Self) -> DirectHandle_String_ {
        let mut visitor = CurrentScriptNameStackVisitor::new(this);
        VisitStack_CurrentScriptNameStackVisitor(
            this,
            &raw mut visitor,
            StackTrace::kDetailed,
            AllowAllocation::new(true),
        );
        visitor.CurrentScriptNameOrSourceURL()
    }

    pub unsafe fn CurrentScriptId(this: *mut Self) -> i32 {
        let mut visitor = CurrentScriptIdStackVisitor::new();
        VisitStack_CurrentScriptIdStackVisitor(
            this,
            &raw mut visitor,
            StackTrace::kDetailed,
            AllowAllocation::new(true),
        );
        visitor.CurrentScriptId()
    }

    pub unsafe fn CurrentScriptIdsAndContexts(this: *mut Self, frame_data: span_ScriptIdAndContext) -> usize {
        if frame_data.size() == 0 {
            return 0;
        }
        let mut visitor = CurrentScriptIdsAndContextsStackVisitor::new(this, frame_data);
        VisitStack_20df(this, &raw mut visitor, StackTrace::kDetailed, AllowAllocation::new(true));
        CurrentScriptIdsAndContextsStackVisitor::FrameCount(&raw const visitor)
    }

    pub unsafe fn CurrentScriptData(this: *mut Self, frame_data: span_ScriptData) -> usize {
        if frame_data.size() == 0 {
            return 0;
        }
        let mut visitor = CurrentScriptDataStackVisitor::new(this, frame_data);
        // CurrentScriptData should only expose frames from the same origin.
        VisitStack_CurrentScriptDataStackVisitor(
            this,
            &raw mut visitor,
            StackTrace::kDetailed,
            AllowAllocation::new(false),
        );
        CurrentScriptDataStackVisitor::FrameCount(&raw const visitor)
    }

    pub unsafe fn CurrentReferrerScript(this: *mut Self) -> MaybeDirectHandle_Script {
        let mut visitor = CurrentScriptStackVisitor::new();
        VisitStack_CurrentScriptStackVisitor(this, &raw mut visitor, StackTrace::kDetailed, AllowAllocation::new(true));
        let mut script = DirectHandle_Script::new();
        if !visitor.CurrentScript().ToHandle_Script(&raw mut script) {
            return MaybeDirectHandle_Script::new();
        }
        MaybeDirectHandle_Script::new_Script_DirectHandle_Script(direct_handle_Script_Tagged_Script_Isolate_ptr_140(
            Script::GetEvalOrigin(script.op_arrow().op_arrow().op_arrow()),
            this,
        ))
    }

    pub unsafe fn GetStackTraceLimit(this: *mut Self, isolate: *mut Self, result: *mut i32) -> bool {
        if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            return false;
        }
        let error = DirectHandle_JSObject::new_JSFunction(Self::error_function(isolate));
        let key = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::stackTraceLimit_string(
            Self::factory(isolate) as *mut FactoryBase_Factory,
        ));
        let stack_trace_limit = DirectHandle_Object::new_Object(JSReceiver::GetDataProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(error),
            DirectHandle_Name::new_String__DirectHandle_String_(key),
            AllowAllocation::new(true),
        ));
        if !IsNumber(stack_trace_limit.op_deref()) {
            return false;
        }
        // Ensure that limit is not negative.
        *result = FastD2IChecked(Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            stack_trace_limit.op_deref(),
            SourceLocation::CurrentIfDebug(),
        )))
        .max(0);
        if *result != (*v8_flags.p()).stack_trace_limit.to_i32() {
            Self::CountUsage(isolate, crate::include::v8_isolate::Isolate::kErrorStackTraceLimit);
        }
        true
    }

    pub unsafe fn PrintStack(
        this: *mut Self,
        out: *mut _IO_FILE,
        mode: Isolate_PrintStackMode,
        allow_allocation: AllowAllocation,
    ) {
        if (*this).stack_trace_nesting_level_ == 0 {
            (*this).stack_trace_nesting_level_ = (*this).stack_trace_nesting_level_.wrapping_add(1);
            StringStream::ClearMentionedObjectCache(this);
            let mut allocator = HeapStringAllocator::new();
            let _allocator = rt::guard(&raw mut allocator);
            let mut accumulator =
                StringStream::new(&raw mut allocator as *mut StringAllocator, StringStream::kPrintObjectVerbose);
            (*this).incomplete_message_ = &raw mut accumulator;
            Self::PrintStack_StringStream_ptr(this, &raw mut accumulator, mode, allow_allocation);
            StringStream::OutputToFile(&raw mut accumulator, out);
            Self::InitializeLoggingAndCounters(this);
            StringStream::Log(&raw mut accumulator, this);
            (*this).incomplete_message_ = std::ptr::null_mut::<StringStream>();
            (*this).stack_trace_nesting_level_ = 0;
        } else if (*this).stack_trace_nesting_level_ == 1 {
            (*this).stack_trace_nesting_level_ = (*this).stack_trace_nesting_level_.wrapping_add(1);
            OS::PrintError(c"\n\nAttempt to print stack while printing stack (double fault)\n".as_ptr(), rt::va!());
            OS::PrintError(c"If you are lucky you may find a partial stack dump on stdout.\n\n".as_ptr(), rt::va!());
            StringStream::OutputToFile((*this).incomplete_message_, out);
        }
    }
}

pub unsafe fn PrintFrames(
    isolate: *mut Isolate,
    accumulator: *mut StringStream,
    mode: StackFrame_PrintMode,
    allow_allocation: AllowAllocation,
) {
    let mut it = rt::room!(StackFrameIterator);
    StackFrameIterator::ctor(&raw mut it, isolate);
    let mut i: i32 = 0;
    while !StackFrameIteratorBase::done(&raw const it.base) {
        let this_1 = StackFrameIterator::frame(&raw const it) as *const StackFrame;
        ((**(this_1 as *const *const StackFrame_vtable)).Print)(
            this_1,
            accumulator,
            mode,
            i,
            rt::same_bytes(allow_allocation),
        );
        i = i.wrapping_add(1);
        StackFrameIterator::Advance(&raw mut it);
    }
}

impl Isolate {
    pub unsafe fn PrintStack_StringStream_ptr(
        this: *mut Self,
        accumulator: *mut StringStream,
        mode: Isolate_PrintStackMode,
        allow_allocation: AllowAllocation,
    ) {
        let _scope = rt::scoped(HandleScope::new(this));
        // Avoid printing anything if there are no frames.
        if Self::c_entry_fp(Self::thread_local_top(this)) == kNullAddress
            && IsolateData::fast_c_call_caller_fp(Self::isolate_data(this)) == kNullAddress
        {
            return;
        }
        StringStream::Add(
            accumulator,
            string_view {
                __data_: c"\n==== JS stack trace =========================================\n\n".as_ptr(),
                __size_: 64,
            },
        );
        PrintFrames(this, accumulator, StackFrame::OVERVIEW, allow_allocation);
        if mode as i32 == Self::kPrintStackVerbose as i32 {
            StringStream::Add(
                accumulator,
                string_view {
                    __data_: c"\n==== Details ================================================\n\n".as_ptr(),
                    __size_: 64,
                },
            );
            PrintFrames(this, accumulator, StackFrame::DETAILS, allow_allocation);
            StringStream::PrintMentionedObjectCache(accumulator, this);
        }
        StringStream::Add(accumulator, string_view { __data_: c"=====================\n\n".as_ptr(), __size_: 23 });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinimalStackPrinter {
    pub out_: stringstream,
    pub max_length_: usize,
    pub prev_script_name_: string,
}

impl rt::Destroy for MinimalStackPrinter {
    #[inline(always)]
    unsafe fn destroy(this: *mut MinimalStackPrinter) { MinimalStackPrinter::dtor(this) }
}

impl MinimalStackPrinter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).prev_script_name_);
        stringstream::dtor(&raw mut (*this).out_);
    }
}

pub static MinimalStackPrinter_kUnknownName: rt::Const<*const i8> = rt::Const::new(c"<none>".as_ptr());

pub static MinimalStackPrinter_kRepeatMarker: rt::Const<*const i8> = rt::Const::new(c"=".as_ptr());

pub static MinimalStackPrinter_kEndMarker: rt::Const<*const i8> = rt::Const::new(c"$".as_ptr());

impl MinimalStackPrinter {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, max_length: usize) {
        stringstream::ctor(&raw mut (*this).out_);
        (*this).max_length_ = max_length;
        string::ctor(&raw mut (*this).prev_script_name_);
    }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, summary: *mut FrameSummary) -> bool {
        if FrameSummary::IsJavaScript(summary) {
            let js_summary: *const FrameSummary_JavaScriptFrameSummary = FrameSummary::AsJavaScript(summary);
            let name = SharedFunctionInfo::Name(
                JSFunction::shared(FrameSummary_JavaScriptFrameSummary::function(js_summary).op_arrow().op_arrow())
                    .op_arrow(),
            );
            if String_::length(name.op_arrow()) == 0 {
                op_shl_char_traits_i8_i8_ptr(
                    (&raw mut (*this).out_ as *mut u8).add(16) as *mut ostream,
                    *MinimalStackPrinter_kUnknownName.p(),
                );
            } else {
                Self::Append(this, name);
            }
            let script = FrameSummary_JavaScriptFrameSummary::script(js_summary);
            Self::PrintScript(this, script);
            let mut s = Tagged_Script::new();
            if FrameSummary_JavaScriptFrameSummary::AreSourcePositionsAvailable(js_summary)
                && TryCast_Script_Object_Tagged(script.op_deref(), &raw mut s)
            {
                let pos = FrameSummary_JavaScriptFrameSummary::SourcePosition(js_summary);
                let line: i32 = Script::GetLineNumber(s.op_arrow(), pos).wrapping_add(1);
                let column: i32 = Script::GetColumnNumber(s.op_arrow(), pos).wrapping_add(1);
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                (&raw mut (*this).out_ as *mut u8).add(16) as *mut ostream,
                                c":".as_ptr(),
                            ),
                            line,
                        ),
                        c":".as_ptr(),
                    ),
                    column,
                );
            }
            op_shl_char_traits_i8_i8_ptr((&raw mut (*this).out_ as *mut u8).add(16) as *mut ostream, c"\n".as_ptr());
        } else if FrameSummary::IsWasm(summary) {
            let wasm_summary: *const FrameSummary_WasmFrameSummary = FrameSummary::AsWasm(summary);
            Self::PrintWasmFrame(
                this,
                FrameSummary_WasmFrameSummary::function_index(wasm_summary) as i32,
                Handle_Object::new_Script(FrameSummary_WasmFrameSummary::script(wasm_summary)),
                FrameSummary_WasmFrameSummary::SourcePosition(wasm_summary),
            );
        } else if FrameSummary::IsWasmInlined(summary) {
            let wasm_inlined_summary: *const FrameSummary_WasmInlinedFrameSummary =
                FrameSummary::AsWasmInlined(summary);
            Self::PrintWasmFrame(
                this,
                FrameSummary_WasmInlinedFrameSummary::function_index(wasm_inlined_summary) as i32,
                Handle_Object::new_Script(FrameSummary_WasmInlinedFrameSummary::script(wasm_inlined_summary)),
                FrameSummary_WasmInlinedFrameSummary::SourcePosition(wasm_inlined_summary),
            );
        }
        // Stop iterating when we emitted too many characters.
        Self::HasMoreSpace(this)
    }

    #[inline]
    pub unsafe fn PrintWasmFrame(this: *mut Self, function_index: i32, script: Handle_Object, source_position: i32) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(
                    (&raw mut (*this).out_ as *mut u8).add(16) as *mut ostream,
                    c"wasm[".as_ptr(),
                ),
                function_index,
            ),
            c"]".as_ptr(),
        );
        Self::PrintScript(this, script);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr((&raw mut (*this).out_ as *mut u8).add(16) as *mut ostream, c":".as_ptr()),
            source_position,
        );
        op_shl_char_traits_i8_i8_ptr((&raw mut (*this).out_ as *mut u8).add(16) as *mut ostream, c"\n".as_ptr());
    }

    #[inline]
    pub unsafe fn PrintScript(this: *mut Self, script: Handle_Object) {
        if IsScript(script.op_deref()) {
            let name_or_url = Script::GetNameOrSourceURL(
                Cast_Script_Object_Handle(script, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            );
            if IsString(name_or_url) {
                let mut current_name = rt::room!(string);
                String_::ToStdString(
                    &raw mut current_name,
                    Cast_String__Object_Tagged(name_or_url, SourceLocation::CurrentIfDebug()).op_arrow(),
                );
                let _current_name = rt::guard(&raw mut current_name);
                if op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                    &raw const current_name,
                    &raw const (*this).prev_script_name_,
                ) {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (&raw mut (*this).out_ as *mut u8).add(16) as *mut ostream,
                            c" in ".as_ptr(),
                        ),
                        *MinimalStackPrinter_kRepeatMarker.p(),
                    );
                } else {
                    op_shl_char_traits_i8_i8_ptr(
                        (&raw mut (*this).out_ as *mut u8).add(16) as *mut ostream,
                        c" in ".as_ptr(),
                    );
                    op_shl_i8_char_traits_i8_allocator_i8(
                        (&raw mut (*this).out_ as *mut u8).add(16) as *mut ostream,
                        &raw const current_name,
                    );
                    string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).prev_script_name_, &raw mut current_name);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn Append(this: *mut Self, value: Tagged_String_) {
        {
            rt::temp!(t_1, string);
            op_shl_i8_char_traits_i8_allocator_i8((&raw mut (*this).out_ as *mut u8).add(16) as *mut ostream, {
                String_::ToStdString(t_1.p(), value.op_arrow());
                t_1.live()
            })
        };
    }

    #[inline]
    pub unsafe fn Build(ret: *mut string, this: *mut Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (&raw mut (*this).out_ as *mut u8).add(16) as *mut ostream,
                *MinimalStackPrinter_kEndMarker.p(),
            ),
            c"\n".as_ptr(),
        );
        stringstream::str__const(ret, &raw const (*this).out_);
    }

    #[inline]
    pub unsafe fn HasMoreSpace(this: *mut Self) -> bool {
        let current = ostream::tellp((&raw mut (*this).out_ as *mut u8).add(16) as *mut ostream)
            .__Cr_to_i64_const_da6d2() as usize;
        current < (*this).max_length_
    }
}

impl Isolate {
    pub unsafe fn BuildMinimalStack(ret: *mut string, this: *mut Self, max_length: usize) {
        let _scope = rt::scoped(HandleScope::new(this));
        rt::large!(printer, MinimalStackPrinter);
        MinimalStackPrinter::ctor(printer, max_length);
        let _printer = rt::guard(printer);
        VisitStack_MinimalStackPrinter(
            this,
            printer,
            Isolate_BuildMinimalStack_stackTraceOptions,
            AllowAllocation::new(false),
        );
        MinimalStackPrinter::Build(ret, printer);
    }
}

pub const Isolate_BuildMinimalStack_stackTraceOptions: StackTrace_StackTraceOptions =
    StackTrace::kDetailed | StackTrace::kExposeFramesAcrossSecurityOrigins;

impl Isolate {
    pub unsafe fn PrintMinimalStack(this: *mut Self, out: *mut _IO_FILE) {
        let mut stack = rt::room!(string);
        Self::BuildMinimalStack(&raw mut stack, this, usize::MAX);
        let _stack = rt::guard(&raw mut stack);
        fputs(string::c_str(&raw const stack), out);
    }

    pub unsafe fn ReportStackAsCrashKey(this: *mut Self) {
        if !Self::HasCrashKeyStringCallbacks(this) {
            return;
        }
        let kMaximumStackLengthBytes: usize = 1024;
        let mut stack = rt::room!(string);
        Self::BuildMinimalStack(&raw mut stack, this, kMaximumStackLengthBytes);
        let _stack = rt::guard(&raw mut stack);
        Self::AddCrashKeyString(
            this,
            c"v8-oom-stack".as_ptr(),
            crash_key_size::Size1024,
            string::to_string_view(&raw const stack),
        );
    }

    pub unsafe fn SetFailedAccessCheckCallback(this: *mut Self, callback: Option<unsafe fn(usize, AccessType, usize)>) {
        (*Self::thread_local_top(this)).failed_access_check_callback_ = callback;
    }

    pub unsafe fn ReportFailedAccessCheck(
        this: *mut Self,
        receiver: DirectHandle_JSObject,
    ) -> MaybeDirectHandle_Object {
        if !(*Self::thread_local_top(this)).failed_access_check_callback_.is_some() {
            let isolate__ = this;
            Self::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Self::factory(isolate__), message_template::kNoAccess).op_deref().base.base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        // Get the data object from access check info.
        let _scope = rt::scoped(HandleScope::new(this));
        let mut data = DirectHandle_Object::new();
        let no_gc = DisallowGarbageCollection::new();
        let access_check_info = AccessCheckInfo::Get(this, receiver);
        if access_check_info.base.is_null() {
            let isolate___2 = this;
            Self::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Self::factory(isolate___2), message_template::kNoAccess).op_deref().base.base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        data = direct_handle_Object(AccessCheckInfo::data(access_check_info.op_arrow()), this);
        {
            // Leaving JavaScript.
            let _state = rt::scoped(VMState_6::new(this));
            rt::known((*Self::thread_local_top(this)).failed_access_check_callback_)(
                rt::same_bytes(Utils::ToLocal_DirectHandle_JSObject(receiver)),
                ACCESS_HAS,
                rt::same_bytes(Utils::ToLocal_DirectHandle_Object(data)),
            );
        }
        let isolate___3 = this;
        if Self::has_exception(isolate___3) {
            return MaybeDirectHandle_Object::new();
        }
        let isolate___4 = this;
        Self::Throw(
            isolate___4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Self::factory(isolate___4), message_template::kNoAccess).op_deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe)
    }

    pub unsafe fn MayAccess(
        this: *mut Self,
        accessing_context: DirectHandle_NativeContext,
        receiver: DirectHandle_JSObject,
    ) -> bool {
        // During bootstrapping, callback functions are not enabled yet.
        if Bootstrapper::IsActive(Self::bootstrapper(this)) {
            return true;
        }
        if IsJSGlobalProxy_Tagged_HeapObject(receiver.op_deref().base) {
            let mut receiver_context = JSReceiver::GetCreationContext(
                &raw const (*Cast_JSGlobalProxy_JSObject_Tagged(receiver.op_deref(), SourceLocation::CurrentIfDebug())
                    .op_arrow())
                .base
                .base
                .base
                .base,
            );
            if !receiver_context.to_bool() {
                return false;
            }
            if NativeContext::HasSameSecurityTokenAs(
                (*optional_Tagged_NativeContext::__Cr_op_deref_89ba7(&raw mut receiver_context)).op_arrow(),
                accessing_context.op_deref(),
            ) {
                return true;
            }
        }
        let _scope = rt::scoped(HandleScope::new(this));
        let mut data = DirectHandle_Object::new();
        let access_check_info = AccessCheckInfo::Get(this, receiver);
        if access_check_info.base.is_null() {
            return false;
        }
        let fun_obj = AccessCheckInfo::callback(access_check_info.op_arrow()).base;
        let callback: Option<unsafe fn(usize, usize, usize) -> bool> = ToCData_fn_78(this, fun_obj);
        data = direct_handle_Object(AccessCheckInfo::data(access_check_info.op_arrow()), this);
        {
            // Leaving JavaScript.
            let _state = rt::scoped(VMState_6::new(this));
            rt::known(callback)(
                rt::same_bytes(Utils::ToLocal_DirectHandle_NativeContext(accessing_context)),
                rt::same_bytes(Utils::ToLocal_DirectHandle_JSObject(receiver)),
                rt::same_bytes(Utils::ToLocal_DirectHandle_Object(data)),
            )
        }
    }

    pub unsafe fn StackOverflow(this: *mut Self) -> Tagged_Object {
        if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            FatalNoSecurityImpact(c"Aborting on stack overflow".as_ptr(), rt::va!());
        }
        let mut no_js = rt::room!(DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(&raw mut no_js, this);
        let _no_js = rt::guard(&raw mut no_js);
        let _scope = rt::scoped(HandleScope::new(this));
        let fun = DirectHandle_JSFunction::new_JSFunction(Self::range_error_function(this));
        let msg = DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Self::factory(this) as *mut FactoryBase_Factory,
            MessageFormatter::TemplateString(message_template::kStackOverflow),
            allocation_type::kYoung,
        ));
        let options = DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Self::factory(this) as *mut FactoryBase_Factory
        ));
        let no_caller = DirectHandle_Object::new();
        let mut exception = DirectHandle_JSObject::new();
        let isolate__ = this;
        if !ErrorUtils::Construct_FrameSkipMode(
            this,
            fun,
            DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(fun),
            msg,
            options,
            SKIP_NONE,
            no_caller,
            error_utils_stack_trace_collection::kEnabled,
        )
        .To_JSObject_DirectHandle_JSObject_ptr(&raw mut exception)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
        JSObject::AddProperty_DirectHandle_Name(
            this,
            exception,
            DirectHandle_Name::new_Symbol(FactoryBase_Factory::wasm_uncatchable_symbol(
                Self::factory(this) as *mut FactoryBase_Factory
            )),
            DirectHandle_Object::new_True(FactoryBase_Factory::true_value(
                Self::factory(this) as *mut FactoryBase_Factory
            )),
            NONE,
        );
        Self::Throw(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(exception.op_deref().base.base),
            std::ptr::null_mut::<MessageLocation>(),
            true,
        );
        Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new(Self::heap(this)).exception().base.base.base)
    }

    pub unsafe fn ThrowAt(
        this: *mut Self,
        exception: DirectHandle_JSObject,
        location: *mut MessageLocation,
    ) -> Tagged_Object {
        let key_start_pos = DirectHandle_Name::new_Symbol(FactoryBase_Factory::error_start_pos_symbol(Self::factory(
            this,
        )
            as *mut FactoryBase_Factory));
        Object::SetProperty_Isolate_ptr(
            this,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(exception),
            key_start_pos,
            DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                Smi::FromInt(MessageLocation::start_pos(location)),
                this,
            )),
            store_origin::kMaybeKeyed,
            Just_ShouldThrow_148(kThrowOnError),
        )
        .Check();
        let key_end_pos = DirectHandle_Name::new_Symbol(FactoryBase_Factory::error_end_pos_symbol(
            Self::factory(this) as *mut FactoryBase_Factory
        ));
        Object::SetProperty_Isolate_ptr(
            this,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(exception),
            key_end_pos,
            DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                Smi::FromInt(MessageLocation::end_pos(location)),
                this,
            )),
            store_origin::kMaybeKeyed,
            Just_ShouldThrow_148(kThrowOnError),
        )
        .Check();
        let key_script = DirectHandle_Name::new_Symbol(FactoryBase_Factory::error_script_symbol(
            Self::factory(this) as *mut FactoryBase_Factory
        ));
        Object::SetProperty_Isolate_ptr(
            this,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(exception),
            key_script,
            DirectHandle_Object::new_Script(MessageLocation::script(location)),
            store_origin::kMaybeKeyed,
            Just_ShouldThrow_148(kThrowOnError),
        )
        .Check();
        Self::Throw(this, Tagged_Object::new_TaggedImpl_1_usize(exception.op_deref().base.base), location, false)
    }

    pub unsafe fn TerminateExecution(this: *mut Self) -> Tagged_Object {
        Self::Throw(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(this).termination_exception().base.base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        )
    }

    pub unsafe fn CancelTerminateExecution(this: *mut Self) {
        if !Self::is_execution_terminating(this) {
            return;
        }
        Self::clear_internal_exception(this);
        if !Self::try_catch_handler(this).is_null() {
            TryCatch::ResetInternal(Self::try_catch_handler(this));
        }
    }

    pub unsafe fn CheckTerminationAfterCallback(this: *mut Self) -> bool {
        if Self::has_exception(this) {
            return true;
        }
        if Debug::IsRestartFrameScheduled(Self::debug(this)) {
            Self::TerminateExecution(this);
            return true;
        }
        false
    }

    pub unsafe fn RequestInterrupt(
        this: *mut Self,
        callback: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let _access = rt::scoped(ExecutionAccess::new(this));
        queue_pair_fn_void_ptr::push(
            &raw mut (*this).api_interrupts_queue_,
            &mut __Cr_pair_fn_void_ptr_77475::new_fn_ref_void_ptr_ref_0(callback, data),
        );
        StackGuard::RequestApiInterrupt(Self::stack_guard(this));
    }

    pub unsafe fn InvokeApiInterruptCallbacks(this: *mut Self) {
        let _scope = rt::scoped(Isolate_InvokeApiInterruptCallbacks_ApiInterruptScope::new(this));
        // Note: callback below should be called outside of execution access lock.
        loop {
            let mut entry = __Cr_pair_fn_void_ptr_77475::new_e660();
            {
                let _access = rt::scoped(ExecutionAccess::new(this));
                if queue_pair_fn_void_ptr::empty(&raw const (*this).api_interrupts_queue_) {
                    return;
                }
                __Cr_pair_fn_void_ptr_77475::__Cr_op_assign_pair_fn_void_ptr_ref_bf3a1(
                    &raw mut entry,
                    queue_pair_fn_void_ptr::front(&raw mut (*this).api_interrupts_queue_),
                );
                queue_pair_fn_void_ptr::pop(&raw mut (*this).api_interrupts_queue_);
            }
            let _state = rt::scoped(VMState_6::new(this));
            let _handle_scope = rt::scoped(HandleScope::new(this));
            let mut no_js = rt::room!(DisallowJavascriptExecution);
            DisallowJavascriptExecution::ctor_Isolate_ptr(&raw mut no_js, this);
            let _no_js = rt::guard(&raw mut no_js);
            rt::known(entry.first)(this as *mut crate::include::v8_isolate::Isolate, entry.second);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate_InvokeApiInterruptCallbacks_ApiInterruptScope {
    pub isolate_: *mut Isolate,
}

impl rt::Destroy for Isolate_InvokeApiInterruptCallbacks_ApiInterruptScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Isolate_InvokeApiInterruptCallbacks_ApiInterruptScope) {
        Isolate_InvokeApiInterruptCallbacks_ApiInterruptScope::dtor(this)
    }
}

impl Isolate_InvokeApiInterruptCallbacks_ApiInterruptScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let this = Self { isolate_: isolate };
        (*this.isolate_).api_interrupt_depth_ = (*this.isolate_).api_interrupt_depth_.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).isolate_).api_interrupt_depth_ = (*(*this).isolate_).api_interrupt_depth_.wrapping_sub(1);
    }
}

impl Isolate {
    pub unsafe fn RequestInvalidateNoProfilingProtector(this: *mut Self) {
        // This request might be triggered from arbitrary thread but protector
        // invalidation must happen on the main thread, so use Api interrupt
        // to achieve that.
        Self::RequestInterrupt(
            this,
            Isolate_RequestInvalidateNoProfilingProtector_Lambda::to_fn(
                &Isolate_RequestInvalidateNoProfilingProtector_Lambda { _empty: 0 },
            ),
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate_RequestInvalidateNoProfilingProtector_Lambda {
    pub _empty: u8,
}

impl Isolate_RequestInvalidateNoProfilingProtector_Lambda {
    #[inline]
    pub unsafe fn __invoke(isolate: *mut crate::include::v8_isolate::Isolate, p2: *mut rt::c_void) {
        Self::call(std::ptr::null::<Self>(), isolate, p2);
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, *mut rt::c_void)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut crate::include::v8_isolate::Isolate, p2: *mut rt::c_void) {
        let i_isolate = isolate as *mut Isolate;
        if Protectors::IsNoProfilingIntact(i_isolate) {
            Protectors::InvalidateNoProfiling(i_isolate);
        }
    }
}

pub unsafe fn ReportBootstrappingException(exception: DirectHandle_Object, location: *mut MessageLocation) {
    OS::PrintError(c"Exception thrown during bootstrapping\n".as_ptr(), rt::va!());
    if location.is_null() || MessageLocation::script(location).base.is_null() {
        return;
    }
    // We are bootstrapping and caught an error where the location is set
    // and we have a script for the location.
    // In this case we could have an extension (or an internal error
    // somewhere) and we print out the line number at which the error occurred
    // to the console for easier debugging.
    let line_number: i32 = Script::GetLineNumber(
        MessageLocation::script(location).op_arrow().op_arrow(),
        MessageLocation::start_pos(location),
    )
    .wrapping_add(1);
    if IsString(exception.op_deref()) && IsString(Script::name(MessageLocation::script(location).op_arrow().op_arrow()))
    {
        OS::PrintError(
            c"Extension or internal compilation error: %s in %s at line %d.\n".as_ptr(),
            rt::va!(
                rt::scoped(String_::ToCString(
                    Cast_String__Object_Tagged(exception.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                    std::ptr::null_mut::<usize>()
                ))
                .0
                .get(),
                rt::scoped(String_::ToCString(
                    Cast_String__Object_Tagged(
                        Script::name(MessageLocation::script(location).op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug()
                    )
                    .op_arrow(),
                    std::ptr::null_mut::<usize>()
                ))
                .0
                .get(),
                line_number
            ),
        );
    } else if IsString(Script::name(MessageLocation::script(location).op_arrow().op_arrow())) {
        OS::PrintError(
            c"Extension or internal compilation error in %s at line %d.\n".as_ptr(),
            rt::va!(
                rt::scoped(String_::ToCString(
                    Cast_String__Object_Tagged(
                        Script::name(MessageLocation::script(location).op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug()
                    )
                    .op_arrow(),
                    std::ptr::null_mut::<usize>()
                ))
                .0
                .get(),
                line_number
            ),
        );
    } else if IsString(exception.op_deref()) {
        OS::PrintError(
            c"Extension or internal compilation error: %s.\n".as_ptr(),
            rt::va!(
                rt::scoped(String_::ToCString(
                    Cast_String__Object_Tagged(exception.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                    std::ptr::null_mut::<usize>()
                ))
                .0
                .get()
            ),
        );
    } else {
        OS::PrintError(c"Extension or internal compilation error.\n".as_ptr(), rt::va!());
    }
}

impl Isolate {
    pub unsafe fn CreateMessageOrAbort(
        this: *mut Self,
        exception: DirectHandle_Object,
        location: *mut MessageLocation,
    ) -> DirectHandle_JSMessageObject {
        let message_obj =
            DirectHandle_JSMessageObject::new_JSMessageObject(Self::CreateMessage(this, exception, location));
        // If the abort-on-uncaught-exception flag is specified, and if the
        // embedder didn't specify a custom uncaught exception callback,
        // or if the custom callback determined that V8 should abort, then
        // abort.
        // Cache the flag on a static so that we can modify the value looked up below
        // in the presence of read-only flags.
        if Isolate_CreateMessageOrAbort_abort_on_uncaught_exception_guard.begin() {
            *Isolate_CreateMessageOrAbort_abort_on_uncaught_exception.p() =
                (*v8_flags.p()).abort_on_uncaught_exception.to_bool();
            Isolate_CreateMessageOrAbort_abort_on_uncaught_exception_guard.end();
        }
        if *Isolate_CreateMessageOrAbort_abort_on_uncaught_exception.p() {
            let prediction = Self::PredictExceptionCatcher(this);
            if (prediction as i32 == Self::NOT_CAUGHT as i32 || prediction as i32 == Self::CAUGHT_BY_EXTERNAL as i32)
                && (!(*this).abort_on_uncaught_exception_callback_.is_some()
                    || rt::known((*this).abort_on_uncaught_exception_callback_)(
                        this as *mut crate::include::v8_isolate::Isolate,
                    ))
            {
                // Prevent endless recursion.
                *Isolate_CreateMessageOrAbort_abort_on_uncaught_exception.p() = false;
                // This flag is intended for use by JavaScript developers, so
                // print a user-friendly stack trace (not an internal one).
                PrintF__IO_FILE_ptr(
                    *stderr.p(),
                    c"%s\n\nFROM\n".as_ptr(),
                    rt::va!(
                        rt::scoped(MessageHandler::GetLocalizedMessage(
                            this,
                            DirectHandle_Object::new_JSMessageObject(message_obj)
                        ))
                        .0
                        .get()
                    ),
                );
                rt::large!(stack_trace_stream, ostringstream);
                ostringstream::ctor(stack_trace_stream);
                let _stack_trace_stream = rt::guard(stack_trace_stream);
                Self::PrintCurrentStackTrace(this, stack_trace_stream as *mut ostream, None);
                {
                    rt::temp!(t_1, string);
                    PrintF__IO_FILE_ptr(
                        *stderr.p(),
                        c"%s".as_ptr(),
                        rt::va!(string::c_str({
                            ostringstream::str__const(t_1.p(), stack_trace_stream);
                            t_1.live()
                        })),
                    );
                }
                OS::Abort();
            }
        }
        message_obj
    }
}

// If the abort-on-uncaught-exception flag is specified, and if the
// embedder didn't specify a custom uncaught exception callback,
// or if the custom callback determined that V8 should abort, then
// abort.
// Cache the flag on a static so that we can modify the value looked up below
// in the presence of read-only flags.
pub static Isolate_CreateMessageOrAbort_abort_on_uncaught_exception: rt::Global<bool> = rt::Global::zeroed();

pub static Isolate_CreateMessageOrAbort_abort_on_uncaught_exception_guard: rt::StaticGuard = rt::StaticGuard::new();

impl Isolate {
    pub unsafe fn Throw(
        this: *mut Self,
        raw_exception: Tagged_Object,
        mut location: *mut MessageLocation,
        is_stack_overflow: bool,
    ) -> Tagged_Object {
        if Self::has_exception(this) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new(Self::heap(this)).exception().base.base.base,
            );
        }
        rt::check!(Self::IsOnCentralStack(this), V8_Fatal, c"IsOnCentralStack()");
        let _scope = rt::scoped(HandleScope::new(this));
        let exception = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(raw_exception, this);
        if (*v8_flags.p()).print_all_exceptions.to_bool() {
            PrintF(c"=========================================================\n".as_ptr(), rt::va!());
            PrintF(c"Exception thrown:\n".as_ptr(), rt::va!());
            if !location.is_null() {
                let script = DirectHandle_Script::new_Script(MessageLocation::script(location));
                let name = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                    Script::GetNameOrSourceURL(script.op_arrow().op_arrow().op_arrow()),
                    this,
                );
                PrintF(c"at ".as_ptr(), rt::va!());
                if IsString(name.op_deref())
                    && String_::length(
                        Cast_String__Object_Tagged(name.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                    ) > 0
                {
                    String_::PrintOn__IO_FILE_ptr(
                        Cast_String__Object_Tagged(name.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                        *stdout.p(),
                    );
                } else {
                    PrintF(c"<anonymous>".as_ptr(), rt::va!());
                }
                PrintF(
                    c", line %d\n".as_ptr(),
                    rt::va!(
                        Script::GetLineNumber(
                            script.op_arrow().op_arrow().op_arrow(),
                            MessageLocation::start_pos(location)
                        )
                        .wrapping_add(1)
                    ),
                );
            }
            Print(exception.op_deref());
            PrintF(c"Stack Trace:\n".as_ptr(), rt::va!());
            Self::PrintStack(this, *stdout.p(), Self::kPrintStackVerbose, AllowAllocation::new(true));
            PrintF(c"=========================================================\n".as_ptr(), rt::va!());
        }
        // Determine whether a message needs to be created for the given exception
        // depending on the following criteria:
        // 1) Uncatchable termination exceptions: No message is ever reported or
        //    propagated to v8::TryCatch, so skip message creation (and stack
        //    walking).
        // 2) External v8::TryCatch missing: Always create a message because any
        //    JavaScript handler for a finally-block might re-throw to top-level.
        // 3) External v8::TryCatch exists: Only create a message if the handler
        //    captures messages or is verbose (which reports despite the catch).
        // 4) ReThrow from v8::TryCatch: The message from a previous throw still
        //    exists and we preserve it instead of creating a new message.
        let requires_message: bool = Self::is_catchable_by_javascript(this, exception.op_deref())
            && (Self::try_catch_handler(this).is_null()
                || TryCatch::IsVerbose(Self::try_catch_handler(this))
                || TryCatch::capture_message(Self::try_catch_handler(this)));
        let rethrowing_message: bool = (*Self::thread_local_top(this)).rethrowing_message_ != 0;
        (*Self::thread_local_top(this)).rethrowing_message_ = false as u8;
        // Notify debugger of exception.
        if Self::is_catchable_by_javascript(this, exception.op_deref()) {
            let message = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(Self::pending_message(this), this);
            let mut maybe_exception = Debug::OnThrow(Self::debug(this), exception, is_stack_overflow);
            if maybe_exception.base.base.base.base.base.has_value() {
                return *optional_Tagged_Object::op_deref(&raw mut maybe_exception);
            }
            // Restore the message in case it was clobbered by debugger.
            Self::set_pending_message(this, message.op_deref());
        }
        // Generate the message if required.
        if requires_message && !rethrowing_message {
            let mut computed_location = rt::room!(MessageLocation);
            MessageLocation::ctor(&raw mut computed_location);
            // If no location was specified we try to use a computed one instead.
            if location.is_null() && Self::ComputeLocation(this, &raw mut computed_location) {
                location = &raw mut computed_location;
            }
            if Bootstrapper::IsActive(Self::bootstrapper(this)) {
                // It's not safe to try to make message objects or collect stack traces
                // while the bootstrapper is active since the infrastructure may not have
                // been properly initialized.
                ReportBootstrappingException(exception, location);
            } else {
                let message_obj =
                    DirectHandle_Object::new_JSMessageObject(Self::CreateMessageOrAbort(this, exception, location));
                Self::set_pending_message(this, message_obj.op_deref());
            }
        }
        // Set the exception being thrown.
        Self::set_exception(this, exception.op_deref());
        Self::PropagateExceptionToExternalTryCatch(this, Self::TopExceptionHandlerType(this, exception.op_deref()));
        if (*v8_flags.p()).experimental_report_exceptions_from_callbacks.to_bool()
            && (*this).exception_propagation_callback_.is_some()
            && !rethrowing_message
            && !(*this).preprocessing_exception_
        {
            // Don't preprocess exceptions that might happen inside
            // |exception_propagation_callback_|.
            (*this).preprocessing_exception_ = true;
            Self::NotifyExceptionPropagationCallback(this);
            (*this).preprocessing_exception_ = false;
        }
        Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new(Self::heap(this)).exception().base.base.base)
    }

    pub unsafe fn ReThrow(this: *mut Self, exception: Tagged_Object) -> Tagged_Object {
        // Set the exception being re-thrown.
        Self::set_exception(this, exception);
        Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new(Self::heap(this)).exception().base.base.base)
    }

    pub unsafe fn ReThrow_Tagged_Object(
        this: *mut Self,
        exception: Tagged_Object,
        message: Tagged_Object,
    ) -> Tagged_Object {
        Self::set_pending_message(this, message);
        Self::ReThrow(this, exception)
    }

    pub unsafe fn UnwindAndFindHandler(this: *mut Self) -> Tagged_Object {
        // TODO(v8:12676): Fix gcmole failures in this function.
        // The topmost_script_having_context value becomes outdated after frames
        // unwinding.
        Self::clear_topmost_script_having_context(this);
        let mut exception = Self::exception(this);
        let FoundHandler = Isolate_UnwindAndFindHandler_Lambda { this_: this, exception: &raw mut exception };
        // Special handling of termination exceptions, uncatchable by JavaScript and
        // Wasm code, we unwind the handlers until the top ENTRY handler is found.
        let catchable_by_js = Self::is_catchable_by_javascript(this, exception);
        if !catchable_by_js && !Self::context(this).base.is_null() {
            // Because the array join stack will not pop the elements when throwing the
            // uncatchable terminate exception, we need to clear the array join stack to
            // avoid leaving the stack in an invalid state.
            // See also CycleProtectedArrayJoin.
            Context::set_array_join_stack(
                Self::raw_native_context(this).op_arrow() as *mut Context,
                ReadOnlyRoots::new_Isolate_ptr(this).undefined_value().base.base,
            );
        }
        // Compute handler and stack unwinding information by performing a full walk
        // over the stack and dispatching according to the frame type.
        let mut ignore_next_frame: bool = false;
        {
            let mut iter = rt::room!(StackFrameIterator);
            StackFrameIterator::ctor_Isolate_ptr_ThreadLocalTop_ptr(&raw mut iter, this, Self::thread_local_top(this));
            loop {
                'next: {
                    if ignore_next_frame {
                        ignore_next_frame = false;
                        // Since we are skipping the next frame, we must manually perform the
                        // unwinding cleanup for it here, as the 'continue' will bypass the
                        // cleanup at the end of the loop body.
                        if StackFrame::is_optimized_js(StackFrameIterator::frame(&raw const iter)) {
                            MaterializedObjectStore::Remove(
                                (*this).materialized_object_store_,
                                StackFrame::fp(StackFrameIterator::frame(&raw const iter)),
                            );
                        }
                        break 'next;
                    }
                    let visited_frames = StackFrame::iteration_depth(StackFrameIterator::frame(&raw const iter)) as i32;
                    let this_1 = StackFrameIterator::frame(&raw const iter) as *const StackFrame;
                    if ((**(this_1 as *const *const StackFrame_vtable)).type_)(this_1) as i32
                        == StackFrame::WASM_JSPI as i32
                    {
                        if catchable_by_js
                            && Code::builtin_id(
                                StackFrame::LookupCode(StackFrameIterator::frame(&raw const iter)).op_arrow(),
                            ) != builtin::JSToWasmStressSwitchStacksAsm
                        {
                            let code = Builtins::code(Self::builtins(this), builtin::WasmReturnPromiseOnSuspendAsm);
                            let mut table = rt::room!(HandlerTable);
                            HandlerTable::ctor(&raw mut table, code);
                            let instruction_start = Code::InstructionStart(
                                code.op_arrow(),
                                this,
                                StackFrame::pc(StackFrameIterator::frame(&raw const iter)),
                            );
                            let handler_offset = HandlerTable::LookupReturn(&raw mut table, 0);
                            return Isolate_UnwindAndFindHandler_Lambda::call(
                                &raw const FoundHandler,
                                &raw mut iter,
                                Tagged_Context::new(),
                                instruction_start,
                                handler_offset as isize,
                                kNullAddress,
                                StackFrame::sp(StackFrameIterator::frame(&raw const iter)),
                                StackFrame::fp(StackFrameIterator::frame(&raw const iter)),
                                visited_frames,
                            );
                        } else {
                            // Just walk across the stack switch here. We only process it once we
                            // have reached the handler.
                            break 'next;
                        }
                    }
                    let frame = StackFrameIterator::frame(&raw const iter);
                    // The debugger implements the "restart frame" feature by throwing a
                    // terminate exception. Check and if we need to restart `frame`,
                    // jump into the `RestartFrameTrampoline` builtin instead of
                    // a catch handler.
                    // Optimized frames take a detour via the deoptimizer before also jumping
                    // to the `RestartFrameTrampoline` builtin.
                    if Debug::ShouldRestartFrame(Self::debug(this), StackFrame::id(frame)) {
                        Self::CancelTerminateExecution(this);
                        rt::check!(!catchable_by_js, V8_Fatal, c"!catchable_by_js");
                        rt::check!(StackFrame::is_javascript(frame), V8_Fatal, c"frame->is_javascript()");
                        if StackFrame::is_optimized_js(frame) {
                            let code = StackFrame::LookupCode(frame);
                            rt::check!(
                                Code::marked_for_deoptimization(code.op_arrow()),
                                V8_Fatal,
                                c"code->marked_for_deoptimization()"
                            );
                            Self::set_deoptimizer_lazy_throw(this, true);
                            // Jump directly to the optimized frames return, to immediately fall
                            // into the deoptimizer.
                            let mut offset =
                                StackFrame::pc(frame).wrapping_sub(Code::instruction_start(code.op_arrow())) as i32;
                            // Compute the stack pointer from the frame pointer. This ensures that
                            // argument slots on the stack are dropped as returning would.
                            // Note: Needed by the deoptimizer to rematerialize frames.
                            let return_sp: usize = StackFrame::fp(frame)
                                .wrapping_add(CommonFrameConstants::kFixedFrameSizeAboveFp as usize)
                                .wrapping_sub(
                                    Code::stack_slots(code.op_arrow()).wrapping_mul(kSystemPointerSize as u32) as usize,
                                );
                            return Isolate_UnwindAndFindHandler_Lambda::call(
                                &raw const FoundHandler,
                                &raw mut iter,
                                Tagged_Context::new(),
                                Code::instruction_start(code.op_arrow()),
                                offset as isize,
                                Code::constant_pool(code.op_arrow()),
                                return_sp,
                                StackFrame::fp(frame),
                                visited_frames,
                            );
                        }
                        Debug::clear_restart_frame(Self::debug(this));
                        let code: Tagged_Code =
                            Builtins::code_handle(Self::builtins(this), builtin::RestartFrameTrampoline).op_deref();
                        return Isolate_UnwindAndFindHandler_Lambda::call(
                            &raw const FoundHandler,
                            &raw mut iter,
                            Tagged_Context::new(),
                            Code::instruction_start(code.op_arrow()),
                            0,
                            Code::constant_pool(code.op_arrow()),
                            kNullAddress,
                            StackFrame::fp(frame),
                            visited_frames,
                        );
                    }
                    match ((**(frame as *const *const StackFrame_vtable)).type_)(frame) {
                        StackFrame::ENTRY | StackFrame::CONSTRUCT_ENTRY => {
                            // For JSEntry frames we always have a handler.
                            let handler = StackFrame::top_handler(frame);
                            // Restore the next handler.
                            (*Self::thread_local_top(this)).handler_ = StackHandler::next_address(handler);
                            // Gather information from the handler.
                            let code = StackFrame::LookupCode(frame);
                            let mut table = rt::room!(HandlerTable);
                            HandlerTable::ctor(&raw mut table, code);
                            return Isolate_UnwindAndFindHandler_Lambda::call(
                                &raw const FoundHandler,
                                &raw mut iter,
                                Tagged_Context::new(),
                                Code::InstructionStart(code.op_arrow(), this, StackFrame::pc(frame)),
                                HandlerTable::LookupReturn(&raw mut table, 0) as isize,
                                Code::constant_pool(code.op_arrow()),
                                StackHandler::address(handler).wrapping_add(StackHandlerConstants::kSize as usize),
                                0,
                                visited_frames,
                            );
                        }
                        StackFrame::C_WASM_ENTRY => {
                            let handler = StackFrame::top_handler(frame);
                            (*Self::thread_local_top(this)).handler_ = StackHandler::next_address(handler);
                            let code = StackFrame::LookupCode(frame);
                            let mut table = rt::room!(HandlerTable);
                            HandlerTable::ctor(&raw mut table, code);
                            let instruction_start = Code::instruction_start(code.op_arrow());
                            let return_offset = StackFrame::pc(frame).wrapping_sub(instruction_start) as i32;
                            let handler_offset = HandlerTable::LookupReturn(&raw mut table, return_offset);
                            // Compute the stack pointer from the frame pointer. This ensures that
                            // argument slots on the stack are dropped as returning would.
                            let return_sp: usize = StackFrame::fp(frame)
                                .wrapping_add(CommonFrameConstants::kFixedFrameSizeAboveFp as usize)
                                .wrapping_sub(
                                    Code::stack_slots(code.op_arrow()).wrapping_mul(kSystemPointerSize as u32) as usize,
                                );
                            return Isolate_UnwindAndFindHandler_Lambda::call(
                                &raw const FoundHandler,
                                &raw mut iter,
                                Tagged_Context::new(),
                                instruction_start,
                                handler_offset as isize,
                                Code::constant_pool(code.op_arrow()),
                                return_sp,
                                StackFrame::fp(frame),
                                visited_frames,
                            );
                        }
                        StackFrame::WASM => 'switch: {
                            if !Self::is_catchable_by_wasm(this, exception) {
                                break 'switch;
                            }
                            let wasm_frame = frame as *mut WasmFrame;
                            let wasm_code = WasmCodeManager::LookupCode_Isolate_ptr(
                                GetWasmCodeManager(),
                                this,
                                StackFrame::pc(frame),
                            );
                            let mut offset = WasmFrame::LookupExceptionHandlerInTable(wasm_frame);
                            if offset < 0 {
                                break 'switch;
                            }
                            // Compute the stack pointer from the frame pointer. This ensures that
                            // argument slots on the stack are dropped as returning would.
                            // The stack slot count needs to be adjusted for Liftoff frames. It has
                            // two components: the fixed frame slots, and the maximum number of
                            // registers pushed on top of the frame in out-of-line code. We know
                            // that we are not currently in an OOL call, because OOL calls don't
                            // have exception handlers. So we subtract the OOL spill count from the
                            // total stack slot count to compute the actual frame size:
                            let stack_slots: i32 =
                                WasmCode::stack_slots(wasm_code).wrapping_sub(WasmCode::ool_spills(wasm_code));
                            let return_sp: usize = StackFrame::fp(frame)
                                .wrapping_add(CommonFrameConstants::kFixedFrameSizeAboveFp as usize)
                                .wrapping_sub(stack_slots.wrapping_mul(kSystemPointerSize) as usize);
                            return Isolate_UnwindAndFindHandler_Lambda::call(
                                &raw const FoundHandler,
                                &raw mut iter,
                                Tagged_Context::new(),
                                WasmCode::instruction_start(wasm_code),
                                offset as isize,
                                WasmCode::constant_pool(wasm_code),
                                return_sp,
                                StackFrame::fp(frame),
                                visited_frames,
                            );
                        }
                        StackFrame::WASM_LIFTOFF_SETUP => {
                            rt::fatal!(V8_Fatal, c"unreachable code");
                        }
                        StackFrame::MAGLEV | StackFrame::TURBOFAN_JS => 'switch: {
                            // For optimized frames we perform a lookup in the handler table.
                            if !catchable_by_js {
                                break 'switch;
                            }
                            let opt_frame = frame as *mut OptimizedJSFrame;
                            let mut offset: i32 = OptimizedJSFrame::LookupExceptionHandlerInTable(
                                opt_frame,
                                std::ptr::null_mut::<i32>(),
                                std::ptr::null_mut::<HandlerTable_CatchPrediction>(),
                            );
                            if offset < 0 {
                                break 'switch;
                            }
                            // The code might be an optimized code or a turbofanned builtin.
                            let code = StackFrame::LookupCode(frame);
                            // Compute the stack pointer from the frame pointer. This ensures
                            // that argument slots on the stack are dropped as returning would.
                            let return_sp: usize = StackFrame::fp(frame)
                                .wrapping_add(CommonFrameConstants::kFixedFrameSizeAboveFp as usize)
                                .wrapping_sub(
                                    Code::stack_slots(code.op_arrow()).wrapping_mul(kSystemPointerSize as u32) as usize,
                                );
                            // TODO(bmeurer): Turbofanned BUILTIN frames appear as TURBOFAN_JS,
                            // but do not have a code kind of TURBOFAN_JS.
                            if CodeKindCanDeoptimize(Code::kind(code.op_arrow()))
                                && Code::marked_for_deoptimization(code.op_arrow())
                            {
                                // If the target code is lazy deoptimized, we jump to the original
                                // return address, but we make a note that we are throwing, so
                                // that the deoptimizer can do the right thing.
                                offset =
                                    StackFrame::pc(frame).wrapping_sub(Code::instruction_start(code.op_arrow())) as i32;
                                Self::set_deoptimizer_lazy_throw(this, true);
                            }
                            return Isolate_UnwindAndFindHandler_Lambda::call(
                                &raw const FoundHandler,
                                &raw mut iter,
                                Tagged_Context::new(),
                                Code::InstructionStart(code.op_arrow(), this, StackFrame::pc(frame)),
                                offset as isize,
                                Code::constant_pool(code.op_arrow()),
                                return_sp,
                                StackFrame::fp(frame),
                                visited_frames,
                            );
                        }
                        StackFrame::STUB => 'switch: {
                            // Some stubs are able to handle exceptions.
                            if !catchable_by_js {
                                break 'switch;
                            }
                            let stub_frame = frame as *mut StubFrame;
                            // The code might be a dynamically generated stub or a turbofanned
                            // embedded builtin.
                            let code = StackFrame::LookupCode(stub_frame as *const StackFrame);
                            if !Code::is_turbofanned(code.op_arrow()) || !Code::has_handler_table(code.op_arrow()) {
                                break 'switch;
                            }
                            let mut offset = StubFrame::LookupExceptionHandlerInTable(stub_frame);
                            if offset < 0 {
                                break 'switch;
                            }
                            // Compute the stack pointer from the frame pointer. This ensures
                            // that argument slots on the stack are dropped as returning would.
                            let return_sp: usize = StackFrame::fp(frame)
                                .wrapping_add(CommonFrameConstants::kFixedFrameSizeAboveFp as usize)
                                .wrapping_sub(
                                    Code::stack_slots(code.op_arrow()).wrapping_mul(kSystemPointerSize as u32) as usize,
                                );
                            return Isolate_UnwindAndFindHandler_Lambda::call(
                                &raw const FoundHandler,
                                &raw mut iter,
                                Tagged_Context::new(),
                                Code::InstructionStart(code.op_arrow(), this, StackFrame::pc(frame)),
                                offset as isize,
                                Code::constant_pool(code.op_arrow()),
                                return_sp,
                                StackFrame::fp(frame),
                                visited_frames,
                            );
                        }
                        StackFrame::INTERPRETED | StackFrame::BASELINE => 'switch: {
                            // For interpreted frame we perform a range lookup in the handler table.
                            if !catchable_by_js {
                                break 'switch;
                            }
                            let js_frame = UnoptimizedJSFrame::internal_cast_StackFrame_ptr_dbdd3(frame);
                            let register_slots =
                                UnoptimizedFrameConstants::RegisterStackSlotCount(BytecodeArray::register_count(
                                    UnoptimizedJSFrame::GetBytecodeArray(js_frame).op_arrow(),
                                ));
                            let mut context_reg: i32 = 0;
                            let mut offset: i32 = UnoptimizedJSFrame::LookupExceptionHandlerInTable(
                                js_frame,
                                &raw mut context_reg,
                                std::ptr::null_mut::<HandlerTable_CatchPrediction>(),
                            );
                            if offset < 0 {
                                break 'switch;
                            }
                            // Compute the stack pointer from the frame pointer. This ensures that
                            // argument slots on the stack are dropped as returning would.
                            // Note: This is only needed for interpreted frames that have been
                            //       materialized by the deoptimizer. If there is a handler frame
                            //       in between then {frame->sp()} would already be correct.
                            let return_sp: usize = StackFrame::fp(frame)
                                .wrapping_sub(UnoptimizedFrameConstants::kFixedFrameSizeFromFp as usize)
                                .wrapping_sub(register_slots.wrapping_mul(kSystemPointerSize) as usize);
                            // Patch the bytecode offset in the interpreted frame to reflect the
                            // position of the exception handler. The special builtin below will
                            // take care of continuing to dispatch at that position. Also restore
                            // the correct context for the handler from the interpreter register.
                            let context = Cast_Context_Object_Tagged(
                                UnoptimizedJSFrame::ReadInterpreterRegister(js_frame, context_reg),
                                SourceLocation::CurrentIfDebug(),
                            );
                            if StackFrame::is_baseline(frame) {
                                let sp_frame =
                                    BaselineFrame::internal_cast_StackFrame_ptr_4bbc4(js_frame as *mut StackFrame);
                                let code = StackFrame::LookupCode(sp_frame as *const StackFrame);
                                let pc_offset = BaselineFrame::GetPCForBytecodeOffset(sp_frame, offset);
                                // Patch the context register directly on the frame, so that we don't
                                // need to have a context read + write in the baseline code.
                                BaselineFrame::PatchContext(sp_frame, context);
                                return Isolate_UnwindAndFindHandler_Lambda::call(
                                    &raw const FoundHandler,
                                    &raw mut iter,
                                    Tagged_Context::new(),
                                    Code::instruction_start(code.op_arrow()),
                                    pc_offset,
                                    Code::constant_pool(code.op_arrow()),
                                    return_sp,
                                    StackFrame::fp(sp_frame as *const StackFrame),
                                    visited_frames,
                                );
                            } else {
                                InterpretedFrame::PatchBytecodeOffset(
                                    InterpretedFrame::internal_cast_StackFrame_ptr_833ac(js_frame as *mut StackFrame),
                                    offset,
                                );
                                let code: Tagged_Code =
                                    Builtins::code_handle(Self::builtins(this), builtin::InterpreterEnterAtBytecode)
                                        .op_deref();
                                let _cmp = CmpGEImpl_i32_i32(visited_frames, 1);
                                rt::check!(_cmp, V8_Fatal, c"visited_frames >= 1");
                                return Isolate_UnwindAndFindHandler_Lambda::call(
                                    &raw const FoundHandler,
                                    &raw mut iter,
                                    context,
                                    Code::instruction_start(code.op_arrow()),
                                    0,
                                    Code::constant_pool(code.op_arrow()),
                                    return_sp,
                                    StackFrame::fp(frame),
                                    visited_frames.wrapping_sub(1),
                                );
                            }
                        }
                        StackFrame::BUILTIN => {
                            // For builtin frames we are guaranteed not to find a handler.
                            if catchable_by_js {
                                let _cmp = CmpEQImpl_i32_i32(
                                    -1,
                                    CommonFrameWithJSLinkage::LookupExceptionHandlerInTable(
                                        BuiltinFrame::cast(frame) as *mut CommonFrameWithJSLinkage,
                                        std::ptr::null_mut::<i32>(),
                                        std::ptr::null_mut::<HandlerTable_CatchPrediction>(),
                                    ),
                                );
                                rt::check!(_cmp, V8_Fatal, c"-1 == BuiltinFrame::cast(frame)->LookupExceptionHandlerInTable( nullptr, nullptr)");
                            }
                        }
                        StackFrame::INTERNAL => 'switch: {
                            if !catchable_by_js {
                                break 'switch;
                            }
                            let code = StackFrame::GcSafeLookupCode(frame);
                            if GcSafeCode::builtin_id(code.op_arrow()) == builtin::DeoptimizationEntry_LazyAfterFastCall
                            {
                                // Deoptimization Entry builtin does the exception handling for the
                                // fast API if the fast API caller was marked for deoptimization.
                                // Therefore, even though `frame->fp()` says that we are coming from
                                // the Deoptimization Entry builtin, we have to do the stack unwinding
                                // as if we come from the fast call. The return address of the fast
                                // call is still stored in the isolate, so we can just load it from
                                // there.
                                let fast_call_pc = IsolateData::fast_c_call_caller_pc(Self::isolate_data(this));
                                let mut result = (*InnerPointerToCodeCache::GetCacheEntry(
                                    Self::inner_pointer_to_code_cache(this),
                                    fast_call_pc,
                                ))
                                .code;
                                rt::check!(
                                    !(*optional_Tagged_GcSafeCode::op_arrow(&raw mut result)).base.is_null(),
                                    V8_Fatal,
                                    c"!result->is_null()"
                                );
                                let caller_code = *optional_Tagged_GcSafeCode::value(&raw mut result);
                                let caller_offset = GcSafeCode::GetOffsetFromInstructionStart(
                                    caller_code.op_arrow(),
                                    this,
                                    fast_call_pc,
                                );
                                // Check if there is actually an exception handler registered at the
                                // return address of the fast call. If so, then we tell the
                                // deoptimizer of the exception and just return the Deoptimization
                                // Entry. Otherwise we iterate the stack further to find a handler.
                                let mut table = rt::room!(HandlerTable);
                                HandlerTable::ctor(
                                    &raw mut table,
                                    TrustedCast_Code_GcSafeCode_Tagged(caller_code, SourceLocation::CurrentIfDebug()),
                                );
                                let handler_offset = HandlerTable::LookupReturn(&raw mut table, caller_offset);
                                if handler_offset < 0 {
                                    // No handler was registered for the fast call. The stack iteration
                                    // would therefore continue with the next frame, which is the frame
                                    // of the caller of the fast API call. We checked that frame already
                                    // here, so there is no need to check it again. Additionally, the
                                    // `pc` of the next frame is off by a call instruction, because for
                                    // a normal deopt, the return address on the stack would point to
                                    // the deopt exit of the call, but to reach the current code
                                    // location, the deopt exit has already been called, to the address
                                    // after the deopt exit is on the stack as the return address.
                                    ignore_next_frame = true;
                                    break 'switch;
                                }
                                // If the target code is lazy deoptimized, we jump to the original
                                // return address, but we make a note that we are throwing, so
                                // that the deoptimizer can do the right thing.
                                let mut offset = StackFrame::pc(frame)
                                    .wrapping_sub(GcSafeCode::instruction_start(code.op_arrow()))
                                    as i32;
                                Self::set_deoptimizer_lazy_throw(this, true);
                                return Isolate_UnwindAndFindHandler_Lambda::call(
                                    &raw const FoundHandler,
                                    &raw mut iter,
                                    Tagged_Context::new(),
                                    GcSafeCode::InstructionStart(code.op_arrow(), this, StackFrame::pc(frame)),
                                    offset as isize,
                                    GcSafeCode::constant_pool(code.op_arrow()),
                                    StackFrame::sp(frame),
                                    StackFrame::fp(frame),
                                    visited_frames,
                                );
                            }
                        }
                        StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH => 'switch: {
                            // Builtin continuation frames with catch can handle exceptions.
                            if !catchable_by_js {
                                break 'switch;
                            }
                            let js_frame = JavaScriptBuiltinContinuationWithCatchFrame::cast(frame);
                            JavaScriptBuiltinContinuationWithCatchFrame::SetException(js_frame, exception);
                            // Reconstruct the stack pointer from the frame pointer.
                            let return_sp: usize = StackFrame::fp(js_frame as *const StackFrame).wrapping_sub(
                                JavaScriptBuiltinContinuationFrame::GetSPToFPDelta(
                                    js_frame as *const JavaScriptBuiltinContinuationFrame,
                                ) as usize,
                            );
                            let code = StackFrame::LookupCode(js_frame as *const StackFrame);
                            return Isolate_UnwindAndFindHandler_Lambda::call(
                                &raw const FoundHandler,
                                &raw mut iter,
                                Tagged_Context::new(),
                                Code::instruction_start(code.op_arrow()),
                                0,
                                Code::constant_pool(code.op_arrow()),
                                return_sp,
                                StackFrame::fp(frame),
                                visited_frames,
                            );
                        }
                        _ => {
                            // All other types can not handle exception.
                        }
                    }
                    if StackFrame::is_optimized_js(frame) {
                        // Remove per-frame stored materialized objects.
                        let removed =
                            MaterializedObjectStore::Remove((*this).materialized_object_store_, StackFrame::fp(frame));
                    }
                }
                StackFrameIterator::Advance(&raw mut iter);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate_UnwindAndFindHandler_Lambda {
    // Store information to be consumed by the CEntry.
    pub this_: *mut Isolate,
    pub exception: *mut Tagged_Object,
}

impl Isolate_UnwindAndFindHandler_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        iter: *mut StackFrameIterator,
        context: Tagged_Context,
        instruction_start: usize,
        handler_offset: isize,
        constant_pool_address: usize,
        handler_sp: usize,
        handler_fp: usize,
        num_frames_above_handler: i32,
    ) -> Tagged_Object {
        // Store information to be consumed by the CEntry.
        (*Isolate::thread_local_top((*this).this_)).pending_handler_context_ = context;
        (*Isolate::thread_local_top((*this).this_)).pending_handler_entrypoint_ =
            instruction_start.wrapping_add(handler_offset as usize);
        (*Isolate::thread_local_top((*this).this_)).pending_handler_constant_pool_ = constant_pool_address;
        (*Isolate::thread_local_top((*this).this_)).pending_handler_fp_ = handler_fp;
        (*Isolate::thread_local_top((*this).this_)).pending_handler_sp_ = handler_sp;
        (*Isolate::thread_local_top((*this).this_)).num_frames_above_pending_handler_ =
            num_frames_above_handler as usize;
        // If the exception was caught in a different stack, process all
        // intermediate stack switches.
        // This cannot be done during unwinding because the stack switching state
        // must stay consistent with the thread local top (see crbug.com/406053619).
        let mut active_stack = IsolateData::active_stack(&raw mut (*(*this).this_).isolate_data_);
        if !active_stack.is_null() {
            let mut parent: *mut StackMemory = std::ptr::null_mut::<StackMemory>();
            let mut suspender = IsolateData::active_suspender(Isolate::isolate_data((*this).this_));
            while active_stack != StackFrameIteratorBase::wasm_stack(iter as *const StackFrameIteratorBase) {
                parent = (*StackMemory::jmpbuf(active_stack)).parent;
                let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                    &raw mut no_sandbox_access,
                    c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                );
                let _cmp = CmpEQImpl_StackState_StackState((*StackMemory::jmpbuf(parent)).state, JumpBuffer::Inactive);
                rt::check!(_cmp, V8_Fatal, c"parent->jmpbuf()->state == wasm::JumpBuffer::Inactive");
                if FlagValues::trace_wasm_stack_switching.to_bool() {
                    PrintF(
                        c"Switch from stack %d to %d (throw)\n".as_ptr(),
                        rt::va!(StackMemory::id(active_stack), StackMemory::id(parent)),
                    );
                }
                Isolate::SwitchStacks_3_2(
                    (*this).this_,
                    active_stack,
                    parent,
                    kNullAddress,
                    kNullAddress,
                    kNullAddress,
                );
                if WasmSuspenderObject::has_parent(suspender.op_arrow())
                    && parent
                        == WasmSuspenderObject::stack(WasmSuspenderObject::parent(suspender.op_arrow()).op_arrow())
                {
                    suspender = WasmSuspenderObject::parent(suspender.op_arrow());
                    WasmSuspenderObject::set_stack(suspender.op_arrow(), std::ptr::null_mut::<StackMemory>());
                }
                Isolate::RetireWasmStack((*this).this_, active_stack);
                active_stack = parent;
            }
            if !parent.is_null() {
                // We switched at least once, update the active continuation.
                IsolateData::set_active_stack(&raw mut (*(*this).this_).isolate_data_, active_stack);
                IsolateData::set_active_suspender(Isolate::isolate_data((*this).this_), suspender);
            }
        }
        // The unwinder is running on the central stack. If the target frame is in a
        // secondary stack, update the central stack flags and the stack limit.
        let stack_address: usize = if handler_sp != kNullAddress { handler_sp } else { handler_fp };
        if !Isolate::IsOnCentralStack_usize((*this).this_, stack_address) {
            (*Isolate::thread_local_top((*this).this_)).is_on_central_stack_flag_ = false as u8;
            StackMemory::ShrinkTo(
                StackFrameIteratorBase::wasm_stack(iter as *const StackFrameIteratorBase),
                stack_address,
            );
            let limit = StackMemory::jslimit(StackFrameIteratorBase::wasm_stack(iter as *const StackFrameIteratorBase))
                as usize;
            StackGuard::SetStackLimitForStackSwitching(Isolate::stack_guard((*this).this_), limit);
            StackMemory::clear_stack_switch_info(StackFrameIteratorBase::wasm_stack(
                iter as *const StackFrameIteratorBase,
            ));
        }
        // Return and clear exception. The contract is that:
        // (1) the exception is stored in one place (no duplication), and
        // (2) within generated-code land, that one place is the return register.
        // If/when we unwind back into C++ (returning to the JSEntry stub,
        // or to Execution::CallWasm), the returned exception will be sent
        // back to isolate->set_exception(...).
        Isolate::clear_internal_exception((*this).this_);
        *(*this).exception
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameSummaryIterator {
    pub stack_iterator_: StackFrameIterator,
    pub summaries_: FrameSummaries,
    pub index_: i32,
}

impl rt::Destroy for StackFrameSummaryIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackFrameSummaryIterator) { StackFrameSummaryIterator::dtor(this) }
}

impl StackFrameSummaryIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FrameSummaries::dtor(&raw mut (*this).summaries_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        StackFrameIterator::ctor(&raw mut (*this).stack_iterator_, isolate);
        (*this).summaries_ = rt::zeroed!(FrameSummaries);
        FrameSummaries::ctor(&raw mut (*this).summaries_);
        (*this).index_ = 0;
        Self::InitSummaries(this);
    }

    #[inline]
    pub unsafe fn Advance(this: *mut Self) {
        if (*this).index_ == 0 {
            SmallVector_FrameSummary_3::clear(&raw mut (*this).summaries_.frames);
            StackFrameIterator::Advance(&raw mut (*this).stack_iterator_);
            Self::InitSummaries(this);
        } else {
            (*this).index_ = (*this).index_.wrapping_sub(1);
        }
    }

    #[inline]
    pub unsafe fn done(this: *const Self) -> bool {
        StackFrameIteratorBase::done(&raw const (*this).stack_iterator_.base)
    }

    #[inline]
    pub unsafe fn frame(this: *const Self) -> *mut StackFrame {
        StackFrameIterator::frame(&raw const (*this).stack_iterator_)
    }

    #[inline]
    pub unsafe fn frame_summary(this: *const Self) -> *const FrameSummary {
        SmallVector_FrameSummary_3::op_index_const(&raw const (*this).summaries_.frames, (*this).index_ as usize)
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate {
        StackFrameIteratorBase::isolate(&raw const (*this).stack_iterator_.base)
    }

    #[inline]
    pub unsafe fn InitSummaries(this: *mut Self) {
        while !Self::done(this) && StackFrame::is_javascript(Self::frame(this)) {
            {
                rt::large_temp!(t_1, FrameSummaries);
                let this_2 = JavaScriptFrame::cast(Self::frame(this)) as *const CommonFrameWithJSLinkage;
                ((**(this_2 as *const *const CommonFrameWithJSLinkage_vtable)).Summarize)(
                    t_1.p(),
                    this_2,
                    rt::same_bytes(AllowAllocation::new(true)),
                );
                FrameSummaries::op_assign(&raw mut (*this).summaries_, t_1.live())
            };
            if FrameSummaries::size(&raw const (*this).summaries_) == 0 {
                // We may have encountered a Builtin::kWasmMethodWrapper. Skip it.
                StackFrameIterator::Advance(&raw mut (*this).stack_iterator_);
                continue;
            }
            (*this).index_ = FrameSummaries::size(&raw const (*this).summaries_).wrapping_sub(1);
            break;
        }
    }
}

pub unsafe fn CatchPredictionFor(builtin_id: Builtin) -> HandlerTable_CatchPrediction {
    match builtin_id {
        builtin::AsyncFromSyncIteratorPrototypeNext => HandlerTable::PROMISE,
        builtin::AsyncFromSyncIteratorPrototypeReturn => HandlerTable::PROMISE,
        builtin::AsyncFromSyncIteratorPrototypeThrow => HandlerTable::PROMISE,
        builtin::AsyncFunctionAwait => HandlerTable::PROMISE,
        builtin::AsyncGeneratorResolve => HandlerTable::PROMISE,
        builtin::AsyncGeneratorAwait => HandlerTable::PROMISE,
        builtin::PromiseAll => HandlerTable::PROMISE,
        builtin::PromiseAny => HandlerTable::PROMISE,
        builtin::PromiseConstructor => HandlerTable::PROMISE,
        builtin::PromiseConstructorLazyDeoptContinuation => HandlerTable::PROMISE,
        builtin::PromiseFulfillReactionJob => HandlerTable::PROMISE,
        builtin::PromiseRejectReactionJob => HandlerTable::PROMISE,
        builtin::PromiseRace => HandlerTable::PROMISE,
        builtin::PromiseTry => HandlerTable::PROMISE,
        builtin::ResolvePromise => HandlerTable::PROMISE,
        builtin::AsyncDisposeFromSyncDispose => HandlerTable::PROMISE,
        _ => HandlerTable::UNCAUGHT,
    }
}

pub unsafe fn PredictExceptionFromBytecode(
    bytecode: Tagged_BytecodeArray,
    code_offset: i32,
) -> HandlerTable_CatchPrediction {
    let mut table = rt::room!(HandlerTable);
    HandlerTable::ctor_Tagged_BytecodeArray(&raw mut table, bytecode);
    let handler_index = HandlerTable::LookupHandlerIndexForRange(&raw const table, code_offset);
    if handler_index < 0 {
        return HandlerTable::UNCAUGHT;
    }
    HandlerTable::GetRangePrediction(&raw const table, handler_index as u32)
}

pub unsafe fn PredictException(summary: *const FrameSummary, isolate: *mut Isolate) -> HandlerTable_CatchPrediction {
    if !FrameSummary::IsJavaScript(summary) {
        // This can happen when WASM is inlined by TurboFan. For now we ignore
        // frames that are not JavaScript.
        // TODO(https://crbug.com/349588762): We should also check Wasm code
        // for exception handling.
        return HandlerTable::UNCAUGHT;
    }
    let code = DirectHandle_AbstractCode::new_AbstractCode(FrameSummary_JavaScriptFrameSummary::abstract_code(
        FrameSummary::AsJavaScript(summary),
    ));
    if AbstractCode::kind(code.op_arrow().op_arrow().op_arrow()) == code_kind::BUILTIN {
        return CatchPredictionFor(Code::builtin_id(
            AbstractCode::GetCode(code.op_arrow().op_arrow().op_arrow()).op_arrow(),
        ));
    }
    let _cmp = CmpEQImpl_CodeKind_CodeKind(
        code_kind::INTERPRETED_FUNCTION,
        AbstractCode::kind(code.op_arrow().op_arrow().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"CodeKind::INTERPRETED_FUNCTION == code->kind()");
    PredictExceptionFromBytecode(
        AbstractCode::GetBytecodeArray(code.op_arrow().op_arrow().op_arrow()),
        FrameSummary::code_offset(summary),
    )
}

pub unsafe fn PredictExceptionFromGenerator(
    generator: DirectHandle_JSGeneratorObject,
    isolate: *mut Isolate,
) -> HandlerTable_CatchPrediction {
    PredictExceptionFromBytecode(
        SharedFunctionInfo::GetBytecodeArray_Isolate(
            JSFunction::shared(JSGeneratorObject::function(generator.op_arrow().op_arrow().op_arrow()).op_arrow())
                .op_arrow(),
            isolate,
        ),
        GetGeneratorBytecodeOffset(generator),
    )
}

pub unsafe fn ToCatchType(prediction: HandlerTable_CatchPrediction) -> Isolate_CatchType {
    match prediction {
        HandlerTable::UNCAUGHT => Isolate::NOT_CAUGHT,
        HandlerTable::CAUGHT => Isolate::CAUGHT_BY_JAVASCRIPT,
        HandlerTable::PROMISE => Isolate::CAUGHT_BY_PROMISE,
        HandlerTable::UNCAUGHT_ASYNC_AWAIT | HandlerTable::ASYNC_AWAIT => Isolate::CAUGHT_BY_ASYNC_AWAIT,
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn PredictExceptionCatchAtFrame(iterator: *const StackFrameSummaryIterator) -> Isolate_CatchType {
    let frame = StackFrameSummaryIterator::frame(iterator) as *const StackFrame;
    match ((**(frame as *const *const StackFrame_vtable)).type_)(frame) {
        StackFrame::ENTRY | StackFrame::CONSTRUCT_ENTRY => {
            let external_handler = ThreadLocalTop::try_catch_handler_address(Isolate::thread_local_top(
                StackFrameSummaryIterator::isolate(iterator),
            ));
            let entry_handler = StackHandler::next_address(StackFrame::top_handler(frame));
            // The exception has been externally caught if and only if there is an
            // external handler which is on top of the top-most JS_ENTRY handler.
            if external_handler != kNullAddress
                && !TryCatch::IsVerbose(Isolate::try_catch_handler(StackFrameSummaryIterator::isolate(iterator)))
                && !Isolate::IsInternalTryCatch(Isolate::try_catch_handler(StackFrameSummaryIterator::isolate(
                    iterator,
                )))
            {
                if entry_handler == kNullAddress || entry_handler > external_handler {
                    return Isolate::CAUGHT_BY_EXTERNAL;
                }
            }
        }
        StackFrame::INTERPRETED
        | StackFrame::BASELINE
        | StackFrame::TURBOFAN_JS
        | StackFrame::MAGLEV
        | StackFrame::BUILTIN => {
            return ToCatchType(PredictException(
                StackFrameSummaryIterator::frame_summary(iterator),
                StackFrameSummaryIterator::isolate(iterator),
            ));
        }
        StackFrame::STUB => 'switch: {
            let code = StackFrame::LookupCode(frame);
            if Code::kind(code.op_arrow()) != code_kind::BUILTIN
                || !Code::has_handler_table(code.op_arrow())
                || !Code::is_turbofanned(code.op_arrow())
            {
                break 'switch;
            }
            return ToCatchType(CatchPredictionFor(Code::builtin_id(code.op_arrow())));
        }
        StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH => {
            let code = StackFrame::LookupCode(frame);
            return ToCatchType(CatchPredictionFor(Code::builtin_id(code.op_arrow())));
        }
        _ => {
            // All other types can not handle exception.
        }
    }
    Isolate::NOT_CAUGHT
}

impl Isolate {
    pub unsafe fn PredictExceptionCatcher(this: *mut Self) -> Isolate_CatchType {
        if Self::TopExceptionHandlerType(this, Tagged_Object::new())
            == isolate_exception_handler_type::kExternalTryCatch
        {
            if !TryCatch::IsInternal(Self::try_catch_handler(this)) {
                return Self::CAUGHT_BY_EXTERNAL;
            }
        }
        // Search for an exception handler by performing a full walk over the stack.
        {
            rt::large!(iter, StackFrameSummaryIterator);
            StackFrameSummaryIterator::ctor(iter, this);
            let _iter = rt::guard(iter);
            while !StackFrameSummaryIterator::done(iter) {
                let prediction = PredictExceptionCatchAtFrame(iter);
                if prediction as i32 != Self::NOT_CAUGHT as i32 {
                    return prediction;
                }
                StackFrameSummaryIterator::Advance(iter);
            }
        }
        // Handler not found.
        Self::NOT_CAUGHT
    }

    pub unsafe fn ThrowIllegalOperation(this: *mut Self) -> Tagged_Object {
        if (*v8_flags.p()).stack_trace_on_illegal.to_bool() {
            Self::PrintStack(this, *stdout.p(), Self::kPrintStackVerbose, AllowAllocation::new(true));
        }
        Self::Throw(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new(Self::heap(this)).illegal_access_string().base.base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        )
    }

    pub unsafe fn PrintCurrentStackTrace(
        this: *mut Self,
        out: *mut ostream,
        should_include_frame_callback: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, usize) -> bool>,
    ) {
        let mut frames = CaptureSimpleStackTrace(
            this,
            FixedArray::kMaxLength as i32,
            SKIP_NONE,
            Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                Self::factory(this) as *mut FactoryBase_Factory
            )),
        );
        frames = CallSiteInfo::ExpandDeferredFrames(this, frames);
        let frame_count: u32 = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*frames.op_arrow().op_arrow()).base.base,
        )) / CallSiteInfo::kCount;
        for i in 0..frame_count {
            let frame =
                CallSiteInfo::ConstructFromRawData(this, DirectHandle_FixedArray::new_FixedArray(frames), i as i32);
            let mut include_frame: bool = true;
            if should_include_frame_callback.is_some() {
                let raw_script_name = CallSiteInfo::GetScriptNameOrSourceURL(frame.op_arrow().op_arrow().op_arrow());
                let mut script_name_local = Local_String_::new();
                let v8_isolate = this as *mut crate::include::v8_isolate::Isolate;
                if IsString(raw_script_name) {
                    let script_name =
                        DirectHandle_String_::new_String_(Handle_String_::new_Tagged_String__Isolate_ptr(
                            Cast_String__Object_Tagged(raw_script_name, SourceLocation::CurrentIfDebug()),
                            this,
                        ));
                    script_name_local = Utils::ToLocal_DirectHandle_String_(script_name);
                } else {
                    script_name_local = crate::include::v8_primitive::String_::Empty(v8_isolate);
                }
                include_frame = rt::known(should_include_frame_callback)(v8_isolate, rt::same_bytes(script_name_local));
            }
            if include_frame {
                let mut serialized_frame = DirectHandle_String_::new();
                if SerializeCallSiteInfo(this, frame, kDontThrow).ToHandle_String_(&raw mut serialized_frame) {
                    String_::PrintOn(serialized_frame.op_arrow().op_arrow().op_arrow(), out);
                } else {
                    op_shl_char_traits_i8_i8_ptr(out, c"<error>".as_ptr());
                }
            } else {
                op_shl_char_traits_i8_i8_ptr(out, c"<redacted>".as_ptr());
            }
            if i != frame_count.wrapping_sub(1) {
                op_shl_char_traits_i8(out, b'\n' as i8);
            }
        }
    }

    pub unsafe fn ComputeLocation(this: *mut Self, target: *mut MessageLocation) -> bool {
        let mut it = rt::room!(DebuggableStackFrameIterator);
        DebuggableStackFrameIterator::ctor(&raw mut it, this);
        if DebuggableStackFrameIterator::done(&raw const it) {
            return false;
        }
        let mut code_ref_scope = rt::room!(WasmCodeRefScope);
        WasmCodeRefScope::ctor(&raw mut code_ref_scope);
        let _code_ref_scope = rt::guard(&raw mut code_ref_scope);
        rt::large!(summary, FrameSummary);
        DebuggableStackFrameIterator::GetTopValidFrame(summary, &raw const it);
        let _summary = rt::guard(summary);
        let mut shared = Handle_SharedFunctionInfo::new();
        let script = FrameSummary::script(summary);
        if !IsScript(script.op_deref())
            || IsUndefined_Tagged_HeapObject(
                Script::source(
                    Cast_Script_Object_Tagged(script.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                )
                .base,
            )
        {
            return false;
        }
        if FrameSummary::IsJavaScript(summary) {
            shared = handle_SharedFunctionInfo(
                JSFunction::shared(
                    FrameSummary_JavaScriptFrameSummary::function(FrameSummary::AsJavaScript(summary))
                        .op_arrow()
                        .op_arrow(),
                ),
                this,
            );
        }
        if FrameSummary::AreSourcePositionsAvailable(summary) {
            let pos = FrameSummary::SourcePosition(summary);
            {
                let mut t_1 = rt::room!(MessageLocation);
                MessageLocation::ctor_Handle_Script_i32_i32_Handle_SharedFunctionInfo(
                    &raw mut t_1,
                    Cast_Script_Object_Handle(script, SourceLocation::CurrentIfDebug()),
                    pos,
                    pos.wrapping_add(1),
                    shared,
                );
                *target = t_1;
            }
        } else {
            {
                let mut t_2 = rt::room!(MessageLocation);
                MessageLocation::ctor_Handle_Script_Handle_SharedFunctionInfo_i32(
                    &raw mut t_2,
                    Cast_Script_Object_Handle(script, SourceLocation::CurrentIfDebug()),
                    shared,
                    FrameSummary::code_offset(summary),
                );
                *target = t_2;
            }
        }
        true
    }

    pub unsafe fn ComputeLocationFromException(
        this: *mut Self,
        target: *mut MessageLocation,
        exception: DirectHandle_Object,
    ) -> bool {
        if !IsJSObject(exception.op_deref()) {
            return false;
        }
        let start_pos_symbol = DirectHandle_Name::new_Symbol(FactoryBase_Factory::error_start_pos_symbol(
            Self::factory(this) as *mut FactoryBase_Factory,
        ));
        let start_pos = DirectHandle_Object::new_Object(JSReceiver::GetDataProperty_Isolate_ptr(
            this,
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(Cast_JSObject_Object_DirectHandle(
                exception,
                SourceLocation::CurrentIfDebug(),
            )),
            start_pos_symbol,
            AllowAllocation::new(true),
        ));
        if !IsSmi_Tagged_Object(start_pos.op_deref()) {
            return false;
        }
        let start_pos_value: i32 =
            Cast_Smi_Object_Tagged(start_pos.op_deref(), SourceLocation::CurrentIfDebug()).value();
        let end_pos_symbol = DirectHandle_Name::new_Symbol(FactoryBase_Factory::error_end_pos_symbol(
            Self::factory(this) as *mut FactoryBase_Factory,
        ));
        let end_pos = DirectHandle_Object::new_Object(JSReceiver::GetDataProperty_Isolate_ptr(
            this,
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(Cast_JSObject_Object_DirectHandle(
                exception,
                SourceLocation::CurrentIfDebug(),
            )),
            end_pos_symbol,
            AllowAllocation::new(true),
        ));
        if !IsSmi_Tagged_Object(end_pos.op_deref()) {
            return false;
        }
        let end_pos_value: i32 = Cast_Smi_Object_Tagged(end_pos.op_deref(), SourceLocation::CurrentIfDebug()).value();
        let script_symbol = DirectHandle_Name::new_Symbol(FactoryBase_Factory::error_script_symbol(
            Self::factory(this) as *mut FactoryBase_Factory,
        ));
        let script = DirectHandle_Object::new_Object(JSReceiver::GetDataProperty_Isolate_ptr(
            this,
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(Cast_JSObject_Object_DirectHandle(
                exception,
                SourceLocation::CurrentIfDebug(),
            )),
            script_symbol,
            AllowAllocation::new(true),
        ));
        if !IsScript(script.op_deref()) {
            return false;
        }
        let cast_script = Handle_Script::new_Tagged_Script_Isolate_ptr(
            Cast_Script_Object_Tagged(script.op_deref(), SourceLocation::CurrentIfDebug()),
            this,
        );
        {
            let mut t_1 = rt::room!(MessageLocation);
            MessageLocation::ctor_Handle_Script_i32_i32(&raw mut t_1, cast_script, start_pos_value, end_pos_value);
            *target = t_1;
        }
        true
    }

    pub unsafe fn ComputeLocationFromSimpleStackTrace(
        this: *mut Self,
        target: *mut MessageLocation,
        exception: DirectHandle_Object,
    ) -> bool {
        if !IsJSReceiver(exception.op_deref()) {
            return false;
        }
        let call_site_infos = DirectHandle_FixedArray::new_FixedArray(Self::GetSimpleStackTrace(
            this,
            Cast_JSReceiver_Object_DirectHandle(exception, SourceLocation::CurrentIfDebug()),
        ));
        let call_site_infos_count = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*call_site_infos.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..call_site_infos_count {
            let call_site_info = DirectHandle_CallSiteInfo::new(
                Cast_CallSiteInfo_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        call_site_infos.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                this,
            );
            if CallSiteInfo::ComputeLocation(call_site_info, target) {
                return true;
            }
        }
        false
    }

    pub unsafe fn ComputeLocationFromDetailedStackTrace(
        this: *mut Self,
        target: *mut MessageLocation,
        exception: DirectHandle_Object,
    ) -> bool {
        if !IsJSReceiver(exception.op_deref()) {
            return false;
        }
        let stack_trace = DirectHandle_StackTraceInfo::new_StackTraceInfo(Self::GetDetailedStackTrace(
            this,
            Cast_JSReceiver_Object_DirectHandle(exception, SourceLocation::CurrentIfDebug()),
        ));
        if stack_trace.is_null() || StackTraceInfo::length(stack_trace.op_arrow().op_arrow().op_arrow()) == 0 {
            return false;
        }
        let info = DirectHandle_StackFrameInfo::new(
            StackTraceInfo::get(stack_trace.op_arrow().op_arrow().op_arrow(), 0),
            this,
        );
        let pos = StackFrameInfo::GetSourcePosition(info);
        {
            let mut t_1 = rt::room!(MessageLocation);
            MessageLocation::ctor_Handle_Script_i32_i32(
                &raw mut t_1,
                handle_Script(StackFrameInfo::script(info.op_arrow().op_arrow().op_arrow()), this),
                pos,
                pos.wrapping_add(1),
            );
            *target = t_1;
        }
        true
    }

    pub unsafe fn CreateMessage(
        this: *mut Self,
        exception: DirectHandle_Object,
        mut location: *mut MessageLocation,
    ) -> Handle_JSMessageObject {
        let mut stack_trace = DirectHandle_StackTraceInfo::new();
        if (*this).capture_stack_trace_for_uncaught_exceptions_ {
            if IsJSObject(exception.op_deref()) {
                // First, check whether a stack trace is already present on this object.
                // It maybe an Error, or the embedder may have stored a stack trace using
                // Exception::CaptureStackTrace().
                // If the lookup fails, we fall through and capture the stack trace
                // at this throw site.
                stack_trace = DirectHandle_StackTraceInfo::new_StackTraceInfo(Self::GetDetailedStackTrace(
                    this,
                    DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(Cast_JSObject_Object_DirectHandle(
                        exception,
                        SourceLocation::CurrentIfDebug(),
                    )),
                ));
            }
            if stack_trace.is_null() {
                // Not an error object, we capture stack and location at throw site.
                stack_trace = Self::CaptureDetailedStackTrace(
                    this,
                    (*this).stack_trace_for_uncaught_exceptions_frame_limit_,
                    (*this).stack_trace_for_uncaught_exceptions_options_,
                );
            }
        }
        let mut computed_location = rt::room!(MessageLocation);
        MessageLocation::ctor(&raw mut computed_location);
        if location.is_null()
            && (Self::ComputeLocationFromException(this, &raw mut computed_location, exception)
                || Self::ComputeLocationFromSimpleStackTrace(this, &raw mut computed_location, exception)
                || Self::ComputeLocation(this, &raw mut computed_location))
        {
            location = &raw mut computed_location;
        }
        MessageHandler::MakeMessageObject(this, message_template::kUncaughtException, location, exception, stack_trace)
    }

    pub unsafe fn CreateMessageFromException(
        this: *mut Self,
        exception: DirectHandle_Object,
    ) -> Handle_JSMessageObject {
        let mut stack_trace = DirectHandle_StackTraceInfo::new();
        if IsJSError(exception.op_deref()) {
            stack_trace = DirectHandle_StackTraceInfo::new_StackTraceInfo(Self::GetDetailedStackTrace(
                this,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(Cast_JSObject_Object_DirectHandle(
                    exception,
                    SourceLocation::CurrentIfDebug(),
                )),
            ));
        }
        let mut location: *mut MessageLocation = std::ptr::null_mut::<MessageLocation>();
        let mut computed_location = rt::room!(MessageLocation);
        MessageLocation::ctor(&raw mut computed_location);
        if Self::ComputeLocationFromException(this, &raw mut computed_location, exception)
            || Self::ComputeLocationFromDetailedStackTrace(this, &raw mut computed_location, exception)
        {
            location = &raw mut computed_location;
        }
        MessageHandler::MakeMessageObject(this, message_template::kPlaceholderOnly, location, exception, stack_trace)
    }

    pub unsafe fn TopExceptionHandlerType(this: *mut Self, exception: Tagged_Object) -> Isolate_ExceptionHandlerType {
        let js_handler = Self::handler(Self::thread_local_top(this));
        let external_handler = ThreadLocalTop::try_catch_handler_address(Self::thread_local_top(this));
        // A handler cannot be on top if it doesn't exist. For uncatchable exceptions,
        // the JavaScript handler cannot be on top.
        if js_handler == kNullAddress || !Self::is_catchable_by_javascript(this, exception) {
            if external_handler == kNullAddress {
                return isolate_exception_handler_type::kNone;
            }
            return isolate_exception_handler_type::kExternalTryCatch;
        }
        if external_handler == kNullAddress {
            return isolate_exception_handler_type::kJavaScriptHandler;
        }
        if external_handler < js_handler {
            return isolate_exception_handler_type::kExternalTryCatch;
        }
        isolate_exception_handler_type::kJavaScriptHandler
    }

    pub unsafe fn GetCodePages(this: *const Self) -> *mut vector_MemoryRange {
        __atomic_base_vector_MemoryRange_ptr_0::load(&raw const (*this).code_pages_.base, memory_order_acquire)
    }

    pub unsafe fn SetCodePages(this: *mut Self, new_code_pages: *mut vector_MemoryRange) {
        __atomic_base_vector_MemoryRange_ptr_0::store(
            &raw mut (*this).code_pages_.base,
            new_code_pages,
            memory_order_release,
        );
    }

    pub unsafe fn ReportPendingMessages(this: *mut Self, report: bool) {
        let exception_obj = Self::exception(this);
        let top_handler = Self::TopExceptionHandlerType(this, exception_obj);
        // Try to propagate the exception to an external v8::TryCatch handler. If
        // propagation was unsuccessful, then we will get another chance at reporting
        // the pending message if the exception is re-thrown.
        let has_been_propagated = Self::PropagateExceptionToExternalTryCatch(this, top_handler);
        if !has_been_propagated {
            return;
        }
        if !report {
            return;
        }
        // The embedder might run script in response to an exception.
        // Clear the pending message object early to avoid endless recursion.
        let message_obj = Self::pending_message(this);
        Self::clear_pending_message(this);
        // For uncatchable exceptions we do nothing. If needed, the exception and the
        // message have already been propagated to v8::TryCatch.
        if !Self::is_catchable_by_javascript(this, exception_obj) {
            return;
        }
        let mut should_report_exception = false;
        if top_handler == isolate_exception_handler_type::kExternalTryCatch {
            should_report_exception = TryCatch::IsVerbose(Self::try_catch_handler(this));
        } else {
            should_report_exception = true;
        }
        // Actually report the pending message to all message handlers.
        if !IsTheHole(message_obj) && should_report_exception {
            let _scope = rt::scoped(HandleScope::new(this));
            let message = DirectHandle_JSMessageObject::new(
                Cast_JSMessageObject_Object_Tagged(message_obj, SourceLocation::CurrentIfDebug()),
                this,
            );
            let script = Handle_Script::new_Tagged_Script_Isolate_ptr(
                JSMessageObject::script(message.op_arrow().op_arrow().op_arrow()),
                this,
            );
            // Clear the exception and restore it afterwards, otherwise
            // CollectSourcePositions will abort.
            {
                let _exception_scope = rt::scoped(Isolate_ExceptionScope::new(this));
                JSMessageObject::EnsureSourcePositionsAvailable(this, message);
            }
            let start_pos = JSMessageObject::GetStartPosition(message.op_arrow().op_arrow().op_arrow());
            let end_pos = JSMessageObject::GetEndPosition(message.op_arrow().op_arrow().op_arrow());
            let mut location = rt::room!(MessageLocation);
            MessageLocation::ctor_Handle_Script_i32_i32(&raw mut location, script, start_pos, end_pos);
            MessageHandler::ReportMessage(this, &raw const location, message);
        }
    }
}

pub unsafe fn ReceiverIsForwardingHandler(isolate: *mut Isolate, handler: DirectHandle_JSReceiver) -> bool {
    // Recurse to the forwarding Promise (e.g. return false) due to
    //  - await reaction forwarding to the throwaway Promise, which has
    //    a dependency edge to the outer Promise.
    //  - PromiseIdResolveHandler forwarding to the output of .then
    //  - Promise.all/Promise.race forwarding to a throwaway Promise, which
    //    has a dependency edge to the generated outer Promise.
    // Otherwise, this is a real reject handler for the Promise.
    let key = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::promise_forwarding_handler_symbol(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
    ));
    let forwarding_handler = DirectHandle_Object::new_Object(JSReceiver::GetDataProperty_Isolate_ptr(
        isolate,
        handler,
        DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key),
        AllowAllocation::new(true),
    ));
    !IsUndefined(forwarding_handler.op_deref())
}

pub unsafe fn WalkPromiseTreeInternal(
    isolate: *mut Isolate,
    promise: DirectHandle_JSPromise,
    callback: *const __Cr_function_fn_e4756,
) -> bool {
    if JSPromise::status(promise.op_arrow().op_arrow().op_arrow()) as i32 != Promise::kPending as i32 {
        // If a rejection reaches an exception that isn't pending, it will be
        // treated as caught.
        return true;
    }
    let mut any_caught: bool = false;
    let mut any_uncaught: bool = false;
    let mut current = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        JSPromise::reactions(promise.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    while !IsSmi_Tagged_Object(current.op_deref()) {
        let reaction = Cast_PromiseReaction_479f(current, SourceLocation::CurrentIfDebug());
        let mut promise_or_capability = DirectHandle_HeapObject::new_Tagged_HeapObject_Isolate_ptr(
            PromiseReaction::promise_or_capability(reaction.op_arrow().op_arrow().op_arrow()).base,
            isolate,
        );
        if !IsUndefined_Tagged_HeapObject(promise_or_capability.op_deref()) {
            if !IsJSPromise_Tagged_HeapObject(promise_or_capability.op_deref()) {
                promise_or_capability =
                    DirectHandle_HeapObject::new_Union_JSReceiver_Undefined(direct_handle_Union_JSReceiver_Undefined(
                        PromiseCapability::promise(
                            Cast_010a(promise_or_capability, SourceLocation::CurrentIfDebug())
                                .op_arrow()
                                .op_arrow()
                                .op_arrow(),
                        ),
                        isolate,
                    ));
            }
            if IsJSPromise_Tagged_HeapObject(promise_or_capability.op_deref()) {
                let next_promise = Cast_JSPromise_660c(promise_or_capability, SourceLocation::CurrentIfDebug());
                let mut caught: bool = false;
                let mut reject_handler = DirectHandle_JSReceiver::new();
                if !IsUndefined_Tagged_HeapObject(
                    PromiseReaction::reject_handler(reaction.op_arrow().op_arrow().op_arrow()).base,
                ) {
                    reject_handler = direct_handle_JSReceiver(
                        Cast_JSReceiver_b762(
                            PromiseReaction::reject_handler(reaction.op_arrow().op_arrow().op_arrow()),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    );
                    if !ReceiverIsForwardingHandler(isolate, reject_handler)
                        && !IsBuiltinForwardingRejectHandler(isolate, reject_handler.op_deref().base)
                    {
                        caught = true;
                    }
                }
                // Pass each handler to the callback
                let mut async_function = DirectHandle_JSGeneratorObject::new();
                if TryGetAsyncGenerator(isolate, reaction)
                    .ToHandle_JSGeneratorObject_DirectHandle_JSGeneratorObject_ptr(&raw mut async_function)
                {
                    caught = caught
                        || PredictExceptionFromGenerator(async_function, isolate) as i32 == HandlerTable::CAUGHT as i32;
                    // Look at the async function, not the individual handlers
                    __Cr_function_fn_e4756::call(
                        callback,
                        Isolate_PromiseHandler {
                            function_info: JSFunction::shared(
                                JSGeneratorObject::function(async_function.op_arrow().op_arrow().op_arrow()).op_arrow(),
                            ),
                            async_: true,
                        },
                    );
                } else {
                    // Not an async function, look at individual handlers
                    if !IsUndefined_Tagged_HeapObject(
                        PromiseReaction::fulfill_handler(reaction.op_arrow().op_arrow().op_arrow()).base,
                    ) {
                        let mut fulfill_handler = DirectHandle_JSReceiver::new_Tagged_JSReceiver(
                            Cast_JSReceiver_b762(
                                PromiseReaction::fulfill_handler(reaction.op_arrow().op_arrow().op_arrow()),
                                SourceLocation::CurrentIfDebug(),
                            ),
                            isolate,
                        );
                        if !ReceiverIsForwardingHandler(isolate, fulfill_handler) {
                            if IsBuiltinFunction(isolate, fulfill_handler.op_deref().base, builtin::PromiseThenFinally)
                            {
                                // If this is the finally handler, get the wrapped callback
                                // from the context to use instead
                                let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
                                    JSFunction::context(
                                        Cast_JSFunction_5224(
                                            PromiseReaction::fulfill_handler(reaction.op_arrow().op_arrow().op_arrow()),
                                            SourceLocation::CurrentIfDebug(),
                                        )
                                        .op_arrow(),
                                    ),
                                    isolate,
                                );
                                let index = PromiseBuiltins::kOnFinallySlot as i32;
                                fulfill_handler = direct_handle_JSReceiver(
                                    Cast_JSReceiver_Object_Tagged(
                                        Context::GetNoCell(context.op_arrow().op_arrow().op_arrow(), index),
                                        SourceLocation::CurrentIfDebug(),
                                    ),
                                    isolate,
                                );
                            }
                            if IsJSFunction_Tagged_HeapObject(fulfill_handler.op_deref().base) {
                                __Cr_function_fn_e4756::call(
                                    callback,
                                    Isolate_PromiseHandler {
                                        function_info: JSFunction::shared(
                                            Cast_JSFunction_d281(fulfill_handler, SourceLocation::CurrentIfDebug())
                                                .op_arrow()
                                                .op_arrow()
                                                .op_arrow(),
                                        ),
                                        async_: true,
                                    },
                                );
                            }
                        }
                    }
                    if caught {
                        // We've already checked that this isn't undefined or
                        // a forwarding handler
                        if IsJSFunction_Tagged_HeapObject(reject_handler.op_deref().base) {
                            __Cr_function_fn_e4756::call(
                                callback,
                                Isolate_PromiseHandler {
                                    function_info: JSFunction::shared(
                                        Cast_JSFunction_d281(reject_handler, SourceLocation::CurrentIfDebug())
                                            .op_arrow()
                                            .op_arrow()
                                            .op_arrow(),
                                    ),
                                    async_: true,
                                },
                            );
                        }
                    }
                }
                caught = caught || WalkPromiseTreeInternal(isolate, next_promise, callback);
                any_caught = any_caught || caught;
                any_uncaught = any_uncaught || !caught;
            }
        } else {
            let mut suspender = DirectHandle_WasmSuspenderObject::new();
            if TryGetWasmSuspender(
                isolate,
                PromiseReaction::fulfill_handler(reaction.op_arrow().op_arrow().op_arrow()).base,
            )
            .ToHandle_WasmSuspenderObject(&raw mut suspender)
            {
                // If in the future we support Wasm exceptions or ignore listing in
                // Wasm, we will need to iterate through these frames. For now, we
                // only care about the resulting promise.
                let next_promise = DirectHandle_JSPromise::new_Tagged_JSPromise(
                    Cast_JSPromise_9add(
                        WasmSuspenderObject::promise(suspender.op_arrow().op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                let mut caught = WalkPromiseTreeInternal(isolate, next_promise, callback);
                any_caught = any_caught || caught;
                any_uncaught = any_uncaught || !caught;
            }
        }
        current = DirectHandle_Object::new_Union_Smi_PromiseReaction(direct_handle_Union_Smi_PromiseReaction(
            PromiseReaction::next(reaction.op_arrow().op_arrow().op_arrow()),
            isolate,
        ));
    }
    let mut caught: bool = any_caught && !any_uncaught;
    if !caught {
        // If there is an outer promise, follow that to see if it is caught.
        let key = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::promise_handled_by_symbol(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase_Factory));
        let outer_promise_obj = DirectHandle_Object::new_Object(JSReceiver::GetDataProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSReceiver::new_JSPromise(promise),
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key),
            AllowAllocation::new(true),
        ));
        if IsJSPromise(outer_promise_obj.op_deref()) {
            return WalkPromiseTreeInternal(
                isolate,
                Cast_JSPromise_Object_DirectHandle(outer_promise_obj, SourceLocation::CurrentIfDebug()),
                callback,
            );
        }
    }
    caught
}

pub type PromiseMethod = u32;
pub const kThen: PromiseMethod = 0;
pub const kCatch: PromiseMethod = 1;
pub const kFinally: PromiseMethod = 2;
pub const kInvalid: PromiseMethod = 3;

// Requires the iterator to be on a GetNamedProperty instruction
pub unsafe fn GetPromiseMethod(isolate: *mut Isolate, iterator: *const BytecodeArrayIterator) -> PromiseMethod {
    let object = DirectHandle_Object::new_Object(BytecodeArrayIterator::GetConstantForOperand(iterator, 1, isolate));
    if !IsString(object.op_deref()) {
        return kInvalid;
    }
    let str_ = Cast_String__Object_DirectHandle(object, SourceLocation::CurrentIfDebug());
    if String_::Equals(
        str_.op_arrow().op_arrow().op_arrow(),
        Tagged_String_::new_ReadOnly_InternalizedString(ReadOnlyRoots::new_Isolate_ptr(isolate).then_string()),
    ) {
        kThen
    } else if String_::IsEqualTo_0(
        str_.op_arrow().op_arrow().op_arrow(),
        string_view { __data_: c"catch".as_ptr(), __size_: 5 },
    ) {
        kCatch
    } else if String_::IsEqualTo_0(
        str_.op_arrow().op_arrow().op_arrow(),
        string_view { __data_: c"finally".as_ptr(), __size_: 7 },
    ) {
        kFinally
    } else {
        kInvalid
    }
}

pub unsafe fn TouchesRegister(iterator: *const BytecodeArrayIterator, index: i32) -> bool {
    let bytecode = BytecodeArrayIterator::current_bytecode(iterator);
    let num_operands = Bytecodes::NumberOfOperands(bytecode);
    let operand_types = Bytecodes::GetOperandTypes(bytecode);
    let mut i: i32 = 0;
    while i < num_operands {
        if Bytecodes::IsRegisterOperandType(*operand_types.offset(i as isize)) {
            let base_index: i32 = BytecodeArrayIterator::GetRegisterOperand(iterator, i).index();
            let mut num_registers: u32 = 0;
            if Bytecodes::IsRegisterListOperandType(*operand_types.offset(i as isize)) {
                i = i.wrapping_add(1);
                num_registers = BytecodeArrayIterator::GetRegisterCountOperand(iterator, i);
            } else {
                num_registers = Bytecodes::GetNumberOfRegistersRepresentedBy(*operand_types.offset(i as isize));
            }
            if base_index <= index
                && index < base_index.wrapping_add(checked_cast_i32_CheckOnFailure_u32(num_registers))
            {
                return true;
            }
        }
        i = i.wrapping_add(1);
    }
    if Bytecodes::WritesImplicitRegister(bytecode) {
        return BytecodeArrayIterator::GetStarTargetRegister(iterator).index() == index;
    }
    false
}

pub unsafe fn CallsCatchMethod_Isolate_ptr(
    isolate: *mut Isolate,
    bytecode_array: Handle_BytecodeArray,
    offset: i32,
) -> bool {
    let mut iterator = rt::room!(BytecodeArrayIterator);
    BytecodeArrayIterator::ctor(&raw mut iterator, bytecode_array, offset);
    let _iterator = rt::guard(&raw mut iterator);
    while !BytecodeArrayIterator::done(&raw const iterator) {
        // We should be on a call instruction of some kind. While we could check
        // this, it may be difficult to create an exhaustive list of instructions
        // that could call, such as property getters, but at a minimum this
        // instruction should write to the accumulator.
        if !Bytecodes::WritesAccumulator(BytecodeArrayIterator::current_bytecode(&raw const iterator)) {
            return false;
        }
        BytecodeArrayIterator::Advance(&raw mut iterator);
        // While usually the next instruction is a Star, sometimes we store and
        // reload from context first.
        if BytecodeArrayIterator::done(&raw const iterator) {
            return false;
        }
        if BytecodeArrayIterator::current_bytecode(&raw const iterator) == bytecode::kStaCurrentContextSlot
            || BytecodeArrayIterator::current_bytecode(&raw const iterator) == bytecode::kStaCurrentContextSlotNoCell
        {
            // Step over patterns like:
            //     StaCurrentContextSlot[NoCell] [x]
            //     LdaImmutableCurrentContextSlot/LdaCurrentContext[NoCell] [x]
            let slot = BytecodeArrayIterator::GetContextSlotOperand(&raw const iterator, 0);
            BytecodeArrayIterator::Advance(&raw mut iterator);
            if !BytecodeArrayIterator::done(&raw const iterator)
                && (BytecodeArrayIterator::current_bytecode(&raw const iterator)
                    == bytecode::kLdaImmutableCurrentContextSlot
                    || BytecodeArrayIterator::current_bytecode(&raw const iterator) == bytecode::kLdaCurrentContextSlot
                    || BytecodeArrayIterator::current_bytecode(&raw const iterator)
                        == bytecode::kLdaCurrentContextSlotNoCell)
            {
                if BytecodeArrayIterator::GetContextSlotOperand(&raw const iterator, 0) != slot {
                    return false;
                }
                BytecodeArrayIterator::Advance(&raw mut iterator);
            }
        } else if BytecodeArrayIterator::current_bytecode(&raw const iterator) == bytecode::kStaContextSlot
            || BytecodeArrayIterator::current_bytecode(&raw const iterator) == bytecode::kStaContextSlotNoCell
        {
            // Step over patterns like:
            //     StaContextSlot[NoCell] r_x [y] [z]
            //     LdaContextSlot[NoCell] r_x [y] [z]
            let context: i32 = BytecodeArrayIterator::GetRegisterOperand(&raw const iterator, 0).index();
            let slot = BytecodeArrayIterator::GetContextSlotOperand(&raw const iterator, 1);
            let depth = BytecodeArrayIterator::GetUnsignedImmediateOperand(&raw const iterator, 2);
            BytecodeArrayIterator::Advance(&raw mut iterator);
            if !BytecodeArrayIterator::done(&raw const iterator)
                && (BytecodeArrayIterator::current_bytecode(&raw const iterator) == bytecode::kLdaImmutableContextSlot
                    || BytecodeArrayIterator::current_bytecode(&raw const iterator) == bytecode::kLdaContextSlot
                    || BytecodeArrayIterator::current_bytecode(&raw const iterator) == bytecode::kLdaContextSlotNoCell)
            {
                if BytecodeArrayIterator::GetRegisterOperand(&raw const iterator, 0).index() != context
                    || BytecodeArrayIterator::GetContextSlotOperand(&raw const iterator, 1) != slot
                    || BytecodeArrayIterator::GetUnsignedImmediateOperand(&raw const iterator, 2) != depth
                {
                    return false;
                }
                BytecodeArrayIterator::Advance(&raw mut iterator);
            }
        } else if BytecodeArrayIterator::current_bytecode(&raw const iterator) == bytecode::kStaLookupSlot {
            // Step over patterns like:
            //     StaLookupSlot [x] [_]
            //     LdaLookupSlot [x]
            let slot = BytecodeArrayIterator::GetConstantPoolIndexOperand(&raw const iterator, 0);
            BytecodeArrayIterator::Advance(&raw mut iterator);
            if !BytecodeArrayIterator::done(&raw const iterator)
                && (BytecodeArrayIterator::current_bytecode(&raw const iterator) == bytecode::kLdaLookupSlot
                    || BytecodeArrayIterator::current_bytecode(&raw const iterator)
                        == bytecode::kLdaLookupSlotInsideTypeof)
            {
                if BytecodeArrayIterator::GetConstantPoolIndexOperand(&raw const iterator, 0) != slot {
                    return false;
                }
                BytecodeArrayIterator::Advance(&raw mut iterator);
            }
        }
        // Next instruction should be a Star (store accumulator to register)
        if BytecodeArrayIterator::done(&raw const iterator)
            || !Bytecodes::IsAnyStar(BytecodeArrayIterator::current_bytecode(&raw const iterator))
        {
            return false;
        }
        // The register it stores to will be assumed to be our promise
        let promise_register: i32 = BytecodeArrayIterator::GetStarTargetRegister(&raw const iterator).index();
        BytecodeArrayIterator::Advance(&raw mut iterator);
        // We should be on a GetNamedProperty instruction.
        if BytecodeArrayIterator::done(&raw const iterator)
            || BytecodeArrayIterator::current_bytecode(&raw const iterator) != bytecode::kGetNamedProperty
            || BytecodeArrayIterator::GetRegisterOperand(&raw const iterator, 0).index() != promise_register
        {
            return false;
        }
        let method = GetPromiseMethod(isolate, &raw const iterator);
        if method as i32 == kInvalid as i32 {
            return false;
        }
        BytecodeArrayIterator::Advance(&raw mut iterator);
        // Next instruction should be a Star (save immediate to register)
        if BytecodeArrayIterator::done(&raw const iterator)
            || !Bytecodes::IsAnyStar(BytecodeArrayIterator::current_bytecode(&raw const iterator))
        {
            return false;
        }
        // This register contains the method we will eventually invoke
        let method_register: i32 = BytecodeArrayIterator::GetStarTargetRegister(&raw const iterator).index();
        if method_register == promise_register {
            return false;
        }
        // Now we step over multiple instructions creating the arguments for the
        // method.
        loop {
            BytecodeArrayIterator::Advance(&raw mut iterator);
            if BytecodeArrayIterator::done(&raw const iterator) {
                return false;
            }
            let bytecode = BytecodeArrayIterator::current_bytecode(&raw const iterator);
            if bytecode == bytecode::kCallProperty1 || bytecode == bytecode::kCallProperty2 {
                // This is a call property call of the right size, but is it a call of
                // the method and on the promise?
                if BytecodeArrayIterator::GetRegisterOperand(&raw const iterator, 0).index() == method_register
                    && BytecodeArrayIterator::GetRegisterOperand(&raw const iterator, 1).index() == promise_register
                {
                    // This is our method call, but does it catch?
                    if method as i32 == kCatch as i32
                        || (method as i32 == kThen as i32 && bytecode == bytecode::kCallProperty2)
                    {
                        return true;
                    }
                    // Break out of the inner loop, continuing the outer loop. We
                    // will use the same procedure to check for chained method calls.
                    break;
                }
            }
            // Check for some instructions that should make us give up scanning.
            if Bytecodes::IsJump(bytecode)
                || Bytecodes::IsSwitch(bytecode)
                || Bytecodes::Returns(bytecode)
                || Bytecodes::UnconditionallyThrows(bytecode)
            {
                // Stop scanning at control flow instructions that aren't calls
                return false;
            }
            if TouchesRegister(&raw const iterator, promise_register)
                || TouchesRegister(&raw const iterator, method_register)
            {
                // Stop scanning at instruction that unexpectedly interacts with one of
                // the registers we care about.
                return false;
            }
        }
    }
    false
}

pub unsafe fn CallsCatchMethod(iterator: *const StackFrameSummaryIterator) -> bool {
    if !StackFrame::is_javascript(StackFrameSummaryIterator::frame(iterator)) {
        return false;
    }
    if FrameSummary::IsJavaScript(StackFrameSummaryIterator::frame_summary(iterator)) {
        let js_summary: *const FrameSummary_JavaScriptFrameSummary =
            FrameSummary::AsJavaScript(StackFrameSummaryIterator::frame_summary(iterator));
        let mut bytecode_array = Tagged_BytecodeArray::new();
        if TryCast_BytecodeArray_1b36(
            AbstractCode::ToUnionType(
                FrameSummary_JavaScriptFrameSummary::abstract_code(js_summary).op_arrow().op_arrow(),
            ),
            &raw mut bytecode_array,
        ) {
            if CallsCatchMethod_Isolate_ptr(
                StackFrameSummaryIterator::isolate(iterator),
                handle_BytecodeArray(bytecode_array, StackFrameSummaryIterator::isolate(iterator)),
                FrameSummary_JavaScriptFrameSummary::code_offset(js_summary),
            ) {
                return true;
            }
        }
    }
    false
}

impl Isolate {
    pub unsafe fn WalkCallStackAndPromiseTree(
        this: *mut Self,
        mut rejected_promise: MaybeDirectHandle_JSPromise,
        callback: *const __Cr_function_fn_e4756,
    ) -> bool {
        let mut is_promise_rejection: bool = false;
        let mut promise = DirectHandle_JSPromise::new();
        if rejected_promise.ToHandle_JSPromise(&raw mut promise) {
            is_promise_rejection = true;
            // If the promise has reactions, follow them and assume we are done. If
            // it has no reactions, assume promise is returned up the call stack and
            // trace accordingly. If the promise is not pending, it has no reactions
            // and is probably the result of a call to Promise.reject().
            if JSPromise::status(promise.op_arrow().op_arrow().op_arrow()) as i32 != Promise::kPending as i32 {
                // Ignore this promise; set to null
                rejected_promise = MaybeDirectHandle_JSPromise::new();
            } else if IsSmi_Tagged_Object(JSPromise::reactions(promise.op_arrow().op_arrow().op_arrow())) {
                // Also check that there is no outer promise
                let key = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::promise_handled_by_symbol(
                    Self::factory(this) as *mut FactoryBase_Factory,
                ));
                if !IsJSPromise(
                    JSReceiver::GetDataProperty_Isolate_ptr(
                        this,
                        DirectHandle_JSReceiver::new_JSPromise(promise),
                        DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key),
                        AllowAllocation::new(true),
                    )
                    .op_deref(),
                ) {
                    // Ignore this promise; set to null
                    rejected_promise = MaybeDirectHandle_JSPromise::new();
                }
            }
        }
        if !is_promise_rejection
            && Self::TopExceptionHandlerType(this, Tagged_Object::new())
                == isolate_exception_handler_type::kExternalTryCatch
        {
            return true;
        }
        // Search for an exception handler by performing a full walk over the stack.
        {
            rt::large!(iter, StackFrameSummaryIterator);
            StackFrameSummaryIterator::ctor(iter, this);
            let _iter = rt::guard(iter);
            while !StackFrameSummaryIterator::done(iter) {
                let prediction = PredictExceptionCatchAtFrame(iter);
                let mut caught = false;
                if rejected_promise.is_null() {
                    match prediction {
                        Self::NOT_CAUGHT => {
                            // Uncaught unless this is a promise rejection and the code will call
                            // .catch()
                            caught = is_promise_rejection && CallsCatchMethod(iter);
                        }
                        Self::CAUGHT_BY_ASYNC_AWAIT => {
                            // Uncaught unless this is a promise rejection and the code will call
                            // .catch()
                            caught = is_promise_rejection && CallsCatchMethod(iter);
                            // Exceptions turn into promise rejections here
                            is_promise_rejection = true;
                        }
                        Self::CAUGHT_BY_PROMISE => {
                            // Exceptions turn into promise rejections here
                            // TODO(leese): Perhaps we can handle the case where the reject method
                            // is called in the promise constructor and it is still on the stack
                            // by ignoring all try/catches on the stack until we get to the right
                            // CAUGHT_BY_PROMISE?
                            is_promise_rejection = true;
                            caught = false;
                        }
                        Self::CAUGHT_BY_EXTERNAL => {
                            caught = !is_promise_rejection;
                        }
                        Self::CAUGHT_BY_JAVASCRIPT => {
                            caught = true;
                            let summary: *const FrameSummary = StackFrameSummaryIterator::frame_summary(iter);
                            if is_promise_rejection && FrameSummary::IsJavaScript(summary) {
                                // If the catch happens in an async function, assume it will
                                // await this promise. Alternately, if the code will call .catch,
                                // assume it is on this promise.
                                caught = IsAsyncFunction(SharedFunctionInfo::kind(
                                    JSFunction::shared(
                                        FrameSummary_JavaScriptFrameSummary::function(FrameSummary::AsJavaScript(
                                            StackFrameSummaryIterator::frame_summary(iter),
                                        ))
                                        .op_arrow()
                                        .op_arrow(),
                                    )
                                    .op_arrow(),
                                )) || CallsCatchMethod(iter);
                            }
                        }
                        _ => {}
                    }
                } else {
                    // The frame that calls the reject handler will not catch that promise
                    // regardless of what else it does. We will trace where this rejection
                    // goes according to its reaction callbacks, but we first need to handle
                    // the topmost debuggable frame just to ensure there is a debuggable
                    // frame and to permit ignore listing there.
                    caught = false;
                }
                if StackFrame::is_javascript(StackFrameSummaryIterator::frame(iter)) {
                    let mut debuggable: bool = false;
                    let summary: *const FrameSummary = StackFrameSummaryIterator::frame_summary(iter);
                    if FrameSummary::IsJavaScript(summary) {
                        let info = JSFunction::shared(
                            FrameSummary_JavaScriptFrameSummary::function(FrameSummary::AsJavaScript(summary))
                                .op_arrow()
                                .op_arrow(),
                        );
                        if SharedFunctionInfo::IsSubjectToDebugging(info.op_arrow()) {
                            __Cr_function_fn_e4756::call(
                                callback,
                                Isolate_PromiseHandler { function_info: info, async_: false },
                            );
                            debuggable = true;
                        }
                    }
                    // Ignore the rest of the call stack if this is a rejection and the
                    // promise has handlers; we will trace where the rejection goes instead
                    // of where it came from.
                    if debuggable && !rejected_promise.is_null() {
                        break;
                    }
                }
                if caught {
                    return true;
                }
                StackFrameSummaryIterator::Advance(iter);
            }
        }
        if rejected_promise.is_null() {
            // Now follow promises if this is a promise reaction job.
            rejected_promise = TryGetCurrentTaskPromise(this);
        }
        if rejected_promise.ToHandle_JSPromise(&raw mut promise) {
            return WalkPromiseTreeInternal(this, promise, callback);
        }
        // Nothing caught.
        false
    }

    pub unsafe fn SetCaptureStackTraceForUncaughtExceptions(
        this: *mut Self,
        capture: bool,
        frame_limit: i32,
        options: StackTrace_StackTraceOptions,
    ) {
        (*this).capture_stack_trace_for_uncaught_exceptions_ = capture;
        (*this).stack_trace_for_uncaught_exceptions_frame_limit_ = frame_limit;
        (*this).stack_trace_for_uncaught_exceptions_options_ = options;
    }

    pub unsafe fn get_capture_stack_trace_for_uncaught_exceptions(this: *const Self) -> bool {
        (*this).capture_stack_trace_for_uncaught_exceptions_
    }

    pub unsafe fn SetAbortOnUncaughtExceptionCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate) -> bool>,
    ) {
        (*this).abort_on_uncaught_exception_callback_ = callback;
    }

    pub unsafe fn InstallConditionalFeatures(this: *mut Self, context: DirectHandle_NativeContext) {
        let global =
            direct_handle_JSGlobalObject(NativeContext::global_object(context.op_arrow().op_arrow().op_arrow()), this);
        // If some fuzzer decided to make the global object non-extensible, then
        // we can't install any features (and would CHECK-fail if we tried).
        if !Map::is_extensible(
            HeapObject::map(&raw const (*global.op_arrow().op_arrow().op_arrow()).base.base.base.base.base).op_arrow(),
        ) {
            return;
        }
        let sab_name = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::SharedArrayBuffer_string(
            Self::factory(this) as *mut FactoryBase_Factory,
        ));
        if Self::IsSharedArrayBufferConstructorEnabled(this, context) {
            if !JSObject::HasRealNamedProperty(
                this,
                DirectHandle_JSObject::new_JSGlobalObject_DirectHandle_JSGlobalObject(global),
                DirectHandle_Name::new_String__DirectHandle_String_(sab_name),
            )
            .FromMaybe(&true)
            {
                JSObject::AddProperty_DirectHandle_Name(
                    this,
                    DirectHandle_JSObject::new_JSGlobalObject_DirectHandle_JSGlobalObject(global),
                    DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::SharedArrayBuffer_string(
                        Self::factory(this) as *mut FactoryBase_Factory,
                    )),
                    DirectHandle_Object::new_JSFunction(Self::shared_array_buffer_fun(this)),
                    DONT_ENUM,
                );
            }
        }
    }

    pub unsafe fn IsSharedArrayBufferConstructorEnabled(this: *mut Self, context: DirectHandle_NativeContext) -> bool {
        if !(*v8_flags.p()).enable_sharedarraybuffer_per_context.to_bool() {
            return true;
        }
        if Self::sharedarraybuffer_constructor_enabled_callback(this).is_some() {
            let api_context = Utils::ToLocal_DirectHandle_NativeContext(context);
            return rt::known(Self::sharedarraybuffer_constructor_enabled_callback(this))(rt::same_bytes(api_context));
        }
        false
    }

    pub unsafe fn IsWasmCustomDescriptorsEnabled(this: *mut Self, context: DirectHandle_NativeContext) -> bool {
        if !(*v8_flags.p()).wasm_custom_descriptors_permitted.to_bool() {
            return false;
        }
        let callback = Self::wasm_custom_descriptors_enabled_callback(this);
        if callback.is_some() {
            let api_context = Utils::ToLocal_DirectHandle_NativeContext(context);
            if rt::known(callback)(rt::same_bytes(api_context)) {
                return true;
            }
        }
        (*v8_flags.p()).wasm_custom_descriptors.to_bool()
    }

    pub unsafe fn GetIncumbentContextSlow(this: *mut Self) -> DirectHandle_NativeContext {
        let mut it = rt::room!(JavaScriptStackFrameIterator);
        JavaScriptStackFrameIterator::ctor(&raw mut it, this);
        // 1st candidate: most-recently-entered author function's context
        // if it's newer than the last Context::BackupIncumbentScope entry.
        //
        // NOTE: This code assumes that the stack grows downward. Compare against
        // fp() rather than sp(), because sp() is kNullAddress on reconstructed
        // Fast C API caller frames whereas fp() is valid and BackupIncumbentScope
        // always resides outside JS frames.
        let top_backup_incumbent: usize = if !Self::top_backup_incumbent_scope(this).is_null() {
            Context_BackupIncumbentScope::JSStackComparableAddressPrivate(Self::top_backup_incumbent_scope(this))
        } else {
            0
        };
        if !JavaScriptStackFrameIterator::done(&raw const it)
            && (top_backup_incumbent == 0
                || StackFrame::fp(JavaScriptStackFrameIterator::frame(&raw const it) as *const StackFrame)
                    < top_backup_incumbent)
        {
            let this_1 = JavaScriptStackFrameIterator::frame(&raw const it) as *const JavaScriptFrame;
            let context =
                Cast_Context_Object_Tagged(JavaScriptFrame::context(this_1), SourceLocation::CurrentIfDebug());
            // If the topmost_script_having_context is set then it must be correct.
            return DirectHandle_NativeContext::new_Tagged_NativeContext(
                Context::native_context(context.op_arrow()),
                this,
            );
        }
        // 2nd candidate: the last Context::Scope's incumbent context if any.
        if !Self::top_backup_incumbent_scope(this).is_null() {
            let incumbent_context = (*Self::top_backup_incumbent_scope(this)).backup_incumbent_context_;
            return Utils::OpenDirectHandle_Context_ptr(Local_Context::op_deref(&raw const incumbent_context), false);
        }
        // Last candidate: the entered context or microtask context.
        // Given that there is no other author function is running, there must be
        // no cross-context function running, then the incumbent realm must match
        // the entry realm.
        let entered_context = crate::include::v8_isolate::Isolate::GetEnteredOrMicrotaskContext(
            this as *mut crate::include::v8_isolate::Isolate,
        );
        Utils::OpenDirectHandle_Context_ptr(Local_Context::op_deref(&raw const entered_context), false)
    }

    pub unsafe fn ArchiveThread(this: *mut Self, to: *mut i8) -> *mut i8 {
        MemCopy(to as *mut rt::c_void, Self::thread_local_top(this) as *const rt::c_void, size_of::<ThreadLocalTop>());
        to.add(size_of::<ThreadLocalTop>())
    }

    pub unsafe fn RestoreThread(this: *mut Self, from: *mut i8) -> *mut i8 {
        MemCopy(
            Self::thread_local_top(this) as *mut rt::c_void,
            from as *const rt::c_void,
            size_of::<ThreadLocalTop>(),
        );
        from.add(size_of::<ThreadLocalTop>())
    }

    pub unsafe fn ReleaseSharedPtrs(this: *mut Self) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).managed_ptr_destructors_mutex_));
        let delete_pointers = Isolate_ReleaseSharedPtrs_Lambda { this_: this };
        Isolate_ReleaseSharedPtrs_Lambda::call(
            &raw const delete_pointers,
            &raw mut (*this).managed_ptr_destructors_head_,
        );
        if Self::is_shared_space_isolate(this) {
            Isolate_ReleaseSharedPtrs_Lambda::call(
                &raw const delete_pointers,
                &raw mut (*this).shared_managed_ptr_destructors_head_,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate_ReleaseSharedPtrs_Lambda {
    pub this_: *mut Isolate,
}

impl Isolate_ReleaseSharedPtrs_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, list: *mut *mut ManagedPtrDestructor) {
        while !(*list).is_null() {
            let mut l = *list;
            let mut n: *mut ManagedPtrDestructor = std::ptr::null_mut::<ManagedPtrDestructor>();
            *list = std::ptr::null_mut::<ManagedPtrDestructor>();
            while !l.is_null() {
                ExternalMemoryAccounter::Decrease(
                    l as *mut ExternalMemoryAccounter,
                    (*this).this_ as *mut crate::include::v8_isolate::Isolate,
                    (*l).estimated_size_,
                );
                rt::known((*l).destructor_)((*l).shared_ptr_ptr_);
                n = (*l).next_;
                if !l.is_null() {
                    ManagedPtrDestructor::dtor(l);
                    Malloced::op_delete(l as *mut rt::c_void);
                }
                l = n;
            }
        }
    }
}

impl Isolate {
    pub unsafe fn IsBuiltinTableHandleLocation(this: *mut Self, handle_location: *mut usize) -> bool {
        let location = FullObjectSlot::new_usize_ptr(handle_location);
        let first_root = FullObjectSlot::new_usize_ptr(Self::builtin_table(this));
        let last_root: FullObjectSlot = first_root.base.op_add(crate::builtin_definitions::COUNT as u32);
        if location.base.op_ge(last_root.base) {
            return false;
        }
        if location.base.op_lt(first_root.base) {
            return false;
        }
        true
    }

    pub unsafe fn RegisterManagedPtrDestructor(this: *mut Self, destructor: *mut ManagedPtrDestructor) {
        if *SharedFlag::to_bool_ref(&raw const (*destructor).shared_) && !Self::is_shared_space_isolate(this) {
            Self::RegisterManagedPtrDestructor(Self::shared_space_isolate(this), destructor);
            return;
        }
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).managed_ptr_destructors_mutex_));
        let list: *mut *mut ManagedPtrDestructor = if *SharedFlag::to_bool_ref(&raw const (*destructor).shared_) {
            &raw mut (*this).shared_managed_ptr_destructors_head_
        } else {
            &raw mut (*this).managed_ptr_destructors_head_
        };
        if !(*list).is_null() {
            (**list).prev_ = destructor;
        }
        (*destructor).next_ = *list;
        *list = destructor;
    }

    pub unsafe fn UnregisterManagedPtrDestructor(this: *mut Self, destructor: *mut ManagedPtrDestructor) {
        if *SharedFlag::to_bool_ref(&raw const (*destructor).shared_) && !Self::is_shared_space_isolate(this) {
            Self::UnregisterManagedPtrDestructor(Self::shared_space_isolate(this), destructor);
            return;
        }
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).managed_ptr_destructors_mutex_));
        if !(*destructor).prev_.is_null() {
            (*(*destructor).prev_).next_ = (*destructor).next_;
        } else {
            let list: *mut *mut ManagedPtrDestructor = if *SharedFlag::to_bool_ref(&raw const (*destructor).shared_) {
                &raw mut (*this).shared_managed_ptr_destructors_head_
            } else {
                &raw mut (*this).managed_ptr_destructors_head_
            };
            *list = (*destructor).next_;
        }
        if !(*destructor).next_.is_null() {
            (*(*destructor).next_).prev_ = (*destructor).prev_;
        }
        (*destructor).prev_ = std::ptr::null_mut::<ManagedPtrDestructor>();
        (*destructor).next_ = std::ptr::null_mut::<ManagedPtrDestructor>();
    }

    // static
    pub unsafe fn IterateRegistersAndStackOfSimulator(visitor: *mut StackVisitor) {
        let isolate = Self::TryGetCurrent();
        if isolate.is_null() {}
    }

    pub unsafe fn IsOnCentralStack_usize(this: *mut Self, addr: usize) -> bool {
        let stack = SimulatorStack::GetCentralStackView(this);
        let stack_base = stack.end() as usize;
        if addr > stack_base {
            return false;
        }
        let stack_top = stack.begin() as usize;
        if stack_top < addr {
            return true;
        }
        // V8's stack limit is a conservative estimate.
        // Try to use the real stack limit now to avoid false negatives.
        // This is a slow operation on some configurations, so only use this as a
        // fallback.
        let real_stack_top: usize = Stack::GetReservedStackLimit().to_usize();
        if real_stack_top != kNullAddress && real_stack_top < addr {
            return true;
        }
        false
    }

    pub unsafe fn IsOnCentralStack(this: *mut Self) -> bool {
        Self::IsOnCentralStack_usize(this, GetCurrentStackPosition())
    }

    pub unsafe fn AddSharedWasmMemory(this: *mut Self, memory_object: DirectHandle_WasmMemoryObject) {
        let mut shared_wasm_memories =
            DirectHandle_WeakArrayList::new_WeakArrayList(Factory::shared_wasm_memories(Self::factory(this)));
        // Avoid adding the same memory object multiple times.
        if WeakArrayList::Contains(
            shared_wasm_memories.op_arrow().op_arrow().op_arrow(),
            Tagged_MaybeObject::new_Weak_WasmMemoryObject(MakeWeak_WasmMemoryObject(memory_object.op_deref())),
        ) {
            return;
        }
        shared_wasm_memories = WeakArrayList::Append(
            this,
            shared_wasm_memories,
            MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_WasmMemoryObject(memory_object)),
            allocation_type::kYoung,
        );
        Heap::set_shared_wasm_memories(Self::heap(this), shared_wasm_memories.op_deref());
    }

    pub unsafe fn SwitchStacks_2_1(
        this: *mut Self,
        from: *mut StackMemory,
        to: *mut StackMemory,
        sp: usize,
        fp: usize,
        pc: usize,
    ) {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpEQImpl_StackState_StackState((*StackMemory::jmpbuf(from)).state, JumpBuffer::Active);
        rt::check!(_cmp, V8_Fatal, c"from->jmpbuf()->state == wasm::JumpBuffer::Active");
        let is_resume: bool = 1 == JumpBuffer::Suspended;
        (*StackMemory::jmpbuf(from)).state = 2;
        (*StackMemory::jmpbuf(from)).sp = sp;
        (*StackMemory::jmpbuf(from)).fp = fp;
        (*StackMemory::jmpbuf(from)).pc = pc;
        (*StackMemory::jmpbuf(from)).stack_limit = StackGuard::real_jslimit(Self::stack_guard(this)) as *mut rt::c_void;
        (*StackMemory::jmpbuf(from)).is_on_central_stack =
            (*Self::thread_local_top(this)).is_on_central_stack_flag_ != 0;
        StackMemory::set_contains_only_old_pointers(from, false);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpEQImpl_StackState_StackState((*StackMemory::jmpbuf(to)).state, 1);
        rt::check!(_cmp, V8_Fatal, c"to->jmpbuf()->state == expected_target_state");
        (*StackMemory::jmpbuf(to)).state = JumpBuffer::Active;
        IsolateData::set_active_stack(Self::isolate_data(this), to);
        // To resume multiple stacks at once, we have to update the parent of the
        // tail of the list:
        let mut tail = to;
        while !(*StackMemory::jmpbuf(tail)).parent.is_null() {
            tail = (*StackMemory::jmpbuf(tail)).parent;
        }
        (*StackMemory::jmpbuf(tail)).parent = from;
        let limit = (*StackMemory::jmpbuf(to)).stack_limit as usize;
        // Synchronize the stack limit with the active continuation for
        // stack-switching. This can be done before or after changing the stack
        // pointer itself, as long as we update both before the next stack check.
        // {StackGuard::SetStackLimitForStackSwitching} doesn't update the value of
        // the jslimit if it contains a sentinel value, and it is also thread-safe. So
        // if an interrupt is requested before, during or after this call, it will be
        // preserved and handled at the next stack check.
        StackGuard::SetStackLimitForStackSwitching(Self::stack_guard(this), limit);
        // Update the central stack info.
        if (*StackMemory::jmpbuf(to)).is_on_central_stack {
            (*Self::thread_local_top(this)).is_on_central_stack_flag_ = true as u8;
            (*Self::thread_local_top(this)).central_stack_sp_ = StackMemory::central_stack_sp(to);
            (*Self::thread_local_top(this)).central_stack_limit_ = (*StackMemory::jmpbuf(to)).stack_limit as usize;
        } else if (*Self::thread_local_top(this)).is_on_central_stack_flag_ != 0 {
            (*Self::thread_local_top(this)).is_on_central_stack_flag_ = false as u8;
            if is_resume {
                // Record the current central stack SP, we will switch back to it for
                // non-wasm calls. Save the previous value to restore it when we return to
                // this stack.
                StackMemory::set_central_stack_sp(from, (*Self::thread_local_top(this)).central_stack_sp_);
                (*Self::thread_local_top(this)).central_stack_sp_ = (*StackMemory::jmpbuf(from)).sp;
                (*Self::thread_local_top(this)).central_stack_limit_ =
                    (*StackMemory::jmpbuf(from)).stack_limit as usize;
            }
        }
    }

    pub unsafe fn SwitchStacks_3_2(
        this: *mut Self,
        from: *mut StackMemory,
        to: *mut StackMemory,
        sp: usize,
        fp: usize,
        pc: usize,
    ) {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpEQImpl_StackState_StackState((*StackMemory::jmpbuf(from)).state, JumpBuffer::Active);
        rt::check!(_cmp, V8_Fatal, c"from->jmpbuf()->state == wasm::JumpBuffer::Active");
        let is_resume: bool = 2 == JumpBuffer::Suspended;
        (*StackMemory::jmpbuf(from)).state = 3;
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpEQImpl_StackState_StackState((*StackMemory::jmpbuf(to)).state, 2);
        rt::check!(_cmp, V8_Fatal, c"to->jmpbuf()->state == expected_target_state");
        (*StackMemory::jmpbuf(to)).state = JumpBuffer::Active;
        IsolateData::set_active_stack(Self::isolate_data(this), to);
        // Return or suspend.
        let mut prev = from;
        let mut skipped = (*StackMemory::jmpbuf(from)).parent;
        while skipped != to {
            prev = skipped;
            skipped = (*StackMemory::jmpbuf(skipped)).parent;
        }
        // Clear the parent to mark the end of the suspended stack chain.
        (*StackMemory::jmpbuf(prev)).parent = std::ptr::null_mut::<StackMemory>();
        let limit = (*StackMemory::jmpbuf(to)).stack_limit as usize;
        // Synchronize the stack limit with the active continuation for
        // stack-switching. This can be done before or after changing the stack
        // pointer itself, as long as we update both before the next stack check.
        // {StackGuard::SetStackLimitForStackSwitching} doesn't update the value of
        // the jslimit if it contains a sentinel value, and it is also thread-safe. So
        // if an interrupt is requested before, during or after this call, it will be
        // preserved and handled at the next stack check.
        StackGuard::SetStackLimitForStackSwitching(Self::stack_guard(this), limit);
        // Update the central stack info.
        if (*StackMemory::jmpbuf(to)).is_on_central_stack {
            (*Self::thread_local_top(this)).is_on_central_stack_flag_ = true as u8;
            (*Self::thread_local_top(this)).central_stack_sp_ = StackMemory::central_stack_sp(to);
            (*Self::thread_local_top(this)).central_stack_limit_ = (*StackMemory::jmpbuf(to)).stack_limit as usize;
        } else if (*Self::thread_local_top(this)).is_on_central_stack_flag_ != 0 {
            (*Self::thread_local_top(this)).is_on_central_stack_flag_ = false as u8;
            if is_resume {
                // Record the current central stack SP, we will switch back to it for
                // non-wasm calls. Save the previous value to restore it when we return to
                // this stack.
                StackMemory::set_central_stack_sp(from, (*Self::thread_local_top(this)).central_stack_sp_);
                (*Self::thread_local_top(this)).central_stack_sp_ = (*StackMemory::jmpbuf(from)).sp;
                (*Self::thread_local_top(this)).central_stack_limit_ =
                    (*StackMemory::jmpbuf(from)).stack_limit as usize;
            }
        }
    }

    pub unsafe fn SwitchStacks_1_2(
        this: *mut Self,
        from: *mut StackMemory,
        to: *mut StackMemory,
        sp: usize,
        fp: usize,
        pc: usize,
    ) {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpEQImpl_StackState_StackState((*StackMemory::jmpbuf(from)).state, JumpBuffer::Active);
        rt::check!(_cmp, V8_Fatal, c"from->jmpbuf()->state == wasm::JumpBuffer::Active");
        let is_resume: bool = 2 == JumpBuffer::Suspended;
        (*StackMemory::jmpbuf(from)).state = 1;
        (*StackMemory::jmpbuf(from)).sp = sp;
        (*StackMemory::jmpbuf(from)).fp = fp;
        (*StackMemory::jmpbuf(from)).pc = pc;
        (*StackMemory::jmpbuf(from)).stack_limit = StackGuard::real_jslimit(Self::stack_guard(this)) as *mut rt::c_void;
        (*StackMemory::jmpbuf(from)).is_on_central_stack =
            (*Self::thread_local_top(this)).is_on_central_stack_flag_ != 0;
        StackMemory::set_contains_only_old_pointers(from, false);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpEQImpl_StackState_StackState((*StackMemory::jmpbuf(to)).state, 2);
        rt::check!(_cmp, V8_Fatal, c"to->jmpbuf()->state == expected_target_state");
        (*StackMemory::jmpbuf(to)).state = JumpBuffer::Active;
        IsolateData::set_active_stack(Self::isolate_data(this), to);
        // Return or suspend.
        let mut prev = from;
        let mut skipped = (*StackMemory::jmpbuf(from)).parent;
        while skipped != to {
            prev = skipped;
            skipped = (*StackMemory::jmpbuf(skipped)).parent;
        }
        // Clear the parent to mark the end of the suspended stack chain.
        (*StackMemory::jmpbuf(prev)).parent = std::ptr::null_mut::<StackMemory>();
        let limit = (*StackMemory::jmpbuf(to)).stack_limit as usize;
        // Synchronize the stack limit with the active continuation for
        // stack-switching. This can be done before or after changing the stack
        // pointer itself, as long as we update both before the next stack check.
        // {StackGuard::SetStackLimitForStackSwitching} doesn't update the value of
        // the jslimit if it contains a sentinel value, and it is also thread-safe. So
        // if an interrupt is requested before, during or after this call, it will be
        // preserved and handled at the next stack check.
        StackGuard::SetStackLimitForStackSwitching(Self::stack_guard(this), limit);
        // Update the central stack info.
        if (*StackMemory::jmpbuf(to)).is_on_central_stack {
            (*Self::thread_local_top(this)).is_on_central_stack_flag_ = true as u8;
            (*Self::thread_local_top(this)).central_stack_sp_ = StackMemory::central_stack_sp(to);
            (*Self::thread_local_top(this)).central_stack_limit_ = (*StackMemory::jmpbuf(to)).stack_limit as usize;
        } else if (*Self::thread_local_top(this)).is_on_central_stack_flag_ != 0 {
            (*Self::thread_local_top(this)).is_on_central_stack_flag_ = false as u8;
            if is_resume {
                // Record the current central stack SP, we will switch back to it for
                // non-wasm calls. Save the previous value to restore it when we return to
                // this stack.
                StackMemory::set_central_stack_sp(from, (*Self::thread_local_top(this)).central_stack_sp_);
                (*Self::thread_local_top(this)).central_stack_sp_ = (*StackMemory::jmpbuf(from)).sp;
                (*Self::thread_local_top(this)).central_stack_limit_ =
                    (*StackMemory::jmpbuf(from)).stack_limit as usize;
            }
        }
    }

    pub unsafe fn RetireWasmStack(this: *mut Self, stack: *mut StackMemory) {
        ExternalPointerTable_ManagedResource::ClearExternalPointerTableEntry(
            stack as *mut ExternalPointerTable_ManagedResource,
        );
        let index = StackMemory::index(stack);
        let mut stack_ptr =
            unique_ptr_StackMemory::new(vector_unique_ptr_StackMemory::op_index(Self::wasm_stacks(this), index));
        let _stack_ptr = rt::guard(&raw mut stack_ptr);
        if index != vector_unique_ptr_StackMemory::size(Self::wasm_stacks(this)).wrapping_sub(1) {
            let a_1 = vector_unique_ptr_StackMemory::back(Self::wasm_stacks(this));
            unique_ptr_StackMemory::op_assign(
                vector_unique_ptr_StackMemory::op_index(Self::wasm_stacks(this), index),
                a_1,
            );
            StackMemory::set_index(
                (*vector_unique_ptr_StackMemory::op_index(Self::wasm_stacks(this), index)).op_arrow(),
                index,
            );
        }
        vector_unique_ptr_StackMemory::pop_back(Self::wasm_stacks(this));
        StackPool::Add(Self::stack_pool(this), unique_ptr_StackMemory::new(&raw mut stack_ptr));
    }

    pub unsafe fn NewWasmOrphanedGlobalHandle(this: *mut Self) -> *mut WasmOrphanedGlobalHandle {
        WasmEngine::NewOrphanedGlobalHandle(&raw mut (*this).wasm_orphaned_handle_)
    }
}

impl Isolate_PerIsolateThreadData {
    pub unsafe fn dtor(this: *mut Self) {}
}

impl Isolate_ThreadDataTable {
    pub unsafe fn Lookup(this: *mut Self, thread_id: ThreadId) -> *mut Isolate_PerIsolateThreadData {
        let t = unordered_map_ThreadId_76b7::find(&raw mut (*this).table_, &raw const thread_id);
        if op_eq___hash_map_iterator_40d1_ref(t, unordered_map_ThreadId_76b7::end(&raw mut (*this).table_)) {
            return std::ptr::null_mut::<Isolate_PerIsolateThreadData>();
        }
        (*t.op_arrow()).second
    }

    pub unsafe fn Insert(this: *mut Self, data: *mut Isolate_PerIsolateThreadData) {
        let inserted = unordered_map_ThreadId_76b7::insert_cc10(
            &raw mut (*this).table_,
            &mut make_pair_ThreadId_ref_a18e((*data).thread_id_, data),
        )
        .second;
        rt::check!(inserted, V8_Fatal, c"inserted");
    }

    pub unsafe fn Remove(this: *mut Self, data: *mut Isolate_PerIsolateThreadData) {
        unordered_map_ThreadId_76b7::erase(&raw mut (*this).table_, &raw const (*data).thread_id_);
        if !data.is_null() {
            Isolate_PerIsolateThreadData::dtor(data);
            rt::operator_delete(data as *mut rt::c_void);
        }
    }

    pub unsafe fn RemoveAllThreads(this: *mut Self) {
        let mut begin_1 = unordered_map_ThreadId_76b7::begin(&raw mut (*this).table_);
        let end_1 = unordered_map_ThreadId_76b7::end(&raw mut (*this).table_);
        while !op_eq___hash_map_iterator_40d1_ref(begin_1, end_1) {
            let x: *mut pair_const_ThreadId_3104 = begin_1.op_deref();
            if !(*x).second.is_null() {
                Isolate_PerIsolateThreadData::dtor((*x).second);
                rt::operator_delete((*x).second as *mut rt::c_void);
            }
            __hash_map_iterator_40d1::op_inc(&raw mut begin_1);
        }
        unordered_map_ThreadId_76b7::clear(&raw mut (*this).table_);
    }
}

impl Isolate {
    // static
    pub unsafe fn New() -> *mut Self { Self::New_IsolateGroup_ptr(IsolateGroup::AcquireDefault()) }

    // static
    pub unsafe fn New_IsolateGroup_ptr(group: *mut IsolateGroup) -> *mut Self { Self::Allocate(group) }

    // static
    pub unsafe fn Allocate(group: *mut IsolateGroup) -> *mut Self {
        // Allocate Isolate itself on C++ heap, ensuring page alignment.
        let isolate_ptr = AlignedAlloc(size_of::<Self>(), kMinimumOSPageSize as usize);
        // IsolateAllocator manages the virtual memory resources for the Isolate.
        let isolate: *mut Self = Self::op_new(size_of::<Self>(), isolate_ptr) as *mut Self;
        Self::ctor(isolate, group);
        isolate
    }

    // static
    pub unsafe fn Delete(isolate: *mut Self) {
        Self::Deinitialize(isolate);
        Self::Free(isolate);
    }

    // static
    pub unsafe fn Deinitialize(isolate: *mut Self) {
        // Temporarily set this isolate as current so that various parts of
        // the isolate can access it in their destructors without having a
        // direct pointer. We don't use Enter/Exit here to avoid
        // initializing the thread data.
        let saved_data = Self::CurrentPerIsolateThreadData();
        let saved_isolate = Self::TryGetCurrent();
        Self::SetIsolateThreadLocals(isolate, std::ptr::null_mut::<Isolate_PerIsolateThreadData>());
        Self::set_thread_id(isolate, ThreadId::Current());
        Heap::SetStackStart(Self::heap(isolate));
        Self::Deinit(isolate);
        let group = Self::isolate_group(isolate);
        Self::dtor(isolate);
        // Only release the group once all other Isolate members have been destroyed.
        IsolateGroup::Release(group);
        // Restore the previous current isolate.
        Self::SetIsolateThreadLocals(saved_isolate, saved_data);
    }

    // static
    pub unsafe fn Free(isolate: *mut Self) {
        // Free the memory allocated for the Isolate.
        AlignedFree(isolate as *mut rt::c_void);
    }

    pub unsafe fn SetUpFromReadOnlyArtifacts(this: *mut Self, artifacts: *mut ReadOnlyArtifacts) {
        let id = ReadOnlyArtifacts::initial_next_unique_sfi_id(artifacts) as i32;
        Self::InitializeNextUniqueSfiId(this, id as u32);
        (*this).read_only_heap_ = ReadOnlyArtifacts::read_only_heap(artifacts);
        Heap::SetUpFromReadOnlyHeap(&raw mut (*this).heap_, (*this).read_only_heap_);
    }

    pub unsafe fn page_allocator(this: *const Self) -> *mut PageAllocator {
        IsolateGroup::page_allocator(Self::isolate_group(this))
    }

    pub unsafe fn ctor(this: *mut Self, isolate_group: *mut IsolateGroup) {
        IsolateData::ctor(&raw mut (*this).isolate_data_, this, isolate_group);
        (*this).is_shared_space_isolate_ = false;
        (*this).isolate_group_ = isolate_group;
        Heap::ctor(&raw mut (*this).heap_);
        (*this).read_only_heap_ = std::ptr::null_mut::<ReadOnlyHeap>();
        (*this).string_table_ = unique_ptr_StringTable::new_default_delete_StringTable_0();
        (*this).string_forwarding_table_ = unique_ptr_StringForwardingTable::new_9aa0();
        (*this).id_ =
            __atomic_base_i32_1::fetch_add(isolate_counter.p() as *mut __atomic_base_i32_1, 1, memory_order_relaxed);
        (*this).entry_stack_ = atomic_EntryStackItem_ptr::new(std::ptr::null_mut::<Isolate_EntryStackItem>());
        (*this).stack_trace_nesting_level_ = 0;
        (*this).was_locker_ever_used_ = atomic_bool::new_bool(false);
        (*this).incomplete_message_ = std::ptr::null_mut::<StringStream>();
        (*this).bootstrapper_ = std::ptr::null_mut::<Bootstrapper>();
        (*this).tiering_manager_ = std::ptr::null_mut::<TieringManager>();
        (*this).compilation_cache_ = std::ptr::null_mut::<CompilationCache>();
        (*this).async_counters_ = shared_ptr_Counters::new();
        RecursiveMutex::ctor(&raw mut (*this).break_access_);
        Mutex::ctor(&raw mut (*this).feedback_vector_access_);
        Mutex::ctor(&raw mut (*this).internalized_string_access_);
        Mutex::ctor(&raw mut (*this).full_transition_array_access_);
        Mutex::ctor(&raw mut (*this).shared_function_info_access_);
        Mutex::ctor(&raw mut (*this).map_updater_access_);
        Mutex::ctor(&raw mut (*this).boilerplate_migration_access_);
        (*this).v8_file_logger_ = std::ptr::null_mut::<V8FileLogger>();
        (*this).load_stub_cache_ = std::ptr::null_mut::<StubCache>();
        (*this).store_stub_cache_ = std::ptr::null_mut::<StubCache>();
        (*this).define_own_stub_cache_ = std::ptr::null_mut::<StubCache>();
        (*this).has_stub_cache_ = std::ptr::null_mut::<StubCache>();
        (*this).current_deoptimizer_ = std::ptr::null_mut::<Deoptimizer>();
        (*this).deoptimizer_lazy_throw_ = false;
        (*this).materialized_object_store_ = std::ptr::null_mut::<MaterializedObjectStore>();
        (*this).capture_stack_trace_for_uncaught_exceptions_ = false;
        (*this).stack_trace_for_uncaught_exceptions_frame_limit_ = 0;
        (*this).stack_trace_for_uncaught_exceptions_options_ = StackTrace::kOverview;
        (*this).descriptor_lookup_cache_ = std::ptr::null_mut::<DescriptorLookupCache>();
        (*this).unicode_cache_ = std::ptr::null_mut::<UnicodeCache>();
        let p_1 = rt::operator_new(size_of::<TracingAccountingAllocator>()) as *mut TracingAccountingAllocator;
        TracingAccountingAllocator::ctor(p_1, this);
        (*this).allocator_ = p_1 as *mut AccountingAllocator;
        (*this).inner_pointer_to_code_cache_ = std::ptr::null_mut::<InnerPointerToCodeCache>();
        (*this).global_handles_ = std::ptr::null_mut::<GlobalHandles>();
        TracedHandles::ctor(&raw mut (*this).traced_handles_, this);
        (*this).eternal_handles_ = std::ptr::null_mut::<EternalHandles>();
        (*this).thread_manager_ = std::ptr::null_mut::<ThreadManager>();
        (*this).bigint_processor_ = std::ptr::null_mut::<Processor>();
        (*this).runtime_state_ = RuntimeState::new();
        (*this).builtins_ = Builtins::new(this);
        (*this).builtins_effects_analyzer_ = std::ptr::null_mut::<BuiltinsEffectsAnalyzer>();
        (*this).setup_delegate_ = std::ptr::null_mut::<SetupIsolateDelegate>();
        (*this).num_active_deserializers_ = atomic_i32::new();
        (*this).regexp_stack_ = std::ptr::null_mut::<crate::src::regexp::regexp_stack::Stack>();
        (*this).regexp_indices_ = vector_i32::new();
        (*this).active_dynamic_regexp_result_vectors_ = unordered_set_i32_ptr::new();
        (*this).date_cache_ = std::ptr::null_mut::<DateCache>();
        (*this).random_number_generator_ = std::ptr::null_mut::<RandomNumberGenerator>();
        (*this).fuzzer_rng_ = std::ptr::null_mut::<RandomNumberGenerator>();
        (*this).release_cpp_heap_callback_ = None;
        (*this).promise_hook_ = None;
        (*this).host_import_module_dynamically_callback_ = None;
        (*this).host_import_module_with_phase_dynamically_callback_ = None;
        (*this).code_coverage_mode_ = atomic_CoverageMode::new(coverage_mode::kBestEffort);
        (*this).battery_saver_mode_enabled_ = atomic_bool::new_bool(false);
        (*this).memory_saver_mode_enabled_ = atomic_bool::new_bool(false);
        (*this).context_slot_not_assigned_is_unreliable_ = atomic_bool::new_bool(false);
        (*this).host_initialize_import_meta_object_callback_ = None;
        (*this).host_create_shadow_realm_context_callback_ = None;
        string::ctor(&raw mut (*this).default_locale_);
        rt::construct_array(&raw mut (*this).icu_object_cache_ as *mut Isolate_ICUObjectCacheEntry, 5usize, |e_2| {
            Isolate_ICUObjectCacheEntry::ctor(e_2)
        });
        (*this).serializer_enabled_ = false;
        (*this).has_fatal_error_ = false;
        (*this).initialized_from_snapshot_ = false;
        (*this).is_short_builtin_calls_enabled_ = false;
        (*this).priority_ = atomic_Priority::new(isolate_priority::kUserBlocking);
        (*this).owns_shareable_data_ = true;
        (*this).log_object_relocation_ = false;
        (*this).code_cage_base_ = 0;
        (*this).time_millis_at_init_ = 0.0;
        (*this).debug_ = std::ptr::null_mut::<Debug>();
        let p_3 = rt::operator_new(size_of::<Logger>()) as *mut Logger;
        *p_3 = rt::zeroed!(Logger);
        Logger::ctor(p_3);
        (*this).logger_ = p_3;
        (*this).ast_string_constants_ = std::ptr::null::<AstStringConstants>();
        (*this).interpreter_ = std::ptr::null_mut::<Interpreter>();
        (*this).compiler_cache_ = std::ptr::null_mut::<PerIsolateCompilerCache>();
        (*this).compiler_zone_ = std::ptr::null_mut::<Zone>();
        (*this).lazy_compile_dispatcher_ = unique_ptr_LazyCompileDispatcher::new_6c64();
        (*this).baseline_batch_compiler_ = std::ptr::null_mut::<BaselineBatchCompiler>();
        (*this).maglev_concurrent_dispatcher_ = std::ptr::null_mut::<MaglevConcurrentDispatcher>();
        (*this).api_interrupts_queue_ = queue_pair_fn_void_ptr::new();
        (*this).api_interrupt_depth_ = 0;
        (*this).string_stream_current_security_token_ = Tagged_Object::new();
        (*this).default_microtask_queue_ =
            BasicPersistent_MicrotaskQueue_8722::new(SourceLocation::Current(source_location {
                __ptr_: __Cr_source_location___impl_value_8046c.p(),
            }));
        (*this).microtask_queues_ = vector_fc75::new();
        (*this).detailed_source_positions_for_profiling_ = (*v8_flags.p()).detailed_line_info.to_bool();
        (*this).preprocessing_exception_ = false;
        (*this).optimizing_compile_dispatcher_ = std::ptr::null_mut::<OptimizingCompileDispatcher>();
        let p_4 = rt::operator_new(size_of::<PersistentHandlesList>()) as *mut PersistentHandlesList;
        PersistentHandlesList::ctor(p_4);
        (*this).persistent_handles_list_ = unique_ptr_PersistentHandlesList::new_d824(p_4);
        (*this).force_slow_path_ = false;
        (*this).enable_ro_allocation_for_snapshot_ = false;
        (*this).initialized_ = false;
        (*this).jitless_ = (*v8_flags.p()).jitless.to_bool();
        (*this).next_optimization_id_ = atomic_i32::new_i32(0);
        (*this).next_unique_sfi_id_ = atomic_u32::new_u32(0);
        (*this).next_module_async_evaluation_ordinal_ = SourceTextModule::kFirstAsyncEvaluationOrdinal;
        (*this).before_call_entered_callbacks_ = vector_fn::new();
        (*this).call_completed_callbacks_ = vector_fn::new();
        (*this).use_counter_callback_ = None;
        (*this).turbo_statistics_ = shared_ptr_CompilationStatistics::new();
        (*this).maglev_statistics_ = shared_ptr_CompilationStatistics::new();
        (*this).metrics_recorder_ = __Cr_shared_ptr_Recorder_807f7::new();
        (*this).last_recorder_context_id_ = 0;
        (*this).recorder_context_id_map_ = unordered_map_usize_Global_Context::new();
        (*this).last_long_task_stats_counter_ = 0;
        (*this).long_task_stats_ = LongTaskStats::new();
        (*this).startup_object_cache_ = vector_Tagged_Object::new();
        (*this).shared_heap_object_cache_ = vector_Tagged_Object::new();
        (*this).builtins_constants_table_builder_ = std::ptr::null_mut::<BuiltinsConstantsTableBuilder>();
        (*this).embedded_blob_code_ = std::ptr::null::<u8>();
        (*this).embedded_blob_code_size_ = 0;
        (*this).embedded_blob_data_ = std::ptr::null::<u8>();
        (*this).embedded_blob_data_size_ = 0;
        (*this).array_buffer_allocator_ = std::ptr::null_mut::<ArrayBuffer_Allocator>();
        (*this).array_buffer_allocator_shared_ = __Cr_shared_ptr_Allocator_b4011::new();
        (*this).array_buffer_max_size_ = 0;
        (*this).task_runner_ = shared_ptr_TaskRunner::new();
        FutexWaitListNode::ctor(&raw mut (*this).futex_wait_list_node_);
        let p_5 = rt::operator_new(size_of::<CancelableTaskManager>()) as *mut CancelableTaskManager;
        CancelableTaskManager::ctor(p_5);
        (*this).cancelable_task_manager_ = p_5;
        (*this).console_delegate_ =
            BasicPersistent_ConsoleDelegate_0828::new(SourceLocation::Current(source_location {
                __ptr_: __Cr_source_location___impl_value_8046c.p(),
            }));
        (*this).async_event_delegate_ = std::ptr::null_mut::<AsyncEventDelegate>();
        (*this).promise_hook_flags_ = 0;
        (*this).current_async_task_id_ = 0;
        (*this).main_thread_local_isolate_ = unique_ptr_LocalIsolate::new_default_delete_LocalIsolate_0();
        (*this).abort_on_uncaught_exception_callback_ = None;
        (*this).allow_atomics_wait_ = true;
        Mutex::ctor(&raw mut (*this).managed_ptr_destructors_mutex_);
        (*this).managed_ptr_destructors_head_ = std::ptr::null_mut::<ManagedPtrDestructor>();
        (*this).shared_managed_ptr_destructors_head_ = std::ptr::null_mut::<ManagedPtrDestructor>();
        (*this).elements_deletion_counter_ = 0;
        (*this).tracing_cpu_profiler_ = unique_ptr_TracingCpuProfilerImpl::new_7d89();
        (*this).embedded_file_writer_ = std::ptr::null_mut::<EmbeddedFileWriterInterface>();
        (*this).prepare_stack_trace_callback_ = None;
        Mutex::ctor(&raw mut (*this).thread_data_table_mutex_);
        (*this).thread_data_table_ = Isolate_ThreadDataTable::new();
        (*this).shared_space_isolate_ = optional_Isolate_ptr::new();
        (*this).shared_external_pointer_space_ = std::ptr::null_mut::<ExternalPointerTable_Space>();
        (*this).shared_trusted_pointer_space_ = std::ptr::null_mut::<ExternalEntityTable_cae5_Space>();
        (*this).global_safepoint_prev_client_isolate_ = std::ptr::null_mut::<Self>();
        (*this).global_safepoint_next_client_isolate_ = std::ptr::null_mut::<Self>();
        (*this).code_pages_ = atomic_vector_MemoryRange_ptr::new(std::ptr::null_mut::<vector_MemoryRange>());
        (*this).code_pages_buffer1_ = vector_MemoryRange::new();
        (*this).code_pages_buffer2_ = vector_MemoryRange::new();
        Mutex::ctor(&raw mut (*this).code_pages_mutex_);
        (*this).stack_size_ = (*v8_flags.p()).stack_size.to_i32().wrapping_mul(KB) as usize;
        Mutex::ctor(&raw mut (*this).wasm_shared_canonical_types_mutex_);
        (*this).wasm_code_look_up_cache_ = std::ptr::null_mut::<WasmCodeLookupCache>();
        (*this).wasm_stacks_ = vector_unique_ptr_StackMemory::new();
        (*this).wasm_orphaned_handle_ = std::ptr::null_mut::<WasmOrphanedGlobalHandle>();
        (*this).stack_pool_ = StackPool::new();
        (*this).allocate_crash_key_string_callback_ = __Cr_function_fn_ab8d8::new();
        (*this).set_crash_key_string_callback_ = __Cr_function_fn_52fc4::new();
        (*this).wasm_revec_verifier_for_test_ = std::ptr::null_mut::<WasmRevecVerifier>();
        (*this).is_frozen_ = false;
        Self::CheckIsolateLayout(this);
        // ThreadManager is initialized early to support locking an isolate
        // before it is entered.
        let p_6 = rt::operator_new(size_of::<ThreadManager>()) as *mut ThreadManager;
        ThreadManager::ctor(p_6, this);
        (*this).thread_manager_ = p_6;
        HandleScopeData::Initialize(Self::handle_scope_data(this));
        (*this).exception_behavior_ = None;
        (*this).oom_behavior_ = None;
        (*this).oom_callback_data_ = std::ptr::null_mut::<rt::c_void>();
        (*this).event_logger_ = None;
        (*this).modify_code_gen_callback_ = None;
        (*this).dynamic_script_callback_ = None;
        (*this).allow_wasm_code_gen_callback_ = None;
        (*this).wasm_module_callback_ = None;
        (*this).deprecated_wasm_module_callback_ = None;
        (*this).wasm_instance_callback_ = None;
        (*this).deprecated_wasm_instance_callback_ = None;
        (*this).sharedarraybuffer_constructor_enabled_callback_ = None;
        (*this).wasm_streaming_callback_ = None;
        (*this).wasm_async_resolve_promise_callback_ = Some(DefaultWasmAsyncResolvePromiseCallback_plain);
        (*this).wasm_load_source_map_callback_ = None;
        (*this).wasm_custom_descriptors_enabled_callback_ = None;
        (*this).is_js_api_wrapper_native_error_callback_ = None;
        (*this).array_buffer_detach_callback_ = None;
        (*this).relocatable_top_ = std::ptr::null_mut::<Relocatable>();
        (*this).string_stream_debug_object_cache_ = std::ptr::null_mut::<vector_Handle_HeapObject>();
        (*this).string_stream_current_security_token_ = Tagged_Object::new();
        (*this).api_external_references_ = std::ptr::null::<isize>();
        (*this).external_reference_map_ = std::ptr::null_mut::<AddressToIndexHashMap>();
        (*this).root_index_map_ = std::ptr::null_mut::<HeapObjectToIndexHashMap>();
        (*this).code_tracer_ = std::ptr::null_mut::<CodeTracer>();
        (*this).promise_reject_callback_ = None;
        (*this).exception_propagation_callback_ = None;
        (*this).snapshot_blob_ = std::ptr::null::<StartupData>();
        (*this).code_and_metadata_size_ = 0;
        (*this).bytecode_and_metadata_size_ = 0;
        (*this).external_script_source_size_ = 0;
        (*this).num_cpu_profilers_ = 0;
        (*this).formatting_stack_trace_ = false;
        (*this).disable_bytecode_flushing_ = false;
        (*this).last_console_context_id_ = 0;
        (*this).inspector_ = std::ptr::null_mut::<V8Inspector>();
        (*this).node_observer_ = std::ptr::null_mut::<NodeObserver>();
        (*this).javascript_execution_assert_ = true;
        (*this).javascript_execution_throws_ = true;
        (*this).javascript_execution_dump_ = true;
        (*this).javascript_execution_counter_ = 0;
        (*this).deoptimization_assert_ = true;
        (*this).compilation_assert_ = true;
        (*this).no_exception_assert_ = true;
        (*this).js_object_modification_assert_ = true;
        (*this).allow_side_effects_in_interrupt_handler_ = true;
        (*this).wasm_switch_to_the_central_stack_counter_ = 0;
        rt::memset_inline(
            &raw mut (*this).jsregexp_static_offsets_vector_ as *mut rt::c_void,
            0i32,
            size_of::<i32>() * Self::kJSRegexpStaticOffsetsVectorSize as usize,
        );
        rt::memset_inline(
            &raw mut (*this).bad_char_shift_table_ as *mut rt::c_void,
            0i32,
            size_of::<i32>() * Self::kUC16AlphabetSize as usize,
        );
        rt::memset_inline(
            &raw mut (*this).good_suffix_shift_table_ as *mut rt::c_void,
            0i32,
            size_of::<i32>() * (Self::kBMMaxShift + 1) as usize,
        );
        rt::memset_inline(
            &raw mut (*this).suffix_table_ as *mut rt::c_void,
            0i32,
            size_of::<i32>() * (Self::kBMMaxShift + 1) as usize,
        );
        Self::InitializeLoggingAndCounters(this);
        let p_7 = rt::operator_new(size_of::<Debug>()) as *mut Debug;
        Debug::ctor(p_7, this);
        (*this).debug_ = p_7;
        Self::InitializeDefaultEmbeddedBlob(this);
        // If we are in production V8 and not in mksnapshot we have to pass the
        // landing pad builtin to the WebAssembly TrapHandler.
        // TODO(ahaas): Isolate creation is the earliest point in time when builtins
        // are available, so we cannot set the landing pad earlier at the moment.
        // However, if builtins ever get loaded during process initialization time,
        // then the initialization of the trap handler landing pad should also go
        // there.
        // TODO(ahaas): The code of the landing pad does not have to be a builtin,
        // we could also just move it to the trap handler, and implement it e.g. with
        // inline assembly. It's not clear if that's worth it.
        if Self::CurrentEmbeddedBlobCodeSize() != 0 && !FlagValues::wasm_jitless.to_bool() {
            let landing_pad = Builtins::EmbeddedEntryOf(builtin::WasmTrapHandlerLandingPad);
            SetLandingPad(landing_pad);
        }
    }

    pub unsafe fn CheckIsolateLayout(this: *mut Self) {
        rt::check!(
            IsAligned_usize_usize(&raw mut (*this).isolate_data_ as usize, kIsolateDataAlignment),
            V8_Fatal,
            c"IsAligned(reinterpret_cast<Address>(&isolate_data_), kIsolateDataAlignment)"
        );
        // Ensure that certain hot IsolateData fields fall into the same CPU cache
        // line.
        // Fields written on every CEntry/CallApiCallback/CallApiGetter call.
        // See MacroAssembler::EnterExitFrame/LeaveExitFrame.
        // Fields written on every MacroAssembler::CallCFunction call.
        // LinearAllocationArea objects must not cross cache line boundary.
    }

    pub unsafe fn ClearSerializerData(this: *mut Self) {
        if !(*this).external_reference_map_.is_null() {
            AddressToIndexHashMap::dtor((*this).external_reference_map_);
            rt::operator_delete((*this).external_reference_map_ as *mut rt::c_void);
        }
        (*this).external_reference_map_ = std::ptr::null_mut::<AddressToIndexHashMap>();
    }

    // When profiling status changes, call this function to update the single bool
    // cache.
    pub unsafe fn UpdateLogObjectRelocation(this: *mut Self) {
        (*this).log_object_relocation_ = FlagValues::verify_predictable.to_bool()
            || Self::IsLoggingCodeCreation(this)
            || V8FileLogger::is_logging(Self::v8_file_logger(this))
            || (!Heap::heap_profiler(Self::heap(this)).is_null()
                && HeapProfiler::is_tracking_object_moves(Heap::heap_profiler(Self::heap(this))))
            || Heap::has_heap_object_allocation_tracker(Self::heap(this));
    }

    pub unsafe fn CompactMicrotaskQueues(this: *mut Self) {
        vector_fc75::erase(
            &raw mut (*this).microtask_queues_,
            __wrap_iter_0ecf::new_23b6(remove_if_5896(
                vector_fc75::begin(&raw mut (*this).microtask_queues_),
                vector_fc75::end(&raw mut (*this).microtask_queues_),
                Isolate_CompactMicrotaskQueues_Lambda { _empty: 0 },
            )),
            __wrap_iter_0ecf::new_23b6(vector_fc75::end(&raw mut (*this).microtask_queues_)),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate_CompactMicrotaskQueues_Lambda {
    pub _empty: u8,
}

impl Isolate_CompactMicrotaskQueues_Lambda {
    #[inline]
    pub unsafe fn call_5312(this: *const Self, weak_ptr: *const BasicPersistent_MicrotaskQueue_1c92) -> bool {
        !BasicPersistent_MicrotaskQueue_1c92::to_bool(weak_ptr)
    }
}

impl Isolate {
    pub unsafe fn RegisterMicrotaskQueue(this: *mut Self, queue: *mut MicrotaskQueue) {
        Self::CompactMicrotaskQueues(this);
        {
            rt::temp!(t_1, BasicPersistent_MicrotaskQueue_1c92);
            BasicPersistent_MicrotaskQueue_1c92::ctor(
                t_1.p(),
                queue,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_056df.p() }),
            );
            vector_fc75::push_back(&raw mut (*this).microtask_queues_, t_1.live());
        }
    }

    pub unsafe fn Deinit(this: *mut Self) {
        // All client isolates should already be detached when the shared heap isolate
        // tears down.
        if Self::is_shared_space_isolate(this) {
            GlobalSafepoint::AssertNoClientsOnTearDown(Self::global_safepoint(this));
        }
        let safepoint = Self::global_safepoint(this);
        if !safepoint.is_null() && this != GlobalSafepoint::shared_space_isolate(safepoint) {
            let _ignore_gc_requests = rt::scoped(IgnoreLocalGCRequests::new(Self::heap(this)));
            LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_91df2(
                Self::main_thread_local_heap(this),
                Isolate_Deinit_Lambda { safepoint },
            );
        }
        // We start with the heap tear down so that releasing managed objects does
        // not cause a GC.
        Heap::StartTearDown(&raw mut (*this).heap_);
        let _ignore_gc_requests_2 = rt::scoped(IgnoreLocalGCRequests::new(Self::heap(this)));
        unique_ptr_TracingCpuProfilerImpl::reset(
            &raw mut (*this).tracing_cpu_profiler_,
            std::ptr::null_mut::<TracingCpuProfilerImpl>(),
        );
        if (*v8_flags.p()).stress_sampling_allocation_profiler.to_i32() > 0 {
            HeapProfiler::StopSamplingHeapProfiler(Heap::heap_profiler(Self::heap(this)));
        }
        Recorder::NotifyIsolateDisposal((*this).metrics_recorder_.op_arrow());
        unordered_map_usize_Global_Context::clear(&raw mut (*this).recorder_context_id_map_);
        FutexEmulation::IsolateDeinit(this);
        Debug::Unload(Self::debug(this));
        WasmEngine::DeleteCompileJobsOnIsolate(GetWasmEngine(), this);
        BackingStore::RemoveSharedWasmMemoryObjects(this);
        if Self::concurrent_recompilation_enabled(this) {
            OptimizingCompileDispatcher::StartTearDown((*this).optimizing_compile_dispatcher_);
        }
        if (*v8_flags.p()).print_deopt_stress.to_bool() {
            PrintF__IO_FILE_ptr(
                *stdout.p(),
                c"=== Stress deopt counter: %lu\n".as_ptr(),
                rt::va!((*this).isolate_data_.stress_deopt_count_),
            );
        }
        // We must stop the logger before we tear down other components.
        let sampler = V8FileLogger::sampler((*this).v8_file_logger_);
        if !sampler.is_null() && Sampler::IsActive(sampler) {
            Sampler::Stop(sampler);
        }
        V8FileLogger::StopProfilerThread((*this).v8_file_logger_);
        Self::FreeThreadResources(this);
        // Stop concurrent tasks before destroying resources since they might still
        // use those.
        CancelableTaskManager::CancelAndWait(Self::cancelable_task_manager(this));
        // Delete any remaining regexp::ResultVector instances.
        let mut begin_1 = unordered_set_i32_ptr::begin(&raw mut (*this).active_dynamic_regexp_result_vectors_);
        let end_1 = unordered_set_i32_ptr::end(&raw mut (*this).active_dynamic_regexp_result_vectors_);
        while op_ne___hash_const_iterator___hash_node_i32_ptr_void_ptr_ptr_ref(begin_1, end_1) {
            let v = *begin_1.op_deref();
            if !v.is_null() {
                rt::operator_delete(v as *mut rt::c_void);
            }
            __hash_const_iterator___hash_node_i32_ptr_void_ptr_ptr::op_inc(&raw mut begin_1);
        }
        unordered_set_i32_ptr::clear(&raw mut (*this).active_dynamic_regexp_result_vectors_);
        if !(*this).baseline_batch_compiler_.is_null() {
            BaselineBatchCompiler::dtor((*this).baseline_batch_compiler_);
            rt::operator_delete((*this).baseline_batch_compiler_ as *mut rt::c_void);
        }
        (*this).baseline_batch_compiler_ = std::ptr::null_mut::<BaselineBatchCompiler>();
        if !(*this).maglev_concurrent_dispatcher_.is_null() {
            MaglevConcurrentDispatcher::dtor((*this).maglev_concurrent_dispatcher_);
            rt::operator_delete((*this).maglev_concurrent_dispatcher_ as *mut rt::c_void);
        }
        (*this).maglev_concurrent_dispatcher_ = std::ptr::null_mut::<MaglevConcurrentDispatcher>();
        if (*this).lazy_compile_dispatcher_.to_bool() {
            LazyCompileDispatcher::AbortAll((*this).lazy_compile_dispatcher_.op_arrow());
            unique_ptr_LazyCompileDispatcher::reset(
                &raw mut (*this).lazy_compile_dispatcher_,
                std::ptr::null_mut::<LazyCompileDispatcher>(),
            );
        }
        if Self::concurrent_recompilation_enabled(this) {
            OptimizingCompileDispatcher::FinishTearDown((*this).optimizing_compile_dispatcher_);
            if !(*this).optimizing_compile_dispatcher_.is_null() {
                OptimizingCompileDispatcher::dtor((*this).optimizing_compile_dispatcher_);
                rt::operator_delete((*this).optimizing_compile_dispatcher_ as *mut rt::c_void);
            }
            (*this).optimizing_compile_dispatcher_ = std::ptr::null_mut::<OptimizingCompileDispatcher>();
        }
        // At this point there are no more background threads left in this isolate.
        IsolateSafepoint::AssertMainThreadIsOnlyThread(Heap::safepoint(&raw mut (*this).heap_));
        // Tear down data that requires the shared heap before detaching.
        Heap::TearDownWithSharedHeap(&raw mut (*this).heap_);
        Self::DumpAndResetBuiltinsProfileData(this);
        // Detach from the isolate group and then unlock the mutex.
        let safepoint = Self::global_safepoint(this);
        if !safepoint.is_null() && this != GlobalSafepoint::shared_space_isolate(safepoint) {
            GlobalSafepoint::RemoveClient(safepoint, this);
            RecursiveMutex::Unlock(&raw mut (*safepoint).clients_mutex_);
        }
        __optional_destruct_base_Isolate_ptr_1::reset(
            &raw mut (*this).shared_space_isolate_.base.base.base.base.base.base,
        );
        // Since there are no other threads left, we can lock this mutex without any
        // ceremony. This signals to the tear down code that we are in a safepoint.
        let _safepoint = rt::scoped(RecursiveMutexGuard::new(
            &raw mut (*Heap::safepoint(&raw mut (*this).heap_)).local_heaps_mutex_,
        ));
        Self::ReleaseSharedPtrs(this);
        Builtins::TearDown(&raw mut (*this).builtins_);
        Bootstrapper::TearDown((*this).bootstrapper_);
        if !(*this).tiering_manager_.is_null() {
            if !(*this).tiering_manager_.is_null() {
                rt::operator_delete((*this).tiering_manager_ as *mut rt::c_void);
            }
            (*this).tiering_manager_ = std::ptr::null_mut::<TieringManager>();
        }
        // After all concurrent tasks are stopped, we know for sure that stats aren't
        // updated anymore.
        Self::DumpAndResetStats(this);
        // Contains zones that should be released to the page pool before the heap is
        // torn down.
        if !((*this).ast_string_constants_ as *mut AstStringConstants).is_null() {
            AstStringConstants::dtor((*this).ast_string_constants_ as *mut AstStringConstants);
            rt::operator_delete((*this).ast_string_constants_ as *mut rt::c_void);
        }
        (*this).ast_string_constants_ = std::ptr::null::<AstStringConstants>();
        Heap::TearDown(&raw mut (*this).heap_);
        IsolateGroup::RemoveIsolate(Self::isolate_group(this), this);
        if !(*this).inner_pointer_to_code_cache_.is_null() {
            InnerPointerToCodeCache::dtor((*this).inner_pointer_to_code_cache_);
            rt::operator_delete((*this).inner_pointer_to_code_cache_ as *mut rt::c_void);
        }
        (*this).inner_pointer_to_code_cache_ = std::ptr::null_mut::<InnerPointerToCodeCache>();
        unique_ptr_LocalIsolate::reset(
            &raw mut (*this).main_thread_local_isolate_,
            std::ptr::null_mut::<LocalIsolate>(),
        );
        let logfile = V8FileLogger::TearDownAndGetLogFile((*this).v8_file_logger_);
        if !logfile.is_null() {
            Fclose(logfile);
        }
        WasmEngine::RemoveIsolate(GetWasmEngine(), this);
        if !(*this).wasm_code_look_up_cache_.is_null() {
            WasmCodeLookupCache::dtor((*this).wasm_code_look_up_cache_);
            rt::operator_delete((*this).wasm_code_look_up_cache_ as *mut rt::c_void);
        }
        (*this).wasm_code_look_up_cache_ = std::ptr::null_mut::<WasmCodeLookupCache>();
        Self::TearDownEmbeddedBlob(this);
        if !(*this).interpreter_.is_null() {
            ((**((*this).interpreter_ as *const *const Interpreter_vtable)).delete)((*this).interpreter_);
        }
        (*this).interpreter_ = std::ptr::null_mut::<Interpreter>();
        if !(*this).logger_.is_null() {
            Logger::dtor((*this).logger_);
            rt::operator_delete((*this).logger_ as *mut rt::c_void);
        }
        (*this).logger_ = std::ptr::null_mut::<Logger>();
        if !(*this).root_index_map_.is_null() {
            HeapObjectToIndexHashMap::dtor((*this).root_index_map_);
            rt::operator_delete((*this).root_index_map_ as *mut rt::c_void);
        }
        (*this).root_index_map_ = std::ptr::null_mut::<HeapObjectToIndexHashMap>();
        if !(*this).compiler_zone_.is_null() {
            Zone::dtor((*this).compiler_zone_);
            rt::operator_delete((*this).compiler_zone_ as *mut rt::c_void);
        }
        (*this).compiler_zone_ = std::ptr::null_mut::<Zone>();
        (*this).compiler_cache_ = std::ptr::null_mut::<PerIsolateCompilerCache>();
        Self::SetCodePages(this, std::ptr::null_mut::<vector_MemoryRange>());
        Self::ClearSerializerData(this);
        if Self::OwnsStringTables(this) {
            StringForwardingTable::TearDown(Self::string_forwarding_table(this));
        }
        ExternalEntityTable_787a::TearDownSpace(
            &raw mut (*Self::external_pointer_table(this)).base.base,
            Heap::young_external_pointer_space(Self::heap(this)) as *mut ExternalEntityTable_787a_Space,
        );
        ExternalEntityTable_787a::TearDownSpace(
            &raw mut (*Self::external_pointer_table(this)).base.base,
            Heap::old_external_pointer_space(Self::heap(this)) as *mut ExternalEntityTable_787a_Space,
        );
        ExternalEntityTable_787a::DetachSpaceFromReadOnlySegments(
            &raw mut (*Self::external_pointer_table(this)).base.base,
            Heap::read_only_external_pointer_space(Self::heap(this)) as *mut ExternalEntityTable_787a_Space,
        );
        ExternalEntityTable_787a::TearDownSpace(
            &raw mut (*Self::external_pointer_table(this)).base.base,
            Heap::read_only_external_pointer_space(Self::heap(this)) as *mut ExternalEntityTable_787a_Space,
        );
        ExternalEntityTable_787a::TearDown(&raw mut (*Self::external_pointer_table(this)).base.base);
        if Self::owns_shareable_data(this) {
            ExternalEntityTable_787a::TearDownSpace(
                &raw mut (*Self::shared_external_pointer_table(this)).base.base,
                Self::shared_external_pointer_space(this) as *mut ExternalEntityTable_787a_Space,
            );
            ExternalEntityTable_787a::TearDown(&raw mut (*Self::shared_external_pointer_table(this)).base.base);
            if !(*this).isolate_data_.shared_external_pointer_table_.is_null() {
                rt::operator_delete((*this).isolate_data_.shared_external_pointer_table_ as *mut rt::c_void);
            }
            (*this).isolate_data_.shared_external_pointer_table_ = std::ptr::null_mut::<ExternalPointerTable>();
            if !(*this).shared_external_pointer_space_.is_null() {
                ExternalPointerTable_Space::dtor((*this).shared_external_pointer_space_);
                rt::operator_delete((*this).shared_external_pointer_space_ as *mut rt::c_void);
            }
            (*this).shared_external_pointer_space_ = std::ptr::null_mut::<ExternalPointerTable_Space>();
        }
        ExternalEntityTable_3b21::TearDownSpace(
            &raw mut (*Self::cpp_heap_pointer_table(this)).base.base,
            Heap::cpp_heap_pointer_space(Self::heap(this)) as *mut ExternalEntityTable_3b21_Space,
        );
        ExternalEntityTable_3b21::TearDown(&raw mut (*Self::cpp_heap_pointer_table(this)).base.base);
        ExternalEntityTable_cae5::TearDownSpace(
            Self::trusted_pointer_table(this) as *mut ExternalEntityTable_cae5,
            Heap::trusted_pointer_space(Self::heap(this)),
        );
        ExternalEntityTable_cae5::DetachSpaceFromReadOnlySegments(
            Self::trusted_pointer_table(this) as *mut ExternalEntityTable_cae5,
            Heap::read_only_trusted_pointer_space(Self::heap(this)),
        );
        ExternalEntityTable_cae5::TearDownSpace(
            Self::trusted_pointer_table(this) as *mut ExternalEntityTable_cae5,
            Heap::read_only_trusted_pointer_space(Self::heap(this)),
        );
        ExternalEntityTable_cae5::TearDown(Self::trusted_pointer_table(this) as *mut ExternalEntityTable_cae5);
        if Self::owns_shareable_data(this) {
            ExternalEntityTable_cae5::TearDownSpace(
                Self::shared_trusted_pointer_table(this) as *mut ExternalEntityTable_cae5,
                Self::shared_trusted_pointer_space(this),
            );
            ExternalEntityTable_cae5::TearDown(
                Self::shared_trusted_pointer_table(this) as *mut ExternalEntityTable_cae5
            );
            if !(*this).isolate_data_.shared_trusted_pointer_table_.is_null() {
                rt::operator_delete((*this).isolate_data_.shared_trusted_pointer_table_ as *mut rt::c_void);
            }
            (*this).isolate_data_.shared_trusted_pointer_table_ = std::ptr::null_mut::<TrustedPointerTable>();
            if !(*this).shared_trusted_pointer_space_.is_null() {
                ExternalEntityTable_cae5_Space::dtor((*this).shared_trusted_pointer_space_);
                rt::operator_delete((*this).shared_trusted_pointer_space_ as *mut rt::c_void);
            }
            (*this).shared_trusted_pointer_space_ = std::ptr::null_mut::<ExternalEntityTable_cae5_Space>();
        }
        ExternalEntityTable_JSDispatchEntry_536870912::TearDownSpace(
            Self::js_dispatch_table(this) as *mut ExternalEntityTable_JSDispatchEntry_536870912,
            Heap::js_dispatch_table_space(Self::heap(this)),
        );
        ExternalEntityTable_JSDispatchEntry_536870912::DetachSpaceFromReadOnlySegments(
            Self::js_dispatch_table(this) as *mut ExternalEntityTable_JSDispatchEntry_536870912,
            Heap::read_only_js_dispatch_table_space(Self::heap(this)),
        );
        ExternalEntityTable_JSDispatchEntry_536870912::TearDownSpace(
            Self::js_dispatch_table(this) as *mut ExternalEntityTable_JSDispatchEntry_536870912,
            Heap::read_only_js_dispatch_table_space(Self::heap(this)),
        );
        ExternalEntityTable_JSDispatchEntry_536870912::TearDown(
            Self::js_dispatch_table(this) as *mut ExternalEntityTable_JSDispatchEntry_536870912
        );
        {
            let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).thread_data_table_mutex_));
            Isolate_ThreadDataTable::RemoveAllThreads(&raw mut (*this).thread_data_table_);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate_Deinit_Lambda {
    pub safepoint: *mut GlobalSafepoint,
}

impl Isolate_Deinit_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { RecursiveMutex::Lock(&raw mut (*(*this).safepoint).clients_mutex_); }
}

impl Isolate {
    pub unsafe fn SetIsolateThreadLocals(isolate: *mut Self, data: *mut Isolate_PerIsolateThreadData) {
        Self::SetCurrent(isolate);
        LocalHeap::SetCurrent(if !isolate.is_null() && !Self::main_thread_local_isolate(isolate).is_null() {
            Self::main_thread_local_heap(isolate)
        } else {
            std::ptr::null_mut::<LocalHeap>()
        });
        *g_current_per_isolate_thread_data_.p() = data;
        if !isolate.is_null() && !Self::main_thread_local_isolate(isolate).is_null() {
            WriteBarrier::SetForThread(LocalHeap::marking_barrier(Self::main_thread_local_heap(isolate)));
        } else {
            WriteBarrier::SetForThread(std::ptr::null_mut::<MarkingBarrier>());
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        let p_1 = __atomic_base_EntryStackItem_ptr_0::to_EntryStackItem_ptr(&raw const (*this).entry_stack_.base);
        if !p_1.is_null() {
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
        atomic_EntryStackItem_ptr::op_assign(
            &raw mut (*this).entry_stack_,
            std::ptr::null_mut::<Isolate_EntryStackItem>(),
        );
        if !(*this).date_cache_.is_null() {
            ((**((*this).date_cache_ as *const *const DateCache_vtable)).delete)((*this).date_cache_);
        }
        (*this).date_cache_ = std::ptr::null_mut::<DateCache>();
        crate::src::regexp::regexp_stack::Stack::Delete((*this).regexp_stack_);
        (*this).regexp_stack_ = std::ptr::null_mut::<crate::src::regexp::regexp_stack::Stack>();
        if !(*this).descriptor_lookup_cache_.is_null() {
            rt::operator_delete((*this).descriptor_lookup_cache_ as *mut rt::c_void);
        }
        (*this).descriptor_lookup_cache_ = std::ptr::null_mut::<DescriptorLookupCache>();
        let p_2 = IsolateData::allocation_site_cache(&raw const (*this).isolate_data_);
        if !p_2.is_null() {
            rt::operator_delete(p_2 as *mut rt::c_void);
        }
        IsolateData::set_allocation_site_cache(
            &raw mut (*this).isolate_data_,
            std::ptr::null_mut::<AllocationSiteCache>(),
        );
        if !(*this).load_stub_cache_.is_null() {
            rt::operator_delete((*this).load_stub_cache_ as *mut rt::c_void);
        }
        (*this).load_stub_cache_ = std::ptr::null_mut::<StubCache>();
        if !(*this).store_stub_cache_.is_null() {
            rt::operator_delete((*this).store_stub_cache_ as *mut rt::c_void);
        }
        (*this).store_stub_cache_ = std::ptr::null_mut::<StubCache>();
        if !(*this).define_own_stub_cache_.is_null() {
            rt::operator_delete((*this).define_own_stub_cache_ as *mut rt::c_void);
        }
        (*this).define_own_stub_cache_ = std::ptr::null_mut::<StubCache>();
        if !(*this).has_stub_cache_.is_null() {
            rt::operator_delete((*this).has_stub_cache_ as *mut rt::c_void);
        }
        (*this).has_stub_cache_ = std::ptr::null_mut::<StubCache>();
        if !(*this).materialized_object_store_.is_null() {
            MaterializedObjectStore::dtor((*this).materialized_object_store_);
            rt::operator_delete((*this).materialized_object_store_ as *mut rt::c_void);
        }
        (*this).materialized_object_store_ = std::ptr::null_mut::<MaterializedObjectStore>();
        if !(*this).v8_file_logger_.is_null() {
            ((**((*this).v8_file_logger_ as *const *const V8FileLogger_vtable)).delete)((*this).v8_file_logger_);
        }
        (*this).v8_file_logger_ = std::ptr::null_mut::<V8FileLogger>();
        let p_3 = Self::code_tracer(this);
        if !p_3.is_null() {
            CodeTracer::dtor(p_3);
            Malloced::op_delete(p_3 as *mut rt::c_void);
        }
        Self::set_code_tracer(this, std::ptr::null_mut::<CodeTracer>());
        if !(*this).compilation_cache_.is_null() {
            rt::operator_delete((*this).compilation_cache_ as *mut rt::c_void);
        }
        (*this).compilation_cache_ = std::ptr::null_mut::<CompilationCache>();
        if !(*this).bootstrapper_.is_null() {
            rt::operator_delete((*this).bootstrapper_ as *mut rt::c_void);
        }
        (*this).bootstrapper_ = std::ptr::null_mut::<Bootstrapper>();
        if !(*this).thread_manager_.is_null() {
            ThreadManager::dtor((*this).thread_manager_);
            rt::operator_delete((*this).thread_manager_ as *mut rt::c_void);
        }
        (*this).thread_manager_ = std::ptr::null_mut::<ThreadManager>();
        Processor::Destroy((*this).bigint_processor_);
        if !(*this).global_handles_.is_null() {
            GlobalHandles::dtor((*this).global_handles_);
            rt::operator_delete((*this).global_handles_ as *mut rt::c_void);
        }
        (*this).global_handles_ = std::ptr::null_mut::<GlobalHandles>();
        if !(*this).eternal_handles_.is_null() {
            EternalHandles::dtor((*this).eternal_handles_);
            rt::operator_delete((*this).eternal_handles_ as *mut rt::c_void);
        }
        (*this).eternal_handles_ = std::ptr::null_mut::<EternalHandles>();
        WasmEngine::FreeAllOrphanedGlobalHandles((*this).wasm_orphaned_handle_);
        if !(*this).string_stream_debug_object_cache_.is_null() {
            vector_Handle_HeapObject::dtor((*this).string_stream_debug_object_cache_);
            rt::operator_delete((*this).string_stream_debug_object_cache_ as *mut rt::c_void);
        }
        (*this).string_stream_debug_object_cache_ = std::ptr::null_mut::<vector_Handle_HeapObject>();
        if !(*this).random_number_generator_.is_null() {
            rt::operator_delete((*this).random_number_generator_ as *mut rt::c_void);
        }
        (*this).random_number_generator_ = std::ptr::null_mut::<RandomNumberGenerator>();
        if !(*this).fuzzer_rng_.is_null() {
            rt::operator_delete((*this).fuzzer_rng_ as *mut rt::c_void);
        }
        (*this).fuzzer_rng_ = std::ptr::null_mut::<RandomNumberGenerator>();
        if !(*this).debug_.is_null() {
            Debug::dtor((*this).debug_);
            rt::operator_delete((*this).debug_ as *mut rt::c_void);
        }
        (*this).debug_ = std::ptr::null_mut::<Debug>();
        if !(*this).cancelable_task_manager_.is_null() {
            CancelableTaskManager::dtor((*this).cancelable_task_manager_);
            rt::operator_delete((*this).cancelable_task_manager_ as *mut rt::c_void);
        }
        (*this).cancelable_task_manager_ = std::ptr::null_mut::<CancelableTaskManager>();
        if !(*this).allocator_.is_null() {
            ((**((*this).allocator_ as *const *const AccountingAllocator_vtable)).delete)((*this).allocator_);
        }
        (*this).allocator_ = std::ptr::null_mut::<AccountingAllocator>();
        // Assert that |default_microtask_queue_| is the last MicrotaskQueue instance.
        Self::CompactMicrotaskQueues(this);
        BasicPersistent_MicrotaskQueue_8722::op_assign(
            &raw mut (*this).default_microtask_queue_,
            std::ptr::null_mut::<rt::c_void>(),
        );
        __Cr_function_fn_52fc4::dtor(&raw mut (*this).set_crash_key_string_callback_);
        __Cr_function_fn_ab8d8::dtor(&raw mut (*this).allocate_crash_key_string_callback_);
        StackPool::dtor(&raw mut (*this).stack_pool_);
        vector_unique_ptr_StackMemory::dtor(&raw mut (*this).wasm_stacks_);
        Mutex::dtor(&raw mut (*this).wasm_shared_canonical_types_mutex_);
        Mutex::dtor(&raw mut (*this).code_pages_mutex_);
        vector_MemoryRange::dtor(&raw mut (*this).code_pages_buffer2_);
        vector_MemoryRange::dtor(&raw mut (*this).code_pages_buffer1_);
        Isolate_ThreadDataTable::dtor(&raw mut (*this).thread_data_table_);
        Mutex::dtor(&raw mut (*this).thread_data_table_mutex_);
        unique_ptr_TracingCpuProfilerImpl::dtor(&raw mut (*this).tracing_cpu_profiler_);
        Mutex::dtor(&raw mut (*this).managed_ptr_destructors_mutex_);
        unique_ptr_LocalIsolate::dtor(&raw mut (*this).main_thread_local_isolate_);
        BasicPersistent_ConsoleDelegate_0828::dtor(&raw mut (*this).console_delegate_);
        FutexWaitListNode::dtor(&raw mut (*this).futex_wait_list_node_);
        shared_ptr_TaskRunner::dtor(&raw mut (*this).task_runner_);
        __Cr_shared_ptr_Allocator_b4011::dtor(&raw mut (*this).array_buffer_allocator_shared_);
        vector_Tagged_Object::dtor(&raw mut (*this).shared_heap_object_cache_);
        vector_Tagged_Object::dtor(&raw mut (*this).startup_object_cache_);
        unordered_map_usize_Global_Context::dtor(&raw mut (*this).recorder_context_id_map_);
        __Cr_shared_ptr_Recorder_807f7::dtor(&raw mut (*this).metrics_recorder_);
        shared_ptr_CompilationStatistics::dtor(&raw mut (*this).maglev_statistics_);
        shared_ptr_CompilationStatistics::dtor(&raw mut (*this).turbo_statistics_);
        vector_fn::dtor(&raw mut (*this).call_completed_callbacks_);
        vector_fn::dtor(&raw mut (*this).before_call_entered_callbacks_);
        unique_ptr_PersistentHandlesList::dtor(&raw mut (*this).persistent_handles_list_);
        vector_fc75::dtor(&raw mut (*this).microtask_queues_);
        BasicPersistent_MicrotaskQueue_8722::dtor(&raw mut (*this).default_microtask_queue_);
        queue_pair_fn_void_ptr::dtor(&raw mut (*this).api_interrupts_queue_);
        unique_ptr_LazyCompileDispatcher::dtor(&raw mut (*this).lazy_compile_dispatcher_);
        rt::destroy_array(&raw mut (*this).icu_object_cache_ as *mut Isolate_ICUObjectCacheEntry, 5usize);
        string::dtor(&raw mut (*this).default_locale_);
        unordered_set_i32_ptr::dtor(&raw mut (*this).active_dynamic_regexp_result_vectors_);
        vector_i32::dtor(&raw mut (*this).regexp_indices_);
        RuntimeState::dtor(&raw mut (*this).runtime_state_);
        TracedHandles::dtor(&raw mut (*this).traced_handles_);
        Mutex::dtor(&raw mut (*this).boilerplate_migration_access_);
        Mutex::dtor(&raw mut (*this).map_updater_access_);
        Mutex::dtor(&raw mut (*this).shared_function_info_access_);
        Mutex::dtor(&raw mut (*this).full_transition_array_access_);
        Mutex::dtor(&raw mut (*this).internalized_string_access_);
        Mutex::dtor(&raw mut (*this).feedback_vector_access_);
        RecursiveMutex::dtor(&raw mut (*this).break_access_);
        shared_ptr_Counters::dtor(&raw mut (*this).async_counters_);
        unique_ptr_StringForwardingTable::dtor(&raw mut (*this).string_forwarding_table_);
        unique_ptr_StringTable::dtor(&raw mut (*this).string_table_);
        Heap::dtor(&raw mut (*this).heap_);
        IsolateData::dtor(&raw mut (*this).isolate_data_);
    }

    pub unsafe fn InitializeThreadLocal(this: *mut Self) {
        ThreadLocalTop::Initialize(Self::thread_local_top(this), this);
        // This method might be called on a thread that's not bound to any Isolate
        // and thus pointer compression schemes might have cage base value unset.
        // So, allow heap access here to let the checks work.
        Self::clear_exception(this);
        Self::clear_pending_message(this);
    }

    pub unsafe fn SetTerminationOnExternalTryCatch(this: *mut Self) {
        if Self::try_catch_handler(this).is_null() {
            return;
        }
        TryCatch::set_can_continue(Self::try_catch_handler(this), false);
        (*Self::try_catch_handler(this)).exception_ =
            ReadOnlyRoots::new(Self::heap(this)).termination_exception().base.base.base.ptr() as *mut rt::c_void;
    }

    pub unsafe fn PropagateExceptionToExternalTryCatch(
        this: *mut Self,
        top_handler: Isolate_ExceptionHandlerType,
    ) -> bool {
        let exception = Self::exception(this);
        if top_handler == isolate_exception_handler_type::kJavaScriptHandler {
            return false;
        }
        if top_handler == isolate_exception_handler_type::kNone {
            return true;
        }
        if !Self::is_catchable_by_javascript(this, exception) {
            Self::SetTerminationOnExternalTryCatch(this);
        } else {
            let handler = Self::try_catch_handler(this);
            TryCatch::set_can_continue(handler, true);
            (*handler).exception_ = exception.base.ptr() as *mut rt::c_void;
            // Propagate to the external try-catch only if we got an actual message.
            if !Self::has_pending_message(this) {
                return true;
            }
            (*handler).message_obj_ = Self::pending_message(this).base.ptr() as *mut rt::c_void;
        }
        true
    }
}

#[inline]
pub unsafe fn GetTargetFunctionTemplateInfo(info: *const FunctionCallbackInfo_Value) -> Tagged_FunctionTemplateInfo {
    let target = FunctionCallbackArguments::GetTarget_Value(info);
    if IsFunctionTemplateInfo(target) {
        return Cast_0593(target, SourceLocation::CurrentIfDebug());
    }
    rt::check!(Is_JSFunction_Object(target), V8_Fatal, c"Is<JSFunction>(target)");
    let shared_info =
        JSFunction::shared(Cast_JSFunction_Object_Tagged(target, SourceLocation::CurrentIfDebug()).op_arrow());
    SharedFunctionInfo::api_func_data(shared_info.op_arrow())
}

impl Isolate {
    pub unsafe fn NotifyExceptionPropagationCallback(this: *mut Self) {
        let ext_callback_scope = Self::external_callback_scope(this);
        let mut it = rt::room!(StackFrameIterator);
        StackFrameIterator::ctor(&raw mut it, this);
        if StackFrameIteratorBase::done(&raw const it.base) && ext_callback_scope.is_null() {
            // The exception was thrown directly by embedder code without crossing
            // "C++ -> JS" or "C++ -> Api callback" boundary.
            return;
        }
        let mut is_direct_api_throw = StackFrameIteratorBase::done(&raw const it.base);
        if !is_direct_api_throw && !ext_callback_scope.is_null() {
            let mut comparable_fp = StackFrame::fp(StackFrameIterator::frame(&raw const it));
            if !Self::IsOnCentralStack_usize(this, comparable_fp) {
                // The topmost frame is on a Wasm secondary stack, whereas
                // |ext_callback_scope| is always on the central stack. Compare against
                // the central-stack SP saved when switching to the secondary stack.
                comparable_fp = (*Self::thread_local_top(this)).central_stack_sp_;
            }
            is_direct_api_throw = ExternalCallbackScope::JSStackComparableAddress(ext_callback_scope) < comparable_fp;
        }
        if is_direct_api_throw {
            let kind = ExternalCallbackScope::exception_context(ext_callback_scope);
            match kind {
                exception_context::kConstructor | exception_context::kOperation => {
                    let callback_info =
                        ExternalCallbackScope::callback_info(ext_callback_scope) as *const FunctionCallbackInfo_Value;
                    let receiver = Utils::OpenDirectHandle_Object_ptr(
                        Local_Object::op_deref(&FunctionCallbackInfo_Value::This(callback_info)),
                        false,
                    );
                    let function_template_info = DirectHandle_FunctionTemplateInfo::new_Tagged_FunctionTemplateInfo(
                        GetTargetFunctionTemplateInfo(callback_info),
                        this,
                    );
                    Self::ReportExceptionFunctionCallback(this, receiver, function_template_info, kind);
                    return;
                }
                exception_context::kAttributeGet
                | exception_context::kAttributeSet
                | exception_context::kIndexedQuery
                | exception_context::kIndexedGetter
                | exception_context::kIndexedDescriptor
                | exception_context::kIndexedSetter
                | exception_context::kIndexedDefiner
                | exception_context::kIndexedDeleter
                | exception_context::kNamedQuery
                | exception_context::kNamedGetter
                | exception_context::kNamedDescriptor
                | exception_context::kNamedSetter
                | exception_context::kNamedDefiner
                | exception_context::kNamedDeleter
                | exception_context::kNamedEnumerator => {
                    let callback_info =
                        ExternalCallbackScope::callback_info(ext_callback_scope) as *const PropertyCallbackInfo_Value;
                    let holder = DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(
                        Utils::OpenDirectHandle_Object_ptr(
                            Local_Object::op_deref(&PropertyCallbackInfo_Value::Holder(callback_info)),
                            false,
                        ),
                    );
                    let mut name = DirectHandle_Name::new();
                    if PropertyCallbackArguments::IsNamed_Value(callback_info) {
                        name = PropertyCallbackArguments::GetPropertyName_Value(callback_info);
                    } else {
                        let index = PropertyCallbackArguments::GetPropertyIndex_Value(callback_info);
                        // TODO(ishell): consider just querying the cache without updating it.
                        name = DirectHandle_Name::new_String_(Factory::SizeToString(
                            Self::factory(this),
                            index as usize,
                            true,
                        ));
                    }
                    // Currently we call only ApiGetters from JS code.
                    Self::ReportExceptionPropertyCallback(
                        this,
                        Cast_JSReceiver_Object_DirectHandle(holder, SourceLocation::CurrentIfDebug()),
                        name,
                        kind,
                    );
                    return;
                }
                exception_context::kUnknown => return,
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        let this_1 = StackFrameIterator::frame(&raw const it) as *const StackFrame;
        let frame_type: StackFrame_Type = ((**(this_1 as *const *const StackFrame_vtable)).type_)(this_1);
        match frame_type {
            StackFrame::API_CALLBACK_EXIT | StackFrame::API_CONSTRUCT_EXIT => {
                let frame = ApiCallbackExitFrame::cast(StackFrameIterator::frame(&raw const it));
                let receiver = DirectHandle_JSReceiver::new_Tagged_JSReceiver(
                    Cast_JSReceiver_Object_Tagged(
                        ApiCallbackExitFrame::receiver(frame),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    this,
                );
                let function_template_info = ApiCallbackExitFrame::GetFunctionTemplateInfo(frame);
                let callback_kind: ExceptionContext = if frame_type as i32 == StackFrame::API_CONSTRUCT_EXIT as i32 {
                    exception_context::kConstructor
                } else {
                    exception_context::kOperation
                };
                Self::ReportExceptionFunctionCallback(this, receiver, function_template_info, callback_kind);
            }
            StackFrame::API_NAMED_ACCESSOR_EXIT => {
                let frame = ApiNamedAccessorExitFrame::cast(StackFrameIterator::frame(&raw const it));
                let holder = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                    ApiAccessorExitFrame::holder(frame as *const ApiAccessorExitFrame),
                    this,
                );
                let mut name = DirectHandle_Name::new_Tagged_Name_Isolate_ptr(
                    ApiNamedAccessorExitFrame::property_name(frame),
                    this,
                );
                // Currently we call only ApiGetters from JS code.
                Self::ReportExceptionPropertyCallback(
                    this,
                    Cast_JSReceiver_Object_DirectHandle(holder, SourceLocation::CurrentIfDebug()),
                    name,
                    exception_context::kAttributeGet,
                );
            }
            StackFrame::API_INDEXED_ACCESSOR_EXIT => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            StackFrame::TURBOFAN_JS | StackFrame::WASM_TO_JS => {
                rt::check!(
                    StackFrame::InFastCCall(StackFrameIterator::frame(&raw const it)),
                    V8_Fatal,
                    c"it.frame()->InFastCCall()"
                );
                // TODO(ishell): support fast Api calls.
            }
            StackFrame::EXIT | StackFrame::BUILTIN_EXIT => {
                // This is a regular runtime function or C++ builtin.
            }
            StackFrame::WASM | StackFrame::WASM_EXIT => {
                // No more info.
            }
            _ => {
                let _cmp = CmpNEImpl_Type_Type(frame_type, frame_type);
                rt::check!(_cmp, V8_Fatal, c"frame_type != frame_type");
            }
        }
    }

    pub unsafe fn ReportExceptionFunctionCallback(
        this: *mut Self,
        receiver: DirectHandle_JSReceiver,
        function: DirectHandle_FunctionTemplateInfo,
        mut exception_context: ExceptionContext,
    ) {
        // Ignore exceptions that we can't extend.
        if !IsJSReceiver(Self::exception(this)) {
            return;
        }
        let exception = DirectHandle_JSReceiver::new_Tagged_JSReceiver(
            Cast_JSReceiver_Object_Tagged(Self::exception(this), SourceLocation::CurrentIfDebug()),
            this,
        );
        let maybe_message = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(Self::pending_message(this), this);
        let property_name = DirectHandle_String_::new_String_(
            if IsUndefined_Tagged_HeapObject(
                FunctionTemplateInfo::class_name(function.op_arrow().op_arrow().op_arrow()).base,
            ) {
                Handle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                    Self::factory(this) as *mut FactoryBase_Factory
                ))
            } else {
                Handle_String_::new_Tagged_String__Isolate_ptr(
                    Cast_String__c240(
                        FunctionTemplateInfo::class_name(function.op_arrow().op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    this,
                )
            },
        );
        let interface_name = DirectHandle_String_::new_String_(
            if IsUndefined_Tagged_HeapObject(
                FunctionTemplateInfo::interface_name(function.op_arrow().op_arrow().op_arrow()).base,
            ) {
                Handle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                    Self::factory(this) as *mut FactoryBase_Factory
                ))
            } else {
                Handle_String_::new_Tagged_String__Isolate_ptr(
                    Cast_String__c240(
                        FunctionTemplateInfo::interface_name(function.op_arrow().op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    this,
                )
            },
        );
        if exception_context != exception_context::kConstructor {
            exception_context = FunctionTemplateInfo::exception_context(function.op_arrow().op_arrow().op_arrow());
        }
        {
            let v8_isolate = this as *mut crate::include::v8_isolate::Isolate;
            // Ignore any exceptions thrown inside the callback and rethrow the
            // original exception/message.
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, v8_isolate);
            let _try_catch = rt::guard(&raw mut try_catch);
            rt::known((*this).exception_propagation_callback_)(ExceptionPropagationMessage::new(
                v8_isolate,
                Utils::ToLocal_DirectHandle_JSReceiver(exception),
                Utils::ToLocal_DirectHandle_String_(interface_name),
                Utils::ToLocal_DirectHandle_String_(property_name),
                exception_context,
            ));
            TryCatch::Reset(&raw mut try_catch);
        }
        Self::ReThrow_Tagged_Object(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(exception.op_deref().base.base),
            maybe_message.op_deref(),
        );
    }

    pub unsafe fn ReportExceptionPropertyCallback(
        this: *mut Self,
        holder: DirectHandle_JSReceiver,
        name: DirectHandle_Name,
        exception_context: ExceptionContext,
    ) {
        if !IsJSReceiver(Self::exception(this)) {
            return;
        }
        let exception = DirectHandle_JSReceiver::new_Tagged_JSReceiver(
            Cast_JSReceiver_Object_Tagged(Self::exception(this), SourceLocation::CurrentIfDebug()),
            this,
        );
        let maybe_message = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(Self::pending_message(this), this);
        let mut property_name = DirectHandle_String_::new();
        __ignore_type::op_assign_bool(
            ignore_.p(),
            &Name::ToFunctionName(this, name).ToHandle_String_(&raw mut property_name),
        );
        let interface_name = JSReceiver::GetConstructorName(this, holder);
        {
            let v8_isolate = this as *mut crate::include::v8_isolate::Isolate;
            // Ignore any exceptions thrown inside the callback and rethrow the
            // original exception/message.
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, v8_isolate);
            let _try_catch = rt::guard(&raw mut try_catch);
            rt::known((*this).exception_propagation_callback_)(ExceptionPropagationMessage::new(
                v8_isolate,
                Utils::ToLocal_DirectHandle_JSReceiver(exception),
                Utils::ToLocal_DirectHandle_String_(interface_name),
                Utils::ToLocal_DirectHandle_String_(property_name),
                exception_context,
            ));
            TryCatch::Reset(&raw mut try_catch);
        }
        Self::ReThrow_Tagged_Object(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(exception.op_deref().base.base),
            maybe_message.op_deref(),
        );
    }

    pub unsafe fn SetExceptionPropagationCallback(
        this: *mut Self,
        callback: Option<unsafe fn(ExceptionPropagationMessage)>,
    ) {
        (*this).exception_propagation_callback_ = callback;
    }

    pub unsafe fn InitializeCounters(this: *mut Self) -> bool {
        if (*this).async_counters_.to_bool() {
            return false;
        }
        shared_ptr_Counters::op_assign(
            &raw mut (*this).async_counters_,
            &mut rt::scoped(make_shared_Counters_Isolate_ptr_0(&mut { this })).0,
        );
        true
    }

    pub unsafe fn InitializeLoggingAndCounters(this: *mut Self) {
        if (*this).v8_file_logger_.is_null() {
            let p_1 = rt::operator_new(size_of::<V8FileLogger>()) as *mut V8FileLogger;
            V8FileLogger::ctor(p_1, this);
            (*this).v8_file_logger_ = p_1;
        }
        Self::InitializeCounters(this);
    }
}

pub unsafe fn FinalizeBuiltinCodeObjects(isolate: *mut Isolate) {
    let d = EmbeddedData::FromBlob_Isolate_ptr(isolate);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut builtin: Builtin = Builtins::kFirst;
    while builtin <= Builtins::kLast {
        let old_code = DirectHandle_Code::new_Code(Builtins::code_handle(Isolate::builtins(isolate), builtin));
        // Note that `old_code.instruction_start` might point to `old_code`'s
        // InstructionStream which might be GCed once we replace the old code
        // with the new code.
        let instruction_start = EmbeddedData::InstructionStartOf(&raw const d, builtin);
        let new_code = Factory::NewCodeObjectForEmbeddedBuiltin(Isolate::factory(isolate), old_code, instruction_start);
        // From this point onwards, the old builtin code object is unreachable and
        // will be collected by the next GC.
        Builtins::set_code(Isolate::builtins(isolate), builtin, new_code.op_deref());
        crate::src::builtins::builtins::op_inc(&raw mut builtin);
    }
}

impl Isolate {
    pub unsafe fn InitializeDefaultEmbeddedBlob(this: *mut Self) {
        let mut code = DefaultEmbeddedBlobCode();
        let mut code_size = DefaultEmbeddedBlobCodeSize();
        let mut data = DefaultEmbeddedBlobData();
        let mut data_size = DefaultEmbeddedBlobDataSize();
        if !StickyEmbeddedBlobCode().is_null() {
            let _guard = rt::scoped(MutexGuard::new(LazyMutex::Pointer(current_embedded_blob_refcount_mutex_.p())));
            // Check again now that we hold the lock.
            if !StickyEmbeddedBlobCode().is_null() {
                code = StickyEmbeddedBlobCode();
                code_size = StickyEmbeddedBlobCodeSize();
                data = StickyEmbeddedBlobData();
                data_size = StickyEmbeddedBlobDataSize();
                *current_embedded_blob_refs_.p() = (*current_embedded_blob_refs_.p()).wrapping_add(1);
            }
        }
        if code_size == 0 {
            let _cmp = CmpEQImpl_i32_u32(0, data_size);
            rt::check!(_cmp, V8_Fatal, c"0 == data_size");
        } else {
            Self::SetEmbeddedBlob(this, code, code_size, data, data_size);
        }
    }

    pub unsafe fn CreateAndSetEmbeddedBlob(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(LazyMutex::Pointer(current_embedded_blob_refcount_mutex_.p())));
        Self::PrepareBuiltinSourcePositionMap(this);
        // If a sticky blob has been set, we reuse it.
        if !StickyEmbeddedBlobCode().is_null() {
            let _cmp = CmpEQImpl_const_u8_ptr_const_u8_ptr(Self::embedded_blob_code(this), StickyEmbeddedBlobCode());
            rt::check!(_cmp, V8_Fatal, c"embedded_blob_code() == StickyEmbeddedBlobCode()");
            let _cmp = CmpEQImpl_const_u8_ptr_const_u8_ptr(Self::embedded_blob_data(this), StickyEmbeddedBlobData());
            rt::check!(_cmp, V8_Fatal, c"embedded_blob_data() == StickyEmbeddedBlobData()");
            let _cmp = CmpEQImpl_const_u8_ptr_const_u8_ptr(Self::CurrentEmbeddedBlobCode(), StickyEmbeddedBlobCode());
            rt::check!(_cmp, V8_Fatal, c"CurrentEmbeddedBlobCode() == StickyEmbeddedBlobCode()");
            let _cmp = CmpEQImpl_const_u8_ptr_const_u8_ptr(Self::CurrentEmbeddedBlobData(), StickyEmbeddedBlobData());
            rt::check!(_cmp, V8_Fatal, c"CurrentEmbeddedBlobData() == StickyEmbeddedBlobData()");
        } else {
            // Create and set a new embedded blob.
            let mut code = std::ptr::null_mut::<u8>();
            let mut code_size: u32 = 0;
            let mut data = std::ptr::null_mut::<u8>();
            let mut data_size: u32 = 0;
            OffHeapInstructionStream::CreateOffHeapOffHeapInstructionStream(
                this,
                &raw mut code,
                &raw mut code_size,
                &raw mut data,
                &raw mut data_size,
            );
            let _cmp = CmpEQImpl_i32_i32(0, *current_embedded_blob_refs_.p());
            rt::check!(_cmp, V8_Fatal, c"0 == current_embedded_blob_refs_");
            let const_code = code as *const u8;
            let const_data = data as *const u8;
            Self::SetEmbeddedBlob(this, const_code, code_size, const_data, data_size);
            *current_embedded_blob_refs_.p() = (*current_embedded_blob_refs_.p()).wrapping_add(1);
            SetStickyEmbeddedBlob(code, code_size, data, data_size);
        }
        Self::MaybeRemapEmbeddedBuiltinsIntoCodeRange(this);
        FinalizeBuiltinCodeObjects(this);
    }

    pub unsafe fn InitializeIsShortBuiltinCallsEnabled(this: *mut Self) {
        if (*v8_flags.p()).short_builtin_calls.to_bool() {
            // Check if the system has more than 4GB of physical memory by comparing the
            // old space size with respective threshold value.
            (*this).is_short_builtin_calls_enabled_ =
                Heap::MaxOldGenerationSize(&raw mut (*this).heap_) >= kShortBuiltinCallsOldSpaceSizeThreshold;
            // Additionally, enable if there is already a process-wide CodeRange that
            // has re-embedded builtins.
            let code_range = IsolateGroup::GetCodeRange(Self::isolate_group(this));
            if !code_range.is_null() && !CodeRange::embedded_blob_code_copy(code_range).is_null() {
                (*this).is_short_builtin_calls_enabled_ = true;
            }
            // The short builtin calls could still be enabled if allocated code range
            // is close enough to embedded builtins so that the latter could be
            // reached using pc-relative (short) calls/jumps.
            (*this).is_short_builtin_calls_enabled_ |=
                Self::GetShortBuiltinsCallRegion().contains_AddressRegion(*Heap::code_region(&raw mut (*this).heap_));
        }
    }

    pub unsafe fn MaybeRemapEmbeddedBuiltinsIntoCodeRange(this: *mut Self) {
        if !Self::is_short_builtin_calls_enabled(this) || !Self::RequiresCodeRange(this) {
            return;
        }
        if Self::GetShortBuiltinsCallRegion().contains_AddressRegion(*Heap::code_region(&raw mut (*this).heap_)) {
            // The embedded builtins are within the pc-relative reach from the code
            // range, so there's no need to remap embedded builtins.
            return;
        }
        rt::check!(!(*this).embedded_blob_code_.is_null(), V8_Fatal, c"(embedded_blob_code_) != nullptr");
        let _cmp = CmpNEImpl_u32_i32((*this).embedded_blob_code_size_, 0);
        rt::check!(_cmp, V8_Fatal, c"embedded_blob_code_size_ != 0");
        (*this).embedded_blob_code_ = CodeRange::RemapEmbeddedBuiltins(
            (*this).heap_.code_range_,
            this,
            (*this).embedded_blob_code_,
            (*this).embedded_blob_code_size_ as usize,
        );
        rt::check!(!(*this).embedded_blob_code_.is_null(), V8_Fatal, c"(embedded_blob_code_) != nullptr");
    }

    pub unsafe fn TearDownEmbeddedBlob(this: *mut Self) {
        // Nothing to do in case the blob is embedded into the binary or unset.
        if StickyEmbeddedBlobCode().is_null() {
            return;
        }
        if !Self::is_short_builtin_calls_enabled(this) {
            let _cmp = CmpEQImpl_const_u8_ptr_const_u8_ptr(Self::embedded_blob_code(this), StickyEmbeddedBlobCode());
            rt::check!(_cmp, V8_Fatal, c"embedded_blob_code() == StickyEmbeddedBlobCode()");
            let _cmp = CmpEQImpl_const_u8_ptr_const_u8_ptr(Self::embedded_blob_data(this), StickyEmbeddedBlobData());
            rt::check!(_cmp, V8_Fatal, c"embedded_blob_data() == StickyEmbeddedBlobData()");
        }
        let _cmp = CmpEQImpl_const_u8_ptr_const_u8_ptr(Self::CurrentEmbeddedBlobCode(), StickyEmbeddedBlobCode());
        rt::check!(_cmp, V8_Fatal, c"CurrentEmbeddedBlobCode() == StickyEmbeddedBlobCode()");
        let _cmp = CmpEQImpl_const_u8_ptr_const_u8_ptr(Self::CurrentEmbeddedBlobData(), StickyEmbeddedBlobData());
        rt::check!(_cmp, V8_Fatal, c"CurrentEmbeddedBlobData() == StickyEmbeddedBlobData()");
        let _guard = rt::scoped(MutexGuard::new(LazyMutex::Pointer(current_embedded_blob_refcount_mutex_.p())));
        *current_embedded_blob_refs_.p() = (*current_embedded_blob_refs_.p()).wrapping_sub(1);
        if *current_embedded_blob_refs_.p() == 0 && *enable_embedded_blob_refcounting_.p() {
            // We own the embedded blob and are the last holder. Free it.
            OffHeapInstructionStream::FreeOffHeapOffHeapInstructionStream(
                Self::CurrentEmbeddedBlobCode() as *mut u8,
                Self::embedded_blob_code_size(this),
                Self::CurrentEmbeddedBlobData() as *mut u8,
                Self::embedded_blob_data_size(this),
            );
            Self::ClearEmbeddedBlob(this);
        }
    }

    pub unsafe fn InitWithoutSnapshot(this: *mut Self) -> bool {
        Self::Init(
            this,
            std::ptr::null_mut::<SnapshotData>(),
            std::ptr::null_mut::<SnapshotData>(),
            std::ptr::null_mut::<SnapshotData>(),
            false,
        )
    }

    pub unsafe fn InitWithSnapshot(
        this: *mut Self,
        startup_snapshot_data: *mut SnapshotData,
        read_only_snapshot_data: *mut SnapshotData,
        shared_heap_snapshot_data: *mut SnapshotData,
        can_rehash: bool,
    ) -> bool {
        Self::Init(this, startup_snapshot_data, read_only_snapshot_data, shared_heap_snapshot_data, can_rehash)
    }
}

pub unsafe fn ToHexString(ret: *mut string, address: usize) {
    rt::large!(stream_address, stringstream);
    stringstream::ctor(stream_address);
    let _stream_address = rt::guard(stream_address);
    ostream::__Cr_op_shl_fn_912af(
        ostream::op_shl_usize(
            ostream::__Cr_op_shl_fn_912af(
                op_shl_char_traits_i8_i8_ptr((stream_address as *mut u8).add(16) as *mut ostream, c"0x".as_ptr()),
                Some(hex),
            ),
            address,
        ),
        Some(dec),
    );
    stringstream::str__const(ret, stream_address);
}

impl Isolate {
    pub unsafe fn AddCrashKeysForIsolateAndHeapPointers(this: *mut Self) {
        if !V8::HasCrashKeyCallbacks() {
            return;
        }
        let _guard = rt::scoped(MutexGuard::new(LazyMutex::Pointer(
            Isolate_AddCrashKeysForIsolateAndHeapPointers_crash_key_mutex.p(),
        )));
        if Isolate_AddCrashKeysForIsolateAndHeapPointers_key_guard_6032.begin() {
            *Isolate_AddCrashKeysForIsolateAndHeapPointers_key_6032.p() =
                V8::AllocateCrashKey(c"v8_isolate_address".as_ptr(), crash_key_size::Size32);
            Isolate_AddCrashKeysForIsolateAndHeapPointers_key_guard_6032.end();
        }
        {
            rt::temp!(t_1, string);
            V8::SetCrashKey(
                *Isolate_AddCrashKeysForIsolateAndHeapPointers_key_6032.p(),
                string::to_string_view({
                    ToHexString(t_1.p(), this as usize);
                    t_1.live()
                }),
            );
        }
        if Isolate_AddCrashKeysForIsolateAndHeapPointers_key_guard_6033.begin() {
            *Isolate_AddCrashKeysForIsolateAndHeapPointers_key_6033.p() =
                V8::AllocateCrashKey(c"v8_ro_space_firstpage_address".as_ptr(), crash_key_size::Size32);
            Isolate_AddCrashKeysForIsolateAndHeapPointers_key_guard_6033.end();
        }
        {
            rt::temp!(t_2, string);
            V8::SetCrashKey(
                *Isolate_AddCrashKeysForIsolateAndHeapPointers_key_6033.p(),
                string::to_string_view({
                    ToHexString(t_2.p(), ReadOnlySpace::FirstPageAddress(Heap::read_only_space(Self::heap(this))));
                    t_2.live()
                }),
            );
        }
        if Isolate_AddCrashKeysForIsolateAndHeapPointers_key_guard_6035.begin() {
            *Isolate_AddCrashKeysForIsolateAndHeapPointers_key_6035.p() =
                V8::AllocateCrashKey(c"v8_old_space_firstpage_address".as_ptr(), crash_key_size::Size32);
            Isolate_AddCrashKeysForIsolateAndHeapPointers_key_guard_6035.end();
        }
        {
            rt::temp!(t_3, string);
            V8::SetCrashKey(
                *Isolate_AddCrashKeysForIsolateAndHeapPointers_key_6035.p(),
                string::to_string_view({
                    ToHexString(t_3.p(), Space::FirstPageAddress(Heap::old_space(Self::heap(this)) as *const Space));
                    t_3.live()
                }),
            );
        }
        if Heap::code_range_base(Self::heap(this)) != 0 {
            if Isolate_AddCrashKeysForIsolateAndHeapPointers_key_guard_6039.begin() {
                *Isolate_AddCrashKeysForIsolateAndHeapPointers_key_6039.p() =
                    V8::AllocateCrashKey(c"v8_code_range_base_address".as_ptr(), crash_key_size::Size32);
                Isolate_AddCrashKeysForIsolateAndHeapPointers_key_guard_6039.end();
            }
            {
                rt::temp!(t_4, string);
                V8::SetCrashKey(
                    *Isolate_AddCrashKeysForIsolateAndHeapPointers_key_6039.p(),
                    string::to_string_view({
                        ToHexString(t_4.p(), Heap::code_range_base(Self::heap(this)));
                        t_4.live()
                    }),
                );
            }
        }
        if !PagedSpaceBase::first_page(Heap::code_space(Self::heap(this)) as *mut PagedSpaceBase).is_null() {
            if Isolate_AddCrashKeysForIsolateAndHeapPointers_key_guard_6043.begin() {
                *Isolate_AddCrashKeysForIsolateAndHeapPointers_key_6043.p() =
                    V8::AllocateCrashKey(c"v8_code_space_firstpage_address".as_ptr(), crash_key_size::Size32);
                Isolate_AddCrashKeysForIsolateAndHeapPointers_key_guard_6043.end();
            }
            {
                rt::temp!(t_5, string);
                V8::SetCrashKey(
                    *Isolate_AddCrashKeysForIsolateAndHeapPointers_key_6043.p(),
                    string::to_string_view({
                        ToHexString(
                            t_5.p(),
                            Space::FirstPageAddress(Heap::code_space(Self::heap(this)) as *const Space),
                        );
                        t_5.live()
                    }),
                );
            }
        }
        if Self::snapshot_available(this) {
            // TODO(cbruni): Implement strategy to infrequently collect this.
            let v8_snapshot_checksum_calculated: u32 = 0;
            if Isolate_AddCrashKeysForIsolateAndHeapPointers_key_guard_6050.begin() {
                *Isolate_AddCrashKeysForIsolateAndHeapPointers_key_6050.p() =
                    V8::AllocateCrashKey(c"v8_snapshot_checksum_calculated".as_ptr(), crash_key_size::Size32);
                Isolate_AddCrashKeysForIsolateAndHeapPointers_key_guard_6050.end();
            }
            {
                rt::temp!(t_6, string);
                V8::SetCrashKey(
                    *Isolate_AddCrashKeysForIsolateAndHeapPointers_key_6050.p(),
                    string::to_string_view({
                        ToHexString(t_6.p(), v8_snapshot_checksum_calculated as usize);
                        t_6.live()
                    }),
                );
            }
            let v8_snapshot_checksum_expected = Snapshot::GetExpectedChecksum(Self::snapshot_blob(this));
            if Isolate_AddCrashKeysForIsolateAndHeapPointers_key_guard_6054.begin() {
                *Isolate_AddCrashKeysForIsolateAndHeapPointers_key_6054.p() =
                    V8::AllocateCrashKey(c"v8_snapshot_checksum_expected".as_ptr(), crash_key_size::Size32);
                Isolate_AddCrashKeysForIsolateAndHeapPointers_key_guard_6054.end();
            }
            {
                rt::temp!(t_7, string);
                V8::SetCrashKey(
                    *Isolate_AddCrashKeysForIsolateAndHeapPointers_key_6054.p(),
                    string::to_string_view({
                        ToHexString(t_7.p(), v8_snapshot_checksum_expected as usize);
                        t_7.live()
                    }),
                );
            }
        }
    }
}

pub static Isolate_AddCrashKeysForIsolateAndHeapPointers_crash_key_mutex: rt::Global<LazyMutex> = rt::Global::zeroed();

pub static Isolate_AddCrashKeysForIsolateAndHeapPointers_key_6032: rt::Global<*mut rt::c_void> = rt::Global::zeroed();

pub static Isolate_AddCrashKeysForIsolateAndHeapPointers_key_guard_6032: rt::StaticGuard = rt::StaticGuard::new();

pub static Isolate_AddCrashKeysForIsolateAndHeapPointers_key_6033: rt::Global<*mut rt::c_void> = rt::Global::zeroed();

pub static Isolate_AddCrashKeysForIsolateAndHeapPointers_key_guard_6033: rt::StaticGuard = rt::StaticGuard::new();

pub static Isolate_AddCrashKeysForIsolateAndHeapPointers_key_6035: rt::Global<*mut rt::c_void> = rt::Global::zeroed();

pub static Isolate_AddCrashKeysForIsolateAndHeapPointers_key_guard_6035: rt::StaticGuard = rt::StaticGuard::new();

pub static Isolate_AddCrashKeysForIsolateAndHeapPointers_key_6039: rt::Global<*mut rt::c_void> = rt::Global::zeroed();

pub static Isolate_AddCrashKeysForIsolateAndHeapPointers_key_guard_6039: rt::StaticGuard = rt::StaticGuard::new();

pub static Isolate_AddCrashKeysForIsolateAndHeapPointers_key_6043: rt::Global<*mut rt::c_void> = rt::Global::zeroed();

pub static Isolate_AddCrashKeysForIsolateAndHeapPointers_key_guard_6043: rt::StaticGuard = rt::StaticGuard::new();

pub static Isolate_AddCrashKeysForIsolateAndHeapPointers_key_6050: rt::Global<*mut rt::c_void> = rt::Global::zeroed();

pub static Isolate_AddCrashKeysForIsolateAndHeapPointers_key_guard_6050: rt::StaticGuard = rt::StaticGuard::new();

pub static Isolate_AddCrashKeysForIsolateAndHeapPointers_key_6054: rt::Global<*mut rt::c_void> = rt::Global::zeroed();

pub static Isolate_AddCrashKeysForIsolateAndHeapPointers_key_guard_6054: rt::StaticGuard = rt::StaticGuard::new();

impl Isolate {
    pub unsafe fn InitializeCodeRanges(this: *mut Self) {
        let embedded_range = MemoryRange {
            start: Self::embedded_blob_code(this) as *const rt::c_void,
            length_in_bytes: Self::embedded_blob_code_size(this) as usize,
        };
        vector_MemoryRange::push_back(&raw mut (*this).code_pages_buffer1_, &raw const embedded_range);
        Self::SetCodePages(this, &raw mut (*this).code_pages_buffer1_);
    }
}

pub static stack_access_count_map: rt::Global<*mut map_string_pair_usize_usize> =
    rt::Global::new(std::ptr::null_mut::<map_string_pair_usize_usize>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntPlatform {
    pub base: Platform,
    pub isolate_: *mut Isolate,
    pub allocator_: *mut Allocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntPlatform_vtable {
    pub destroy: unsafe fn(*mut BigIntPlatform),
    pub delete: unsafe fn(*mut BigIntPlatform),
    pub Allocate: unsafe fn(*mut BigIntPlatform, usize) -> *mut usize,
    pub Free: unsafe fn(*mut BigIntPlatform, *mut usize),
    pub InterruptRequested: unsafe fn(*mut BigIntPlatform) -> bool,
}

pub static BigIntPlatform_VTABLE: rt::Const<(rt::VTable<BigIntPlatform_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BigIntPlatform_vtable {
        destroy: BigIntPlatform::dtor,
        delete: |p0| unsafe {
            BigIntPlatform::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Allocate: BigIntPlatform::Allocate,
        Free: BigIntPlatform::Free,
        InterruptRequested: BigIntPlatform::InterruptRequested,
    },
},));

impl BigIntPlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Platform::dtor(this as *mut Platform); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self {
            base: Platform::new(),
            isolate_: isolate,
            allocator_: IsolateGroup::GetInSandboxAllocator(IsolateGroup::current()),
        };
        this.base.vptr = &raw const BigIntPlatform_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, count: usize) -> *mut usize {
        ((**((*this).allocator_ as *const *const Allocator_vtable)).AllocateUninitializedOrCrash)(
            (*this).allocator_,
            count.wrapping_mul(size_of::<usize>()),
        ) as *mut usize
    }

    #[inline]
    pub unsafe fn Free(this: *mut Self, ptr: *mut usize) {
        ((**((*this).allocator_ as *const *const Allocator_vtable)).Free)((*this).allocator_, ptr as *mut rt::c_void);
    }

    #[inline]
    pub unsafe fn InterruptRequested(this: *mut Self) -> bool {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate_);
        StackLimitCheck::InterruptRequested(&raw mut interrupt_check, stack_guard_interrupt_level::kAnyEffect)
            && StackGuard::HasTerminationRequest(Isolate::stack_guard((*this).isolate_))
    }
}

impl Isolate {
    pub unsafe fn GetPtrComprCodeCageForTesting(this: *mut Self) -> *mut VirtualMemoryCage {
        Heap::code_range(&raw mut (*this).heap_) as *mut VirtualMemoryCage
    }

    pub unsafe fn VerifyStaticRoots(this: *mut Self) {
        let roots: *mut RootsTable = Self::roots_table(this);
        let mut idx: RootIndex = root_index::kFirstReadOnlyRoot;
        for cmp_ptr in rt::values(
            array_u32_1032::begin(StaticReadOnlyRootsPointerTable.p()).__i_,
            array_u32_1032::end(StaticReadOnlyRootsPointerTable.p()).__i_,
        ) {
            let the_root = *RootsTable::op_index(roots, idx);
            let ptr = V8HeapCompressionScheme::DecompressTagged(cmp_ptr);
            rt::check!(
                the_root == ptr,
                V8_Fatal,
                c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
            );
            op_inc(&raw mut idx);
        }
        idx = root_index::kFirstReadOnlyRoot;
        rt::check!(
            StaticReadOnlyRoot::kUndefinedValue
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kTheHoleValue
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kNullValue
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kTrueValue
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kFalseValue
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kempty_string
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kprototype_string
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kname_string
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::klength_string
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kByteArrayMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kFixedArrayMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kFixedCOWArrayMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kFixedDoubleArrayMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kHashTableMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSymbolMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSeqOneByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kInternalizedOneByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSharedFunctionInfoMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kCellMap == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kGlobalPropertyCellMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kHeapNumberMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kTransitionArrayMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kPropertyArrayMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kWeakFixedArrayMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEmptyEnumCache
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEmptyScopeInfo
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEmptyPropertyArray
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEmptyFixedArray
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEmptyDescriptorArray
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEmptyWeakArrayList
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kInvalidPrototypeValidityCell
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kManyClosuresCell
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kArgumentsMarker
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kException
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kHashTableHoleValue
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kOptimizedOut
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kPromiseHoleValue
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kPropertyCellHoleValue
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kStaleRegister
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kTerminationException
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kTdzHoleValue
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kUninitializedValue
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kMetaMap == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kWeakHomomorphicFixedArrayMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kFreeSpaceMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kOnePointerFillerMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kTwoPointerFillerMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kAccessorInfoMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kArrayListMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kBigIntMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kClosureFeedbackCellArrayMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kContextCellMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kCoverageInfoMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kDictionaryTemplateInfoMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kDoubleStringCacheMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kFeedbackMetadataArrayMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kFeedbackVectorMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kForeignMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kHashSeedWrapperMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kFunctionTemplateInfoMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kGlobalDictionaryMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kInterceptorInfoMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kManyClosuresCellMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kMegaDomHandlerMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kModuleInfoMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kNameDictionaryMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kNameToIndexHashTableMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kNoClosuresCellMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kNumberDictionaryMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kObjectBoilerplateDescriptionMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kObjectTemplateInfoMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kOneClosureCellMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kOrderedHashMapMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kOrderedHashSetMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kOrderedNameDictionaryMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kPreparseDataMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kRegExpMatchInfoMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kRegisteredSymbolTableMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kScopeInfoMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kScriptContextTableMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSloppyArgumentsElementsMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSimpleNameDictionaryMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSimpleNumberDictionaryMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSmallOrderedHashMapMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSmallOrderedHashSetMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSmallOrderedNameDictionaryMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSourceTextModuleMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSwissNameDictionaryMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSyntheticModuleMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kWasmFuncRefMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kWasmNullMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kWasmResumeDataMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kWasmContinuationObjectMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kWasmStackObjectMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kWasmTypeInfoMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kWeakArrayListMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEphemeronHashTableMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEmbedderDataArrayMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kWeakCellMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kUninitializedHeapNumberMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kAtomRegExpDataMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kCodeMap == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kDebugInfoMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kInstructionStreamMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kInterpreterDataMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kIrRegExpDataMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kProtectedFixedArrayMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kProtectedWeakFixedArrayMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kRegExpDataMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSharedFunctionInfoWrapperMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kTrustedForeignMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kTrustedWeakFixedArrayMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kWasmCapiFunctionDataMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kWasmDispatchTableMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kWasmDispatchTableForImportsMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kWasmExportedFunctionDataMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kWasmImportDataMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kWasmInternalFunctionMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kWasmSuspenderObjectMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kWasmTrustedInstanceDataMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kBytecodeArrayMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kTrustedByteArrayMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kTrustedFixedArrayMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kUncompiledDataWithoutPreparseDataMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kUncompiledDataWithPreparseDataMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kUncompiledDataWithoutPreparseDataWithJobMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kUncompiledDataWithPreparseDataAndJobMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSeqTwoByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kConsTwoByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kConsOneByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kThinTwoByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kThinOneByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSlicedTwoByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSlicedOneByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kExternalTwoByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kExternalOneByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kInternalizedTwoByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kExternalInternalizedTwoByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kExternalInternalizedOneByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kUncachedExternalInternalizedTwoByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kUncachedExternalInternalizedOneByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kUncachedExternalTwoByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kUncachedExternalOneByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSharedSeqOneByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSharedSeqTwoByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSharedExternalOneByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSharedExternalTwoByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSharedUncachedExternalOneByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSharedUncachedExternalTwoByteStringMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kUndefinedMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kNullMap == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kBooleanMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kHoleMap == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kDescriptorArrayMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kOnHeapBasicBlockProfilerDataMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kTurbofanBitsetTypeMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kTurbofanUnionTypeMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kTurbofanRangeTypeMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kTurbofanHeapConstantTypeMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kTurbofanOtherNumberConstantTypeMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kTurboshaftWord32RangeTypeMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kTurboshaftWord32SetTypeMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kTurboshaftWord64RangeTypeMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kTurboshaftWord64SetTypeMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kTurboshaftFloat64RangeTypeMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kTurboshaftFloat64SetTypeMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSortStateMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kWasmFastApiCallDataMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kWasmStringViewIterMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEmptyByteArray
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEmptyObjectBoilerplateDescription
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEmptyArrayBoilerplateDescription
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEmptyClosureFeedbackCellArray
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEmptySlowElementDictionary
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEmptyOrderedHashMap
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEmptyOrderedHashSet
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEmptyFeedbackMetadata
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEmptyPropertyDictionary
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEmptyOrderedPropertyDictionary
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEmptySwissPropertyDictionary
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kNoOpNamedInterceptorInfo
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kNoOpIndexedInterceptorInfo
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEmptyArrayList
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEmptyWeakFixedArray
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kNanValue == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kUndefinedNanValue
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kHoleNanValue
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kInfinityValue
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kMinusZeroValue
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kMinusInfinityValue
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kMaxSafeInteger
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kMaxUInt32
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSmiMinValue
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSmiMaxValuePlusOne
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kSelfReferenceMarker
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kBasicBlockCountersMarker
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kGlobalThisBindingScopeInfo
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEmptyFunctionScopeInfo
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kNativeScopeInfo
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kShadowRealmScopeInfo
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kEmptySymbolTable
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kUndefinedContextCell
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kHashSeed == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kPreallocatedNumberStringTable
                == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        rt::check!(
            StaticReadOnlyRoot::kWasmNull == V8HeapCompressionScheme::CompressObject(*RootsTable::op_index(roots, idx)),
            V8_Fatal,
            c"Read-only heap layout changed. Run `tools/dev/gen-static-roots.py` to update static-roots.h."
        );
        op_inc(&raw mut idx);
        // Check if instance types to map range mappings are still valid.
        //
        // Is##type(map) may be computed by checking if the map pointer lies in a
        // statically known range of addresses, whereas Is##type(instance_type) is the
        // definitive source of truth. If they disagree it means that a particular
        // entry in InstanceTypeChecker::kUniqueMapRangeOfInstanceTypeRangeList is out
        // of date. This can also happen if an instance type is starting to be used by
        // more maps.
        //
        // If this check fails either re-arrange allocations in the read-only heap
        // such that the static map range is restored (consult static-roots.h for a
        // sorted list of addresses) or remove the offending entry from the list.
        idx = root_index::kFirstRoot;
        while idx <= root_index::kLastRoot {
            'next: {
                // WasmNull is entirely inaccessible, we cannot loads its instance type.
                if idx == root_index::kWasmNull {
                    break 'next;
                }
                let obj: Tagged_Object = RootsTable::slot(Self::roots_table(this), idx)
                    .load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr(this));
                if obj.base.ptr() == kNullAddress || !IsMap(obj) {
                    break 'next;
                }
                let map = Cast_Map_Object_Tagged(obj, SourceLocation::CurrentIfDebug());
                let _cmp =
                    CmpEQImpl_bool_bool(IsSymbol(map), IsSymbol_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsSymbol(map) == InstanceTypeChecker::IsSymbol(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsBigIntBase(map),
                    IsBigIntBase_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsBigIntBase(map) == InstanceTypeChecker::IsBigIntBase(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsHeapNumber(map),
                    IsHeapNumber_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsHeapNumber(map) == InstanceTypeChecker::IsHeapNumber(map->instance_type())");
                let _cmp =
                    CmpEQImpl_bool_bool(IsOddball(map), IsOddball_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsOddball(map) == InstanceTypeChecker::IsOddball(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsPromiseFulfillReactionJobTask(map),
                    IsPromiseFulfillReactionJobTask_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsPromiseFulfillReactionJobTask(map) == InstanceTypeChecker::IsPromiseFulfillReactionJobTask(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsPromiseRejectReactionJobTask(map),
                    IsPromiseRejectReactionJobTask_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsPromiseRejectReactionJobTask(map) == InstanceTypeChecker::IsPromiseRejectReactionJobTask(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    crate::src::objects::instance_type::IsAsyncResumeTask(map),
                    IsAsyncResumeTask_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsAsyncResumeTask(map) == InstanceTypeChecker::IsAsyncResumeTask(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsCallableTask(map),
                    IsCallableTask_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsCallableTask(map) == InstanceTypeChecker::IsCallableTask(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsCallbackTask(map),
                    IsCallbackTask_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsCallbackTask(map) == InstanceTypeChecker::IsCallbackTask(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    crate::src::objects::instance_type::IsPromiseResolveThenableJobTask(map),
                    IsPromiseResolveThenableJobTask_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsPromiseResolveThenableJobTask(map) == InstanceTypeChecker::IsPromiseResolveThenableJobTask(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsLoadHandler(map),
                    IsLoadHandler_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsLoadHandler(map) == InstanceTypeChecker::IsLoadHandler(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsStoreHandler(map),
                    IsStoreHandler_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsStoreHandler(map) == InstanceTypeChecker::IsStoreHandler(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsAccessCheckInfo(map),
                    IsAccessCheckInfo_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsAccessCheckInfo(map) == InstanceTypeChecker::IsAccessCheckInfo(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsAccessorPair(map),
                    IsAccessorPair_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsAccessorPair(map) == InstanceTypeChecker::IsAccessorPair(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsAliasedArgumentsEntry(map),
                    IsAliasedArgumentsEntry_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsAliasedArgumentsEntry(map) == InstanceTypeChecker::IsAliasedArgumentsEntry(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsArrayBoilerplateDescription(map),
                    IsArrayBoilerplateDescription_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsArrayBoilerplateDescription(map) == InstanceTypeChecker::IsArrayBoilerplateDescription(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsAsyncGeneratorRequest(map),
                    IsAsyncGeneratorRequest_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsAsyncGeneratorRequest(map) == InstanceTypeChecker::IsAsyncGeneratorRequest(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsBreakPoint(map),
                    IsBreakPoint_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsBreakPoint(map) == InstanceTypeChecker::IsBreakPoint(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsBreakPointInfo(map),
                    IsBreakPointInfo_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsBreakPointInfo(map) == InstanceTypeChecker::IsBreakPointInfo(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsBytecodeWrapper(map),
                    IsBytecodeWrapper_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsBytecodeWrapper(map) == InstanceTypeChecker::IsBytecodeWrapper(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsCallSiteInfo(map),
                    IsCallSiteInfo_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsCallSiteInfo(map) == InstanceTypeChecker::IsCallSiteInfo(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsClassBoilerplate(map),
                    IsClassBoilerplate_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsClassBoilerplate(map) == InstanceTypeChecker::IsClassBoilerplate(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsClassPositions(map),
                    IsClassPositions_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsClassPositions(map) == InstanceTypeChecker::IsClassPositions(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsCodeWrapper(map),
                    IsCodeWrapper_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsCodeWrapper(map) == InstanceTypeChecker::IsCodeWrapper(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsDebugScriptScopeInfo(map),
                    IsDebugScriptScopeInfo_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsDebugScriptScopeInfo(map) == InstanceTypeChecker::IsDebugScriptScopeInfo(map->instance_type())");
                let _cmp =
                    CmpEQImpl_bool_bool(IsEnumCache(map), IsEnumCache_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsEnumCache(map) == InstanceTypeChecker::IsEnumCache(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    crate::src::objects::instance_type::IsErrorStackData(map),
                    IsErrorStackData_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsErrorStackData(map) == InstanceTypeChecker::IsErrorStackData(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsFeedbackCell(map),
                    IsFeedbackCell_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsFeedbackCell(map) == InstanceTypeChecker::IsFeedbackCell(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsForInEnumeratorHolder(map),
                    IsForInEnumeratorHolder_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsForInEnumeratorHolder(map) == InstanceTypeChecker::IsForInEnumeratorHolder(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsFunctionTemplateRareData(map),
                    IsFunctionTemplateRareData_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsFunctionTemplateRareData(map) == InstanceTypeChecker::IsFunctionTemplateRareData(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsModuleRequest(map),
                    IsModuleRequest_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsModuleRequest(map) == InstanceTypeChecker::IsModuleRequest(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsPromiseCapability(map),
                    IsPromiseCapability_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsPromiseCapability(map) == InstanceTypeChecker::IsPromiseCapability(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    crate::src::objects::instance_type::IsPromiseReaction(map),
                    IsPromiseReaction_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsPromiseReaction(map) == InstanceTypeChecker::IsPromiseReaction(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsPropertyDescriptorObject(map),
                    IsPropertyDescriptorObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsPropertyDescriptorObject(map) == InstanceTypeChecker::IsPropertyDescriptorObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsPrototypeInfo(map),
                    IsPrototypeInfo_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsPrototypeInfo(map) == InstanceTypeChecker::IsPrototypeInfo(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsPrototypeSharedClosureInfo(map),
                    IsPrototypeSharedClosureInfo_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsPrototypeSharedClosureInfo(map) == InstanceTypeChecker::IsPrototypeSharedClosureInfo(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsRegExpBoilerplateDescription(map),
                    IsRegExpBoilerplateDescription_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsRegExpBoilerplateDescription(map) == InstanceTypeChecker::IsRegExpBoilerplateDescription(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsRegExpDataWrapper(map),
                    IsRegExpDataWrapper_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsRegExpDataWrapper(map) == InstanceTypeChecker::IsRegExpDataWrapper(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    crate::src::objects::instance_type::IsScript(map),
                    IsScript_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsScript(map) == InstanceTypeChecker::IsScript(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsScriptOrModule(map),
                    IsScriptOrModule_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsScriptOrModule(map) == InstanceTypeChecker::IsScriptOrModule(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsSourceTextModuleInfoEntry(map),
                    IsSourceTextModuleInfoEntry_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsSourceTextModuleInfoEntry(map) == InstanceTypeChecker::IsSourceTextModuleInfoEntry(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsStackFrameInfo(map),
                    IsStackFrameInfo_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsStackFrameInfo(map) == InstanceTypeChecker::IsStackFrameInfo(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsStackTraceInfo(map),
                    IsStackTraceInfo_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsStackTraceInfo(map) == InstanceTypeChecker::IsStackTraceInfo(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTemplateObjectDescription(map),
                    IsTemplateObjectDescription_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTemplateObjectDescription(map) == InstanceTypeChecker::IsTemplateObjectDescription(map->instance_type())");
                let _cmp =
                    CmpEQImpl_bool_bool(IsTuple2(map), IsTuple2_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsTuple2(map) == InstanceTypeChecker::IsTuple2(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmExceptionTag(map),
                    IsWasmExceptionTag_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmExceptionTag(map) == InstanceTypeChecker::IsWasmExceptionTag(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsUncompiledDataWithPreparseDataAndJob(map),
                    IsUncompiledDataWithPreparseDataAndJob_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsUncompiledDataWithPreparseDataAndJob(map) == InstanceTypeChecker::IsUncompiledDataWithPreparseDataAndJob(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsUncompiledDataWithoutPreparseDataWithJob(map),
                    IsUncompiledDataWithoutPreparseDataWithJob_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsUncompiledDataWithoutPreparseDataWithJob(map) == InstanceTypeChecker::IsUncompiledDataWithoutPreparseDataWithJob(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsAtomRegExpData(map),
                    IsAtomRegExpData_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsAtomRegExpData(map) == InstanceTypeChecker::IsAtomRegExpData(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsIrRegExpData(map),
                    IsIrRegExpData_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsIrRegExpData(map) == InstanceTypeChecker::IsIrRegExpData(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmCapiFunctionData(map),
                    IsWasmCapiFunctionData_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmCapiFunctionData(map) == InstanceTypeChecker::IsWasmCapiFunctionData(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmExportedFunctionData(map),
                    IsWasmExportedFunctionData_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmExportedFunctionData(map) == InstanceTypeChecker::IsWasmExportedFunctionData(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsBytecodeArray(map),
                    IsBytecodeArray_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsBytecodeArray(map) == InstanceTypeChecker::IsBytecodeArray(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(IsCode(map), IsCode_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsCode(map) == InstanceTypeChecker::IsCode(map->instance_type())"
                );
                let _cmp =
                    CmpEQImpl_bool_bool(IsDebugInfo(map), IsDebugInfo_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsDebugInfo(map) == InstanceTypeChecker::IsDebugInfo(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsInterpreterData(map),
                    IsInterpreterData_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsInterpreterData(map) == InstanceTypeChecker::IsInterpreterData(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmDispatchTable(map),
                    IsWasmDispatchTable_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmDispatchTable(map) == InstanceTypeChecker::IsWasmDispatchTable(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmInternalFunction(map),
                    IsWasmInternalFunction_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmInternalFunction(map) == InstanceTypeChecker::IsWasmInternalFunction(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmSuspenderObject(map),
                    IsWasmSuspenderObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmSuspenderObject(map) == InstanceTypeChecker::IsWasmSuspenderObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmTrustedInstanceData(map),
                    IsWasmTrustedInstanceData_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmTrustedInstanceData(map) == InstanceTypeChecker::IsWasmTrustedInstanceData(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsProtectedFixedArray(map),
                    IsProtectedFixedArray_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsProtectedFixedArray(map) == InstanceTypeChecker::IsProtectedFixedArray(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsProtectedWeakFixedArray(map),
                    IsProtectedWeakFixedArray_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsProtectedWeakFixedArray(map) == InstanceTypeChecker::IsProtectedWeakFixedArray(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTrustedByteArray(map),
                    IsTrustedByteArray_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTrustedByteArray(map) == InstanceTypeChecker::IsTrustedByteArray(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTrustedFixedArray(map),
                    IsTrustedFixedArray_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTrustedFixedArray(map) == InstanceTypeChecker::IsTrustedFixedArray(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTrustedWeakFixedArray(map),
                    IsTrustedWeakFixedArray_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTrustedWeakFixedArray(map) == InstanceTypeChecker::IsTrustedWeakFixedArray(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsInstructionStream(map),
                    IsInstructionStream_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsInstructionStream(map) == InstanceTypeChecker::IsInstructionStream(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsSharedFunctionInfoWrapper(map),
                    IsSharedFunctionInfoWrapper_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsSharedFunctionInfoWrapper(map) == InstanceTypeChecker::IsSharedFunctionInfoWrapper(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTrustedForeign(map),
                    IsTrustedForeign_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTrustedForeign(map) == InstanceTypeChecker::IsTrustedForeign(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmDispatchTableForImports(map),
                    IsWasmDispatchTableForImports_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmDispatchTableForImports(map) == InstanceTypeChecker::IsWasmDispatchTableForImports(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmImportData(map),
                    IsWasmImportData_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmImportData(map) == InstanceTypeChecker::IsWasmImportData(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmCustomMap(map),
                    IsWasmCustomMap_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmCustomMap(map) == InstanceTypeChecker::IsWasmCustomMap(map->instance_type())");
                let _cmp =
                    CmpEQImpl_bool_bool(IsForeign(map), IsForeign_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsForeign(map) == InstanceTypeChecker::IsForeign(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsEphemeronHashTable(map),
                    IsEphemeronHashTable_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsEphemeronHashTable(map) == InstanceTypeChecker::IsEphemeronHashTable(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsGlobalDictionary(map),
                    IsGlobalDictionary_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsGlobalDictionary(map) == InstanceTypeChecker::IsGlobalDictionary(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsNameDictionary(map),
                    IsNameDictionary_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsNameDictionary(map) == InstanceTypeChecker::IsNameDictionary(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsNameToIndexHashTable(map),
                    IsNameToIndexHashTable_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsNameToIndexHashTable(map) == InstanceTypeChecker::IsNameToIndexHashTable(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsNumberDictionary(map),
                    IsNumberDictionary_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsNumberDictionary(map) == InstanceTypeChecker::IsNumberDictionary(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsRegisteredSymbolTable(map),
                    IsRegisteredSymbolTable_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsRegisteredSymbolTable(map) == InstanceTypeChecker::IsRegisteredSymbolTable(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsSimpleNameDictionary(map),
                    IsSimpleNameDictionary_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsSimpleNameDictionary(map) == InstanceTypeChecker::IsSimpleNameDictionary(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsSimpleNumberDictionary(map),
                    IsSimpleNumberDictionary_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsSimpleNumberDictionary(map) == InstanceTypeChecker::IsSimpleNumberDictionary(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsOrderedHashMap(map),
                    IsOrderedHashMap_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsOrderedHashMap(map) == InstanceTypeChecker::IsOrderedHashMap(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsOrderedHashSet(map),
                    IsOrderedHashSet_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsOrderedHashSet(map) == InstanceTypeChecker::IsOrderedHashSet(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsOrderedNameDictionary(map),
                    IsOrderedNameDictionary_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsOrderedNameDictionary(map) == InstanceTypeChecker::IsOrderedNameDictionary(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTransitionArray(map),
                    IsTransitionArray_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTransitionArray(map) == InstanceTypeChecker::IsTransitionArray(map->instance_type())");
                let _cmp =
                    CmpEQImpl_bool_bool(IsByteArray(map), IsByteArray_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsByteArray(map) == InstanceTypeChecker::IsByteArray(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsClosureFeedbackCellArray(map),
                    IsClosureFeedbackCellArray_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsClosureFeedbackCellArray(map) == InstanceTypeChecker::IsClosureFeedbackCellArray(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsFixedDoubleArray(map),
                    IsFixedDoubleArray_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsFixedDoubleArray(map) == InstanceTypeChecker::IsFixedDoubleArray(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsObjectBoilerplateDescription(map),
                    IsObjectBoilerplateDescription_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsObjectBoilerplateDescription(map) == InstanceTypeChecker::IsObjectBoilerplateDescription(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsRegExpMatchInfo(map),
                    IsRegExpMatchInfo_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsRegExpMatchInfo(map) == InstanceTypeChecker::IsRegExpMatchInfo(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsSloppyArgumentsElements(map),
                    IsSloppyArgumentsElements_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsSloppyArgumentsElements(map) == InstanceTypeChecker::IsSloppyArgumentsElements(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWeakHomomorphicFixedArray(map),
                    IsWeakHomomorphicFixedArray_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWeakHomomorphicFixedArray(map) == InstanceTypeChecker::IsWeakHomomorphicFixedArray(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsAwaitContext(map),
                    IsAwaitContext_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsAwaitContext(map) == InstanceTypeChecker::IsAwaitContext(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsBlockContext(map),
                    IsBlockContext_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsBlockContext(map) == InstanceTypeChecker::IsBlockContext(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsCatchContext(map),
                    IsCatchContext_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsCatchContext(map) == InstanceTypeChecker::IsCatchContext(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsDebugEvaluateContext(map),
                    IsDebugEvaluateContext_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsDebugEvaluateContext(map) == InstanceTypeChecker::IsDebugEvaluateContext(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsEvalContext(map),
                    IsEvalContext_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsEvalContext(map) == InstanceTypeChecker::IsEvalContext(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsFunctionContext(map),
                    IsFunctionContext_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsFunctionContext(map) == InstanceTypeChecker::IsFunctionContext(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsModuleContext(map),
                    IsModuleContext_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsModuleContext(map) == InstanceTypeChecker::IsModuleContext(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsNativeContext(map),
                    IsNativeContext_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsNativeContext(map) == InstanceTypeChecker::IsNativeContext(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsScriptContext(map),
                    IsScriptContext_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsScriptContext(map) == InstanceTypeChecker::IsScriptContext(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWithContext(map),
                    IsWithContext_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWithContext(map) == InstanceTypeChecker::IsWithContext(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTurboshaftFloat64RangeType(map),
                    IsTurboshaftFloat64RangeType_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTurboshaftFloat64RangeType(map) == InstanceTypeChecker::IsTurboshaftFloat64RangeType(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTurboshaftFloat64SetType(map),
                    IsTurboshaftFloat64SetType_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTurboshaftFloat64SetType(map) == InstanceTypeChecker::IsTurboshaftFloat64SetType(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTurboshaftWord32RangeType(map),
                    IsTurboshaftWord32RangeType_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTurboshaftWord32RangeType(map) == InstanceTypeChecker::IsTurboshaftWord32RangeType(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTurboshaftWord32SetType(map),
                    IsTurboshaftWord32SetType_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTurboshaftWord32SetType(map) == InstanceTypeChecker::IsTurboshaftWord32SetType(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTurboshaftWord64RangeType(map),
                    IsTurboshaftWord64RangeType_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTurboshaftWord64RangeType(map) == InstanceTypeChecker::IsTurboshaftWord64RangeType(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTurboshaftWord64SetType(map),
                    IsTurboshaftWord64SetType_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTurboshaftWord64SetType(map) == InstanceTypeChecker::IsTurboshaftWord64SetType(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTurbofanBitsetType(map),
                    IsTurbofanBitsetType_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTurbofanBitsetType(map) == InstanceTypeChecker::IsTurbofanBitsetType(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTurbofanHeapConstantType(map),
                    IsTurbofanHeapConstantType_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTurbofanHeapConstantType(map) == InstanceTypeChecker::IsTurbofanHeapConstantType(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTurbofanOtherNumberConstantType(map),
                    IsTurbofanOtherNumberConstantType_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTurbofanOtherNumberConstantType(map) == InstanceTypeChecker::IsTurbofanOtherNumberConstantType(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTurbofanRangeType(map),
                    IsTurbofanRangeType_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTurbofanRangeType(map) == InstanceTypeChecker::IsTurbofanRangeType(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTurbofanUnionType(map),
                    IsTurbofanUnionType_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTurbofanUnionType(map) == InstanceTypeChecker::IsTurbofanUnionType(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsSmallOrderedHashMap(map),
                    IsSmallOrderedHashMap_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsSmallOrderedHashMap(map) == InstanceTypeChecker::IsSmallOrderedHashMap(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsSmallOrderedHashSet(map),
                    IsSmallOrderedHashSet_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsSmallOrderedHashSet(map) == InstanceTypeChecker::IsSmallOrderedHashSet(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsSmallOrderedNameDictionary(map),
                    IsSmallOrderedNameDictionary_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsSmallOrderedNameDictionary(map) == InstanceTypeChecker::IsSmallOrderedNameDictionary(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    crate::src::objects::instance_type::IsFunctionTemplateInfo(map),
                    IsFunctionTemplateInfo_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsFunctionTemplateInfo(map) == InstanceTypeChecker::IsFunctionTemplateInfo(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsObjectTemplateInfo(map),
                    IsObjectTemplateInfo_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsObjectTemplateInfo(map) == InstanceTypeChecker::IsObjectTemplateInfo(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsDictionaryTemplateInfo(map),
                    IsDictionaryTemplateInfo_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsDictionaryTemplateInfo(map) == InstanceTypeChecker::IsDictionaryTemplateInfo(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsSourceTextModule(map),
                    IsSourceTextModule_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsSourceTextModule(map) == InstanceTypeChecker::IsSourceTextModule(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsSyntheticModule(map),
                    IsSyntheticModule_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsSyntheticModule(map) == InstanceTypeChecker::IsSyntheticModule(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsAccessorInfo(map),
                    IsAccessorInfo_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsAccessorInfo(map) == InstanceTypeChecker::IsAccessorInfo(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsAllocationSite(map),
                    IsAllocationSite_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsAllocationSite(map) == InstanceTypeChecker::IsAllocationSite(map->instance_type())");
                let _cmp =
                    CmpEQImpl_bool_bool(IsArrayList(map), IsArrayList_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsArrayList(map) == InstanceTypeChecker::IsArrayList(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(IsCell(map), IsCell_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsCell(map) == InstanceTypeChecker::IsCell(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsContextCell(map),
                    IsContextCell_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsContextCell(map) == InstanceTypeChecker::IsContextCell(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsCoverageInfo(map),
                    IsCoverageInfo_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsCoverageInfo(map) == InstanceTypeChecker::IsCoverageInfo(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsCppGCManagedBase(map),
                    IsCppGCManagedBase_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsCppGCManagedBase(map) == InstanceTypeChecker::IsCppGCManagedBase(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsCppHeapExternalObject(map),
                    IsCppHeapExternalObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsCppHeapExternalObject(map) == InstanceTypeChecker::IsCppHeapExternalObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsDescriptorArray(map),
                    IsDescriptorArray_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsDescriptorArray(map) == InstanceTypeChecker::IsDescriptorArray(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsDoubleStringCache(map),
                    IsDoubleStringCache_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsDoubleStringCache(map) == InstanceTypeChecker::IsDoubleStringCache(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsEmbedderDataArray(map),
                    IsEmbedderDataArray_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsEmbedderDataArray(map) == InstanceTypeChecker::IsEmbedderDataArray(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsFeedbackMetadata(map),
                    IsFeedbackMetadata_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsFeedbackMetadata(map) == InstanceTypeChecker::IsFeedbackMetadata(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsFeedbackVector(map),
                    IsFeedbackVector_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsFeedbackVector(map) == InstanceTypeChecker::IsFeedbackVector(map->instance_type())");
                let _cmp =
                    CmpEQImpl_bool_bool(IsFiller(map), IsFiller_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsFiller(map) == InstanceTypeChecker::IsFiller(map->instance_type())"
                );
                let _cmp =
                    CmpEQImpl_bool_bool(IsFreeSpace(map), IsFreeSpace_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsFreeSpace(map) == InstanceTypeChecker::IsFreeSpace(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsHashSeedWrapper(map),
                    IsHashSeedWrapper_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsHashSeedWrapper(map) == InstanceTypeChecker::IsHashSeedWrapper(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(IsHole(map), IsHole_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsHole(map) == InstanceTypeChecker::IsHole(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsInterceptorInfo(map),
                    IsInterceptorInfo_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsInterceptorInfo(map) == InstanceTypeChecker::IsInterceptorInfo(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsMegaDomHandler(map),
                    IsMegaDomHandler_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsMegaDomHandler(map) == InstanceTypeChecker::IsMegaDomHandler(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsOnHeapBasicBlockProfilerData(map),
                    IsOnHeapBasicBlockProfilerData_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsOnHeapBasicBlockProfilerData(map) == InstanceTypeChecker::IsOnHeapBasicBlockProfilerData(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsPreparseData(map),
                    IsPreparseData_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsPreparseData(map) == InstanceTypeChecker::IsPreparseData(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsPropertyArray(map),
                    IsPropertyArray_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsPropertyArray(map) == InstanceTypeChecker::IsPropertyArray(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsPropertyCell(map),
                    IsPropertyCell_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsPropertyCell(map) == InstanceTypeChecker::IsPropertyCell(map->instance_type())");
                let _cmp =
                    CmpEQImpl_bool_bool(IsScopeInfo(map), IsScopeInfo_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsScopeInfo(map) == InstanceTypeChecker::IsScopeInfo(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsScriptContextTable(map),
                    IsScriptContextTable_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsScriptContextTable(map) == InstanceTypeChecker::IsScriptContextTable(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    crate::src::objects::instance_type::IsSharedFunctionInfo(map),
                    IsSharedFunctionInfo_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsSharedFunctionInfo(map) == InstanceTypeChecker::IsSharedFunctionInfo(map->instance_type())");
                let _cmp =
                    CmpEQImpl_bool_bool(IsSortState(map), IsSortState_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsSortState(map) == InstanceTypeChecker::IsSortState(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsSwissNameDictionary(map),
                    IsSwissNameDictionary_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsSwissNameDictionary(map) == InstanceTypeChecker::IsSwissNameDictionary(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsUninitializedHeapNumber(map),
                    IsUninitializedHeapNumber_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsUninitializedHeapNumber(map) == InstanceTypeChecker::IsUninitializedHeapNumber(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmContinuationObject(map),
                    IsWasmContinuationObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmContinuationObject(map) == InstanceTypeChecker::IsWasmContinuationObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmFastApiCallData(map),
                    IsWasmFastApiCallData_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmFastApiCallData(map) == InstanceTypeChecker::IsWasmFastApiCallData(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmFuncRef(map),
                    IsWasmFuncRef_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmFuncRef(map) == InstanceTypeChecker::IsWasmFuncRef(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmResumeData(map),
                    IsWasmResumeData_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmResumeData(map) == InstanceTypeChecker::IsWasmResumeData(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmStackObject(map),
                    IsWasmStackObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmStackObject(map) == InstanceTypeChecker::IsWasmStackObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmStringViewIter(map),
                    IsWasmStringViewIter_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmStringViewIter(map) == InstanceTypeChecker::IsWasmStringViewIter(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmTypeInfo(map),
                    IsWasmTypeInfo_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmTypeInfo(map) == InstanceTypeChecker::IsWasmTypeInfo(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWeakArrayList(map),
                    IsWeakArrayList_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWeakArrayList(map) == InstanceTypeChecker::IsWeakArrayList(map->instance_type())");
                let _cmp =
                    CmpEQImpl_bool_bool(IsWeakCell(map), IsWeakCell_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsWeakCell(map) == InstanceTypeChecker::IsWeakCell(map->instance_type())"
                );
                let _cmp =
                    CmpEQImpl_bool_bool(IsWasmArray(map), IsWasmArray_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsWasmArray(map) == InstanceTypeChecker::IsWasmArray(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmStruct(map),
                    IsWasmStruct_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmStruct(map) == InstanceTypeChecker::IsWasmStruct(map->instance_type())");
                let _cmp =
                    CmpEQImpl_bool_bool(IsJSProxy(map), IsJSProxy_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsJSProxy(map) == InstanceTypeChecker::IsJSProxy(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSDeferredModuleNamespace(map),
                    IsJSDeferredModuleNamespace_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSDeferredModuleNamespace(map) == InstanceTypeChecker::IsJSDeferredModuleNamespace(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSGlobalObject(map),
                    IsJSGlobalObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSGlobalObject(map) == InstanceTypeChecker::IsJSGlobalObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSGlobalProxy(map),
                    IsJSGlobalProxy_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSGlobalProxy(map) == InstanceTypeChecker::IsJSGlobalProxy(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSSpecialApiObject(map),
                    IsJSSpecialApiObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSSpecialApiObject(map) == InstanceTypeChecker::IsJSSpecialApiObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSPrimitiveWrapper(map),
                    IsJSPrimitiveWrapper_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSPrimitiveWrapper(map) == InstanceTypeChecker::IsJSPrimitiveWrapper(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSLastDummyApiObject(map),
                    IsJSLastDummyApiObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSLastDummyApiObject(map) == InstanceTypeChecker::IsJSLastDummyApiObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSDataView(map),
                    IsJSDataView_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSDataView(map) == InstanceTypeChecker::IsJSDataView(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSRabGsabDataView(map),
                    IsJSRabGsabDataView_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSRabGsabDataView(map) == InstanceTypeChecker::IsJSRabGsabDataView(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSDetachedTypedArray(map),
                    IsJSDetachedTypedArray_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSDetachedTypedArray(map) == InstanceTypeChecker::IsJSDetachedTypedArray(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSArrayBuffer(map),
                    IsJSArrayBuffer_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSArrayBuffer(map) == InstanceTypeChecker::IsJSArrayBuffer(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSFunctionWithoutPrototype(map),
                    IsJSFunctionWithoutPrototype_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSFunctionWithoutPrototype(map) == InstanceTypeChecker::IsJSFunctionWithoutPrototype(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsBigint64TypedArrayConstructor(map),
                    IsBigint64TypedArrayConstructor_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsBigint64TypedArrayConstructor(map) == InstanceTypeChecker::IsBigint64TypedArrayConstructor(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsBiguint64TypedArrayConstructor(map),
                    IsBiguint64TypedArrayConstructor_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsBiguint64TypedArrayConstructor(map) == InstanceTypeChecker::IsBiguint64TypedArrayConstructor(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsFloat16TypedArrayConstructor(map),
                    IsFloat16TypedArrayConstructor_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsFloat16TypedArrayConstructor(map) == InstanceTypeChecker::IsFloat16TypedArrayConstructor(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsFloat32TypedArrayConstructor(map),
                    IsFloat32TypedArrayConstructor_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsFloat32TypedArrayConstructor(map) == InstanceTypeChecker::IsFloat32TypedArrayConstructor(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsFloat64TypedArrayConstructor(map),
                    IsFloat64TypedArrayConstructor_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsFloat64TypedArrayConstructor(map) == InstanceTypeChecker::IsFloat64TypedArrayConstructor(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsInt16TypedArrayConstructor(map),
                    IsInt16TypedArrayConstructor_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsInt16TypedArrayConstructor(map) == InstanceTypeChecker::IsInt16TypedArrayConstructor(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsInt32TypedArrayConstructor(map),
                    IsInt32TypedArrayConstructor_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsInt32TypedArrayConstructor(map) == InstanceTypeChecker::IsInt32TypedArrayConstructor(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsInt8TypedArrayConstructor(map),
                    IsInt8TypedArrayConstructor_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsInt8TypedArrayConstructor(map) == InstanceTypeChecker::IsInt8TypedArrayConstructor(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsUint16TypedArrayConstructor(map),
                    IsUint16TypedArrayConstructor_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsUint16TypedArrayConstructor(map) == InstanceTypeChecker::IsUint16TypedArrayConstructor(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsUint32TypedArrayConstructor(map),
                    IsUint32TypedArrayConstructor_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsUint32TypedArrayConstructor(map) == InstanceTypeChecker::IsUint32TypedArrayConstructor(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsUint8ClampedTypedArrayConstructor(map),
                    IsUint8ClampedTypedArrayConstructor_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsUint8ClampedTypedArrayConstructor(map) == InstanceTypeChecker::IsUint8ClampedTypedArrayConstructor(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsUint8TypedArrayConstructor(map),
                    IsUint8TypedArrayConstructor_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsUint8TypedArrayConstructor(map) == InstanceTypeChecker::IsUint8TypedArrayConstructor(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSArrayConstructor(map),
                    IsJSArrayConstructor_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSArrayConstructor(map) == InstanceTypeChecker::IsJSArrayConstructor(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSPromiseConstructor(map),
                    IsJSPromiseConstructor_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSPromiseConstructor(map) == InstanceTypeChecker::IsJSPromiseConstructor(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSRegExpConstructor(map),
                    IsJSRegExpConstructor_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSRegExpConstructor(map) == InstanceTypeChecker::IsJSRegExpConstructor(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSClassConstructor(map),
                    IsJSClassConstructor_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSClassConstructor(map) == InstanceTypeChecker::IsJSClassConstructor(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSBoundFunction(map),
                    IsJSBoundFunction_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSBoundFunction(map) == InstanceTypeChecker::IsJSBoundFunction(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSWrappedFunction(map),
                    IsJSWrappedFunction_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSWrappedFunction(map) == InstanceTypeChecker::IsJSWrappedFunction(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSArrayIteratorPrototype(map),
                    IsJSArrayIteratorPrototype_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSArrayIteratorPrototype(map) == InstanceTypeChecker::IsJSArrayIteratorPrototype(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSIteratorPrototype(map),
                    IsJSIteratorPrototype_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSIteratorPrototype(map) == InstanceTypeChecker::IsJSIteratorPrototype(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSMapIteratorPrototype(map),
                    IsJSMapIteratorPrototype_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSMapIteratorPrototype(map) == InstanceTypeChecker::IsJSMapIteratorPrototype(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSObjectPrototype(map),
                    IsJSObjectPrototype_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSObjectPrototype(map) == InstanceTypeChecker::IsJSObjectPrototype(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSPromisePrototype(map),
                    IsJSPromisePrototype_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSPromisePrototype(map) == InstanceTypeChecker::IsJSPromisePrototype(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSRegExpPrototype(map),
                    IsJSRegExpPrototype_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSRegExpPrototype(map) == InstanceTypeChecker::IsJSRegExpPrototype(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSSetIteratorPrototype(map),
                    IsJSSetIteratorPrototype_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSSetIteratorPrototype(map) == InstanceTypeChecker::IsJSSetIteratorPrototype(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSSetPrototype(map),
                    IsJSSetPrototype_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSSetPrototype(map) == InstanceTypeChecker::IsJSSetPrototype(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSStringIteratorPrototype(map),
                    IsJSStringIteratorPrototype_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSStringIteratorPrototype(map) == InstanceTypeChecker::IsJSStringIteratorPrototype(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSTypedArrayPrototype(map),
                    IsJSTypedArrayPrototype_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSTypedArrayPrototype(map) == InstanceTypeChecker::IsJSTypedArrayPrototype(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSIteratorConcatHelper(map),
                    IsJSIteratorConcatHelper_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSIteratorConcatHelper(map) == InstanceTypeChecker::IsJSIteratorConcatHelper(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSIteratorDropHelper(map),
                    IsJSIteratorDropHelper_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSIteratorDropHelper(map) == InstanceTypeChecker::IsJSIteratorDropHelper(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSIteratorFilterHelper(map),
                    IsJSIteratorFilterHelper_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSIteratorFilterHelper(map) == InstanceTypeChecker::IsJSIteratorFilterHelper(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSIteratorFlatMapHelper(map),
                    IsJSIteratorFlatMapHelper_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSIteratorFlatMapHelper(map) == InstanceTypeChecker::IsJSIteratorFlatMapHelper(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSIteratorMapHelper(map),
                    IsJSIteratorMapHelper_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSIteratorMapHelper(map) == InstanceTypeChecker::IsJSIteratorMapHelper(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSIteratorTakeHelper(map),
                    IsJSIteratorTakeHelper_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSIteratorTakeHelper(map) == InstanceTypeChecker::IsJSIteratorTakeHelper(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSIteratorZipKeyedHelper(map),
                    IsJSIteratorZipKeyedHelper_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSIteratorZipKeyedHelper(map) == InstanceTypeChecker::IsJSIteratorZipKeyedHelper(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSMapKeyIterator(map),
                    IsJSMapKeyIterator_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSMapKeyIterator(map) == InstanceTypeChecker::IsJSMapKeyIterator(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSMapKeyValueIterator(map),
                    IsJSMapKeyValueIterator_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSMapKeyValueIterator(map) == InstanceTypeChecker::IsJSMapKeyValueIterator(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSMapValueIterator(map),
                    IsJSMapValueIterator_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSMapValueIterator(map) == InstanceTypeChecker::IsJSMapValueIterator(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSSetKeyValueIterator(map),
                    IsJSSetKeyValueIterator_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSSetKeyValueIterator(map) == InstanceTypeChecker::IsJSSetKeyValueIterator(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSSetValueIterator(map),
                    IsJSSetValueIterator_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSSetValueIterator(map) == InstanceTypeChecker::IsJSSetValueIterator(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSAsyncDisposableStack(map),
                    IsJSAsyncDisposableStack_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSAsyncDisposableStack(map) == InstanceTypeChecker::IsJSAsyncDisposableStack(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSSyncDisposableStack(map),
                    IsJSSyncDisposableStack_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSSyncDisposableStack(map) == InstanceTypeChecker::IsJSSyncDisposableStack(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    crate::src::objects::instance_type::IsJSAsyncFunctionObject(map),
                    IsJSAsyncFunctionObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSAsyncFunctionObject(map) == InstanceTypeChecker::IsJSAsyncFunctionObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSAsyncGeneratorObject(map),
                    IsJSAsyncGeneratorObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSAsyncGeneratorObject(map) == InstanceTypeChecker::IsJSAsyncGeneratorObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(IsJSMap(map), IsJSMap_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsJSMap(map) == InstanceTypeChecker::IsJSMap(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(IsJSSet(map), IsJSSet_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsJSSet(map) == InstanceTypeChecker::IsJSSet(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    crate::src::objects::instance_type::IsJSPromise(map),
                    IsJSPromise_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsJSPromise(map) == InstanceTypeChecker::IsJSPromise(map->instance_type())"
                );
                let _cmp =
                    CmpEQImpl_bool_bool(IsJSWeakMap(map), IsJSWeakMap_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsJSWeakMap(map) == InstanceTypeChecker::IsJSWeakMap(map->instance_type())"
                );
                let _cmp =
                    CmpEQImpl_bool_bool(IsJSWeakSet(map), IsJSWeakSet_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsJSWeakSet(map) == InstanceTypeChecker::IsJSWeakSet(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSArgumentsObject(map),
                    IsJSArgumentsObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSArgumentsObject(map) == InstanceTypeChecker::IsJSArgumentsObject(map->instance_type())");
                let _cmp =
                    CmpEQImpl_bool_bool(IsJSArray(map), IsJSArray_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsJSArray(map) == InstanceTypeChecker::IsJSArray(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSArrayIterator(map),
                    IsJSArrayIterator_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSArrayIterator(map) == InstanceTypeChecker::IsJSArrayIterator(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSAsyncFromSyncIterator(map),
                    IsJSAsyncFromSyncIterator_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSAsyncFromSyncIterator(map) == InstanceTypeChecker::IsJSAsyncFromSyncIterator(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSCollator(map),
                    IsJSCollator_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSCollator(map) == InstanceTypeChecker::IsJSCollator(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSContextExtensionObject(map),
                    IsJSContextExtensionObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSContextExtensionObject(map) == InstanceTypeChecker::IsJSContextExtensionObject(map->instance_type())");
                let _cmp =
                    CmpEQImpl_bool_bool(IsJSDate(map), IsJSDate_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsJSDate(map) == InstanceTypeChecker::IsJSDate(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSDateTimeFormat(map),
                    IsJSDateTimeFormat_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSDateTimeFormat(map) == InstanceTypeChecker::IsJSDateTimeFormat(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSDisplayNames(map),
                    IsJSDisplayNames_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSDisplayNames(map) == InstanceTypeChecker::IsJSDisplayNames(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSDurationFormat(map),
                    IsJSDurationFormat_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSDurationFormat(map) == InstanceTypeChecker::IsJSDurationFormat(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    crate::src::objects::instance_type::IsJSError(map),
                    IsJSError_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsJSError(map) == InstanceTypeChecker::IsJSError(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSExternalObject(map),
                    IsJSExternalObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSExternalObject(map) == InstanceTypeChecker::IsJSExternalObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSFinalizationRegistry(map),
                    IsJSFinalizationRegistry_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSFinalizationRegistry(map) == InstanceTypeChecker::IsJSFinalizationRegistry(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSListFormat(map),
                    IsJSListFormat_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSListFormat(map) == InstanceTypeChecker::IsJSListFormat(map->instance_type())");
                let _cmp =
                    CmpEQImpl_bool_bool(IsJSLocale(map), IsJSLocale_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsJSLocale(map) == InstanceTypeChecker::IsJSLocale(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSMessageObject(map),
                    IsJSMessageObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSMessageObject(map) == InstanceTypeChecker::IsJSMessageObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSNumberFormat(map),
                    IsJSNumberFormat_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSNumberFormat(map) == InstanceTypeChecker::IsJSNumberFormat(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSPluralRules(map),
                    IsJSPluralRules_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSPluralRules(map) == InstanceTypeChecker::IsJSPluralRules(map->instance_type())");
                let _cmp =
                    CmpEQImpl_bool_bool(IsJSRawJson(map), IsJSRawJson_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsJSRawJson(map) == InstanceTypeChecker::IsJSRawJson(map->instance_type())"
                );
                let _cmp =
                    CmpEQImpl_bool_bool(IsJSRegExp(map), IsJSRegExp_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsJSRegExp(map) == InstanceTypeChecker::IsJSRegExp(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSRegExpStringIterator(map),
                    IsJSRegExpStringIterator_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSRegExpStringIterator(map) == InstanceTypeChecker::IsJSRegExpStringIterator(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSRelativeTimeFormat(map),
                    IsJSRelativeTimeFormat_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSRelativeTimeFormat(map) == InstanceTypeChecker::IsJSRelativeTimeFormat(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSSegmentIterator(map),
                    IsJSSegmentIterator_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSSegmentIterator(map) == InstanceTypeChecker::IsJSSegmentIterator(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSSegmenter(map),
                    IsJSSegmenter_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSSegmenter(map) == InstanceTypeChecker::IsJSSegmenter(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSSegments(map),
                    IsJSSegments_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSSegments(map) == InstanceTypeChecker::IsJSSegments(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSShadowRealm(map),
                    IsJSShadowRealm_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSShadowRealm(map) == InstanceTypeChecker::IsJSShadowRealm(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSStringIterator(map),
                    IsJSStringIterator_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSStringIterator(map) == InstanceTypeChecker::IsJSStringIterator(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSTemporalDuration(map),
                    IsJSTemporalDuration_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSTemporalDuration(map) == InstanceTypeChecker::IsJSTemporalDuration(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSTemporalInstant(map),
                    IsJSTemporalInstant_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSTemporalInstant(map) == InstanceTypeChecker::IsJSTemporalInstant(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSTemporalPlainDate(map),
                    IsJSTemporalPlainDate_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSTemporalPlainDate(map) == InstanceTypeChecker::IsJSTemporalPlainDate(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSTemporalPlainDateTime(map),
                    IsJSTemporalPlainDateTime_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSTemporalPlainDateTime(map) == InstanceTypeChecker::IsJSTemporalPlainDateTime(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSTemporalPlainMonthDay(map),
                    IsJSTemporalPlainMonthDay_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSTemporalPlainMonthDay(map) == InstanceTypeChecker::IsJSTemporalPlainMonthDay(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSTemporalPlainTime(map),
                    IsJSTemporalPlainTime_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSTemporalPlainTime(map) == InstanceTypeChecker::IsJSTemporalPlainTime(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSTemporalPlainYearMonth(map),
                    IsJSTemporalPlainYearMonth_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSTemporalPlainYearMonth(map) == InstanceTypeChecker::IsJSTemporalPlainYearMonth(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSTemporalZonedDateTime(map),
                    IsJSTemporalZonedDateTime_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSTemporalZonedDateTime(map) == InstanceTypeChecker::IsJSTemporalZonedDateTime(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSV8BreakIterator(map),
                    IsJSV8BreakIterator_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSV8BreakIterator(map) == InstanceTypeChecker::IsJSV8BreakIterator(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSValidIteratorWrapper(map),
                    IsJSValidIteratorWrapper_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSValidIteratorWrapper(map) == InstanceTypeChecker::IsJSValidIteratorWrapper(map->instance_type())");
                let _cmp =
                    CmpEQImpl_bool_bool(IsJSWeakRef(map), IsJSWeakRef_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsJSWeakRef(map) == InstanceTypeChecker::IsJSWeakRef(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmCustomMapWrapper(map),
                    IsWasmCustomMapWrapper_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmCustomMapWrapper(map) == InstanceTypeChecker::IsWasmCustomMapWrapper(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmExceptionPackage(map),
                    IsWasmExceptionPackage_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmExceptionPackage(map) == InstanceTypeChecker::IsWasmExceptionPackage(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmGlobalObject(map),
                    IsWasmGlobalObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmGlobalObject(map) == InstanceTypeChecker::IsWasmGlobalObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmInstanceObject(map),
                    IsWasmInstanceObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmInstanceObject(map) == InstanceTypeChecker::IsWasmInstanceObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmMemoryObject(map),
                    IsWasmMemoryObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmMemoryObject(map) == InstanceTypeChecker::IsWasmMemoryObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmModuleObject(map),
                    IsWasmModuleObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmModuleObject(map) == InstanceTypeChecker::IsWasmModuleObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmSuspendingObject(map),
                    IsWasmSuspendingObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmSuspendingObject(map) == InstanceTypeChecker::IsWasmSuspendingObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmTableObject(map),
                    IsWasmTableObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmTableObject(map) == InstanceTypeChecker::IsWasmTableObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmTagObject(map),
                    IsWasmTagObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmTagObject(map) == InstanceTypeChecker::IsWasmTagObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmValueObject(map),
                    IsWasmValueObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmValueObject(map) == InstanceTypeChecker::IsWasmValueObject(map->instance_type())");
                let _cmp =
                    CmpEQImpl_bool_bool(IsBigInt(map), IsBigInt_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsBigInt(map) == InstanceTypeChecker::IsBigInt(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSObjectExact(map),
                    IsJSObjectExact_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSObjectExact(map) == InstanceTypeChecker::IsJSObjectExact(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsFixedArrayExact(map),
                    IsFixedArrayExact_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsFixedArrayExact(map) == InstanceTypeChecker::IsFixedArrayExact(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    crate::src::objects::instance_type::IsString(map),
                    IsString_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsString(map) == InstanceTypeChecker::IsString(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(IsName(map), IsName_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsName(map) == InstanceTypeChecker::IsName(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsPrimitiveHeapObject(map),
                    IsPrimitiveHeapObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsPrimitiveHeapObject(map) == InstanceTypeChecker::IsPrimitiveHeapObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    crate::src::objects::instance_type::IsPromiseReactionJobTask(map),
                    IsPromiseReactionJobTask_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsPromiseReactionJobTask(map) == InstanceTypeChecker::IsPromiseReactionJobTask(map->instance_type())");
                let _cmp =
                    CmpEQImpl_bool_bool(IsMicrotask(map), IsMicrotask_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsMicrotask(map) == InstanceTypeChecker::IsMicrotask(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsDataHandler(map),
                    IsDataHandler_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsDataHandler(map) == InstanceTypeChecker::IsDataHandler(map->instance_type())");
                let _cmp =
                    CmpEQImpl_bool_bool(IsStruct(map), IsStruct_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsStruct(map) == InstanceTypeChecker::IsStruct(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsUncompiledDataWithPreparseData(map),
                    IsUncompiledDataWithPreparseData_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsUncompiledDataWithPreparseData(map) == InstanceTypeChecker::IsUncompiledDataWithPreparseData(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsUncompiledDataWithoutPreparseData(map),
                    IsUncompiledDataWithoutPreparseData_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsUncompiledDataWithoutPreparseData(map) == InstanceTypeChecker::IsUncompiledDataWithoutPreparseData(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsUncompiledData(map),
                    IsUncompiledData_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsUncompiledData(map) == InstanceTypeChecker::IsUncompiledData(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsRegExpData(map),
                    IsRegExpData_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsRegExpData(map) == InstanceTypeChecker::IsRegExpData(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmFunctionData(map),
                    IsWasmFunctionData_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmFunctionData(map) == InstanceTypeChecker::IsWasmFunctionData(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsExposedTrustedObject(map),
                    IsExposedTrustedObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsExposedTrustedObject(map) == InstanceTypeChecker::IsExposedTrustedObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTrustedFixedArrayBase(map),
                    IsTrustedFixedArrayBase_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTrustedFixedArrayBase(map) == InstanceTypeChecker::IsTrustedFixedArrayBase(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTrustedObject(map),
                    IsTrustedObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTrustedObject(map) == InstanceTypeChecker::IsTrustedObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    crate::src::objects::instance_type::IsMap(map),
                    IsMap_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsMap(map) == InstanceTypeChecker::IsMap(map->instance_type())"
                );
                let _cmp =
                    CmpEQImpl_bool_bool(IsHashTable(map), IsHashTable_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsHashTable(map) == InstanceTypeChecker::IsHashTable(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    crate::src::objects::instance_type::IsFixedArray(map),
                    IsFixedArray_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsFixedArray(map) == InstanceTypeChecker::IsFixedArray(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsWeakFixedArray(map),
                    IsWeakFixedArray_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWeakFixedArray(map) == InstanceTypeChecker::IsWeakFixedArray(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsFixedArrayBase(map),
                    IsFixedArrayBase_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsFixedArrayBase(map) == InstanceTypeChecker::IsFixedArrayBase(map->instance_type())");
                let _cmp =
                    CmpEQImpl_bool_bool(IsContext(map), IsContext_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsContext(map) == InstanceTypeChecker::IsContext(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsTurboshaftFloat64Type(map),
                    IsTurboshaftFloat64Type_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTurboshaftFloat64Type(map) == InstanceTypeChecker::IsTurboshaftFloat64Type(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTurboshaftWord32Type(map),
                    IsTurboshaftWord32Type_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTurboshaftWord32Type(map) == InstanceTypeChecker::IsTurboshaftWord32Type(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTurboshaftWord64Type(map),
                    IsTurboshaftWord64Type_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTurboshaftWord64Type(map) == InstanceTypeChecker::IsTurboshaftWord64Type(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTurboshaftType(map),
                    IsTurboshaftType_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTurboshaftType(map) == InstanceTypeChecker::IsTurboshaftType(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTurbofanType(map),
                    IsTurbofanType_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTurbofanType(map) == InstanceTypeChecker::IsTurbofanType(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsSmallOrderedHashTable(map),
                    IsSmallOrderedHashTable_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsSmallOrderedHashTable(map) == InstanceTypeChecker::IsSmallOrderedHashTable(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTemplateInfoWithProperties(map),
                    IsTemplateInfoWithProperties_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTemplateInfoWithProperties(map) == InstanceTypeChecker::IsTemplateInfoWithProperties(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTemplateInfo(map),
                    IsTemplateInfo_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTemplateInfo(map) == InstanceTypeChecker::IsTemplateInfo(map->instance_type())");
                let _cmp =
                    CmpEQImpl_bool_bool(IsModule(map), IsModule_InstanceType(Map::instance_type(map.op_arrow())));
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsModule(map) == InstanceTypeChecker::IsModule(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    IsWasmObject(map),
                    IsWasmObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsWasmObject(map) == InstanceTypeChecker::IsWasmObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSModuleNamespace(map),
                    IsJSModuleNamespace_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSModuleNamespace(map) == InstanceTypeChecker::IsJSModuleNamespace(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSSpecialObject(map),
                    IsJSSpecialObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSSpecialObject(map) == InstanceTypeChecker::IsJSSpecialObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSCustomElementsObject(map),
                    IsJSCustomElementsObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSCustomElementsObject(map) == InstanceTypeChecker::IsJSCustomElementsObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSApiObject(map),
                    IsJSApiObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSApiObject(map) == InstanceTypeChecker::IsJSApiObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSDataViewOrRabGsabDataView(map),
                    IsJSDataViewOrRabGsabDataView_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSDataViewOrRabGsabDataView(map) == InstanceTypeChecker::IsJSDataViewOrRabGsabDataView(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSTypedArray(map),
                    IsJSTypedArray_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSTypedArray(map) == InstanceTypeChecker::IsJSTypedArray(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSArrayBufferView(map),
                    IsJSArrayBufferView_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSArrayBufferView(map) == InstanceTypeChecker::IsJSArrayBufferView(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSAPIObjectWithEmbedderSlots(map),
                    IsJSAPIObjectWithEmbedderSlots_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSAPIObjectWithEmbedderSlots(map) == InstanceTypeChecker::IsJSAPIObjectWithEmbedderSlots(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsTypedArrayConstructor(map),
                    IsTypedArrayConstructor_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTypedArrayConstructor(map) == InstanceTypeChecker::IsTypedArrayConstructor(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSFunctionWithPrototype(map),
                    IsJSFunctionWithPrototype_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSFunctionWithPrototype(map) == InstanceTypeChecker::IsJSFunctionWithPrototype(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSFunction(map),
                    IsJSFunction_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSFunction(map) == InstanceTypeChecker::IsJSFunction(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSFunctionOrBoundFunctionOrWrappedFunction(map),
                    IsJSFunctionOrBoundFunctionOrWrappedFunction_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSFunctionOrBoundFunctionOrWrappedFunction(map) == InstanceTypeChecker::IsJSFunctionOrBoundFunctionOrWrappedFunction(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSInternalPrototypeBase(map),
                    IsJSInternalPrototypeBase_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSInternalPrototypeBase(map) == InstanceTypeChecker::IsJSInternalPrototypeBase(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSIteratorHelperSimple(map),
                    IsJSIteratorHelperSimple_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSIteratorHelperSimple(map) == InstanceTypeChecker::IsJSIteratorHelperSimple(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSIteratorZipHelper(map),
                    IsJSIteratorZipHelper_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSIteratorZipHelper(map) == InstanceTypeChecker::IsJSIteratorZipHelper(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSIteratorHelper(map),
                    IsJSIteratorHelper_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSIteratorHelper(map) == InstanceTypeChecker::IsJSIteratorHelper(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSMapIterator(map),
                    IsJSMapIterator_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSMapIterator(map) == InstanceTypeChecker::IsJSMapIterator(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSSetIterator(map),
                    IsJSSetIterator_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSSetIterator(map) == InstanceTypeChecker::IsJSSetIterator(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSCollectionIterator(map),
                    IsJSCollectionIterator_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSCollectionIterator(map) == InstanceTypeChecker::IsJSCollectionIterator(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSDisposableStackBase(map),
                    IsJSDisposableStackBase_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSDisposableStackBase(map) == InstanceTypeChecker::IsJSDisposableStackBase(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSGeneratorObject(map),
                    IsJSGeneratorObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSGeneratorObject(map) == InstanceTypeChecker::IsJSGeneratorObject(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSCollection(map),
                    IsJSCollection_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSCollection(map) == InstanceTypeChecker::IsJSCollection(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSObjectWithEmbedderSlots(map),
                    IsJSObjectWithEmbedderSlots_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSObjectWithEmbedderSlots(map) == InstanceTypeChecker::IsJSObjectWithEmbedderSlots(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsJSWeakCollection(map),
                    IsJSWeakCollection_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSWeakCollection(map) == InstanceTypeChecker::IsJSWeakCollection(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    crate::src::objects::instance_type::IsJSObject(map),
                    IsJSObject_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"InstanceTypeChecker::IsJSObject(map) == InstanceTypeChecker::IsJSObject(map->instance_type())"
                );
                let _cmp = CmpEQImpl_bool_bool(
                    crate::src::objects::instance_type::IsJSReceiver(map),
                    IsJSReceiver_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsJSReceiver(map) == InstanceTypeChecker::IsJSReceiver(map->instance_type())");
                let _cmp = CmpEQImpl_bool_bool(
                    IsCallableJSFunction(map),
                    IsCallableJSFunction_InstanceType(Map::instance_type(map.op_arrow())),
                );
                rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsCallableJSFunction(map) == InstanceTypeChecker::IsCallableJSFunction(map->instance_type())");
                rt::check!(!IsPrimitiveHeapObject_InstanceType(Map::instance_type(map.op_arrow())) || V8HeapCompressionScheme::CompressObject(map.base.base.ptr()) < kNonJsReceiverMapLimit, V8_Fatal, c"InstanceTypeChecker::IsPrimitiveHeapObject(map->instance_type()) implies V8HeapCompressionScheme::CompressObject(map.ptr()) < InstanceTypeChecker::kNonJsReceiverMapLimit");
                rt::check!(!IsJSReceiver_InstanceType(Map::instance_type(map.op_arrow())) || V8HeapCompressionScheme::CompressObject(map.base.base.ptr()) >= kNonJsReceiverMapLimit, V8_Fatal, c"InstanceTypeChecker::IsJSReceiver(map->instance_type()) implies V8HeapCompressionScheme::CompressObject(map.ptr()) >= InstanceTypeChecker::kNonJsReceiverMapLimit");
                rt::check!(
                    (kNonJsReceiverMapLimit as usize)
                        < ReadOnlySpace::Capacity(ReadOnlyHeap::read_only_space(Self::read_only_heap(this))),
                    V8_Fatal,
                    c"InstanceTypeChecker::kNonJsReceiverMapLimit < read_only_heap()->read_only_space()->Capacity()"
                );
                if IsString_InstanceType(Map::instance_type(map.op_arrow())) {
                    let _cmp = CmpEQImpl_bool_bool(
                        crate::src::objects::instance_type::IsString(map),
                        IsString_InstanceType(Map::instance_type(map.op_arrow())),
                    );
                    rt::check!(
                        _cmp,
                        V8_Fatal,
                        c"InstanceTypeChecker::IsString(map) == InstanceTypeChecker::IsString(map->instance_type())"
                    );
                    let _cmp = CmpEQImpl_bool_bool(
                        IsSeqString(map),
                        IsSeqString_InstanceType(Map::instance_type(map.op_arrow())),
                    );
                    rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsSeqString(map) == InstanceTypeChecker::IsSeqString(map->instance_type())");
                    let _cmp = CmpEQImpl_bool_bool(
                        IsExternalString(map),
                        IsExternalString_InstanceType(Map::instance_type(map.op_arrow())),
                    );
                    rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsExternalString(map) == InstanceTypeChecker::IsExternalString(map->instance_type())");
                    let _cmp = CmpEQImpl_bool_bool(
                        IsUncachedExternalString(map),
                        IsUncachedExternalString_InstanceType(Map::instance_type(map.op_arrow())),
                    );
                    rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsUncachedExternalString(map) == InstanceTypeChecker::IsUncachedExternalString(map->instance_type())");
                    let _cmp = CmpEQImpl_bool_bool(
                        IsInternalizedString(map),
                        IsInternalizedString_InstanceType(Map::instance_type(map.op_arrow())),
                    );
                    rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsInternalizedString(map) == InstanceTypeChecker::IsInternalizedString(map->instance_type())");
                    let _cmp = CmpEQImpl_bool_bool(
                        IsConsString(map),
                        IsConsString_InstanceType(Map::instance_type(map.op_arrow())),
                    );
                    rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsConsString(map) == InstanceTypeChecker::IsConsString(map->instance_type())");
                    let _cmp = CmpEQImpl_bool_bool(
                        IsSlicedString(map),
                        IsSlicedString_InstanceType(Map::instance_type(map.op_arrow())),
                    );
                    rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsSlicedString(map) == InstanceTypeChecker::IsSlicedString(map->instance_type())");
                    let _cmp = CmpEQImpl_bool_bool(
                        IsThinString(map),
                        IsThinString_InstanceType(Map::instance_type(map.op_arrow())),
                    );
                    rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsThinString(map) == InstanceTypeChecker::IsThinString(map->instance_type())");
                    let _cmp = CmpEQImpl_bool_bool(
                        IsOneByteString(map),
                        IsOneByteString_InstanceType(Map::instance_type(map.op_arrow())),
                    );
                    rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsOneByteString(map) == InstanceTypeChecker::IsOneByteString(map->instance_type())");
                    let _cmp = CmpEQImpl_bool_bool(
                        IsTwoByteString(map),
                        IsTwoByteString_InstanceType(Map::instance_type(map.op_arrow())),
                    );
                    rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsTwoByteString(map) == InstanceTypeChecker::IsTwoByteString(map->instance_type())");
                    let _cmp = CmpEQImpl_bool_bool(
                        IsSharedString(map),
                        IsSharedString_InstanceType(Map::instance_type(map.op_arrow())),
                    );
                    rt::check!(_cmp, V8_Fatal, c"InstanceTypeChecker::IsSharedString(map) == InstanceTypeChecker::IsSharedString(map->instance_type())");
                }
            }
            op_inc(&raw mut idx);
        }
        let _cmp = CmpEQImpl_usize_usize(
            Internals::GetRoot(this as *mut crate::include::v8_isolate::Isolate, root_index::kNullValue as i32),
            ReadOnlyRoots::new_Isolate_ptr(this).null_value().base.base.base.ptr(),
        );
        rt::check!(_cmp, V8_Fatal, c"v8::internal::Internals::GetRoot(reinterpret_cast<v8::Isolate*>(this), static_cast<int>(RootIndex::kNullValue)) == ReadOnlyRoots(this).null_value().ptr()");
    }

    pub unsafe fn Init(
        this: *mut Self,
        startup_snapshot_data: *mut SnapshotData,
        read_only_snapshot_data: *mut SnapshotData,
        shared_heap_snapshot_data: *mut SnapshotData,
        can_rehash: bool,
    ) -> bool {
        let _cmp = CmpEQImpl_usize_usize(V8HeapCompressionScheme::base(), Self::cage_base(this));
        rt::check!(_cmp, V8_Fatal, c"V8HeapCompressionScheme::base() == cage_base()");
        let create_heap_objects: bool = shared_heap_snapshot_data.is_null();
        let _enable_ro_allocation = rt::scoped(Isolate_EnableRoAllocationForSnapshotScope::new(this));
        let mut timer = ElapsedTimer::new();
        if create_heap_objects && (*v8_flags.p()).profile_deserialization.to_bool() {
            ElapsedTimer::Start(&raw mut timer);
        }
        (*this).time_millis_at_init_ = Heap::MonotonicallyIncreasingTimeInMs(&raw const (*this).heap_);
        shared_ptr_TaskRunner::op_assign(
            &raw mut (*this).task_runner_,
            &mut rt::scoped(crate::include::v8_platform::Platform::GetForegroundTaskRunner(
                V8::GetCurrentPlatform(),
                this as *mut crate::include::v8_isolate::Isolate,
            ))
            .0,
        );
        IsolateGroup::AddIsolate(Self::isolate_group(this), this);
        let use_shared_space_isolate = IsolateGroup::shared_space_isolate(Self::isolate_group(this));
        rt::check!(
            !Self::is_shared_space_isolate(this) || true,
            V8_Fatal,
            c"is_shared_space_isolate() implies V8_CAN_CREATE_SHARED_HEAP_BOOL"
        );
        (*this).force_slow_path_ = (*v8_flags.p()).force_slow_path.to_bool();
        (*this).has_fatal_error_ = false;
        // The initialization process does not handle memory exhaustion.
        let _always_allocate = rt::scoped(AlwaysAllocateScope::new(Self::heap(this)));
        // We need to initialize code_pages_ before any on-heap code is allocated to
        // make sure we record all code allocations.
        Self::InitializeCodeRanges(this);
        let p_1 = rt::operator_new(size_of::<CompilationCache>()) as *mut CompilationCache;
        CompilationCache::ctor(p_1, this);
        (*this).compilation_cache_ = p_1;
        let p_2 = rt::operator_new(size_of::<DescriptorLookupCache>()) as *mut DescriptorLookupCache;
        DescriptorLookupCache::ctor(p_2);
        (*this).descriptor_lookup_cache_ = p_2;
        let p_3 = rt::operator_new(size_of::<AllocationSiteCache>()) as *mut AllocationSiteCache;
        AllocationSiteCache::ctor(p_3);
        IsolateData::set_allocation_site_cache(&raw mut (*this).isolate_data_, p_3);
        let p_4 = rt::operator_new(size_of::<GlobalHandles>()) as *mut GlobalHandles;
        GlobalHandles::ctor(p_4, this);
        (*this).global_handles_ = p_4;
        (*this).eternal_handles_ =
            rt::new_at(rt::operator_new(size_of::<EternalHandles>()) as *mut EternalHandles, EternalHandles::new());
        let p_6 = rt::operator_new(size_of::<Bootstrapper>()) as *mut Bootstrapper;
        Bootstrapper::ctor(p_6, this);
        (*this).bootstrapper_ = p_6;
        let p_7 = rt::operator_new(size_of::<StubCache>()) as *mut StubCache;
        StubCache::ctor(p_7, this);
        (*this).load_stub_cache_ = p_7;
        let p_8 = rt::operator_new(size_of::<StubCache>()) as *mut StubCache;
        StubCache::ctor(p_8, this);
        (*this).store_stub_cache_ = p_8;
        let p_9 = rt::operator_new(size_of::<StubCache>()) as *mut StubCache;
        StubCache::ctor(p_9, this);
        (*this).define_own_stub_cache_ = p_9;
        let p_10 = rt::operator_new(size_of::<StubCache>()) as *mut StubCache;
        StubCache::ctor(p_10, this);
        (*this).has_stub_cache_ = p_10;
        (*this).materialized_object_store_ = rt::new_at(
            rt::operator_new(size_of::<MaterializedObjectStore>()) as *mut MaterializedObjectStore,
            MaterializedObjectStore::new(this),
        );
        (*this).regexp_stack_ = crate::src::regexp::regexp_stack::Stack::New();
        IsolateData::set_regexp_static_result_offsets_vector(
            &raw mut (*this).isolate_data_,
            Self::jsregexp_static_offsets_vector(this),
        );
        let p_12 = rt::operator_new(size_of::<DateCache>()) as *mut DateCache;
        DateCache::ctor(p_12);
        (*this).date_cache_ = p_12;
        let p_13 = rt::operator_new(size_of::<Interpreter>()) as *mut Interpreter;
        Interpreter::ctor(p_13, this);
        (*this).interpreter_ = p_13;
        (*this).bigint_processor_ = Processor::New(rt::new_at(
            rt::operator_new(size_of::<BigIntPlatform>()) as *mut BigIntPlatform,
            BigIntPlatform::new(this),
        ) as *mut Platform);
        if (*v8_flags.p()).lazy_compile_dispatcher.to_bool() {
            unique_ptr_LazyCompileDispatcher::op_assign(
                &raw mut (*this).lazy_compile_dispatcher_,
                &mut rt::scoped(make_unique_dbf5(this, V8::GetCurrentPlatform(), (*v8_flags.p()).stack_size)).0,
            );
        }
        let p_15 = rt::operator_new(size_of::<BaselineBatchCompiler>()) as *mut BaselineBatchCompiler;
        BaselineBatchCompiler::ctor(p_15, this);
        (*this).baseline_batch_compiler_ = p_15;
        let p_16 = rt::operator_new(size_of::<MaglevConcurrentDispatcher>()) as *mut MaglevConcurrentDispatcher;
        MaglevConcurrentDispatcher::ctor(p_16, this);
        (*this).maglev_concurrent_dispatcher_ = p_16;
        // Enable logging before setting up the heap
        V8FileLogger::SetUp((*this).v8_file_logger_, this);
        __Cr_shared_ptr_Recorder_807f7::op_assign(
            &raw mut (*this).metrics_recorder_,
            &mut rt::scoped(make_shared_Recorder_0()).0,
        );
        {
            // Ensure that the thread has a valid stack guard.  The v8::Locker object
            // will ensure this too, but we don't have to use lockers if we are only
            // using one thread.
            let mut lock = ExecutionAccess::new(this);
            let _lock = rt::guard(&raw mut lock);
            StackGuard::InitThread(Self::stack_guard(this), &raw const lock);
        }
        // Create LocalIsolate/LocalHeap for the main thread and set state to Running.
        let p_17 = rt::operator_new(size_of::<LocalIsolate>()) as *mut LocalIsolate;
        LocalIsolate::ctor(
            p_17,
            this,
            thread_kind::kMain,
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        unique_ptr_LocalIsolate::reset(&raw mut (*this).main_thread_local_isolate_, p_17);
        {
            let _ignore_gc_requests = rt::scoped(IgnoreLocalGCRequests::new(Self::heap(this)));
            LocalHeap::Unpark(Self::main_thread_local_heap(this));
        }
        // Requires a LocalHeap to be set up to register a GC epilogue callback.
        let p_18 = rt::operator_new(size_of::<InnerPointerToCodeCache>()) as *mut InnerPointerToCodeCache;
        InnerPointerToCodeCache::ctor(p_18, this);
        (*this).inner_pointer_to_code_cache_ = p_18;
        let p_19 = rt::operator_new(size_of::<WasmCodeLookupCache>()) as *mut WasmCodeLookupCache;
        WasmCodeLookupCache::ctor(p_19);
        (*this).wasm_code_look_up_cache_ = p_19;
        // Lock clients_mutex_ in order to prevent shared GCs from other clients
        // during deserialization.
        let mut clients_guard = optional_RecursiveMutexGuard::new();
        let _clients_guard = rt::guard(&raw mut clients_guard);
        let safepoint = Self::global_safepoint(this);
        if !safepoint.is_null() && this != GlobalSafepoint::shared_space_isolate(safepoint) {
            optional_RecursiveMutexGuard::emplace_RecursiveMutex_ptr_0(
                &raw mut clients_guard,
                &mut &raw mut (*safepoint).clients_mutex_,
            );
            GlobalSafepoint::AppendClient(safepoint, this);
        }
        (*this).shared_space_isolate_ = optional_Isolate_ptr::new_Isolate_ptr_ref_0(use_shared_space_isolate);
        (*this).isolate_data_.is_shared_space_isolate_flag_ = Self::is_shared_space_isolate(this) as u8;
        (*this).isolate_data_.uses_shared_heap_flag_ = Self::has_shared_space(this) as u8;
        (*this).isolate_data_.stress_deopt_count_ = (*v8_flags.p()).deopt_every_n_times.to_i32() as usize;
        (*this).isolate_data_.has_lazy_closures_ = (*v8_flags.p()).proto_assign_seq_lazy_func_opt.to_bool() as u8;
        if !use_shared_space_isolate.is_null()
            && !Self::is_shared_space_isolate(this)
            && IncrementalMarking::IsMajorMarking(Heap::incremental_marking(Self::heap(use_shared_space_isolate)))
        {
            Heap::SetIsSharedMarkingFlag(&raw mut (*this).heap_, true);
        }
        Heap::SetUp(&raw mut (*this).heap_, Self::main_thread_local_heap(this));
        MicrotaskQueue::SetUpDefaultMicrotaskQueue(this);
        Self::InitializeIsShortBuiltinCallsEnabled(this);
        if !create_heap_objects {
            // Must be done before deserializing RO space, since RO space may contain
            // builtin Code objects which point into the (potentially remapped)
            // embedded blob.
            Self::MaybeRemapEmbeddedBuiltinsIntoCodeRange(this);
        }
        // Must be done before deserializing RO space since the deserialization
        // process refers to these data structures.
        ExternalReferenceTable::InitIsolateIndependent(
            IsolateData::external_reference_table(&raw mut (*this).isolate_data_),
            IsolateGroup::external_ref_table(Self::isolate_group(this)),
        );
        ExternalEntityTable_787a::Initialize(&raw mut (*Self::external_pointer_table(this)).base.base);
        ExternalEntityTable_787a::AttachSpaceToReadOnlySegments(
            &raw mut (*Self::external_pointer_table(this)).base.base,
            Heap::read_only_external_pointer_space(Self::heap(this)) as *mut ExternalEntityTable_787a_Space,
        );
        ExternalEntityTable_3b21::Initialize(&raw mut (*Self::cpp_heap_pointer_table(this)).base.base);
        ExternalEntityTable_cae5::Initialize(Self::trusted_pointer_table(this) as *mut ExternalEntityTable_cae5);
        ExternalEntityTable_cae5::AttachSpaceToReadOnlySegments(
            Self::trusted_pointer_table(this) as *mut ExternalEntityTable_cae5,
            Heap::read_only_trusted_pointer_space(Self::heap(this)),
        );
        {
            // LocalHeap initialization requires the TLS variable to be set already.
            // However, we can't move SetIsolateThreadLocals here because the marking
            // barrier isn't setup yet.
            let _local_heap_scope = rt::scoped(SetCurrentLocalHeapScope::new(this));
            IsolateGroup::SetupReadOnlyHeap(Self::isolate_group(this), this, read_only_snapshot_data, can_rehash);
            Heap::SetUpSpaces(&raw mut (*this).heap_);
        }
        let current_data = Self::CurrentPerIsolateThreadData();
        Self::SetIsolateThreadLocals(this, current_data);
        if Self::OwnsStringTables(this) {
            unique_ptr_StringTable::op_assign(
                &raw mut (*this).string_table_,
                &mut rt::scoped(make_unique_StringTable_Isolate_ptr_0(this)).0,
            );
            unique_ptr_StringForwardingTable::op_assign(
                &raw mut (*this).string_forwarding_table_,
                &mut rt::scoped(make_unique_37f4(this)).0,
            );
        }
        let mut code_cage = std::ptr::null_mut::<VirtualMemoryCage>();
        if !Heap::code_range(&raw mut (*this).heap_).is_null() {
            code_cage = Heap::code_range(&raw mut (*this).heap_) as *mut VirtualMemoryCage;
        } else {
            rt::check!((*this).jitless_, V8_Fatal, c"jitless_");
            // In jitless mode the code space pages will be allocated in the main
            // pointer compression cage.
            code_cage = IsolateGroup::GetPtrComprCage((*this).isolate_group_);
        }
        (*this).code_cage_base_ =
            ExternalCodeCompressionScheme::PrepareCageBaseAddress(VirtualMemoryCage::base(code_cage));
        let _cmp = CmpEQImpl_usize_usize(ExternalCodeCompressionScheme::base(), (*this).code_cage_base_);
        rt::check!(_cmp, V8_Fatal, c"ExternalCodeCompressionScheme::base() == code_cage_base_");
        // Ensure that ExternalCodeCompressionScheme is applicable to all objects
        // stored in the code cage.
        let base: usize = VirtualMemoryCage::base(code_cage).wrapping_add(kHeapObjectTag as usize);
        let last: usize = base.wrapping_add(VirtualMemoryCage::size(code_cage)).wrapping_sub(kTaggedSize as usize);
        let upper_bound: usize = base.wrapping_add(kPtrComprCageReservationSize).wrapping_sub(kTaggedSize as usize);
        let _cmp = CmpEQImpl_usize_usize(
            base,
            ExternalCodeCompressionScheme::DecompressTagged(ExternalCodeCompressionScheme::CompressAny(base)),
        );
        rt::check!(_cmp, V8_Fatal, c"base == ComprScheme::DecompressTagged(ComprScheme::CompressAny(base))");
        let _cmp = CmpEQImpl_usize_usize(
            last,
            ExternalCodeCompressionScheme::DecompressTagged(ExternalCodeCompressionScheme::CompressAny(last)),
        );
        rt::check!(_cmp, V8_Fatal, c"last == ComprScheme::DecompressTagged(ComprScheme::CompressAny(last))");
        let _cmp = CmpEQImpl_usize_usize(
            upper_bound,
            ExternalCodeCompressionScheme::DecompressTagged(ExternalCodeCompressionScheme::CompressAny(upper_bound)),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"upper_bound == ComprScheme::DecompressTagged( ComprScheme::CompressAny(upper_bound))"
        );
        ExternalEntityTable_JSDispatchEntry_536870912::Initialize(
            Self::js_dispatch_table(this) as *mut ExternalEntityTable_JSDispatchEntry_536870912
        );
        ExternalReferenceTable::Init(IsolateData::external_reference_table(&raw mut (*this).isolate_data_), this);
        if Self::owns_shareable_data(this) {
            (*this).isolate_data_.shared_external_pointer_table_ = rt::new_at(
                rt::operator_new(size_of::<ExternalPointerTable>()) as *mut ExternalPointerTable,
                ExternalPointerTable::new(),
            );
            let p_21 = rt::operator_new(size_of::<ExternalPointerTable_Space>()) as *mut ExternalPointerTable_Space;
            *p_21 = rt::zeroed!(ExternalPointerTable_Space);
            ExternalPointerTable_Space::ctor(p_21);
            (*this).shared_external_pointer_space_ = p_21;
            ExternalEntityTable_787a::Initialize(&raw mut (*Self::shared_external_pointer_table(this)).base.base);
        } else {
            (*this).isolate_data_.shared_external_pointer_table_ =
                (*Self::shared_space_isolate(this)).isolate_data_.shared_external_pointer_table_;
            (*this).shared_external_pointer_space_ = (*Self::shared_space_isolate(this)).shared_external_pointer_space_;
        }
        if Self::owns_shareable_data(this) {
            (*this).isolate_data_.shared_trusted_pointer_table_ = rt::new_at(
                rt::operator_new(size_of::<TrustedPointerTable>()) as *mut TrustedPointerTable,
                TrustedPointerTable::new(),
            );
            let p_23 =
                rt::operator_new(size_of::<ExternalEntityTable_cae5_Space>()) as *mut ExternalEntityTable_cae5_Space;
            *p_23 = rt::zeroed!(ExternalEntityTable_cae5_Space);
            ExternalEntityTable_cae5_Space::ctor(p_23);
            (*this).shared_trusted_pointer_space_ = p_23;
            ExternalEntityTable_cae5::Initialize(
                Self::shared_trusted_pointer_table(this) as *mut ExternalEntityTable_cae5
            );
        } else {
            (*this).isolate_data_.shared_trusted_pointer_table_ =
                (*Self::shared_space_isolate(this)).isolate_data_.shared_trusted_pointer_table_;
            (*this).shared_trusted_pointer_space_ = (*Self::shared_space_isolate(this)).shared_trusted_pointer_space_;
        }
        let read_only_js_dispatch_table_space = Heap::read_only_js_dispatch_table_space(Self::heap(this));
        ExternalEntityTable_JSDispatchEntry_536870912::AttachSpaceToReadOnlySegments(
            Self::js_dispatch_table(this) as *mut ExternalEntityTable_JSDispatchEntry_536870912,
            read_only_js_dispatch_table_space,
        );
        WasmEngine::AddIsolate(GetWasmEngine(), this);
        // Initialize the central stack for JSPI/WasmFX:
        let mut stack = StackMemory::GetCentralStackView(this);
        (*StackMemory::jmpbuf(stack)).state = JumpBuffer::Active;
        vector_unique_ptr_StackMemory::emplace_back_StackMemory_ptr_ref(Self::wasm_stacks(this), &raw mut stack);
        StackMemory::set_index(stack, 0);
        IsolateData::set_active_stack(
            &raw mut (*this).isolate_data_,
            (*vector_unique_ptr_StackMemory::op_index(Self::wasm_stacks(this), 0)).get(),
        );
        if FlagValues::trace_wasm_stack_switching.to_bool() {
            PrintF(
                c"Set up central stack object (limit: %p, base: %p)\n".as_ptr(),
                rt::va!(StackMemory::jslimit(stack), StackMemory::base(stack) as *mut rt::c_void),
            );
        }
        (*this).isolate_data_.cpu_features_ = CpuFeatures::SupportedFeatures();
        if (*this).setup_delegate_.is_null() {
            (*this).setup_delegate_ = rt::new_at(
                rt::operator_new(size_of::<SetupIsolateDelegate>()) as *mut SetupIsolateDelegate,
                SetupIsolateDelegate::new(),
            );
        }
        if !(*v8_flags.p()).inline_new.to_bool() {
            Heap::DisableInlineAllocation(&raw mut (*this).heap_);
        }
        if !((**((*this).setup_delegate_ as *const *const SetupIsolateDelegate_vtable)).SetupHeap)(
            (*this).setup_delegate_,
            this,
            create_heap_objects,
        ) {
            V8::FatalProcessOutOfMemory(this, c"heap object creation".as_ptr(), V8_kNoOOMDetails.p());
        }
        if create_heap_objects {
            // Terminate the startup and shared heap object caches so we can iterate.
            vector_Tagged_Object::push_back(
                &raw mut (*this).startup_object_cache_,
                &mut Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(this).undefined_value().base.base.base,
                ),
            );
            vector_Tagged_Object::push_back(
                &raw mut (*this).shared_heap_object_cache_,
                &mut Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(this).undefined_value().base.base.base,
                ),
            );
        }
        Self::InitializeThreadLocal(this);
        // Profiler has to be created after ThreadLocal is initialized
        // because it makes use of interrupts.
        let p_25 = rt::operator_new(size_of::<TracingCpuProfilerImpl>()) as *mut TracingCpuProfilerImpl;
        TracingCpuProfilerImpl::ctor(p_25, this);
        unique_ptr_TracingCpuProfilerImpl::reset(&raw mut (*this).tracing_cpu_profiler_, p_25);
        Bootstrapper::Initialize((*this).bootstrapper_, create_heap_objects);
        if create_heap_objects {
            let p_26 =
                rt::operator_new(size_of::<BuiltinsConstantsTableBuilder>()) as *mut BuiltinsConstantsTableBuilder;
            BuiltinsConstantsTableBuilder::ctor(p_26, this);
            (*this).builtins_constants_table_builder_ = p_26;
            if (*v8_flags.p()).concurrent_builtin_generation.to_bool() {
                let p_27 =
                    rt::operator_new(size_of::<OptimizingCompileDispatcher>()) as *mut OptimizingCompileDispatcher;
                OptimizingCompileDispatcher::ctor(
                    p_27,
                    this,
                    IsolateGroup::optimizing_compile_task_executor((*this).isolate_group_),
                );
                (*this).optimizing_compile_dispatcher_ = p_27;
                OptimizingCompileDispatcher::set_finalize((*this).optimizing_compile_dispatcher_, false);
            }
            ((**((*this).setup_delegate_ as *const *const SetupIsolateDelegate_vtable)).SetupBuiltins)(
                (*this).setup_delegate_,
                this,
                true,
            );
            if (*v8_flags.p()).concurrent_builtin_generation.to_bool() {
                if !(*this).optimizing_compile_dispatcher_.is_null() {
                    OptimizingCompileDispatcher::dtor((*this).optimizing_compile_dispatcher_);
                    rt::operator_delete((*this).optimizing_compile_dispatcher_ as *mut rt::c_void);
                }
                (*this).optimizing_compile_dispatcher_ = std::ptr::null_mut::<OptimizingCompileDispatcher>();
            }
            BuiltinsConstantsTableBuilder::Finalize((*this).builtins_constants_table_builder_);
            if !(*this).builtins_constants_table_builder_.is_null() {
                BuiltinsConstantsTableBuilder::dtor((*this).builtins_constants_table_builder_);
                rt::operator_delete((*this).builtins_constants_table_builder_ as *mut rt::c_void);
            }
            (*this).builtins_constants_table_builder_ = std::ptr::null_mut::<BuiltinsConstantsTableBuilder>();
            Self::CreateAndSetEmbeddedBlob(this);
        } else {
            ((**((*this).setup_delegate_ as *const *const SetupIsolateDelegate_vtable)).SetupBuiltins)(
                (*this).setup_delegate_,
                this,
                false,
            );
        }
        if ((*v8_flags.p()).trace_turbo.to_bool()
            || (*v8_flags.p()).trace_turbo_graph.to_bool()
            || (*v8_flags.p()).turbo_profiling.to_bool()
            || (*v8_flags.p()).print_turbolev_frontend.to_bool()
            || (*v8_flags.p()).print_turbolev_inline_functions.to_bool())
            && !(*v8_flags.p()).concurrent_turbo_tracing.to_bool()
        {
            PrintF(c"Concurrent recompilation has been disabled for tracing.\n".as_ptr(), rt::va!());
        } else if OptimizingCompileDispatcher::Enabled() {
            let p_28 = rt::operator_new(size_of::<OptimizingCompileDispatcher>()) as *mut OptimizingCompileDispatcher;
            OptimizingCompileDispatcher::ctor(
                p_28,
                this,
                IsolateGroup::optimizing_compile_task_executor((*this).isolate_group_),
            );
            (*this).optimizing_compile_dispatcher_ = p_28;
        }
        // Initialize before deserialization since collections may occur,
        // clearing/updating ICs (and thus affecting tiering decisions).
        (*this).tiering_manager_ =
            rt::new_at(rt::operator_new(size_of::<TieringManager>()) as *mut TieringManager, TieringManager::new(this));
        if !create_heap_objects {
            // If we are deserializing, read the state into the now-empty heap.
            rt::large!(shared_heap_deserializer, SharedHeapDeserializer);
            SharedHeapDeserializer::ctor(shared_heap_deserializer, this, shared_heap_snapshot_data, can_rehash);
            let _shared_heap_deserializer = rt::guard(shared_heap_deserializer);
            SharedHeapDeserializer::DeserializeIntoIsolate(shared_heap_deserializer);
            rt::large!(startup_deserializer, StartupDeserializer);
            StartupDeserializer::ctor(startup_deserializer, this, startup_snapshot_data, can_rehash);
            let _startup_deserializer = rt::guard(startup_deserializer);
            StartupDeserializer::DeserializeIntoIsolate(startup_deserializer);
        }
        Self::InitializeBuiltinJSDispatchTable(this);
        Interpreter::Initialize((*this).interpreter_);
        Heap::NotifyDeserializationComplete(&raw mut (*this).heap_);
        if !(*this).setup_delegate_.is_null() {
            ((**((*this).setup_delegate_ as *const *const SetupIsolateDelegate_vtable)).delete)(
                (*this).setup_delegate_,
            );
        }
        (*this).setup_delegate_ = std::ptr::null_mut::<SetupIsolateDelegate>();
        Builtins::InitializeIsolateDataTables(this);
        // Extra steps in the logger after the heap has been set up.
        V8FileLogger::LateSetup((*this).v8_file_logger_, this);
        if FlagValues::print_builtin_code.to_bool() {
            Builtins::PrintBuiltinCode(Self::builtins(this));
        }
        if (*v8_flags.p()).print_builtin_size.to_bool() {
            Builtins::PrintBuiltinSize(Self::builtins(this));
        }
        // Finish initialization of ThreadLocal after deserialization is done.
        Self::clear_exception(this);
        Self::clear_pending_message(this);
        // Quiet the heap NaN if needed on target platform.
        if !create_heap_objects {}
        if (*v8_flags.p()).trace_turbo.to_bool() {
            // Create an empty file.
            {
                rt::temp!(t_31, string);
                rt::large_temp!(t_30, ofstream);
                ofstream::ctor_i8_ptr(
                    t_30.p(),
                    string::c_str({
                        Self::GetTurboCfgFileName(t_31.p(), this);
                        t_31.live()
                    }),
                    ios_base::trunc,
                );
                t_30.live()
            };
        }
        Tagged_Object::op_assign(
            &raw mut (*this).isolate_data_.continuation_preserved_embedder_data_,
            FactoryBase_Factory::undefined_value(Self::factory(this) as *mut FactoryBase_Factory).op_deref().base.base,
        );
        {
            let _scope = rt::scoped(HandleScope::new(this));
            let p_32 = rt::operator_new(size_of::<AstStringConstants>()) as *mut AstStringConstants;
            AstStringConstants::ctor(p_32, this, HashSeed::new_Isolate_ptr(this));
            (*this).ast_string_constants_ = p_32;
        }
        (*this).initialized_from_snapshot_ = !create_heap_objects;
        if (*v8_flags.p()).stress_sampling_allocation_profiler.to_i32() > 0 {
            let sample_interval = (*v8_flags.p()).stress_sampling_allocation_profiler.to_i32() as usize;
            let stack_depth: i32 = 128;
            let sampling_flags: HeapProfiler_SamplingFlags =
                crate::include::v8_profiler::HeapProfiler::kSamplingForceGC;
            HeapProfiler::StartSamplingHeapProfiler(
                Heap::heap_profiler(Self::heap(this)),
                sample_interval,
                stack_depth,
                sampling_flags,
                None,
            );
        }
        if create_heap_objects && (*v8_flags.p()).profile_deserialization.to_bool() {
            let ms = TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            PrintF(c"[Initializing isolate from scratch took %0.3f ms]\n".as_ptr(), rt::va!(ms));
        }
        if (*this).initialized_from_snapshot_ {}
        // A read-only heap deserialized from a snapshot was already protected when
        // it was set up. One created from scratch only has its holes now.
        if create_heap_objects {
            ReadOnlyHeap::DecommitGuardRegions(Self::read_only_heap(this), this);
        }
        // Crash keys are process-wide; only record pointer crash keys for the main
        // isolate so worker isolates do not overwrite them.
        if IsolateGroup::main_isolate(Self::isolate_group(this)) == this {
            Self::AddCrashKeysForIsolateAndHeapPointers(this);
        }
        (*this).initialized_ = true;
        true
    }

    pub unsafe fn Enter(this: *mut Self) {
        let mut current_isolate: *mut Self = std::ptr::null_mut::<Self>();
        let current_data = Self::CurrentPerIsolateThreadData();
        // Set the stack start for the main thread that enters the isolate.
        Heap::SetStackStart(Self::heap(this));
        if !current_data.is_null() {
            current_isolate = (*current_data).isolate_;
            if current_isolate == this {
                let entry_stack = __atomic_base_EntryStackItem_ptr_0::load(
                    &raw const (*this).entry_stack_.base,
                    memory_order_seq_cst,
                );
                // Same thread re-enters the isolate, no need to re-init anything.
                (*entry_stack).entry_count = (*entry_stack).entry_count.wrapping_add(1);
                return;
            }
        }
        let data = Self::FindOrAllocatePerThreadDataForThisThread(this);
        let item: *mut Isolate_EntryStackItem = rt::new_at(
            rt::operator_new(size_of::<Isolate_EntryStackItem>()) as *mut Isolate_EntryStackItem,
            Isolate_EntryStackItem::new(
                current_data,
                current_isolate,
                __atomic_base_EntryStackItem_ptr_0::to_EntryStackItem_ptr(&raw const (*this).entry_stack_.base),
            ),
        );
        atomic_EntryStackItem_ptr::op_assign(&raw mut (*this).entry_stack_, item);
        Self::SetIsolateThreadLocals(this, data);
        // In case it's the first time some thread enters the isolate.
        Self::set_thread_id(this, Isolate_PerIsolateThreadData::thread_id(data));
    }

    pub unsafe fn Exit(this: *mut Self) {
        let current_entry_stack =
            __atomic_base_EntryStackItem_ptr_0::load(&raw const (*this).entry_stack_.base, memory_order_seq_cst);
        (*current_entry_stack).entry_count = (*current_entry_stack).entry_count.wrapping_sub(1);
        if (*current_entry_stack).entry_count > 0 {
            return;
        }
        // Pop the stack.
        atomic_EntryStackItem_ptr::op_assign(&raw mut (*this).entry_stack_, (*current_entry_stack).previous_item);
        let previous_thread_data = (*current_entry_stack).previous_thread_data;
        let previous_isolate = (*current_entry_stack).previous_isolate;
        if !current_entry_stack.is_null() {
            rt::operator_delete(current_entry_stack as *mut rt::c_void);
        }
        // Reinit the current thread for the isolate it was running before this one.
        Self::SetIsolateThreadLocals(previous_isolate, previous_thread_data);
    }

    pub unsafe fn SetOptimizingCompileDispatcherForTesting(
        this: *mut Self,
        dispatcher: *mut OptimizingCompileDispatcher,
    ) -> *mut OptimizingCompileDispatcher {
        exchange_3904(&raw mut (*this).optimizing_compile_dispatcher_, dispatcher)
    }

    pub unsafe fn NewPersistentHandles(this: *mut Self) -> unique_ptr_PersistentHandles {
        make_unique_PersistentHandles_Isolate_ptr_0(this)
    }

    pub unsafe fn DumpAndResetStats(this: *mut Self) {
        if (*v8_flags.p()).trace_turbo_stack_accesses.to_bool() {
            rt::large!(os, StdoutStream);
            StdoutStream::ctor(os);
            let _os = rt::guard(os);
            let mut total_loads: usize = 0;
            let mut total_stores: usize = 0;
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"=== Stack access counters === ".as_ptr()),
                Some(endl_i8_char_traits_i8),
            );
            if (*stack_access_count_map.p()).is_null() {
                op_shl_char_traits_i8_i8_ptr(
                    os as *mut ostream,
                    c"No stack accesses in optimized/wasm functions found.".as_ptr(),
                );
            } else {
                ostream::__Cr_op_shl_fn_54236(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(
                            os as *mut ostream,
                            c"Number of optimized/wasm stack-access functions: ".as_ptr(),
                        ),
                        map_string_pair_usize_usize::size(*stack_access_count_map.p()),
                    ),
                    Some(endl_i8_char_traits_i8),
                );
                let mut it = map_string_pair_usize_usize::cbegin(*stack_access_count_map.p());
                while op_ne___map_const_iterator_5659_ref(
                    it,
                    map_string_pair_usize_usize::cend(*stack_access_count_map.p()),
                ) {
                    {
                        let mut function_name = rt::room!(string);
                        string::__Cr_ctor_string_ref_366d5(
                            &raw mut function_name,
                            &raw const (*__map_const_iterator_5659::op_deref(&raw const it)).first,
                        );
                        let _function_name = rt::guard(&raw mut function_name);
                        let per_func_count = (*__map_const_iterator_5659::op_deref(&raw const it)).second;
                        ostream::__Cr_op_shl_fn_54236(
                            ostream::op_shl_usize(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_usize(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_i8_char_traits_i8_allocator_i8(
                                                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"Name: ".as_ptr()),
                                                &raw const function_name,
                                            ),
                                            c", Loads: ".as_ptr(),
                                        ),
                                        per_func_count.first,
                                    ),
                                    c", Stores: ".as_ptr(),
                                ),
                                per_func_count.second,
                            ),
                            Some(endl_i8_char_traits_i8),
                        );
                        total_loads = total_loads.wrapping_add(per_func_count.first);
                        total_stores = total_stores.wrapping_add(per_func_count.second);
                    }
                    __map_const_iterator_5659::op_post_inc(&raw mut it, 0);
                }
                ostream::__Cr_op_shl_fn_54236(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_usize(
                                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"Total Loads: ".as_ptr()),
                                total_loads,
                            ),
                            c", Total Stores: ".as_ptr(),
                        ),
                        total_stores,
                    ),
                    Some(endl_i8_char_traits_i8),
                );
                *stack_access_count_map.p() = std::ptr::null_mut::<map_string_pair_usize_usize>();
            }
        }
        if !op_eq_CompilationStatistics((*this).turbo_statistics_, std::ptr::null_mut::<rt::c_void>()) {
            rt::large!(os, StdoutStream);
            StdoutStream::ctor(os);
            let _os_2 = rt::guard(os);
            if (*v8_flags.p()).turbo_stats.to_bool() {
                let ps = AsPrintableStatistics {
                    compiler: c"Turbofan".as_ptr(),
                    s: (*this).turbo_statistics_.op_deref(),
                    machine_output: false,
                };
                ostream::__Cr_op_shl_fn_54236(op_shl(os as *mut ostream, &raw const ps), Some(endl_i8_char_traits_i8));
            }
            if (*v8_flags.p()).turbo_stats_nvp.to_bool() {
                let ps = AsPrintableStatistics {
                    compiler: c"Turbofan".as_ptr(),
                    s: (*this).turbo_statistics_.op_deref(),
                    machine_output: true,
                };
                ostream::__Cr_op_shl_fn_54236(op_shl(os as *mut ostream, &raw const ps), Some(endl_i8_char_traits_i8));
            }
            shared_ptr_CompilationStatistics::reset(&raw mut (*this).turbo_statistics_);
        }
        if !op_eq_CompilationStatistics((*this).maglev_statistics_, std::ptr::null_mut::<rt::c_void>()) {
            rt::large!(os, StdoutStream);
            StdoutStream::ctor(os);
            let _os_3 = rt::guard(os);
            if (*v8_flags.p()).maglev_stats.to_bool() {
                let ps = AsPrintableStatistics {
                    compiler: c"Maglev".as_ptr(),
                    s: (*this).maglev_statistics_.op_deref(),
                    machine_output: false,
                };
                ostream::__Cr_op_shl_fn_54236(op_shl(os as *mut ostream, &raw const ps), Some(endl_i8_char_traits_i8));
            }
            if (*v8_flags.p()).maglev_stats_nvp.to_bool() {
                let ps = AsPrintableStatistics {
                    compiler: c"Maglev".as_ptr(),
                    s: (*this).maglev_statistics_.op_deref(),
                    machine_output: true,
                };
                ostream::__Cr_op_shl_fn_54236(op_shl(os as *mut ostream, &raw const ps), Some(endl_i8_char_traits_i8));
            }
            shared_ptr_CompilationStatistics::reset(&raw mut (*this).maglev_statistics_);
        }
        // TODO(7424): There is no public API for the {WasmEngine} yet. So for now we
        // just dump and reset the engines statistics together with the Isolate.
        if (*v8_flags.p()).turbo_stats_wasm.to_bool() {
            WasmEngine::DumpAndResetTurboStatistics(GetWasmEngine());
        }
        if (*v8_flags.p()).trace_number_string_cache.to_bool() {
            Self::PrintNumberStringCacheStats(this, c"DumpAndResetStats".as_ptr(), true);
        }
    }

    pub unsafe fn DumpAndResetBuiltinsProfileData(this: *mut Self) {
        if BasicBlockProfiler::HasData(BasicBlockProfiler::Get(), this) {
            if !(*v8_flags.p()).turbo_profiling_output.to_i8_ptr().is_null() {
                let f = fopen((*v8_flags.p()).turbo_profiling_output.to_i8_ptr(), c"w".as_ptr());
                if f.is_null() {
                    V8_Fatal(
                        c"Unable to open file \"%s\" for writing.\n".as_ptr(),
                        rt::va!((*v8_flags.p()).turbo_profiling_output.value()),
                    );
                }
                rt::large!(pgo_stream, OFStream);
                OFStream::ctor(pgo_stream, f);
                let _pgo_stream = rt::guard(pgo_stream);
                BasicBlockProfiler::Log(BasicBlockProfiler::Get(), this, pgo_stream as *mut ostream);
            } else {
                rt::large!(out, StdoutStream);
                StdoutStream::ctor(out);
                let _out = rt::guard(out);
                BasicBlockProfiler::Print(BasicBlockProfiler::Get(), this, out as *mut ostream);
            }
            BasicBlockProfiler::ResetCounts(BasicBlockProfiler::Get(), this);
        }
    }

    pub unsafe fn IncreaseConcurrentOptimizationPriority(
        this: *mut Self,
        kind: CodeKind,
        function: Tagged_SharedFunctionInfo,
    ) {
        OptimizingCompileDispatcher::Prioritize(Self::optimizing_compile_dispatcher(this), function);
    }

    pub unsafe fn AbortConcurrentOptimization(this: *mut Self, behavior: BlockingBehavior) {
        if Self::concurrent_recompilation_enabled(this) {
            OptimizingCompileDispatcher::Flush(Self::optimizing_compile_dispatcher(this), behavior);
        }
        if MaglevConcurrentDispatcher::is_enabled(Self::maglev_concurrent_dispatcher(this)) {
            MaglevConcurrentDispatcher::Flush(Self::maglev_concurrent_dispatcher(this), behavior);
        }
    }

    pub unsafe fn WaitForConcurrentOptimizationJobs(this: *mut Self) {
        if Self::concurrent_recompilation_enabled(this) {
            OptimizingCompileDispatcher::WaitUntilCompilationJobsDone(Self::optimizing_compile_dispatcher(this));
        }
        if MaglevConcurrentDispatcher::is_enabled(Self::maglev_concurrent_dispatcher(this)) {
            MaglevConcurrentDispatcher::AwaitCompileJobs(Self::maglev_concurrent_dispatcher(this));
        }
    }

    pub unsafe fn GetTurboStatistics(this: *mut Self) -> shared_ptr_CompilationStatistics {
        if op_eq_CompilationStatistics((*this).turbo_statistics_, std::ptr::null_mut::<rt::c_void>()) {
            let p_1 = Malloced::op_new(size_of::<CompilationStatistics>()) as *mut CompilationStatistics;
            *p_1 = rt::zeroed!(CompilationStatistics);
            CompilationStatistics::ctor(p_1);
            shared_ptr_CompilationStatistics::reset_CompilationStatistics_0(&raw mut (*this).turbo_statistics_, p_1);
        }
        shared_ptr_CompilationStatistics::__Cr_new_shared_ptr_CompilationStatistics_ref_49ee7((*this).turbo_statistics_)
    }

    pub unsafe fn GetMaglevStatistics(this: *mut Self) -> shared_ptr_CompilationStatistics {
        if op_eq_CompilationStatistics((*this).maglev_statistics_, std::ptr::null_mut::<rt::c_void>()) {
            let p_1 = Malloced::op_new(size_of::<CompilationStatistics>()) as *mut CompilationStatistics;
            *p_1 = rt::zeroed!(CompilationStatistics);
            CompilationStatistics::ctor(p_1);
            shared_ptr_CompilationStatistics::reset_CompilationStatistics_0(&raw mut (*this).maglev_statistics_, p_1);
        }
        shared_ptr_CompilationStatistics::__Cr_new_shared_ptr_CompilationStatistics_ref_49ee7(
            (*this).maglev_statistics_,
        )
    }

    pub unsafe fn GetCodeTracer(this: *mut Self) -> *mut CodeTracer {
        if Self::code_tracer(this).is_null() {
            let p_1 = Malloced::op_new(size_of::<CodeTracer>()) as *mut CodeTracer;
            CodeTracer::ctor(p_1, Self::id(this));
            Self::set_code_tracer(this, p_1);
        }
        Self::code_tracer(this)
    }

    pub unsafe fn use_optimizer(this: *mut Self) -> bool {
        // TODO(v8:7700): Update this predicate for a world with multiple tiers.
        ((*v8_flags.p()).turbofan.to_bool() || (*v8_flags.p()).maglev.to_bool())
            && !(*this).serializer_enabled_
            && CpuFeatures::SupportsOptimizer()
            && !Self::is_precise_count_code_coverage(this)
    }

    pub unsafe fn NeedsDetailedOptimizedCodeLineInfo(this: *const Self) -> bool {
        Self::NeedsSourcePositions(this) || Self::detailed_source_positions_for_profiling(this)
    }

    pub unsafe fn IsLoggingCodeCreation(this: *const Self) -> bool {
        let this_1 = Self::v8_file_logger(this);
        V8FileLogger::is_listening_to_code_events(this_1)
            || Self::is_profiling(this)
            || (*v8_flags.p()).log_function_events.to_bool()
            || Logger::is_listening_to_code_events(Self::logger(this))
    }

    pub unsafe fn AllowsCodeCompaction(this: *const Self) -> bool {
        (*v8_flags.p()).compact_code_space.to_bool() && Logger::allows_code_compaction(Self::logger(this))
    }

    pub unsafe fn NeedsSourcePositions(this: *const Self) -> bool {
        (*v8_flags.p()).trace_deopt.to_bool()
            || (*v8_flags.p()).trace_turbo.to_bool()
            || (*v8_flags.p()).trace_turbo_graph.to_bool()
            || (*v8_flags.p()).turbo_profiling.to_bool()
            || (*v8_flags.p()).print_maglev_code.to_bool()
            || (*v8_flags.p()).perf_prof.to_bool()
            || (*v8_flags.p()).log_maps.to_bool()
            || (*v8_flags.p()).log_ic.to_bool()
            || (*v8_flags.p()).log_function_events.to_bool()
            || (*v8_flags.p()).heap_snapshot_on_oom.to_bool()
            || Self::is_profiling(this)
            || Debug::is_active((*this).debug_)
            || V8FileLogger::is_logging((*this).v8_file_logger_)
    }

    pub unsafe fn SetFeedbackVectorsForProfilingTools(this: *mut Self, value: Tagged_Object) {
        Heap::set_feedback_vectors_for_profiling_tools(Self::heap(this), value);
    }

    pub unsafe fn MaybeInitializeVectorListFromHeap(this: *mut Self) {
        if !IsUndefined(Heap::feedback_vectors_for_profiling_tools(Self::heap(this))) {
            return;
        }
        // Collect existing feedback vectors.
        let mut vectors = DirectHandleVector_FeedbackVector::new_Isolate(this);
        let _vectors = rt::guard(&raw mut vectors);
        {
            let mut heap_iterator = rt::room!(HeapObjectIterator);
            HeapObjectIterator::ctor(&raw mut heap_iterator, Self::heap(this), HeapObjectIterator::kNoFiltering);
            let _heap_iterator = rt::guard(&raw mut heap_iterator);
            let mut current_obj = HeapObjectIterator::Next(&raw mut heap_iterator);
            while !current_obj.is_null() {
                'next: {
                    if !IsFeedbackVector_Tagged_HeapObject(current_obj) {
                        break 'next;
                    }
                    let vector = Cast_FeedbackVector_HeapObject_Tagged(current_obj, SourceLocation::CurrentIfDebug());
                    let shared = FeedbackVector::shared_function_info(vector.op_arrow());
                    // No need to preserve the feedback vector for non-user-visible functions.
                    if !SharedFunctionInfo::IsSubjectToDebugging(shared.op_arrow()) {
                        break 'next;
                    }
                    DirectHandleVector_FeedbackVector::emplace_back_01b0(&raw mut vectors, vector, this);
                }
                current_obj = HeapObjectIterator::Next(&raw mut heap_iterator);
            }
        }
        // Add collected feedback vectors to the root list lest we lose them to GC.
        let mut list = ArrayList::New_Isolate(
            this,
            DirectHandleVector_FeedbackVector::size(&raw const vectors) as u32,
            allocation_type::kYoung,
        );
        let mut begin_1 = DirectHandleVector_FeedbackVector::begin(&raw mut vectors);
        let end_1 = DirectHandleVector_FeedbackVector::end(&raw mut vectors);
        while !WrappedIterator_a9e6::op_eq_7576(&raw const begin_1, &raw const end_1) {
            let vector: *const DirectHandle_FeedbackVector = begin_1.op_deref();
            list = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_ae33a(
                this,
                list,
                DirectHandle_Object::new_FeedbackVector(*vector),
                allocation_type::kYoung,
            );
            WrappedIterator_a9e6::op_inc(&raw mut begin_1);
        }
        Self::SetFeedbackVectorsForProfilingTools(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(list.op_deref().base.base),
        );
    }

    pub unsafe fn set_date_cache(this: *mut Self, date_cache: *mut DateCache) {
        if date_cache != (*this).date_cache_ {
            if !(*this).date_cache_.is_null() {
                ((**((*this).date_cache_ as *const *const DateCache_vtable)).delete)((*this).date_cache_);
            }
        }
        (*this).date_cache_ = date_cache;
    }

    pub unsafe fn IncreaseDateCacheStampAndInvalidateProtector(this: *mut Self) {
        // There's no need to update stamp and invalidate the protector since there
        // were no JSDate instances created yet and thus such a configuration change
        // is not observable anyway.
        if (*Self::isolate_data(this)).is_date_cache_used_ == 0 {
            return;
        }
        if (*Self::isolate_data(this)).date_cache_stamp_ < Smi::kMaxValue {
            let p_1 = &raw mut (*Self::isolate_data(this)).date_cache_stamp_;
            *p_1 = (*p_1).wrapping_add(1);
        } else {
            (*Self::isolate_data(this)).date_cache_stamp_ = 1;
        }
        if Protectors::IsNoDateTimeConfigurationChangeIntact(this) {
            Protectors::InvalidateNoDateTimeConfigurationChange(this);
        }
    }

    pub unsafe fn IsArrayOrObjectOrStringPrototype(this: *mut Self, object: Tagged_JSObject) -> Isolate_KnownPrototype {
        let metamap =
            HeapObject::map(HeapObject::map(&raw const (*object.op_arrow()).base.base).op_arrow() as *const HeapObject);
        let native_context = Map::native_context(metamap.op_arrow());
        if Context::initial_object_prototype(native_context.op_arrow() as *const Context)
            .base
            .base
            .op_eq_1_usize(object.base.base)
        {
            return isolate_known_prototype::kObject;
        } else if Context::initial_array_prototype(native_context.op_arrow() as *const Context)
            .base
            .base
            .op_eq_1_usize(object.base.base)
        {
            return isolate_known_prototype::kArray;
        } else if Context::initial_string_prototype(native_context.op_arrow() as *const Context)
            .base
            .base
            .op_eq_1_usize(object.base.base)
        {
            return isolate_known_prototype::kString;
        }
        isolate_known_prototype::kNone
    }

    pub unsafe fn IsInCreationContext(this: *mut Self, object: Tagged_JSObject, index: u32) -> bool {
        let metamap =
            HeapObject::map(HeapObject::map(&raw const (*object.op_arrow()).base.base).op_arrow() as *const HeapObject);
        // Filter out native-context independent objects.
        if metamap.base.base.op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(this).meta_map().base.base.base) {
            return false;
        }
        let native_context = Map::native_context(metamap.op_arrow());
        Context::GetNoCell(native_context.op_arrow() as *mut Context, index as i32).base.op_eq_1_usize(object.base.base)
    }

    pub unsafe fn UpdateNoElementsProtectorOnSetElement(this: *mut Self, object: DirectHandle_JSObject) {
        if !Map::is_prototype_map(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
        ) {
            return;
        }
        if !Protectors::IsNoElementsIntact(this) {
            return;
        }
        let obj_type = Self::IsArrayOrObjectOrStringPrototype(this, object.op_deref());
        if obj_type == isolate_known_prototype::kNone {
            return;
        }
        if obj_type == isolate_known_prototype::kObject {
            Self::CountUsage(this, crate::include::v8_isolate::Isolate::kObjectPrototypeHasElements);
        } else if obj_type == isolate_known_prototype::kArray {
            Self::CountUsage(this, crate::include::v8_isolate::Isolate::kArrayPrototypeHasElements);
        }
        Protectors::InvalidateNoElements(this);
    }

    pub unsafe fn UpdateProtectorsOnSetPrototype(
        this: *mut Self,
        object: DirectHandle_JSObject,
        new_prototype: DirectHandle_Object,
    ) {
        Self::UpdateNoElementsProtectorOnSetPrototype(this, object);
        Self::UpdateTypedArraySpeciesLookupChainProtectorOnSetPrototype(this, object);
        Self::UpdateNumberStringNotRegexpLikeProtectorOnSetPrototype(this, object);
        Self::UpdateStringWrapperToPrimitiveProtectorOnSetPrototype(this, object, new_prototype);
    }

    pub unsafe fn UpdateTypedArraySpeciesLookupChainProtectorOnSetPrototype(
        this: *mut Self,
        object: DirectHandle_JSObject,
    ) {
        // Setting the __proto__ of TypedArray constructor could change TypedArray's
        // @@species. So we need to invalidate the @@species protector.
        if crate::src::objects::heap_object::IsTypedArrayConstructor(object.op_deref().base)
            && Protectors::IsTypedArraySpeciesLookupChainIntact(this)
        {
            Protectors::InvalidateTypedArraySpeciesLookupChain(this);
        }
    }

    pub unsafe fn UpdateNumberStringNotRegexpLikeProtectorOnSetPrototype(
        this: *mut Self,
        object: DirectHandle_JSObject,
    ) {
        if !Protectors::IsNumberStringNotRegexpLikeIntact(this) {
            return;
        }
        if Map::is_prototype_map(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
        ) && IsJSPrimitiveWrapper_Tagged_HeapObject(object.op_deref().base)
        {
            Protectors::InvalidateNumberStringNotRegexpLike(this);
        }
    }

    pub unsafe fn UpdateStringWrapperToPrimitiveProtectorOnSetPrototype(
        this: *mut Self,
        object: DirectHandle_JSObject,
        new_prototype: DirectHandle_Object,
    ) {
        if !Protectors::IsStringWrapperToPrimitiveIntact(this) {
            return;
        }
        // We can have a custom @@toPrimitive on a string wrapper also if we subclass
        // String and the subclass (or one of its subclasses) defines its own
        // @@toPrimitive. Thus we invalidate the protector whenever we detect
        // subclassing String - it should be reasonably rare.
        if IsStringWrapper_Tagged_HeapObject(object.op_deref().base) || IsStringWrapper(new_prototype.op_deref()) {
            Protectors::InvalidateStringWrapperToPrimitive(this);
        }
    }
}

pub unsafe fn ensure_rng_exists(rng: *mut *mut RandomNumberGenerator, seed: i32) -> *mut RandomNumberGenerator {
    if (*rng).is_null() {
        if seed != 0 {
            let p_1 = rt::operator_new(size_of::<RandomNumberGenerator>()) as *mut RandomNumberGenerator;
            RandomNumberGenerator::ctor_isize(p_1, seed as isize);
            *rng = p_1;
        } else {
            let p_2 = rt::operator_new(size_of::<RandomNumberGenerator>()) as *mut RandomNumberGenerator;
            RandomNumberGenerator::ctor(p_2);
            *rng = p_2;
        }
    }
    *rng
}

impl Isolate {
    pub unsafe fn random_number_generator(this: *mut Self) -> *mut RandomNumberGenerator {
        // TODO(bmeurer) Initialized lazily because it depends on flags; can
        // be fixed once the default isolate cleanup is done.
        ensure_rng_exists(&raw mut (*this).random_number_generator_, (*v8_flags.p()).random_seed.to_i32())
    }

    pub unsafe fn fuzzer_rng(this: *mut Self) -> *mut RandomNumberGenerator {
        if (*this).fuzzer_rng_.is_null() {
            let mut seed = (*v8_flags.p()).fuzzer_random_seed.to_i32() as isize;
            if seed == 0 {
                seed = RandomNumberGenerator::initial_seed(Self::random_number_generator(this));
            }
            let p_1 = rt::operator_new(size_of::<RandomNumberGenerator>()) as *mut RandomNumberGenerator;
            RandomNumberGenerator::ctor_isize(p_1, seed);
            (*this).fuzzer_rng_ = p_1;
        }
        (*this).fuzzer_rng_
    }

    pub unsafe fn SetStackSize(this: *mut Self, v: usize) {
        (*this).stack_size_ = v;
        // During early isolate initialization (inside v8::Isolate::Initialize),
        // SetStackSize is called before Isolate::Init allocates the first central
        // Wasm stack. When that happens, wasm_stacks() is empty. Skip the bounds
        // update since the central stack will query stack_size() upon creation.
        if !vector_unique_ptr_StackMemory::empty(Self::wasm_stacks(this)) {
            StackMemory::UpdateCentralStackLimit(
                (*vector_unique_ptr_StackMemory::op_index(Self::wasm_stacks(this), 0)).op_arrow(),
                this,
            );
        }
    }

    pub unsafe fn GenerateIdentityHash(this: *mut Self, mask: u32) -> i32 {
        let mut hash: i32 = 0;
        let mut attempts: i32 = 0;
        loop {
            hash = (RandomNumberGenerator::NextInt(Self::random_number_generator(this)) as u32 & mask) as i32;
            if !(hash == 0 && {
                let v_1 = attempts;
                attempts = v_1.wrapping_add(1);
                v_1
            } < 30)
            {
                break;
            }
        }
        if hash != 0 { hash } else { 1 }
    }

    pub unsafe fn SymbolFor(
        this: *mut Self,
        dictionary_index: RootIndex,
        name: Handle_String_,
        private_symbol: bool,
    ) -> DirectHandle_Symbol {
        let key = DirectHandle_String_::new_String_(Factory::InternalizeString_String_(Self::factory(this), name));
        let mut dictionary = Cast_c04e(Self::root_handle(this, dictionary_index), SourceLocation::CurrentIfDebug());
        let entry =
            HashTable_c424::FindEntry_Isolate(dictionary.op_arrow().op_arrow() as *mut HashTable_c424, this, key);
        let mut symbol = DirectHandle_Symbol::new();
        if entry.is_not_found() {
            symbol = DirectHandle_Symbol::new_Symbol(if private_symbol {
                Factory::NewPrivateSymbol(Self::factory(this), allocation_type::kOld)
            } else {
                Factory::NewSymbol(Self::factory(this), allocation_type::kOld)
            });
            Symbol::set_description(
                symbol.op_arrow().op_arrow().op_arrow(),
                Tagged_Union_String__Undefined::new_String_(key.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
            dictionary = RegisteredSymbolTable::Add(this, dictionary, key, symbol);
            match dictionary_index {
                root_index::kPublicSymbolTable => {
                    Symbol::set_is_in_public_symbol_table(symbol.op_arrow().op_arrow().op_arrow(), true);
                    Heap::set_public_symbol_table(Self::heap(this), dictionary.op_deref());
                }
                root_index::kApiSymbolTable => {
                    Heap::set_api_symbol_table(Self::heap(this), dictionary.op_deref());
                }
                root_index::kApiPrivateSymbolTable => {
                    Heap::set_api_private_symbol_table(Self::heap(this), dictionary.op_deref());
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        } else {
            symbol = DirectHandle_Symbol::new_Tagged_Symbol(
                Cast_Symbol_Object_Tagged(
                    RegisteredSymbolTable::ValueAt(dictionary.op_arrow().op_arrow(), entry),
                    SourceLocation::CurrentIfDebug(),
                ),
                this,
            );
        }
        symbol
    }

    pub unsafe fn AddBeforeCallEnteredCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    ) {
        let pos = find___wrap_iter_fn_ptr_fn(
            vector_fn::begin(&raw mut (*this).before_call_entered_callbacks_),
            vector_fn::end(&raw mut (*this).before_call_entered_callbacks_),
            &raw const callback,
        );
        let a_2 = vector_fn::end(&raw mut (*this).before_call_entered_callbacks_);
        if !op_eq___wrap_iter_fn_ptr_ref(pos, a_2) {
            return;
        }
        vector_fn::push_back(&raw mut (*this).before_call_entered_callbacks_, &raw const callback);
    }

    pub unsafe fn RemoveBeforeCallEnteredCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    ) {
        let pos = find___wrap_iter_fn_ptr_fn(
            vector_fn::begin(&raw mut (*this).before_call_entered_callbacks_),
            vector_fn::end(&raw mut (*this).before_call_entered_callbacks_),
            &raw const callback,
        );
        let a_2 = vector_fn::end(&raw mut (*this).before_call_entered_callbacks_);
        if op_eq___wrap_iter_fn_ptr_ref(pos, a_2) {
            return;
        }
        vector_fn::erase(&raw mut (*this).before_call_entered_callbacks_, __wrap_iter_const_fn_ptr::new_fn_ptr_0(pos));
    }

    pub unsafe fn AddCallCompletedCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    ) {
        let pos = find___wrap_iter_fn_ptr_fn(
            vector_fn::begin(&raw mut (*this).call_completed_callbacks_),
            vector_fn::end(&raw mut (*this).call_completed_callbacks_),
            &raw const callback,
        );
        let a_2 = vector_fn::end(&raw mut (*this).call_completed_callbacks_);
        if !op_eq___wrap_iter_fn_ptr_ref(pos, a_2) {
            return;
        }
        vector_fn::push_back(&raw mut (*this).call_completed_callbacks_, &raw const callback);
    }

    pub unsafe fn RemoveCallCompletedCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    ) {
        let pos = find___wrap_iter_fn_ptr_fn(
            vector_fn::begin(&raw mut (*this).call_completed_callbacks_),
            vector_fn::end(&raw mut (*this).call_completed_callbacks_),
            &raw const callback,
        );
        let a_2 = vector_fn::end(&raw mut (*this).call_completed_callbacks_);
        if op_eq___wrap_iter_fn_ptr_ref(pos, a_2) {
            return;
        }
        vector_fn::erase(&raw mut (*this).call_completed_callbacks_, __wrap_iter_const_fn_ptr::new_fn_ptr_0(pos));
    }

    pub unsafe fn FireCallCompletedCallbackInternal(this: *mut Self, microtask_queue: *mut MicrotaskQueue) {
        let perform_checkpoint: bool = !microtask_queue.is_null()
            && MicrotaskQueue::microtasks_policy(microtask_queue) == microtasks_policy::kAuto
            && !Self::is_execution_terminating(this);
        let isolate = this as *mut crate::include::v8_isolate::Isolate;
        if perform_checkpoint {
            MicrotaskQueue::PerformCheckpoint(microtask_queue, isolate);
        }
        if vector_fn::empty(&raw const (*this).call_completed_callbacks_) {
            return;
        }
        // Fire callbacks.  Increase call depth to prevent recursive callbacks.
        let mut suppress = rt::room!(Isolate_SuppressMicrotaskExecutionScope);
        Isolate_SuppressMicrotaskExecutionScope::ctor(
            &raw mut suppress,
            isolate,
            std::ptr::null_mut::<crate::include::v8_microtask_queue::MicrotaskQueue>(),
        );
        let _suppress = rt::guard(&raw mut suppress);
        let mut callbacks = rt::room!(vector_fn);
        vector_fn::ctor(&raw mut callbacks, &raw const (*this).call_completed_callbacks_);
        let _callbacks = rt::guard(&raw mut callbacks);
        for callback in rt::each(vector_fn::begin(&raw mut callbacks).__i_, vector_fn::end(&raw mut callbacks).__i_) {
            rt::known(*callback)(this as *mut crate::include::v8_isolate::Isolate);
        }
    }

    pub unsafe fn WasmInitJSPIFeature(this: *mut Self) {
        if FlagValues::wasm_jitless.to_bool() {
            return;
        }
        if IsolateData::active_suspender(&raw mut (*this).isolate_data_).base.is_null() {
            // Add a sentinel active suspender object to represent the
            // initial stack. This ensures that other suspenders created via
            // JSPI always have a parent to suspend to.
            let _scope = rt::scoped(HandleScope::new(this));
            let suspender = Factory::NewWasmSuspenderObject(Self::factory(this));
            IsolateData::set_active_suspender(&raw mut (*this).isolate_data_, suspender.op_deref());
        }
    }

    pub unsafe fn UpdatePromiseHookProtector(this: *mut Self) {
        if Protectors::IsPromiseHookIntact(this) {
            let _scope = rt::scoped(HandleScope::new(this));
            Protectors::InvalidatePromiseHook(this);
        }
    }

    pub unsafe fn PromiseHookStateUpdated(this: *mut Self) {
        (*this).promise_hook_flags_ = ((*this).promise_hook_flags_ & BitField_bool_0_1::kMask)
            | BitField_bool_1_1::encode((*this).promise_hook_.is_some())
            | BitField_bool_2_1::encode(!(*this).async_event_delegate_.is_null())
            | BitField_bool_3_1::encode(Debug::is_active(Self::debug(this)));
        if (*this).promise_hook_flags_ != 0 {
            Self::UpdatePromiseHookProtector(this);
        }
    }
}

pub unsafe fn NewRejectedPromise(
    isolate: *mut Isolate,
    api_context: Local_Context,
    exception: DirectHandle_Object,
) -> MaybeDirectHandle_JSPromise {
    let mut resolver = Local_Resolver::new();
    if !MaybeLocal_Resolver::ToLocal_Resolver(&Promise_Resolver::New(api_context), &raw mut resolver) {
        return MaybeDirectHandle_JSPromise::new();
    }
    if Promise_Resolver::Reject(
        Local_Resolver::op_arrow(&raw const resolver),
        api_context,
        Utils::ToLocal_DirectHandle_Object(exception),
    )
    .IsEmpty()
    {
        return MaybeDirectHandle_JSPromise::new();
    }
    let promise = Promise_Resolver::GetPromise(Local_Resolver::op_arrow(&raw const resolver));
    MaybeDirectHandle_JSPromise::new_JSPromise(Utils::OpenDirectHandle_Promise_ptr(
        Local_Promise::op_deref(&raw const promise),
        false,
    ))
}

impl Isolate {
    pub unsafe fn RunHostImportModuleDynamicallyCallback(
        this: *mut Self,
        maybe_referrer: MaybeDirectHandle_Script,
        specifier: Handle_Object,
        phase: ModuleImportPhase,
        maybe_import_options_argument: MaybeDirectHandle_Object,
    ) -> MaybeDirectHandle_JSPromise {
        let api_context = Utils::ToLocal_Handle_NativeContext(Self::native_context(this));
        match phase {
            module_import_phase::kDefer | module_import_phase::kEvaluation => {
                if (*this).host_import_module_dynamically_callback_.is_none()
                    && (*this).host_import_module_with_phase_dynamically_callback_.is_none()
                {
                    let exception = DirectHandle_Object::new_JSObject_DirectHandle_JSObject(
                        Factory::NewError_DirectHandle_JSFunction_MessageTemplate_1052(
                            Self::factory(this),
                            DirectHandle_JSFunction::new_JSFunction(Self::error_function(this)),
                            message_template::kUnsupported,
                        ),
                    );
                    return NewRejectedPromise(this, api_context, exception);
                }
            }
            module_import_phase::kSource => {
                if (*this).host_import_module_with_phase_dynamically_callback_.is_none() {
                    let exception = DirectHandle_Object::new_JSObject_DirectHandle_JSObject(
                        Factory::NewError_DirectHandle_JSFunction_MessageTemplate_1052(
                            Self::factory(this),
                            DirectHandle_JSFunction::new_JSFunction(Self::error_function(this)),
                            message_template::kUnsupported,
                        ),
                    );
                    return NewRejectedPromise(this, api_context, exception);
                }
            }
            _ => {}
        }
        let mut specifier_str = DirectHandle_String_::new();
        let maybe_specifier =
            MaybeDirectHandle_String_::new_String__MaybeHandle_String_(Object::ToString_Object_Handle(this, specifier));
        if !maybe_specifier.ToHandle_String_(&raw mut specifier_str) {
            if Self::is_execution_terminating(this) {
                return MaybeDirectHandle_JSPromise::new();
            }
            let exception = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(Self::exception(this), this);
            Self::clear_exception(this);
            return NewRejectedPromise(this, api_context, exception);
        }
        let mut promise = Local_Promise::new();
        let mut import_attributes_array = DirectHandle_FixedArray::new();
        if !Self::GetImportAttributesFromArgument(this, maybe_import_options_argument)
            .ToHandle_FixedArray(&raw mut import_attributes_array)
        {
            if Self::is_execution_terminating(this) {
                return MaybeDirectHandle_JSPromise::new();
            }
            let exception = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(Self::exception(this), this);
            Self::clear_exception(this);
            return NewRejectedPromise(this, api_context, exception);
        }
        let mut host_defined_options = DirectHandle_FixedArray::new();
        let mut resource_name = DirectHandle_Object::new();
        if maybe_referrer.is_null() {
            host_defined_options = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                Self::factory(this) as *mut FactoryBase_Factory,
            ));
            resource_name = DirectHandle_Object::new_Null(FactoryBase_Factory::null_value(
                Self::factory(this) as *mut FactoryBase_Factory
            ));
        } else {
            let referrer: DirectHandle_Script = maybe_referrer.ToHandleChecked();
            host_defined_options =
                direct_handle_FixedArray(Script::host_defined_options(referrer.op_arrow().op_arrow().op_arrow()), this);
            resource_name = direct_handle_Object(Script::name(referrer.op_arrow().op_arrow().op_arrow()), this);
        }
        match phase {
            module_import_phase::kEvaluation => {
                // TODO(42204365): Deprecate HostImportModuleDynamicallyCallback once
                // HostImportModuleWithPhaseDynamicallyCallback is stable.
                if !(*this).host_import_module_with_phase_dynamically_callback_.is_none() {
                    if !MaybeLocal_Promise::ToLocal_Promise(
                        &rt::known((*this).host_import_module_with_phase_dynamically_callback_)(
                            rt::same_bytes(api_context),
                            rt::same_bytes(Local_Data::new_Value(Utils::ToLocal_DirectHandle_Object(
                                DirectHandle_Object::new_FixedArray_DirectHandle_FixedArray(host_defined_options),
                            ))),
                            rt::same_bytes(Utils::ToLocal_DirectHandle_Object(resource_name)),
                            rt::same_bytes(Utils::ToLocal_DirectHandle_String_(specifier_str)),
                            phase,
                            rt::same_bytes(ToApiHandle_FixedArray(
                                DirectHandle_Object::new_FixedArray_DirectHandle_FixedArray(import_attributes_array),
                            )),
                        ),
                        &raw mut promise,
                    ) {
                        return MaybeDirectHandle_JSPromise::new();
                    }
                } else if !MaybeLocal_Promise::ToLocal_Promise(
                    &rt::known((*this).host_import_module_dynamically_callback_)(
                        rt::same_bytes(api_context),
                        rt::same_bytes(Local_Data::new_Value(Utils::ToLocal_DirectHandle_Object(
                            DirectHandle_Object::new_FixedArray_DirectHandle_FixedArray(host_defined_options),
                        ))),
                        rt::same_bytes(Utils::ToLocal_DirectHandle_Object(resource_name)),
                        rt::same_bytes(Utils::ToLocal_DirectHandle_String_(specifier_str)),
                        rt::same_bytes(ToApiHandle_FixedArray(
                            DirectHandle_Object::new_FixedArray_DirectHandle_FixedArray(import_attributes_array),
                        )),
                    ),
                    &raw mut promise,
                ) {
                    return MaybeDirectHandle_JSPromise::new();
                }
            }
            module_import_phase::kDefer | module_import_phase::kSource => {
                rt::check!(
                    (*v8_flags.p()).js_source_phase_imports.to_bool() || (*v8_flags.p()).js_defer_import_eval.to_bool(),
                    V8_Fatal,
                    c"v8_flags.js_source_phase_imports || v8_flags.js_defer_import_eval"
                );
                rt::check!(
                    !(*this).host_import_module_with_phase_dynamically_callback_.is_none(),
                    V8_Fatal,
                    c"(host_import_module_with_phase_dynamically_callback_) != nullptr"
                );
                if !MaybeLocal_Promise::ToLocal_Promise(
                    &rt::known((*this).host_import_module_with_phase_dynamically_callback_)(
                        rt::same_bytes(api_context),
                        rt::same_bytes(Local_Data::new_Value(Utils::ToLocal_DirectHandle_Object(
                            DirectHandle_Object::new_FixedArray_DirectHandle_FixedArray(host_defined_options),
                        ))),
                        rt::same_bytes(Utils::ToLocal_DirectHandle_Object(resource_name)),
                        rt::same_bytes(Utils::ToLocal_DirectHandle_String_(specifier_str)),
                        phase,
                        rt::same_bytes(ToApiHandle_FixedArray(
                            DirectHandle_Object::new_FixedArray_DirectHandle_FixedArray(import_attributes_array),
                        )),
                    ),
                    &raw mut promise,
                ) {
                    return MaybeDirectHandle_JSPromise::new();
                }
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        MaybeDirectHandle_JSPromise::new_JSPromise(Utils::OpenDirectHandle_Promise_ptr(
            Local_Promise::op_deref(&raw const promise),
            false,
        ))
    }

    pub unsafe fn GetImportAttributesFromArgument(
        this: *mut Self,
        maybe_import_options_argument: MaybeDirectHandle_Object,
    ) -> MaybeDirectHandle_FixedArray {
        let mut import_attributes_array = DirectHandle_FixedArray::new_FixedArray(
            FactoryBase_Factory::empty_fixed_array(Self::factory(this) as *mut FactoryBase_Factory),
        );
        let mut import_options_argument = DirectHandle_Object::new();
        if !maybe_import_options_argument.ToHandle_Object(&raw mut import_options_argument)
            || IsUndefined(import_options_argument.op_deref())
        {
            return MaybeDirectHandle_FixedArray::new_FixedArray_DirectHandle_FixedArray(import_attributes_array);
        }
        if !IsJSReceiver(import_options_argument.op_deref()) {
            Self::Throw(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Self::factory(this), message_template::kNonObjectImportArgument)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_FixedArray::new();
        }
        let import_options_argument_receiver =
            Cast_JSReceiver_Object_DirectHandle(import_options_argument, SourceLocation::CurrentIfDebug());
        let mut import_attributes_object = DirectHandle_Object::new();
        if (*v8_flags.p()).harmony_import_attributes.to_bool() {
            let with_key = DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::with_string(Self::factory(
                this,
            )
                as *mut FactoryBase_Factory));
            if !JSReceiver::GetProperty_DirectHandle_Name(this, import_options_argument_receiver, with_key)
                .ToHandle_Object_DirectHandle_Object_ptr(&raw mut import_attributes_object)
            {
                // This can happen if the property has a getter function that throws
                // an error.
                return MaybeDirectHandle_FixedArray::new();
            }
        }
        // If there is no 'with' option in the options bag, it's not an error. Just do
        // the import() as if no attributes were provided.
        if IsUndefined(import_attributes_object.op_deref()) {
            return MaybeDirectHandle_FixedArray::new_FixedArray_DirectHandle_FixedArray(import_attributes_array);
        }
        if !IsJSReceiver(import_attributes_object.op_deref()) {
            Self::Throw(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Self::factory(this), message_template::kNonObjectAttributesOption)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_FixedArray::new();
        }
        let import_attributes_object_receiver =
            Cast_JSReceiver_Object_DirectHandle(import_attributes_object, SourceLocation::CurrentIfDebug());
        let mut attribute_keys = DirectHandle_FixedArray::new();
        if !KeyAccumulator::GetKeys_Isolate_ptr(
            this,
            import_attributes_object_receiver,
            key_collection_mode::kOwnOnly,
            ENUMERABLE_STRINGS,
            get_keys_conversion::kConvertToString,
            false,
            false,
        )
        .ToHandle_FixedArray_DirectHandle_FixedArray_ptr(&raw mut attribute_keys)
        {
            // This happens if the attributes object is a Proxy whose ownKeys() or
            // getOwnPropertyDescriptor() trap throws.
            return MaybeDirectHandle_FixedArray::new();
        }
        let mut has_non_string_attribute: bool = false;
        // The attributes will be passed to the host in the form: [key1,
        // value1, key2, value2, ...].
        let kAttributeEntrySizeForDynamicImport: u32 = 2;
        let attributes_keys_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*attribute_keys.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        import_attributes_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Self::factory(this) as *mut FactoryBase_Factory,
            attributes_keys_len.wrapping_mul(kAttributeEntrySizeForDynamicImport),
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        for i in 0..attributes_keys_len {
            let attribute_key = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
                Cast_String__Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        attribute_keys.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                this,
            );
            let mut attribute_value = DirectHandle_Object::new();
            if !Object::GetPropertyOrElement_DirectHandle_Name(
                this,
                DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(import_attributes_object_receiver),
                DirectHandle_Name::new_String__DirectHandle_String_(attribute_key),
            )
            .ToHandle_Object_DirectHandle_Object_ptr(&raw mut attribute_value)
            {
                // This can happen if the property has a getter function that throws
                // an error.
                return MaybeDirectHandle_FixedArray::new();
            }
            if !IsString(attribute_value.op_deref()) {
                has_non_string_attribute = true;
            }
            TaggedArrayBase_FixedArray_Object::set(
                import_attributes_array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i.wrapping_mul(kAttributeEntrySizeForDynamicImport),
                Tagged_Object::new_TaggedImpl_1_usize(attribute_key.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            TaggedArrayBase_FixedArray_Object::set(
                import_attributes_array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i.wrapping_mul(kAttributeEntrySizeForDynamicImport).wrapping_add(1),
                attribute_value.op_deref(),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        if has_non_string_attribute {
            Self::Throw(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Self::factory(this), message_template::kNonStringImportAttributeValue)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_FixedArray::new();
        }
        MaybeDirectHandle_FixedArray::new_FixedArray_DirectHandle_FixedArray(import_attributes_array)
    }

    pub unsafe fn ClearKeptObjects(this: *mut Self) { Heap::ClearKeptObjects(Self::heap(this)); }

    pub unsafe fn SetHostImportModuleDynamicallyCallback(
        this: *mut Self,
        callback: Option<unsafe fn(usize, usize, usize, usize, usize) -> MaybeLocal_Promise>,
    ) {
        (*this).host_import_module_dynamically_callback_ = callback;
    }

    pub unsafe fn SetHostImportModuleWithPhaseDynamicallyCallback(
        this: *mut Self,
        callback: Option<unsafe fn(usize, usize, usize, usize, ModuleImportPhase, usize) -> MaybeLocal_Promise>,
    ) {
        (*this).host_import_module_with_phase_dynamically_callback_ = callback;
    }

    pub unsafe fn RunHostInitializeImportMetaObjectCallback(
        this: *mut Self,
        module: DirectHandle_SourceTextModule,
    ) -> MaybeHandle_JSObject {
        rt::check!(
            IsTheHole_Tagged_HeapObject(
                SourceTextModule::import_meta(module.op_arrow().op_arrow().op_arrow(), kAcquireLoad).base
            ),
            V8_Fatal,
            c"IsTheHole(module->import_meta(kAcquireLoad))"
        );
        let import_meta = Factory::NewJSObjectWithNullProto(Self::factory(this));
        if !(*this).host_initialize_import_meta_object_callback_.is_none() {
            let api_context = Utils::ToLocal_Handle_NativeContext(Self::native_context(this));
            rt::known((*this).host_initialize_import_meta_object_callback_)(
                rt::same_bytes(api_context),
                rt::same_bytes(Utils::ToLocal_DirectHandle_Module(Cast_Module_e928(
                    module,
                    SourceLocation::CurrentIfDebug(),
                ))),
                rt::same_bytes(Local_Object::Cast_Object(Utils::ToLocal_Handle_JSObject(import_meta))),
            );
            if Self::has_exception(this) {
                return MaybeHandle_JSObject::new();
            }
        }
        MaybeHandle_JSObject::new_JSObject(import_meta)
    }

    pub unsafe fn SetHostInitializeImportMetaObjectCallback(
        this: *mut Self,
        callback: Option<unsafe fn(usize, usize, usize)>,
    ) {
        (*this).host_initialize_import_meta_object_callback_ = callback;
    }

    pub unsafe fn SetHostCreateShadowRealmContextCallback(
        this: *mut Self,
        callback: Option<unsafe fn(usize) -> MaybeLocal_Context>,
    ) {
        (*this).host_create_shadow_realm_context_callback_ = callback;
    }

    pub unsafe fn RunHostCreateShadowRealmContextCallback(this: *mut Self) -> MaybeDirectHandle_NativeContext {
        if (*this).host_create_shadow_realm_context_callback_.is_none() {
            let exception = DirectHandle_Object::new_JSObject_DirectHandle_JSObject(
                Factory::NewError_DirectHandle_JSFunction_MessageTemplate_1052(
                    Self::factory(this),
                    DirectHandle_JSFunction::new_JSFunction(Self::error_function(this)),
                    message_template::kUnsupported,
                ),
            );
            Self::Throw(this, exception.op_deref(), std::ptr::null_mut::<MessageLocation>(), false);
            return MaybeDirectHandle_NativeContext::new_NullMaybeHandleType(kNullMaybeHandle);
        }
        let api_context = Utils::ToLocal_Handle_NativeContext(Self::native_context(this));
        let mut shadow_realm_context = Local_Context::new();
        if !MaybeLocal_Context::ToLocal_Context(
            &rt::known((*this).host_create_shadow_realm_context_callback_)(rt::same_bytes(api_context)),
            &raw mut shadow_realm_context,
        ) {
            return MaybeDirectHandle_NativeContext::new();
        }
        let shadow_realm_context_handle = DirectHandle_Context::new_NativeContext_DirectHandle_NativeContext(
            Utils::OpenDirectHandle_Context_ptr(Local_Context::op_deref(&raw const shadow_realm_context), false),
        );
        Context::set_scope_info(
            shadow_realm_context_handle.op_arrow().op_arrow().op_arrow(),
            Tagged_ScopeInfo::new_ReadOnly_ScopeInfo(ReadOnlyRoots::new_Isolate_ptr(this).shadow_realm_scope_info()),
            UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle_NativeContext::new_NativeContext_DirectHandle_NativeContext(Cast_NativeContext_d24b(
            shadow_realm_context_handle,
            SourceLocation::CurrentIfDebug(),
        ))
    }

    pub unsafe fn RunPrepareStackTraceCallback(
        this: *mut Self,
        context: DirectHandle_NativeContext,
        error: DirectHandle_JSObject,
        sites: DirectHandle_JSArray,
    ) -> MaybeDirectHandle_Object {
        let api_context = Utils::ToLocal_DirectHandle_NativeContext(context);
        let mut stack = Local_Value::new();
        if !MaybeLocal_Value::ToLocal_Value(
            &rt::known((*this).prepare_stack_trace_callback_)(
                rt::same_bytes(api_context),
                rt::same_bytes(Local_Value::new_Object(Utils::ToLocal_DirectHandle_JSObject(error))),
                rt::same_bytes(Utils::ToLocal_DirectHandle_JSArray(sites)),
            ),
            &raw mut stack,
        ) {
            return MaybeDirectHandle_Object::new();
        }
        MaybeDirectHandle_Object::new_Object_DirectHandle_Object(Utils::OpenDirectHandle_Data_ptr(
            Local_Value::op_deref(&raw const stack) as *const Data,
            false,
        ))
    }

    pub unsafe fn IsJSApiWrapperNativeError(this: *mut Self, obj: DirectHandle_JSReceiver) -> bool {
        !(*this).is_js_api_wrapper_native_error_callback_.is_none()
            && rt::known((*this).is_js_api_wrapper_native_error_callback_)(
                this as *mut crate::include::v8_isolate::Isolate,
                rt::same_bytes(Utils::ToLocal_DirectHandle_JSReceiver(obj)),
            )
    }

    pub unsafe fn LookupOrAddExternallyCompiledFilename(this: *mut Self, filename: *const i8) -> i32 {
        if !(*this).embedded_file_writer_.is_null() {
            return ((**((*this).embedded_file_writer_ as *const *const EmbeddedFileWriterInterface_vtable))
                .LookupOrAddExternallyCompiledFilename)((*this).embedded_file_writer_, filename);
        }
        0
    }

    pub unsafe fn GetExternallyCompiledFilename(this: *const Self, index: i32) -> *const i8 {
        if !(*this).embedded_file_writer_.is_null() {
            return ((**((*this).embedded_file_writer_ as *const *const EmbeddedFileWriterInterface_vtable))
                .GetExternallyCompiledFilename)((*this).embedded_file_writer_, index);
        }
        rt::EMPTY.as_ptr()
    }

    pub unsafe fn GetExternallyCompiledFilenameCount(this: *const Self) -> i32 {
        if !(*this).embedded_file_writer_.is_null() {
            return ((**((*this).embedded_file_writer_ as *const *const EmbeddedFileWriterInterface_vtable))
                .GetExternallyCompiledFilenameCount)((*this).embedded_file_writer_);
        }
        0
    }

    pub unsafe fn PrepareBuiltinSourcePositionMap(this: *mut Self) {
        if !(*this).embedded_file_writer_.is_null() {
            ((**((*this).embedded_file_writer_ as *const *const EmbeddedFileWriterInterface_vtable))
                .PrepareBuiltinSourcePositionMap)((*this).embedded_file_writer_, Self::builtins(this));
        }
    }

    pub unsafe fn SetPrepareStackTraceCallback(
        this: *mut Self,
        callback: Option<unsafe fn(usize, usize, usize) -> MaybeLocal_Value>,
    ) {
        (*this).prepare_stack_trace_callback_ = callback;
    }

    pub unsafe fn HasPrepareStackTraceCallback(this: *const Self) -> bool {
        !(*this).prepare_stack_trace_callback_.is_none()
    }

    pub unsafe fn SetCrashKeyStringCallbacks(
        this: *mut Self,
        allocate_callback: *mut __Cr_function_fn_ab8d8,
        set_callback: *mut __Cr_function_fn_52fc4,
    ) {
        __Cr_function_fn_ab8d8::op_assign(&raw mut (*this).allocate_crash_key_string_callback_, allocate_callback);
        __Cr_function_fn_52fc4::op_assign(&raw mut (*this).set_crash_key_string_callback_, set_callback);
    }

    pub unsafe fn HasCrashKeyStringCallbacks(this: *mut Self) -> bool {
        if V8::HasCrashKeyCallbacks() {
            return true;
        }
        __Cr_function_fn_ab8d8::to_bool(&raw const (*this).allocate_crash_key_string_callback_)
    }

    pub unsafe fn AllocateCrashKeyString(this: *mut Self, key: *const i8, size: CrashKeySize) -> *mut rt::c_void {
        if V8::HasCrashKeyCallbacks() {
            return V8::AllocateCrashKey(key, size);
        }
        rt::check!(Self::HasCrashKeyStringCallbacks(this), V8_Fatal, c"HasCrashKeyStringCallbacks()");
        __Cr_function_fn_ab8d8::call(&raw const (*this).allocate_crash_key_string_callback_, key, size)
    }

    pub unsafe fn AddCrashKeyString(
        this: *mut Self,
        key: *const i8,
        size: CrashKeySize,
        value: string_view,
    ) -> *mut rt::c_void {
        let crash_key = Self::AllocateCrashKeyString(this, key, size);
        Self::SetCrashKeyString(this, crash_key, value);
        crash_key
    }

    pub unsafe fn SetCrashKeyString(this: *mut Self, key: *mut rt::c_void, value: string_view) {
        if key.is_null() {
            return;
        }
        if V8::HasCrashKeyCallbacks() {
            V8::SetCrashKey(key, value);
            return;
        }
        if !__Cr_function_fn_52fc4::to_bool(&raw const (*this).set_crash_key_string_callback_) {
            return;
        }
        __Cr_function_fn_52fc4::call(&raw const (*this).set_crash_key_string_callback_, key, value);
    }

    pub unsafe fn SetReleaseCppHeapCallback(this: *mut Self, callback: Option<unsafe fn(usize)>) {
        (*this).release_cpp_heap_callback_ = callback;
    }

    pub unsafe fn RunReleaseCppHeapCallback(this: *mut Self, mut cpp_heap: __Cr_unique_ptr_CppHeap_ec652) {
        let _cpp_heap = rt::guard(&raw mut cpp_heap);
        if (*this).release_cpp_heap_callback_.is_some() {
            // Invalidate the isolate alive token, as the CppHeap will continue to exist
            // after the isolate is destroyed.
            CppHeap::invalidate_isolate_alive_token(CppHeap::From(cpp_heap.get()));
            rt::known((*this).release_cpp_heap_callback_)(rt::same_bytes(__Cr_unique_ptr_CppHeap_ec652::new(
                &raw mut cpp_heap,
            )));
        }
    }

    pub unsafe fn cpp_heap_isolate_alive_token(this: *const Self) -> shared_ptr_bool {
        CppHeap::isolate_alive_token(CppHeap::From(Heap::cpp_heap(&raw const (*this).heap_)))
    }

    pub unsafe fn SetPromiseHook(this: *mut Self, hook: Option<unsafe fn(PromiseHookType, usize, usize)>) {
        (*this).promise_hook_ = hook;
        Self::PromiseHookStateUpdated(this);
    }

    pub unsafe fn RunAllPromiseHooks(
        this: *mut Self,
        type_: PromiseHookType,
        promise: DirectHandle_JSPromise,
        parent: DirectHandle_Object,
    ) {
        if Self::HasIsolatePromiseHooks(this) || Self::HasAsyncEventDelegate(this) {
            Self::RunPromiseHook(this, type_, promise, parent);
        }
    }

    pub unsafe fn RunPromiseHook(
        this: *mut Self,
        type_: PromiseHookType,
        promise: DirectHandle_JSPromise,
        parent: DirectHandle_Object,
    ) {
        if !Self::HasIsolatePromiseHooks(this) {
            return;
        }
        rt::known((*this).promise_hook_)(
            type_,
            rt::same_bytes(Utils::ToLocal_DirectHandle_JSPromise(promise)),
            rt::same_bytes(Utils::ToLocal_DirectHandle_Object(parent)),
        );
    }

    pub unsafe fn OnAsyncFunctionSuspended(
        this: *mut Self,
        promise: DirectHandle_JSPromise,
        parent: DirectHandle_JSPromise,
        skip_frame_count: i32,
    ) {
        Self::RunAllPromiseHooks(
            this,
            promise_hook_type::kInit,
            promise,
            DirectHandle_Object::new_JSPromise_DirectHandle_JSPromise(parent),
        );
        if Self::HasAsyncEventDelegate(this) {
            (*this).current_async_task_id_ = JSPromise::GetNextAsyncTaskId((*this).current_async_task_id_);
            JSPromise::set_async_task_id(promise.op_arrow().op_arrow().op_arrow(), (*this).current_async_task_id_);
            ((**((*this).async_event_delegate_ as *const *const AsyncEventDelegate_vtable)).AsyncEventOccurred)(
                (*this).async_event_delegate_,
                kDebugAwait,
                JSPromise::async_task_id(promise.op_arrow().op_arrow().op_arrow()) as i32,
                false,
                skip_frame_count,
            );
        }
    }

    pub unsafe fn OnPromiseThen(this: *mut Self, promise: DirectHandle_JSPromise) {
        if !Self::HasAsyncEventDelegate(this) {
            return;
        }
        let mut action_type = Nothing_DebugAsyncActionType();
        {
            let mut frame_it = rt::room!(JavaScriptStackFrameIterator);
            JavaScriptStackFrameIterator::ctor(&raw mut frame_it, this);
            while !JavaScriptStackFrameIterator::done(&raw const frame_it) {
                {
                    let mut infos = vector_Handle_SharedFunctionInfo::new();
                    let _infos = rt::guard(&raw mut infos);
                    JavaScriptFrame::GetFunctions(
                        JavaScriptStackFrameIterator::frame(&raw const frame_it),
                        &raw mut infos,
                    );
                    let range_1 = Reversed_vector_Handle_SharedFunctionInfo(&raw mut infos);
                    let mut begin_1: reverse_iterator_80b1 = range_1.begin();
                    let end_1: reverse_iterator_80b1 = range_1.end();
                    while op_ne_1c7e(begin_1, end_1) {
                        'next: {
                            let info = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(*begin_1.op_deref());
                            if SharedFunctionInfo::HasBuiltinId(info.op_arrow().op_arrow().op_arrow()) {
                                // We should not report PromiseThen and PromiseCatch which is called
                                // indirectly, e.g. Promise.all calls Promise.then internally.
                                match SharedFunctionInfo::builtin_id(info.op_arrow().op_arrow().op_arrow()) {
                                    builtin::PromisePrototypeCatch => {
                                        action_type = Just_DebugAsyncActionType(kDebugPromiseCatch);
                                        break 'next;
                                    }
                                    builtin::PromisePrototypeFinally => {
                                        action_type = Just_DebugAsyncActionType(kDebugPromiseFinally);
                                        break 'next;
                                    }
                                    builtin::PromisePrototypeThen => {
                                        action_type = Just_DebugAsyncActionType(kDebugPromiseThen);
                                        break 'next;
                                    }
                                    _ => return,
                                }
                            }
                            if SharedFunctionInfo::IsUserJavaScript(info.op_arrow().op_arrow().op_arrow())
                                && action_type.IsJust()
                            {
                                (*this).current_async_task_id_ =
                                    JSPromise::GetNextAsyncTaskId((*this).current_async_task_id_);
                                JSPromise::set_async_task_id(
                                    promise.op_arrow().op_arrow().op_arrow(),
                                    (*this).current_async_task_id_,
                                );
                                let kDontSkipFrames: i32 = 0;
                                ((**((*this).async_event_delegate_ as *const *const AsyncEventDelegate_vtable))
                                    .AsyncEventOccurred)(
                                    (*this).async_event_delegate_,
                                    Maybe_DebugAsyncActionType::FromJust(&raw const action_type),
                                    JSPromise::async_task_id(promise.op_arrow().op_arrow().op_arrow()) as i32,
                                    Debug::IsBlackboxed(Self::debug(this), info),
                                    kDontSkipFrames,
                                );
                            }
                            return;
                        }
                        reverse_iterator_80b1::op_inc(&raw mut begin_1);
                    }
                }
                JavaScriptStackFrameIterator::Advance(&raw mut frame_it);
            }
        }
    }

    pub unsafe fn OnPromiseBefore(this: *mut Self, promise: DirectHandle_JSPromise) {
        Self::RunPromiseHook(
            this,
            promise_hook_type::kBefore,
            promise,
            DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                Self::factory(this) as *mut FactoryBase_Factory
            )),
        );
        if Self::HasAsyncEventDelegate(this) {
            if JSPromise::has_async_task_id(promise.op_arrow().op_arrow().op_arrow()) {
                let kDontSkipFrames: i32 = 0;
                ((**((*this).async_event_delegate_ as *const *const AsyncEventDelegate_vtable)).AsyncEventOccurred)(
                    (*this).async_event_delegate_,
                    kDebugWillHandle,
                    JSPromise::async_task_id(promise.op_arrow().op_arrow().op_arrow()) as i32,
                    false,
                    kDontSkipFrames,
                );
            }
        }
    }

    pub unsafe fn OnPromiseAfter(this: *mut Self, promise: DirectHandle_JSPromise) {
        Self::RunPromiseHook(
            this,
            promise_hook_type::kAfter,
            promise,
            DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                Self::factory(this) as *mut FactoryBase_Factory
            )),
        );
        if Self::HasAsyncEventDelegate(this) {
            if JSPromise::has_async_task_id(promise.op_arrow().op_arrow().op_arrow()) {
                let kDontSkipFrames: i32 = 0;
                ((**((*this).async_event_delegate_ as *const *const AsyncEventDelegate_vtable)).AsyncEventOccurred)(
                    (*this).async_event_delegate_,
                    kDebugDidHandle,
                    JSPromise::async_task_id(promise.op_arrow().op_arrow().op_arrow()) as i32,
                    false,
                    kDontSkipFrames,
                );
            }
        }
    }

    pub unsafe fn OnStackTraceCaptured(this: *mut Self, stack_trace: DirectHandle_StackTraceInfo) {
        if Self::HasAsyncEventDelegate(this) {
            let kDontSkipFrames: i32 = 0;
            ((**((*this).async_event_delegate_ as *const *const AsyncEventDelegate_vtable)).AsyncEventOccurred)(
                (*this).async_event_delegate_,
                kDebugStackTraceCaptured,
                StackTraceInfo::id(stack_trace.op_arrow().op_arrow().op_arrow()),
                false,
                kDontSkipFrames,
            );
        }
    }

    pub unsafe fn OnTerminationDuringRunMicrotasks(this: *mut Self) {
        // Reset the |current_microtask| global slot.
        let current_microtask = DirectHandle_Microtask::new(
            Cast_Microtask_HeapObject_Tagged(
                Heap::current_microtask(Self::heap(this)),
                SourceLocation::CurrentIfDebug(),
            ),
            this,
        );
        Heap::set_current_microtask(Self::heap(this), ReadOnlyRoots::new_Isolate_ptr(this).undefined_value().base.base);
        if IsPromiseReactionJobTask_Tagged_HeapObject(current_microtask.op_deref().base) {
            let promise_reaction_job_task = Cast_60e4(current_microtask, SourceLocation::CurrentIfDebug());
            let mut promise_or_capability = DirectHandle_HeapObject::new_Tagged_HeapObject_Isolate_ptr(
                PromiseReactionJobTask::promise_or_capability(
                    promise_reaction_job_task.op_arrow().op_arrow().op_arrow(),
                )
                .base,
                this,
            );
            if IsPromiseCapability_Tagged_HeapObject(promise_or_capability.op_deref()) {
                promise_or_capability =
                    DirectHandle_HeapObject::new_Union_JSReceiver_Undefined(direct_handle_Union_JSReceiver_Undefined(
                        PromiseCapability::promise(
                            Cast_010a(promise_or_capability, SourceLocation::CurrentIfDebug())
                                .op_arrow()
                                .op_arrow()
                                .op_arrow(),
                        ),
                        this,
                    ));
            }
            if IsJSPromise_Tagged_HeapObject(promise_or_capability.op_deref()) {
                Self::OnPromiseAfter(
                    this,
                    Cast_JSPromise_660c(promise_or_capability, SourceLocation::CurrentIfDebug()),
                );
            }
        } else if IsPromiseResolveThenableJobTask_Tagged_HeapObject(current_microtask.op_deref().base) {
            let promise_resolve_thenable_job_task = Cast_d7d1(current_microtask, SourceLocation::CurrentIfDebug());
            let promise_to_resolve = DirectHandle_JSPromise::new_Tagged_JSPromise(
                PromiseResolveThenableJobTask::promise_to_resolve(
                    promise_resolve_thenable_job_task.op_arrow().op_arrow().op_arrow(),
                ),
                this,
            );
            Self::OnPromiseAfter(this, promise_to_resolve);
        }
        Self::SetTerminationOnExternalTryCatch(this);
    }

    pub unsafe fn SetPromiseRejectCallback(this: *mut Self, callback: Option<unsafe fn(PromiseRejectMessage)>) {
        (*this).promise_reject_callback_ = callback;
    }

    pub unsafe fn ReportPromiseReject(
        this: *mut Self,
        promise: DirectHandle_JSPromise,
        value: DirectHandle_Object,
        event: PromiseRejectEvent,
    ) {
        if (*this).promise_reject_callback_.is_none() {
            return;
        }
        rt::known((*this).promise_reject_callback_)(PromiseRejectMessage::new(
            Utils::ToLocal_DirectHandle_JSPromise(promise),
            event,
            Utils::ToLocal_DirectHandle_Object(value),
        ));
    }

    pub unsafe fn SetUseCounterCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, Isolate_UseCounterFeature)>,
    ) {
        (*this).use_counter_callback_ = callback;
    }

    pub unsafe fn CountUsage(this: *mut Self, feature: Isolate_UseCounterFeature) {
        Self::CountUsage_Vector_const_UseCounterFeature(
            this,
            VectorOf_UseCounterFeature(initializer_list_UseCounterFeature {
                __begin_: &[feature] as *const [Isolate_UseCounterFeature; 1] as *const Isolate_UseCounterFeature,
                __size_: 1,
            }),
        );
    }

    pub unsafe fn CountUsage_Vector_const_UseCounterFeature(this: *mut Self, features: Vector_const_UseCounterFeature) {
        // The counter callback
        // - may cause the embedder to call into V8, which is not generally possible
        //   during GC.
        // - requires a current native context, which may not always exist.
        // TODO(jgruber): Consider either removing the native context requirement in
        // blink, or passing it to the callback explicitly.
        if Heap::gc_state(&raw const (*this).heap_) as i32 == Heap::NOT_IN_GC as i32
            && !Self::context(this).base.is_null()
        {
            if (*this).use_counter_callback_.is_some() {
                let _handle_scope = rt::scoped(HandleScope::new(this));
                for feature in rt::values(features.begin(), features.end()) {
                    rt::known((*this).use_counter_callback_)(this as *mut crate::include::v8_isolate::Isolate, feature);
                }
            }
        } else {
            Heap::IncrementDeferredCounts(&raw mut (*this).heap_, features);
        }
    }

    pub unsafe fn GetNextScriptId(this: *mut Self) -> i32 { Heap::NextScriptId(Self::heap(this)) }

    // static
    pub unsafe fn GetTurboCfgFileName(ret: *mut string, isolate: *mut Self) {
        let filename: *const i8 = (*v8_flags.p()).trace_turbo_cfg_file.to_i8_ptr();
        if !filename.is_null() {
            string::ctor_0(ret, filename, rt::zeroed!(allocator_i8));
            return;
        }
        rt::large!(os, ostringstream);
        ostringstream::ctor(os);
        let _os = rt::guard(os);
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"turbo-".as_ptr()),
                OS::GetCurrentProcessId(),
            ),
            c"-".as_ptr(),
        );
        if !isolate.is_null() {
            ostream::op_shl_i32(os as *mut ostream, Self::id(isolate));
        } else {
            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"any".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c".cfg".as_ptr());
        ostringstream::str__const(ret, os);
    }

    // Heap::detached_contexts tracks detached contexts as pairs
    // (the context, number of GC since the context was detached).
    pub unsafe fn AddDetachedContext(this: *mut Self, context: DirectHandle_Context) {
        let _scope = rt::scoped(HandleScope::new(this));
        let mut detached_contexts = Factory::detached_contexts(Self::factory(this));
        detached_contexts = WeakArrayList::AddToEnd_Tagged_Smi(
            this,
            detached_contexts,
            MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_Context(context)),
            Smi::zero(),
        );
        Heap::set_detached_contexts(Self::heap(this), detached_contexts.op_deref());
    }

    pub unsafe fn CheckDetachedContextsAfterGC(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(this));
        let detached_contexts =
            DirectHandle_WeakArrayList::new_WeakArrayList(Factory::detached_contexts(Self::factory(this)));
        let length = *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(
            detached_contexts.op_arrow().op_arrow().op_arrow(),
        ));
        if length == 0 {
            return;
        }
        let mut new_length: u32 = 0;
        let mut i: u32 = 0;
        while i < length {
            let context = WeakArrayList::Get(detached_contexts.op_arrow().op_arrow().op_arrow(), i);
            if !context.base.IsCleared() {
                let mark_sweeps: i32 =
                    WeakArrayList::Get(detached_contexts.op_arrow().op_arrow().op_arrow(), i.wrapping_add(1))
                        .base
                        .ToSmi()
                        .value();
                WeakArrayList::Set_Tagged_MaybeObject(
                    detached_contexts.op_arrow().op_arrow().op_arrow(),
                    new_length,
                    context,
                    UPDATE_WRITE_BARRIER,
                );
                WeakArrayList::Set(
                    detached_contexts.op_arrow().op_arrow().op_arrow(),
                    new_length.wrapping_add(1),
                    Smi::FromInt(mark_sweeps.wrapping_add(1)),
                );
                new_length = new_length.wrapping_add(2);
            }
            i = i.wrapping_add(2);
        }
        WeakArrayList::set_length(detached_contexts.op_arrow().op_arrow().op_arrow(), new_length);
        let mut last_context_index = new_length;
        while last_context_index < length {
            WeakArrayList::Set(detached_contexts.op_arrow().op_arrow().op_arrow(), last_context_index, Smi::zero());
            last_context_index = last_context_index.wrapping_add(1);
        }
        if (*v8_flags.p()).trace_detached_contexts.to_bool() {
            PrintF(
                c"%d detached contexts are collected out of %d\n".as_ptr(),
                rt::va!(length.wrapping_sub(new_length), length),
            );
            let mut i: u32 = 0;
            while i < new_length {
                let context = WeakArrayList::Get(detached_contexts.op_arrow().op_arrow().op_arrow(), i);
                let mark_sweeps: i32 =
                    WeakArrayList::Get(detached_contexts.op_arrow().op_arrow().op_arrow(), i.wrapping_add(1))
                        .base
                        .ToSmi()
                        .value();
                if mark_sweeps > 3 {
                    PrintF(
                        c"detached context %p\n survived %d GCs (leak?)\n".as_ptr(),
                        rt::va!(context.base.ptr() as *mut rt::c_void, mark_sweeps),
                    );
                }
                i = i.wrapping_add(2);
            }
        }
    }

    pub unsafe fn DetachGlobal(this: *mut Self, env: DirectHandle_NativeContext) {
        if NativeContext::IsDetached(env.op_arrow().op_arrow().op_arrow()) {
            return;
        }
        let _cmp = CmpEQImpl_da7e(
            JSGlobalObject::global_proxy_for_api(
                NativeContext::global_object(env.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ),
            JSGlobalObject::global_proxy(NativeContext::global_object(env.op_arrow().op_arrow().op_arrow()).op_arrow()),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"env->global_object()->global_proxy_for_api() == env->global_object()->global_proxy()"
        );
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(
                &raw const (*JSGlobalObject::global_proxy_for_api(
                    NativeContext::global_object(env.op_arrow().op_arrow().op_arrow()).op_arrow(),
                )
                .op_arrow())
                .base
                .base
                .base
                .base
                .base,
            ),
            this,
        );
        let global_proxy_for_api = DirectHandle_JSGlobalProxy::new_JSGlobalProxy(Cast_JSGlobalProxy_JSObject_Handle(
            Factory::NewJSObjectFromMap(
                Self::factory(this),
                map,
                allocation_type::kOld,
                MaybeDirectHandle_AllocationSite::new(),
                new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        JSGlobalObject::set_global_proxy_for_api(
            NativeContext::global_object(env.op_arrow().op_arrow().op_arrow()).op_arrow(),
            global_proxy_for_api.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        let global_proxy = DirectHandle_JSGlobalProxy::new_Tagged_JSGlobalProxy(
            NativeContext::global_proxy(env.op_arrow().op_arrow().op_arrow()),
            this,
        );
        JSGlobalProxy::MigrateToContextlessMap(
            this,
            global_proxy,
            DirectHandle_JSPrototype::new_Null(FactoryBase_Factory::null_value(
                Self::factory(this) as *mut FactoryBase_Factory
            )),
            DirectHandle_Union_FunctionTemplateInfo_Null::new_Null(FactoryBase_Factory::null_value(
                Self::factory(this) as *mut FactoryBase_Factory,
            )),
            c"DetachGlobal".as_ptr(),
        );
        if (*v8_flags.p()).track_detached_contexts.to_bool() {
            Self::AddDetachedContext(this, DirectHandle_Context::new_NativeContext_DirectHandle_NativeContext(env));
        }
        NativeContext::set_microtask_queue(
            env.op_arrow().op_arrow().op_arrow(),
            IsolateForPointerCompression::new_Isolate(this),
            std::ptr::null_mut::<MicrotaskQueue>(),
        );
        // Invalidate the EnqueueMicrotask cache if it references this context.
        if Self::current_microtask_native_context(this).base.op_eq_1_usize(env.op_deref().base.base) {
            Self::set_current_microtask_native_context(this, Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base));
        }
        // Set security token back to default (unique) state making sure that only
        // accesses from the same native context are allowed.
        Context::set_security_token(
            env.op_arrow().op_arrow().op_arrow() as *mut Context,
            Tagged_Object::new_TaggedImpl_1_usize(
                NativeContext::global_object(env.op_arrow().op_arrow().op_arrow()).base.base,
            ),
        );
        // Invalidate LoadGlobalIC/StoreGlobalIC handlers to enforce access checks
        // for the rewired global proxy from the detached context.
        JSObject::InvalidatePrototypeValidityCell(NativeContext::global_object(env.op_arrow().op_arrow().op_arrow()));
    }

    pub unsafe fn SetIsLoading(this: *mut Self, is_loading: bool) {
        if is_loading {
            Heap::NotifyLoadingStarted(Self::heap(this));
        } else {
            Heap::NotifyLoadingEnded(Self::heap(this), leave_heap_state::kNotify);
        }
        if (*v8_flags.p()).trace_rail.to_bool() {
            // TODO(crbug.com/373688984): Switch to a trace flag for loading state.
            PrintIsolate(
                this as *mut rt::c_void,
                c"RAIL mode: %s\n".as_ptr(),
                rt::va!(if is_loading { c"LOAD".as_ptr() } else { c"ANIMATION".as_ptr() }),
            );
        }
    }

    pub unsafe fn SetIsInputHandling(this: *mut Self, is_input_handling: bool) {
        if is_input_handling {
            Heap::NotifyInputHandlingStarted(Self::heap(this));
        } else {
            Heap::NotifyInputHandlingEnded(Self::heap(this), leave_heap_state::kNotify);
        }
    }

    pub unsafe fn SetPriority(this: *mut Self, priority: Isolate_Priority) {
        atomic_Priority::op_assign(&raw mut (*this).priority_, priority);
        GCTracer::UpdateCurrentEventPriority(
            Heap::tracer(Self::heap(this)),
            __atomic_base_Priority_0::to_Priority(&raw const (*this).priority_.base),
        );
        if __atomic_base_Priority_0::to_Priority(&raw const (*this).priority_.base) == isolate_priority::kBestEffort {
            Heap::ActivateMemoryReducerIfNeeded(Self::heap(this));
        }
    }
}

pub static print_with_timestamp_mutex_: rt::Global<LazyMutex> = rt::Global::zeroed();

impl Isolate {
    pub unsafe fn PrintWithTimestamp(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let _guard = rt::scoped(MutexGuard::new(LazyMutex::Pointer(print_with_timestamp_mutex_.p())));
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
        vsnprintf(
            Isolate_PrintWithTimestamp_output_buffer.p() as *mut i8,
            Isolate_PrintWithTimestamp_kBufferSize,
            format,
            &raw mut arguments as *mut __va_list_tag,
        );
        OS::Print(
            c"[%d:%p:%d] %8.0f ms: %s".as_ptr(),
            rt::va!(
                OS::GetCurrentProcessId(),
                this as *mut rt::c_void,
                Self::id(this),
                Self::time_millis_since_init(this),
                Isolate_PrintWithTimestamp_output_buffer.p() as *mut i8
            ),
        );
    }
}

pub const Isolate_PrintWithTimestamp_kBufferSize: usize = (16 * KB) as usize;

pub static Isolate_PrintWithTimestamp_output_buffer: rt::Global<[i8; 16384]> = rt::Global::zeroed();

impl Isolate {
    pub unsafe fn SetIdle(this: *mut Self, is_idle: bool) {
        let state = Self::current_vm_state(this);
        if Self::js_entry_sp(this) != kNullAddress {
            return;
        }
        if is_idle {
            Self::set_current_vm_state(this, IDLE);
        } else if state == IDLE {
            Self::set_current_vm_state(this, IDLE_EXTERNAL);
        }
    }

    pub unsafe fn CollectSourcePositionsForAllBytecodeArrays(this: *mut Self) {
        if !(*this).initialized_ {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(this));
        let mut sfis = vector_Handle_SharedFunctionInfo::new();
        let _sfis = rt::guard(&raw mut sfis);
        {
            let mut iterator = rt::room!(HeapObjectIterator);
            HeapObjectIterator::ctor(&raw mut iterator, Self::heap(this), HeapObjectIterator::kNoFiltering);
            let _iterator = rt::guard(&raw mut iterator);
            let mut obj = HeapObjectIterator::Next(&raw mut iterator);
            while !obj.is_null() {
                'next: {
                    if !IsSharedFunctionInfo_Tagged_HeapObject(obj) {
                        break 'next;
                    }
                    let sfi = Cast_d483(obj, SourceLocation::CurrentIfDebug());
                    // If the script is a Smi, then the SharedFunctionInfo is in
                    // the process of being deserialized.
                    let script = SharedFunctionInfo::raw_script(sfi.op_arrow(), kAcquireLoad);
                    if IsSmi_Tagged_Object(script) {
                        break 'next;
                    }
                    if !SharedFunctionInfo::CanCollectSourcePosition(sfi.op_arrow(), this) {
                        break 'next;
                    }
                    vector_Handle_SharedFunctionInfo::__Cr_push_back_Handle_SharedFunctionInfo_ref_cbae8(
                        &raw mut sfis,
                        &mut Handle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(sfi, this),
                    );
                }
                obj = HeapObjectIterator::Next(&raw mut iterator);
            }
        }
        for sfi in rt::values(
            vector_Handle_SharedFunctionInfo::begin(&raw mut sfis).__i_,
            vector_Handle_SharedFunctionInfo::end(&raw mut sfis).__i_,
        ) {
            SharedFunctionInfo::EnsureSourcePositionsAvailable(
                this,
                DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(sfi),
            );
        }
    }
}

pub unsafe fn GetStringFromLocales(ret: *mut string, isolate: *mut Isolate, locales: DirectHandle_Object) {
    if IsUndefined(locales.op_deref()) {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    string::ctor_0(
        ret,
        rt::scoped(String_::ToCString(
            Cast_String__Object_Tagged(locales.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            std::ptr::null_mut::<usize>(),
        ))
        .0
        .get(),
        rt::zeroed!(allocator_i8),
    );
}

pub unsafe fn StringEqualsLocales(isolate: *mut Isolate, str_: *const string, locales: DirectHandle_Object) -> bool {
    if IsUndefined(locales.op_deref()) {
        return string::empty(str_);
    }
    String_::IsEqualTo_0_i8(
        Cast_String__Object_DirectHandle(locales, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
        VectorOf_const_i8(string::c_str(str_), string::length(str_)),
    )
}

impl Isolate {
    pub unsafe fn DefaultLocale(this: *mut Self) -> *const string {
        if string::empty(&raw const (*this).default_locale_) {
            rt::large!(default_locale, Locale);
            icu_78_ctor_d8abf(default_locale);
            let _default_locale = rt::guard(default_locale);
            // Translate ICU's fallback locale to a well-known locale.
            if strcmp(icu_78_getName_const_1aa0f(default_locale), c"en_US_POSIX".as_ptr()) == 0
                || strcmp(icu_78_getName_const_1aa0f(default_locale), c"c".as_ptr()) == 0
            {
                {
                    rt::temp!(t_1, string);
                    string::ctor_0(t_1.p(), c"en-US".as_ptr(), rt::zeroed!(allocator_i8));
                    Self::set_default_locale(this, t_1.live());
                }
            } else {
                // Set the locale
                {
                    rt::temp!(t_3, Maybe_string);
                    rt::temp!(t_2, string);
                    if Locale::isBogus(default_locale) != 0 {
                        string::ctor_0(t_2.p(), c"und".as_ptr(), rt::zeroed!(allocator_i8));
                    } else {
                        Maybe_string::FromJust(t_2.p(), {
                            Intl::ToLanguageTag(t_3.p(), default_locale);
                            t_3.live()
                        });
                    }
                    Self::set_default_locale(this, t_2.live());
                }
            }
        }
        &raw const (*this).default_locale_
    }

    pub unsafe fn set_default_locale(this: *mut Self, locale: *const string) {
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).default_locale_, locale);
        (*this).isolate_data_.default_locale_may_require_special_case_mapping_ =
            Intl::LocaleRequiresSpecialCaseMapping(string::to_string_view(&raw const (*this).default_locale_)) as u8;
    }

    pub unsafe fn ResetDefaultLocale(this: *mut Self) {
        string::clear(&raw mut (*this).default_locale_);
        (*this).isolate_data_.default_locale_may_require_special_case_mapping_ = true as u8;
        Self::clear_cached_icu_objects(this);
        // We inline fast paths assuming certain locales. Since this path is rarely
        // taken, we deoptimize everything to keep things simple.
        Deoptimizer::DeoptimizeAll(this);
    }

    pub unsafe fn get_cached_icu_object(
        this: *mut Self,
        cache_type: Isolate_ICUObjectCacheType,
        locales: DirectHandle_Object,
    ) -> shared_ptr_UMemory {
        let entry: *const Isolate_ICUObjectCacheEntry =
            (&raw mut (*this).icu_object_cache_ as *mut Isolate_ICUObjectCacheEntry).offset(cache_type as isize);
        if StringEqualsLocales(this, &raw const (*entry).locales, locales) {
            shared_ptr_UMemory::__Cr_new_shared_ptr_UMemory_ref_278ff((*entry).obj)
        } else {
            shared_ptr_UMemory::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
        }
    }

    pub unsafe fn set_icu_object_in_cache(
        this: *mut Self,
        cache_type: Isolate_ICUObjectCacheType,
        locales: DirectHandle_Object,
        mut obj: shared_ptr_UMemory,
    ) {
        let _obj = rt::guard(&raw mut obj);
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, Isolate_ICUObjectCacheEntry);
            Isolate_ICUObjectCacheEntry::op_assign(
                (&raw mut (*this).icu_object_cache_ as *mut Isolate_ICUObjectCacheEntry).offset(cache_type as isize),
                {
                    Isolate_ICUObjectCacheEntry::ctor_string(
                        t_1.p(),
                        {
                            GetStringFromLocales(t_2.p(), this, locales);
                            t_2.live()
                        },
                        shared_ptr_UMemory::__Cr_new_shared_ptr_UMemory_ref_22a06(&raw mut obj),
                    );
                    t_1.live()
                },
            )
        };
    }

    pub unsafe fn clear_cached_icu_object(this: *mut Self, cache_type: Isolate_ICUObjectCacheType) {
        {
            rt::temp!(t_1, Isolate_ICUObjectCacheEntry);
            Isolate_ICUObjectCacheEntry::op_assign(
                (&raw mut (*this).icu_object_cache_ as *mut Isolate_ICUObjectCacheEntry).offset(cache_type as isize),
                {
                    Isolate_ICUObjectCacheEntry::ctor(t_1.p());
                    t_1.live()
                },
            )
        };
    }

    pub unsafe fn clear_cached_icu_objects(this: *mut Self) {
        for i in 0..Self::kICUObjectCacheTypeCount {
            Self::clear_cached_icu_object(this, i);
        }
    }
}

impl StackLimitCheck {
    pub unsafe fn HandleStackOverflowAndTerminationRequest(this: *mut Self) -> bool {
        if (*this).HasOverflowed() {
            Isolate::StackOverflow((*this).isolate_);
            return true;
        }
        if StackGuard::HasTerminationRequest(Isolate::stack_guard((*this).isolate_)) {
            Isolate::TerminateExecution((*this).isolate_);
            return true;
        }
        false
    }
}

// Guard {sp - gap} against unsigned underflow when a 32-bit stack sits below
// {gap} (e.g. a low-placed secondary Wasm stack).
pub unsafe fn StackBelowLimitWithGap(sp: usize, gap: usize, limit: usize) -> bool {
    sp < gap || sp.wrapping_sub(gap) < limit
}

impl StackLimitCheck {
    pub unsafe fn JsHasOverflowed(this: *const Self, gap: usize) -> bool {
        let stack_guard = Isolate::stack_guard((*this).isolate_);
        StackBelowLimitWithGap(GetCurrentStackPosition(), gap, StackGuard::real_climit(stack_guard))
    }

    pub unsafe fn WasmHasOverflowed(this: *const Self, gap: usize) -> bool {
        let stack_guard = Isolate::stack_guard((*this).isolate_);
        let active_stack = IsolateData::active_stack(Isolate::isolate_data((*this).isolate_));
        let mut sp: usize = 0;
        let mut limit: usize = 0;
        let fp = (*Isolate::thread_local_top((*this).isolate_)).c_entry_fp_;
        if StackMemory::Contains(active_stack, fp) {
            // If wasm was running on a secondary stack, we had to switch to the central
            // stack to perform this check, and the current SP is not relevant in this
            // case. Check whether the wasm SP overflowed the wasm stack limit instead.
            sp = fp.wrapping_add(ExitFrameConstants::kCallerSPDisplacement as usize);
            limit = StackMemory::jslimit(active_stack) as usize;
        } else {
            sp = GetCurrentStackPosition();
            limit = StackGuard::real_climit(stack_guard);
        }
        StackBelowLimitWithGap(sp, gap, limit)
    }

    pub unsafe fn WasmGrowableStackHasOverflowed(this: *const Self, gap: usize) -> bool {
        // Initial stack overflow check for growable stacks.
        // Called from a fast C call, check the current SP directly.
        let active_stack = IsolateData::active_stack(Isolate::isolate_data((*this).isolate_));
        let sp = GetCurrentStackPosition();
        let limit = StackMemory::jslimit(active_stack) as usize;
        StackBelowLimitWithGap(sp, gap, limit)
    }
}

impl SaveContext {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).context_ = Handle_Context::new();
        (*this).topmost_script_having_context_ = Handle_Context::new();
        if !Isolate::context(isolate).base.is_null() {
            (*this).context_ = Handle_Context::new_Tagged_Context_Isolate_ptr(Isolate::context(isolate), isolate);
        }
        if !Isolate::topmost_script_having_context(isolate).base.is_null() {
            (*this).topmost_script_having_context_ = Handle_Context::new_Tagged_Context_Isolate_ptr(
                Isolate::topmost_script_having_context(isolate),
                isolate,
            );
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        Isolate::set_context(
            (*this).isolate_,
            if (*this).context_.base.is_null() { Tagged_Context::new() } else { (*this).context_.op_deref() },
        );
        Isolate::set_topmost_script_having_context(
            (*this).isolate_,
            if (*this).topmost_script_having_context_.base.is_null() {
                Tagged_Context::new()
            } else {
                (*this).topmost_script_having_context_.op_deref()
            },
        );
    }
}

impl SaveAndSwitchContext {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, new_context: Tagged_Context) {
        SaveContext::ctor(this as *mut SaveContext, isolate);
        Isolate::set_context(isolate, new_context);
    }
}

impl Isolate {
    pub unsafe fn AddCodeMemoryRange(this: *mut Self, mut range: MemoryRange) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).code_pages_mutex_));
        let old_code_pages = Self::GetCodePages(this);
        let mut new_code_pages = std::ptr::null_mut::<vector_MemoryRange>();
        if old_code_pages == &raw mut (*this).code_pages_buffer1_ {
            new_code_pages = &raw mut (*this).code_pages_buffer2_;
        } else {
            new_code_pages = &raw mut (*this).code_pages_buffer1_;
        }
        // Copy all existing data from the old vector to the new vector and insert the
        // new page.
        vector_MemoryRange::clear(new_code_pages);
        vector_MemoryRange::reserve(new_code_pages, vector_MemoryRange::size(old_code_pages).wrapping_add(1));
        merge_af03(
            vector_MemoryRange::begin(old_code_pages),
            vector_MemoryRange::end(old_code_pages),
            &raw mut range,
            (&raw mut range).add(1),
            back_inserter_vector_MemoryRange(new_code_pages),
            Isolate_AddCodeMemoryRange_Lambda { _empty: 0 },
        );
        // Atomically switch out the pointer
        Self::SetCodePages(this, new_code_pages);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate_AddCodeMemoryRange_Lambda {
    pub _empty: u8,
}

impl Isolate_AddCodeMemoryRange_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: MemoryRange, b: MemoryRange) -> bool { a.start < b.start }
}

impl Isolate {
    // |chunk| is either a Page or an executable LargePage.
    pub unsafe fn AddCodeMemoryChunk(this: *mut Self, chunk: *mut MutablePage) {}

    pub unsafe fn AddCodeRange(this: *mut Self, begin: usize, length_in_bytes: usize) {
        Self::AddCodeMemoryRange(this, MemoryRange { start: begin as *mut rt::c_void, length_in_bytes });
    }

    pub unsafe fn RequiresCodeRange(this: *const Self) -> bool { kPlatformRequiresCodeRange && !(*this).jitless_ }

    pub unsafe fn GetOrRegisterRecorderContextId(
        this: *mut Self,
        context: DirectHandle_NativeContext,
    ) -> Recorder_ContextId {
        if (*this).serializer_enabled_ {
            return Recorder_ContextId::Empty();
        }
        let id = Context::recorder_context_id(context.op_arrow().op_arrow().op_arrow() as *const Context);
        if IsNullOrUndefined(id) {
            let _cmp = CmpLTImpl_usize_i32((*this).last_recorder_context_id_, Smi::kMaxValue);
            rt::check!(_cmp, V8_Fatal, c"last_recorder_context_id_ < i::Smi::kMaxValue");
            Context::set_recorder_context_id(
                context.op_arrow().op_arrow().op_arrow() as *mut Context,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Smi::FromIntptr({
                        (*this).last_recorder_context_id_ = (*this).last_recorder_context_id_.wrapping_add(1);
                        (*this).last_recorder_context_id_
                    } as isize)
                    .base,
                ),
            );
            let _handle_scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(
                this as *mut crate::include::v8_isolate::Isolate,
            ));
            let result = unordered_map_usize_Global_Context::emplace_836f(
                &raw mut (*this).recorder_context_id_map_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_usize_ref_usize_ref_1154_cf5c6(&raw mut (*this).last_recorder_context_id_),
                &mut forward_as_tuple_Isolate_ptr_Local_Context(
                    &mut (this as *mut crate::include::v8_isolate::Isolate),
                    &mut ToApiHandle_Context(DirectHandle_Object::new_NativeContext(context)),
                ),
            );
            PersistentBase_Context::SetWeak_void(
                &raw mut (*result.first.op_arrow()).second.base,
                (*this).last_recorder_context_id_ as *mut rt::c_void,
                Some(Self::RemoveContextIdCallback),
                weak_callback_type::kParameter,
            );
            Recorder_ContextId::new_usize((*this).last_recorder_context_id_)
        } else {
            Recorder_ContextId::new_usize(Smi::ToInt(id) as usize)
        }
    }

    pub unsafe fn GetContextFromRecorderContextId(this: *mut Self, id: Recorder_ContextId) -> MaybeLocal_Context {
        let result =
            unordered_map_usize_Global_Context::find(&raw mut (*this).recorder_context_id_map_, &raw const id.id_);
        if op_eq___hash_map_iterator_91d1_ref(
            result,
            unordered_map_usize_Global_Context::end(&raw mut (*this).recorder_context_id_map_),
        ) || (*result.op_arrow()).second.base.base.IsEmpty()
        {
            return MaybeLocal_Context::new();
        }
        MaybeLocal_Context::new_Context(PersistentBase_Context::Get(
            &raw const (*result.op_arrow()).second.base,
            this as *mut crate::include::v8_isolate::Isolate,
        ))
    }

    pub unsafe fn UpdateLongTaskStats(this: *mut Self) {
        if (*this).last_long_task_stats_counter_ != (*this).isolate_data_.long_task_stats_counter_ {
            (*this).last_long_task_stats_counter_ = (*this).isolate_data_.long_task_stats_counter_;
            (*this).long_task_stats_ = LongTaskStats {
                gc_full_atomic_wall_clock_duration_us: 0,
                gc_full_incremental_wall_clock_duration_us: 0,
                gc_young_wall_clock_duration_us: 0,
                v8_execute_us: 0,
            };
        }
    }

    pub unsafe fn GetCurrentLongTaskStats(this: *mut Self) -> *mut LongTaskStats {
        Self::UpdateLongTaskStats(this);
        &raw mut (*this).long_task_stats_
    }

    pub unsafe fn RemoveContextIdCallback(data: *const WeakCallbackInfo_void) {
        let isolate = WeakCallbackInfo_void::GetIsolate(data) as *mut Self;
        let context_id = WeakCallbackInfo_void::GetParameter(data) as usize;
        unordered_map_usize_Global_Context::erase(&raw mut (*isolate).recorder_context_id_map_, &raw const context_id);
    }

    pub unsafe fn main_thread_local_heap(this: *mut Self) -> *mut LocalHeap {
        LocalIsolate::heap(Self::main_thread_local_isolate(this))
    }

    // |chunk| is either a Page or an executable LargePage.
    pub unsafe fn RemoveCodeMemoryChunk(this: *mut Self, chunk: *mut MutablePage) {}

    // static
    pub unsafe fn load_from_stack_count_address(function_name: *const i8) -> usize {
        if (*stack_access_count_map.p()).is_null() {
            let p_1 = rt::operator_new(size_of::<map_string_pair_usize_usize>()) as *mut map_string_pair_usize_usize;
            map_string_pair_usize_usize::ctor(p_1);
            *stack_access_count_map.p() = p_1;
        }
        let map: *mut map_string_pair_usize_usize = *stack_access_count_map.p();
        let mut name = rt::room!(string);
        string::ctor_0(&raw mut name, function_name, rt::zeroed!(allocator_i8));
        let _name = rt::guard(&raw mut name);
        // It is safe to return the address of std::map values.
        // Only iterators and references to the erased elements are invalidated.
        &raw mut (*map_string_pair_usize_usize::op_index(map, &raw const name)).first as usize
    }

    // static
    pub unsafe fn store_to_stack_count_address(function_name: *const i8) -> usize {
        if (*stack_access_count_map.p()).is_null() {
            let p_1 = rt::operator_new(size_of::<map_string_pair_usize_usize>()) as *mut map_string_pair_usize_usize;
            map_string_pair_usize_usize::ctor(p_1);
            *stack_access_count_map.p() = p_1;
        }
        let map: *mut map_string_pair_usize_usize = *stack_access_count_map.p();
        let mut name = rt::room!(string);
        string::ctor_0(&raw mut name, function_name, rt::zeroed!(allocator_i8));
        let _name = rt::guard(&raw mut name);
        // It is safe to return the address of std::map values.
        // Only iterators and references to the erased elements are invalidated.
        &raw mut (*map_string_pair_usize_usize::op_index(map, &raw const name)).second as usize
    }

    pub unsafe fn LocalsBlockListCacheRehash(this: *mut Self) {
        if crate::src::objects::heap_object::IsEphemeronHashTable(Heap::locals_block_list_cache(Self::heap(this))) {
            let cache = Cast_605f(Heap::locals_block_list_cache(Self::heap(this)), SourceLocation::CurrentIfDebug());
            HashTable_0777::Rehash(&raw mut (*cache.op_arrow()).base.base);
        }
    }

    pub unsafe fn LocalsBlockListCacheSet(
        this: *mut Self,
        scope_info: DirectHandle_ScopeInfo,
        outer_scope_info: DirectHandle_ScopeInfo,
        locals_blocklist: DirectHandle_StringSet,
    ) {
        let mut cache = Handle_EphemeronHashTable::new();
        if crate::src::objects::heap_object::IsEphemeronHashTable(Heap::locals_block_list_cache(Self::heap(this))) {
            cache = handle_EphemeronHashTable(
                Cast_605f(Heap::locals_block_list_cache(Self::heap(this)), SourceLocation::CurrentIfDebug()),
                this,
            );
        } else {
            rt::check!(
                IsUndefined_Tagged_HeapObject(Heap::locals_block_list_cache(Self::heap(this))),
                V8_Fatal,
                c"IsUndefined(heap()->locals_block_list_cache())"
            );
            let kInitialCapacity: i32 = 8;
            cache = HashTable_0777::New_Isolate(
                this,
                kInitialCapacity as u32,
                allocation_type::kYoung,
                USE_DEFAULT_MINIMUM_CAPACITY,
            );
        }
        let mut value = DirectHandle_Object::new();
        if !outer_scope_info.is_null() {
            value = DirectHandle_Object::new_Tuple2(Factory::NewTuple2(
                Self::factory(this),
                DirectHandle_Object::new_ScopeInfo(outer_scope_info),
                DirectHandle_Object::new_StringSet(locals_blocklist),
                allocation_type::kYoung,
            ));
        } else {
            value = DirectHandle_Object::new_StringSet(locals_blocklist);
        }
        rt::check!(!value.is_null(), V8_Fatal, c"!value.is_null()");
        cache = ObjectHashTableBase_9f5f::Put(this, cache, DirectHandle_Object::new_ScopeInfo(scope_info), value);
        Heap::set_locals_block_list_cache(Self::heap(this), cache.op_deref().base);
    }

    pub unsafe fn LocalsBlockListCacheGet(
        this: *mut Self,
        scope_info: DirectHandle_ScopeInfo,
    ) -> Tagged_Union_TheHole_StringSet {
        if !crate::src::objects::heap_object::IsEphemeronHashTable(Heap::locals_block_list_cache(Self::heap(this))) {
            return Tagged_Union_TheHole_StringSet::new_ReadOnly_TheHole(
                ReadOnlyRoots::new_Isolate_ptr(this).the_hole_value(),
            );
        }
        let maybe_value = ObjectHashTableBase_9f5f::Lookup(
            Cast_605f(Heap::locals_block_list_cache(Self::heap(this)), SourceLocation::CurrentIfDebug()).op_arrow()
                as *mut ObjectHashTableBase_9f5f,
            DirectHandle_Object::new_ScopeInfo(scope_info),
        );
        if IsTheHole(maybe_value) {
            return Tagged_Union_TheHole_StringSet::new_TheHole(Cast_TheHole_Object_Tagged(
                maybe_value,
                SourceLocation::CurrentIfDebug(),
            ));
        }
        let mut tuple = Tagged_Tuple2::new();
        if TryCast_Tuple2_Object_Tagged(maybe_value, &raw mut tuple) {
            return Tagged_Union_TheHole_StringSet::new_StringSet(Cast_StringSet_Object_Tagged(
                Tuple2::value2(tuple.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ));
        }
        rt::check!(IsStringSet(maybe_value), V8_Fatal, c"IsStringSet(maybe_value)");
        Tagged_Union_TheHole_StringSet::new_StringSet(Cast_StringSet_Object_Tagged(
            maybe_value,
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

pub unsafe fn DefaultWasmAsyncResolvePromiseCallback(
    isolate: *mut crate::include::v8_isolate::Isolate,
    context: Local_Context,
    resolver: Local_Resolver,
    result: Local_Value,
    success: WasmAsyncSuccess,
) {
    let mut microtasks_scope = rt::room!(MicrotasksScope);
    MicrotasksScope::ctor(&raw mut microtasks_scope, context, MicrotasksScope::kDoNotRunMicrotasks);
    let _microtasks_scope = rt::guard(&raw mut microtasks_scope);
    let ret_: Maybe_bool = if success == wasm_async_success::kSuccess {
        Promise_Resolver::Resolve(Local_Resolver::op_arrow(&raw const resolver), context, result)
    } else {
        Promise_Resolver::Reject(Local_Resolver::op_arrow(&raw const resolver), context, result)
    };
    rt::check!(
        if ret_.IsJust() {
            Maybe_bool::FromJust_const(&raw const ret_)
        } else {
            crate::include::v8_isolate::Isolate::IsExecutionTerminating(isolate)
        },
        V8_Fatal,
        c"ret.IsJust() ? ret.FromJust() : isolate->IsExecutionTerminating()"
    );
}

impl Isolate {
    pub unsafe fn InitializeBuiltinJSDispatchTable(this: *mut Self) {
        let jdt: *mut JSDispatchTable = Self::js_dispatch_table(this);
        // For static dispatch handles we need:
        // 1. Builtins be shared across isolates.
        // 2. Predictable handles in the dispatch table's r/o segment.
        let mut last_handle: JSDispatchHandle = kNullJSDispatchHandle;
        let _unseal_scope =
            rt::scoped(SegmentedTableBase_UnsealReadOnlySegmentScope::new(&raw mut (*jdt).base.base.base));
        let mut idx: JSBuiltinDispatchHandleRoot_Idx = JSBuiltinDispatchHandleRoot::kFirst;
        while (idx as i32) < JSBuiltinDispatchHandleRoot::kCount as i32 {
            let builtin = JSBuiltinDispatchHandleRoot::to_builtin(idx);
            let mut code = Builtins::code(&raw mut (*this).builtins_, builtin);
            if Code::is_disabled_builtin(code.op_arrow()) {
                // Initialize preallocated entry for disabled builtin with kIllegal
                // builtin's Code to ensure that the actual builtin's code can't be
                // called by reusing the dispatch table handle.
                code = Builtins::code(&raw mut (*this).builtins_, builtin::Illegal);
            }
            // TODO(olivf, 40931165): It might be more robust to get the static
            // parameter count of this builtin.
            let parameter_count = Code::parameter_count(code.op_arrow()) as i32;
            let handle = JSDispatchTable::AllocateAndInitializeEntry(
                jdt,
                Heap::read_only_js_dispatch_table_space(Self::heap(this)),
                parameter_count as u16,
                code,
            );
            last_handle = handle;
            let _cmp = CmpEQImpl_1908(handle, JSDispatchTable::GetStaticHandleForReadOnlySegmentEntry(idx as i32));
            rt::check!(_cmp, V8_Fatal, c"handle == JSDispatchTable::GetStaticHandleForReadOnlySegmentEntry(idx)");
            idx = (idx as i32).wrapping_add(1) as JSBuiltinDispatchHandleRoot_Idx;
        }
    }

    pub unsafe fn PrintNumberStringCacheStats(this: *mut Self, comment: *const i8, final_summary: bool) {
        let write_barriers = StatsCounter::Get(Counters::write_barriers(Self::counters(this))) as u32;
        let number_string_cache_smi_probes =
            StatsCounter::Get(Counters::number_string_cache_smi_probes(Self::counters(this))) as u32;
        let number_string_cache_smi_misses =
            StatsCounter::Get(Counters::number_string_cache_smi_misses(Self::counters(this))) as u32;
        let number_string_cache_double_probes =
            StatsCounter::Get(Counters::number_string_cache_double_probes(Self::counters(this))) as u32;
        let number_string_cache_double_misses =
            StatsCounter::Get(Counters::number_string_cache_double_misses(Self::counters(this))) as u32;
        PrintF(c"=== NumberToString cache usage stats (%s):\n".as_ptr(), rt::va!(comment));
        if final_summary && write_barriers == 0 {
            // If write barriers count is zero, then it's most likely because
            // builtins are compiled without --native-code-counters.
            PrintF(
                c"=== WARNING: empty stats! Ensure gn args contain: `v8_enable_snapshot_native_code_counters = true`\n"
                    .as_ptr(),
                rt::va!(),
            );
        }
        let smi_miss_rate: f64 = if number_string_cache_smi_probes != 0 {
            number_string_cache_smi_misses as f64 / number_string_cache_smi_probes as f64
        } else {
            0.0
        };
        let double_miss_rate: f64 = if number_string_cache_double_probes != 0 {
            number_string_cache_double_misses as f64 / number_string_cache_double_probes as f64
        } else {
            0.0
        };
        PrintF(
            c"=== SmiStringCache miss rate:    %.6f (%d / %d)\n".as_ptr(),
            rt::va!(smi_miss_rate, number_string_cache_smi_misses, number_string_cache_smi_probes),
        );
        PrintF(
            c"=== DoubleStringCache miss rate: %.6f (%d / %d)\n".as_ptr(),
            rt::va!(double_miss_rate, number_string_cache_double_misses, number_string_cache_double_probes),
        );
        let smi_string_cache_capacity =
            SmiStringCache::capacity(Factory::smi_string_cache(Self::factory(this)).op_arrow().op_arrow());
        let smi_string_used_entries =
            SmiStringCache::GetUsedEntriesCount(Factory::smi_string_cache(Self::factory(this)).op_arrow().op_arrow());
        let double_string_cache_capacity =
            DoubleStringCache::capacity(Factory::double_string_cache(Self::factory(this)).op_arrow().op_arrow());
        let double_string_used_entries = DoubleStringCache::GetUsedEntriesCount(
            Factory::double_string_cache(Self::factory(this)).op_arrow().op_arrow(),
        );
        let smi_cache_utilization_rate: f64 = smi_string_used_entries as f64 / smi_string_cache_capacity as f64;
        let double_cache_utilization_rate: f64 =
            double_string_used_entries as f64 / double_string_cache_capacity as f64;
        PrintF(
            c"=== SmiStringCache utilization:    %.6f (%d / %d)\n".as_ptr(),
            rt::va!(smi_cache_utilization_rate, smi_string_used_entries, smi_string_cache_capacity),
        );
        PrintF(
            c"=== DoubleStringCache utilization: %.6f (%d / %d)\n".as_ptr(),
            rt::va!(double_cache_utilization_rate, double_string_used_entries, double_string_cache_capacity),
        );
        if final_summary {
            PrintF(
                c"=== --smi-string-cache-size=%d\n".as_ptr(),
                rt::va!((*v8_flags.p()).smi_string_cache_size.value()),
            );
            PrintF(
                c"=== --double-string-cache-size=%d\n".as_ptr(),
                rt::va!((*v8_flags.p()).double_string_cache_size.value()),
            );
        }
        PrintF(c"\n".as_ptr(), rt::va!());
    }

    pub unsafe fn MarkContextSlotNotAssignedIsUnreliable(this: *mut Self) {
        if Self::is_context_slot_not_assigned_unreliable(this) {
            return;
        }
        __atomic_base_bool_0::store(
            &raw mut (*this).context_slot_not_assigned_is_unreliable_.base,
            true,
            memory_order_relaxed,
        );
        // Abort any in-flight concurrent compilations that may have relied on
        // kNotAssigned and deoptimize existing optimized code.
        Self::AbortConcurrentOptimization(this, blocking_behavior::kBlock);
        Deoptimizer::DeoptimizeAll(this);
    }
}

pub unsafe fn DefaultWasmAsyncResolvePromiseCallback_plain(
    p0: *mut crate::include::v8_isolate::Isolate,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: WasmAsyncSuccess,
) {
    DefaultWasmAsyncResolvePromiseCallback(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate {
    // This class contains a collection of data accessible from both C++ runtime
    // and compiled code (including assembly stubs, builtins, interpreter bytecode
    // handlers and optimized code).
    pub isolate_data_: IsolateData,
    // Set to true if this isolate is used as main isolate with a shared space.
    pub is_shared_space_isolate_: bool,
    pub isolate_group_: *mut IsolateGroup,
    pub heap_: Heap,
    pub read_only_heap_: *mut ReadOnlyHeap,
    // These are guaranteed empty when !OwnsStringTables().
    pub string_table_: unique_ptr_StringTable,
    pub string_forwarding_table_: unique_ptr_StringForwardingTable,
    pub id_: i32,
    pub entry_stack_: atomic_EntryStackItem_ptr,
    pub stack_trace_nesting_level_: i32,
    pub was_locker_ever_used_: atomic_bool,
    pub incomplete_message_: *mut StringStream,
    pub bootstrapper_: *mut Bootstrapper,
    pub tiering_manager_: *mut TieringManager,
    pub compilation_cache_: *mut CompilationCache,
    pub async_counters_: shared_ptr_Counters,
    pub break_access_: RecursiveMutex,
    pub feedback_vector_access_: Mutex,
    pub internalized_string_access_: Mutex,
    pub full_transition_array_access_: Mutex,
    pub shared_function_info_access_: Mutex,
    pub map_updater_access_: Mutex,
    pub boilerplate_migration_access_: Mutex,
    pub v8_file_logger_: *mut V8FileLogger,
    pub load_stub_cache_: *mut StubCache,
    pub store_stub_cache_: *mut StubCache,
    pub define_own_stub_cache_: *mut StubCache,
    pub has_stub_cache_: *mut StubCache,
    pub current_deoptimizer_: *mut Deoptimizer,
    pub deoptimizer_lazy_throw_: bool,
    pub materialized_object_store_: *mut MaterializedObjectStore,
    pub capture_stack_trace_for_uncaught_exceptions_: bool,
    pub stack_trace_for_uncaught_exceptions_frame_limit_: i32,
    pub stack_trace_for_uncaught_exceptions_options_: StackTrace_StackTraceOptions,
    pub descriptor_lookup_cache_: *mut DescriptorLookupCache,
    pub unicode_cache_: *mut UnicodeCache,
    pub allocator_: *mut AccountingAllocator,
    pub inner_pointer_to_code_cache_: *mut InnerPointerToCodeCache,
    pub global_handles_: *mut GlobalHandles,
    pub traced_handles_: TracedHandles,
    pub eternal_handles_: *mut EternalHandles,
    pub thread_manager_: *mut ThreadManager,
    pub bigint_processor_: *mut Processor,
    pub runtime_state_: RuntimeState,
    pub builtins_: Builtins,
    pub builtins_effects_analyzer_: *mut BuiltinsEffectsAnalyzer,
    pub setup_delegate_: *mut SetupIsolateDelegate,
    pub num_active_deserializers_: atomic_i32,
    pub regexp_stack_: *mut crate::src::regexp::regexp_stack::Stack,
    pub regexp_indices_: vector_i32,
    // Necessary in order to avoid memory leaks in the presence of
    // TerminateExecution exceptions.
    pub active_dynamic_regexp_result_vectors_: unordered_set_i32_ptr,
    pub date_cache_: *mut DateCache,
    pub random_number_generator_: *mut RandomNumberGenerator,
    pub fuzzer_rng_: *mut RandomNumberGenerator,
    pub release_cpp_heap_callback_: Option<unsafe fn(usize)>,
    pub promise_hook_: Option<unsafe fn(PromiseHookType, usize, usize)>,
    pub host_import_module_dynamically_callback_:
        Option<unsafe fn(usize, usize, usize, usize, usize) -> MaybeLocal_Promise>,
    pub host_import_module_with_phase_dynamically_callback_:
        Option<unsafe fn(usize, usize, usize, usize, ModuleImportPhase, usize) -> MaybeLocal_Promise>,
    pub code_coverage_mode_: atomic_CoverageMode,
    pub battery_saver_mode_enabled_: atomic_bool,
    pub memory_saver_mode_enabled_: atomic_bool,
    pub context_slot_not_assigned_is_unreliable_: atomic_bool,
    pub host_initialize_import_meta_object_callback_: Option<unsafe fn(usize, usize, usize)>,
    pub host_create_shadow_realm_context_callback_: Option<unsafe fn(usize) -> MaybeLocal_Context>,
    pub default_locale_: string,
    pub icu_object_cache_: [Isolate_ICUObjectCacheEntry; 5],
    // Whether the isolate has been created for snapshotting.
    pub serializer_enabled_: bool,
    // True if fatal error has been signaled for this isolate.
    pub has_fatal_error_: bool,
    // True if this isolate was initialized from a snapshot.
    pub initialized_from_snapshot_: bool,
    // True if short builtin calls optimization is enabled.
    pub is_short_builtin_calls_enabled_: bool,
    // The isolate current's priority. This flag is used to prioritize
    // between memory usage and latency.
    pub priority_: atomic_Priority,
    // Indicates whether the isolate owns shareable data.
    // Only false for client isolates attached to a shared isolate.
    pub owns_shareable_data_: bool,
    pub log_object_relocation_: bool,
    // Base address of the pointer compression cage containing external code
    // space, when external code space is enabled.
    pub code_cage_base_: usize,
    // Time stamp at initialization.
    pub time_millis_at_init_: f64,
    pub debug_: *mut Debug,
    pub logger_: *mut Logger,
    pub ast_string_constants_: *const AstStringConstants,
    pub interpreter_: *mut Interpreter,
    pub compiler_cache_: *mut PerIsolateCompilerCache,
    // The following zone is for compiler-related objects that should live
    // through all compilations (and thus all JSHeapBroker instances).
    pub compiler_zone_: *mut Zone,
    pub lazy_compile_dispatcher_: unique_ptr_LazyCompileDispatcher,
    pub baseline_batch_compiler_: *mut BaselineBatchCompiler,
    pub maglev_concurrent_dispatcher_: *mut MaglevConcurrentDispatcher,
    pub api_interrupts_queue_: queue_pair_fn_void_ptr,
    pub api_interrupt_depth_: i32,
    pub exception_behavior_: Option<unsafe fn(*const i8, *const i8)>,
    pub oom_behavior_: Option<unsafe fn(*const i8, *const OOMDetails, *mut rt::c_void)>,
    pub oom_callback_data_: *mut rt::c_void,
    pub event_logger_: Option<unsafe fn(*const i8, i32)>,
    pub modify_code_gen_callback_: Option<unsafe fn(usize, usize, bool) -> ModifyCodeGenerationFromStringsResult>,
    pub dynamic_script_callback_: Option<unsafe fn(usize, i32)>,
    pub allow_wasm_code_gen_callback_: Option<unsafe fn(usize, usize) -> bool>,
    pub wasm_module_callback_: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, usize) -> bool>,
    pub deprecated_wasm_module_callback_: Option<unsafe fn(*const FunctionCallbackInfo_Value) -> bool>,
    pub wasm_instance_callback_: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, usize) -> bool>,
    pub deprecated_wasm_instance_callback_: Option<unsafe fn(*const FunctionCallbackInfo_Value) -> bool>,
    pub sharedarraybuffer_constructor_enabled_callback_: Option<unsafe fn(usize) -> bool>,
    pub wasm_streaming_callback_: Option<unsafe fn(*const FunctionCallbackInfo_Value)>,
    pub wasm_async_resolve_promise_callback_:
        Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, usize, usize, usize, WasmAsyncSuccess)>,
    pub wasm_load_source_map_callback_:
        Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, *const i8) -> Local_String_>,
    pub wasm_custom_descriptors_enabled_callback_: Option<unsafe fn(usize) -> bool>,
    pub is_js_api_wrapper_native_error_callback_:
        Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, usize) -> bool>,
    pub array_buffer_detach_callback_: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, usize)>,
    pub relocatable_top_: *mut Relocatable,
    pub string_stream_debug_object_cache_: *mut vector_Handle_HeapObject,
    pub string_stream_current_security_token_: Tagged_Object,
    pub api_external_references_: *const isize,
    pub external_reference_map_: *mut AddressToIndexHashMap,
    pub root_index_map_: *mut HeapObjectToIndexHashMap,
    pub code_tracer_: *mut CodeTracer,
    pub promise_reject_callback_: Option<unsafe fn(PromiseRejectMessage)>,
    pub exception_propagation_callback_: Option<unsafe fn(ExceptionPropagationMessage)>,
    pub snapshot_blob_: *const StartupData,
    pub code_and_metadata_size_: i32,
    pub bytecode_and_metadata_size_: i32,
    pub external_script_source_size_: i32,
    pub num_cpu_profilers_: usize,
    pub formatting_stack_trace_: bool,
    pub disable_bytecode_flushing_: bool,
    pub last_console_context_id_: i32,
    pub inspector_: *mut V8Inspector,
    pub node_observer_: *mut NodeObserver,
    pub javascript_execution_assert_: bool,
    pub javascript_execution_throws_: bool,
    pub javascript_execution_dump_: bool,
    pub javascript_execution_counter_: u32,
    pub deoptimization_assert_: bool,
    pub compilation_assert_: bool,
    pub no_exception_assert_: bool,
    pub js_object_modification_assert_: bool,
    pub allow_side_effects_in_interrupt_handler_: bool,
    pub wasm_switch_to_the_central_stack_counter_: u32,
    pub jsregexp_static_offsets_vector_: [i32; 128],
    pub bad_char_shift_table_: [i32; 256],
    pub good_suffix_shift_table_: [i32; 251],
    pub suffix_table_: [i32; 251],
    pub default_microtask_queue_: BasicPersistent_MicrotaskQueue_8722,
    // This list is used for visiting Microtask objects within live
    // microtask queues during atomic pause.
    pub microtask_queues_: vector_fc75,
    pub detailed_source_positions_for_profiling_: bool,
    pub preprocessing_exception_: bool,
    pub optimizing_compile_dispatcher_: *mut OptimizingCompileDispatcher,
    pub persistent_handles_list_: unique_ptr_PersistentHandlesList,
    pub force_slow_path_: bool,
    // Certain objects may be allocated in RO space if suitable for the snapshot.
    pub enable_ro_allocation_for_snapshot_: bool,
    pub initialized_: bool,
    pub jitless_: bool,
    pub next_optimization_id_: atomic_i32,
    pub next_unique_sfi_id_: atomic_u32,
    pub next_module_async_evaluation_ordinal_: u32,
    // Vector of callbacks before a Call starts execution.
    pub before_call_entered_callbacks_: vector_fn,
    // Vector of callbacks when a Call completes.
    pub call_completed_callbacks_: vector_fn,
    pub use_counter_callback_: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, Isolate_UseCounterFeature)>,
    pub turbo_statistics_: shared_ptr_CompilationStatistics,
    pub maglev_statistics_: shared_ptr_CompilationStatistics,
    pub metrics_recorder_: __Cr_shared_ptr_Recorder_807f7,
    pub last_recorder_context_id_: usize,
    pub recorder_context_id_map_: unordered_map_usize_Global_Context,
    pub last_long_task_stats_counter_: usize,
    pub long_task_stats_: LongTaskStats,
    pub startup_object_cache_: vector_Tagged_Object,
    // When sharing data among Isolates (e.g. v8_flags.shared_string_table), only
    // the shared Isolate populates this and client Isolates reference that copy.
    //
    // Otherwise this is populated for all Isolates.
    pub shared_heap_object_cache_: vector_Tagged_Object,
    // Used during builtins compilation to build the builtins constants table,
    // which is stored on the root list prior to serialization.
    pub builtins_constants_table_builder_: *mut BuiltinsConstantsTableBuilder,
    pub embedded_blob_code_: *const u8,
    pub embedded_blob_code_size_: u32,
    pub embedded_blob_data_: *const u8,
    pub embedded_blob_data_size_: u32,
    pub array_buffer_allocator_: *mut ArrayBuffer_Allocator,
    pub array_buffer_allocator_shared_: __Cr_shared_ptr_Allocator_b4011,
    pub array_buffer_max_size_: usize,
    pub task_runner_: shared_ptr_TaskRunner,
    pub futex_wait_list_node_: FutexWaitListNode,
    pub cancelable_task_manager_: *mut CancelableTaskManager,
    pub console_delegate_: BasicPersistent_ConsoleDelegate_0828,
    pub async_event_delegate_: *mut AsyncEventDelegate,
    pub promise_hook_flags_: u32,
    pub current_async_task_id_: u32,
    pub main_thread_local_isolate_: unique_ptr_LocalIsolate,
    pub abort_on_uncaught_exception_callback_: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate) -> bool>,
    pub allow_atomics_wait_: bool,
    pub managed_ptr_destructors_mutex_: Mutex,
    pub managed_ptr_destructors_head_: *mut ManagedPtrDestructor,
    // This is only maintained by the shared-space isolate, otherwise it is
    // always null.
    pub shared_managed_ptr_destructors_head_: *mut ManagedPtrDestructor,
    pub elements_deletion_counter_: usize,
    pub tracing_cpu_profiler_: unique_ptr_TracingCpuProfilerImpl,
    pub embedded_file_writer_: *mut EmbeddedFileWriterInterface,
    pub prepare_stack_trace_callback_: Option<unsafe fn(usize, usize, usize) -> MaybeLocal_Value>,
    // TODO(kenton@cloudflare.com): This mutex can be removed if
    // thread_data_table_ is always accessed under the isolate lock. I do not
    // know if this is the case, so I'm preserving it for now.
    pub thread_data_table_mutex_: Mutex,
    pub thread_data_table_: Isolate_ThreadDataTable,
    // Stores the isolate containing the shared space.
    pub shared_space_isolate_: optional_Isolate_ptr,
    // Stores the external pointer table space for the shared external pointer
    // table.
    pub shared_external_pointer_space_: *mut ExternalPointerTable_Space,
    // Stores the trusted pointer table space for the shared trusted pointer
    // table.
    pub shared_trusted_pointer_space_: *mut ExternalEntityTable_cae5_Space,
    // Client isolates list managed by GlobalSafepoint.
    pub global_safepoint_prev_client_isolate_: *mut Isolate,
    pub global_safepoint_next_client_isolate_: *mut Isolate,
    // A signal-safe vector of heap pages containing code. Used with the
    // v8::Unwinder API.
    pub code_pages_: atomic_vector_MemoryRange_ptr,
    pub code_pages_buffer1_: vector_MemoryRange,
    pub code_pages_buffer2_: vector_MemoryRange,
    // The mutex only guards adding pages, the retrieval is signal safe.
    pub code_pages_mutex_: Mutex,
    // Stack size set with ResourceConstraints or Isolate::SetStackLimit, in
    // bytes. This is initialized with value of --stack-size.
    pub stack_size_: usize,
    pub wasm_shared_canonical_types_mutex_: Mutex,
    pub wasm_code_look_up_cache_: *mut WasmCodeLookupCache,
    pub wasm_stacks_: vector_unique_ptr_StackMemory,
    pub wasm_orphaned_handle_: *mut WasmOrphanedGlobalHandle,
    pub stack_pool_: StackPool,
    pub allocate_crash_key_string_callback_: __Cr_function_fn_ab8d8,
    pub set_crash_key_string_callback_: __Cr_function_fn_52fc4,
    pub wasm_revec_verifier_for_test_: *mut WasmRevecVerifier,
    pub is_frozen_: bool,
}

// A thread has a PerIsolateThreadData instance for each isolate that it has
// entered. That instance is allocated when the isolate is initially entered
// and reused on subsequent entries.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate_PerIsolateThreadData {
    pub isolate_: *mut Isolate,
    pub thread_id_: ThreadId,
    pub stack_limit_: usize,
    pub thread_state_: *mut ThreadState,
}

impl Isolate_PerIsolateThreadData {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, thread_id: ThreadId) -> Self {
        Self {
            isolate_: isolate,
            thread_id_: thread_id,
            stack_limit_: 0,
            thread_state_: std::ptr::null_mut::<ThreadState>(),
        }
    }

    #[inline]
    pub unsafe fn thread_id(this: *const Self) -> ThreadId { (*this).thread_id_ }

    #[inline]
    pub unsafe fn set_stack_limit(this: *mut Self, v: usize) { (*this).stack_limit_ = v; }

    #[inline]
    pub unsafe fn stack_limit(this: *const Self) -> usize { (*this).stack_limit_ }

    #[inline]
    pub unsafe fn set_thread_state(this: *mut Self, v: *mut ThreadState) { (*this).thread_state_ = v; }

    #[inline]
    pub unsafe fn thread_state(this: *const Self) -> *mut ThreadState { (*this).thread_state_ }
}

// Used for walking the promise tree for catch prediction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate_PromiseHandler {
    pub function_info: Tagged_SharedFunctionInfo,
    pub async_: bool,
}

impl Isolate {
    #[inline(always)]
    pub unsafe fn TryGetCurrent() -> *mut Self { *g_current_isolate_.p() }

    #[inline(always)]
    pub unsafe fn Current() -> *mut Self {
        let isolate = Self::TryGetCurrent();
        isolate
    }

    // True if at least one thread Enter'ed this isolate.
    #[inline]
    pub unsafe fn IsInUse(this: *mut Self) -> bool {
        !__atomic_base_EntryStackItem_ptr_0::to_EntryStackItem_ptr(&raw const (*this).entry_stack_.base).is_null()
    }

    // Mutex for serializing access to break control structures.
    #[inline]
    pub unsafe fn break_access(this: *mut Self) -> *mut RecursiveMutex { &raw mut (*this).break_access_ }

    // Shared mutex for allowing thread-safe concurrent reads of FeedbackVectors.
    #[inline]
    pub unsafe fn feedback_vector_access(this: *mut Self) -> *mut Mutex { &raw mut (*this).feedback_vector_access_ }

    // Shared mutex for allowing thread-safe concurrent reads of
    // InternalizedStrings.
    #[inline]
    pub unsafe fn internalized_string_access(this: *mut Self) -> *mut Mutex {
        &raw mut (*this).internalized_string_access_
    }

    // Shared mutex for allowing thread-safe concurrent reads of TransitionArrays
    // of kind kFullTransitionArray.
    #[inline]
    pub unsafe fn full_transition_array_access(this: *mut Self) -> *mut Mutex {
        &raw mut (*this).full_transition_array_access_
    }

    // Shared mutex for allowing thread-safe concurrent reads of
    // SharedFunctionInfos.
    #[inline]
    pub unsafe fn shared_function_info_access(this: *mut Self) -> *mut Mutex {
        &raw mut (*this).shared_function_info_access_
    }

    // Protects (most) map update operations, see also MapUpdater.
    #[inline]
    pub unsafe fn map_updater_access(this: *mut Self) -> *mut Mutex { &raw mut (*this).map_updater_access_ }

    // Protects JSObject boilerplate migrations (i.e. calls to MigrateInstance on
    // boilerplate objects; elements kind transitions are *not* protected).
    // Note this lock interacts with `map_updater_access` as follows
    //
    // - boilerplate migrations may trigger map updates.
    // - if so, `boilerplate_migration_access` is locked before
    //   `map_updater_access`.
    // - backgrounds threads must use the same lock order to avoid deadlocks.
    #[inline]
    pub unsafe fn boilerplate_migration_access(this: *mut Self) -> *mut Mutex {
        &raw mut (*this).boilerplate_migration_access_
    }

    #[inline]
    pub unsafe fn wasm_shared_canonical_types_mutex(this: *mut Self) -> *mut Mutex {
        &raw mut (*this).wasm_shared_canonical_types_mutex_
    }

    #[inline]
    pub unsafe fn read_only_artifacts(this: *const Self) -> *mut ReadOnlyArtifacts {
        let artifacts = IsolateGroup::read_only_artifacts(Self::isolate_group(this));
        artifacts
    }

    // The isolate's string table.
    #[inline]
    pub unsafe fn string_table(this: *const Self) -> *mut StringTable {
        if Self::OwnsStringTables(this) {
            (*this).string_table_.get()
        } else {
            (*Self::shared_space_isolate(this)).string_table_.get()
        }
    }

    #[inline]
    pub unsafe fn string_forwarding_table(this: *const Self) -> *mut StringForwardingTable {
        if Self::OwnsStringTables(this) {
            (*this).string_forwarding_table_.get()
        } else {
            (*Self::shared_space_isolate(this)).string_forwarding_table_.get()
        }
    }

    // Access to top context (where the current function object was created).
    #[inline]
    pub unsafe fn context(this: *const Self) -> Tagged_Context { (*Self::thread_local_top_const(this)).context_ }

    #[inline]
    pub unsafe fn context_address(this: *mut Self) -> *mut Tagged_Context {
        &raw mut (*Self::thread_local_top(this)).context_
    }

    // The "topmost script-having execution context" from the Web IDL spec
    // (i.e. the context of the topmost user JavaScript code, see
    // https://html.spec.whatwg.org/multipage/webappapis.html#topmost-script-having-execution-context)
    // if known or Context::kNoContext otherwise.
    #[inline]
    pub unsafe fn topmost_script_having_context(this: *const Self) -> Tagged_Context {
        (*Self::thread_local_top_const(this)).topmost_script_having_context_
    }

    #[inline]
    pub unsafe fn topmost_script_having_context_address(this: *mut Self) -> *mut Tagged_Context {
        &raw mut (*Self::thread_local_top(this)).topmost_script_having_context_
    }

    #[inline]
    pub unsafe fn set_last_entered_context(this: *mut Self, value: Tagged_NativeContext) {
        (*Self::thread_local_top(this)).last_entered_context_ = value;
    }

    // Access to current thread id.
    #[inline]
    pub unsafe fn set_thread_id(this: *mut Self, id: ThreadId) {
        __atomic_base_ThreadId_0::store(
            &raw mut (*Self::thread_local_top(this)).thread_id_.base,
            id,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn thread_id(this: *const Self) -> ThreadId {
        __atomic_base_ThreadId_0::load(
            &raw const (*Self::thread_local_top_const(this)).thread_id_.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn try_catch_handler(this: *mut Self) -> *mut TryCatch {
        (*Self::thread_local_top(this)).try_catch_handler_
    }

    #[inline]
    pub unsafe fn exception_address(this: *mut Self) -> *mut Tagged_Object {
        &raw mut (*Self::thread_local_top(this)).exception_
    }

    #[inline]
    pub unsafe fn pending_message_address(this: *mut Self) -> *mut Tagged_Object {
        &raw mut (*Self::thread_local_top(this)).pending_message_
    }
}

pub type Isolate_ExceptionHandlerType = i32;
pub mod isolate_exception_handler_type {
    pub const kJavaScriptHandler: i32 = 0;
    pub const kExternalTryCatch: i32 = 1;
    pub const kNone: i32 = 2;
}

impl Isolate {
    // JS execution stack (see frames.h).
    #[inline]
    pub unsafe fn c_entry_fp(thread: *mut ThreadLocalTop) -> usize { (*thread).c_entry_fp_ }

    #[inline]
    pub unsafe fn handler(thread: *mut ThreadLocalTop) -> usize { (*thread).handler_ }

    #[inline]
    pub unsafe fn c_function(this: *mut Self) -> usize { (*Self::thread_local_top(this)).c_function_ }

    #[inline]
    pub unsafe fn c_entry_fp_address(this: *mut Self) -> *mut usize {
        &raw mut (*Self::thread_local_top(this)).c_entry_fp_
    }

    // Count the number of active deserializers. This is necessary for:
    // - This is needed as the verifier currently doesn't support verifying
    //   objects which are partially deserialized.
    // - The snapshot generator being invoked on GC can trigger DCHECKs where the
    //   graph is not yet consistent.
    //
    // TODO(leszeks): Make the verifier a bit more deserialization compatible.
    #[inline]
    pub unsafe fn RegisterDeserializerStarted(this: *mut Self) {
        __atomic_base_i32_1::op_inc(&raw mut (*this).num_active_deserializers_.base);
    }

    #[inline]
    pub unsafe fn RegisterDeserializerFinished(this: *mut Self) {
        let _cmp = CmpGEImpl_i32_i32(__atomic_base_i32_1::op_dec(&raw mut (*this).num_active_deserializers_.base), 0);
        rt::check!(_cmp, V8_Fatal, c"--num_active_deserializers_ >= 0");
    }

    #[inline]
    pub unsafe fn has_active_deserializer(this: *const Self) -> bool {
        __atomic_base_i32_0::load(&raw const (*this).num_active_deserializers_.base.base, memory_order_acquire) > 0
    }

    // Bottom JS entry.
    #[inline]
    pub unsafe fn js_entry_sp(this: *mut Self) -> usize { (*Self::thread_local_top(this)).js_entry_sp_ }

    #[inline]
    pub unsafe fn js_entry_sp_address(this: *mut Self) -> *mut usize {
        &raw mut (*Self::thread_local_top(this)).js_entry_sp_
    }

    #[inline]
    pub unsafe fn ArchiveSpacePerThread() -> i32 { size_of::<ThreadLocalTop>() as i32 }

    #[inline]
    pub unsafe fn FreeThreadResources(this: *mut Self) { ThreadLocalTop::Free(Self::thread_local_top(this)); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate_ExceptionScope {
    pub isolate_: *mut Isolate,
    pub exception_: Handle_Object,
}

impl rt::Destroy for Isolate_ExceptionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Isolate_ExceptionScope) { Isolate_ExceptionScope::dtor(this) }
}

pub type Isolate_PrintStackMode = u32;
impl Isolate {
    pub const kPrintStackConcise: Isolate_PrintStackMode = 0;
    pub const kPrintStackVerbose: Isolate_PrintStackMode = 1;

    #[inline]
    pub unsafe fn FatalProcessOutOfHeapMemory(this: *mut Self, location: *const i8) {
        Heap::FatalProcessOutOfMemory(Self::heap(this), location)
    }

    #[inline]
    pub unsafe fn set_console_delegate(this: *mut Self, delegate: *mut ConsoleDelegate) {
        BasicPersistent_ConsoleDelegate_0828::op_assign(&raw mut (*this).console_delegate_, delegate);
    }

    #[inline]
    pub unsafe fn console_delegate(this: *mut Self) -> *mut ConsoleDelegate {
        BasicPersistent_ConsoleDelegate_0828::Get(&raw const (*this).console_delegate_)
    }

    #[inline]
    pub unsafe fn set_async_event_delegate(this: *mut Self, delegate: *mut AsyncEventDelegate) {
        (*this).async_event_delegate_ = delegate;
        Self::PromiseHookStateUpdated(this);
    }

    #[inline]
    pub unsafe fn microtask_queues(this: *const Self) -> *const vector_fc75 { &raw const (*this).microtask_queues_ }
}

// Tries to predict whether an exception will be caught. Note that this can
// only produce an estimate, because it is undecidable whether a finally
// clause will consume or re-throw an exception.
pub type Isolate_CatchType = u32;
impl Isolate {
    pub const NOT_CAUGHT: Isolate_CatchType = 0;
    pub const CAUGHT_BY_JAVASCRIPT: Isolate_CatchType = 1;
    pub const CAUGHT_BY_EXTERNAL: Isolate_CatchType = 2;
    pub const CAUGHT_BY_PROMISE: Isolate_CatchType = 3;
    pub const CAUGHT_BY_ASYNC_AWAIT: Isolate_CatchType = 4;

    #[inline]
    pub unsafe fn is_executing_api_interrupt(this: *const Self) -> bool { (*this).api_interrupt_depth_ > 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate_PauseApiInterruptScopeForTesting {
    pub isolate_: *mut Isolate,
    pub saved_depth_: i32,
}

impl rt::Destroy for Isolate_PauseApiInterruptScopeForTesting {
    #[inline(always)]
    unsafe fn destroy(this: *mut Isolate_PauseApiInterruptScopeForTesting) {
        Isolate_PauseApiInterruptScopeForTesting::dtor(this)
    }
}

impl Isolate_PauseApiInterruptScopeForTesting {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let this = Self { isolate_: isolate, saved_depth_: (*isolate).api_interrupt_depth_ };
        (*this.isolate_).api_interrupt_depth_ = 0;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { (*(*this).isolate_).api_interrupt_depth_ = (*this).saved_depth_; }
}

impl Isolate {
    pub const kUC16AlphabetSize: i32 = 256;

    pub const kBMMaxShift: i32 = 250;

    #[inline]
    pub unsafe fn allow_side_effects_in_interrupt_handler(this: *const Self) -> bool {
        (*this).allow_side_effects_in_interrupt_handler_
    }

    #[inline]
    pub unsafe fn allow_wasm_code_gen_callback(this: *const Self) -> Option<unsafe fn(usize, usize) -> bool> {
        (*this).allow_wasm_code_gen_callback_
    }

    #[inline]
    pub unsafe fn api_external_references(this: *const Self) -> *const isize { (*this).api_external_references_ }

    #[inline]
    pub unsafe fn array_buffer_detach_callback(
        this: *const Self,
    ) -> Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, usize)> {
        (*this).array_buffer_detach_callback_
    }

    #[inline]
    pub unsafe fn bytecode_and_metadata_size(this: *const Self) -> i32 { (*this).bytecode_and_metadata_size_ }

    #[inline]
    pub unsafe fn code_and_metadata_size(this: *const Self) -> i32 { (*this).code_and_metadata_size_ }

    #[inline]
    pub unsafe fn code_tracer(this: *const Self) -> *mut CodeTracer { (*this).code_tracer_ }

    #[inline]
    pub unsafe fn compilation_assert(this: *const Self) -> bool { (*this).compilation_assert_ }

    #[inline]
    pub unsafe fn deoptimization_assert(this: *const Self) -> bool { (*this).deoptimization_assert_ }

    #[inline]
    pub unsafe fn deprecated_wasm_instance_callback(
        this: *const Self,
    ) -> Option<unsafe fn(*const FunctionCallbackInfo_Value) -> bool> {
        (*this).deprecated_wasm_instance_callback_
    }

    #[inline]
    pub unsafe fn deprecated_wasm_module_callback(
        this: *const Self,
    ) -> Option<unsafe fn(*const FunctionCallbackInfo_Value) -> bool> {
        (*this).deprecated_wasm_module_callback_
    }

    #[inline]
    pub unsafe fn disable_bytecode_flushing(this: *const Self) -> bool { (*this).disable_bytecode_flushing_ }

    #[inline]
    pub unsafe fn dynamic_script_callback(this: *const Self) -> Option<unsafe fn(usize, i32)> {
        (*this).dynamic_script_callback_
    }

    #[inline]
    pub unsafe fn event_logger(this: *const Self) -> Option<unsafe fn(*const i8, i32)> { (*this).event_logger_ }

    #[inline]
    pub unsafe fn exception_behavior(this: *const Self) -> Option<unsafe fn(*const i8, *const i8)> {
        (*this).exception_behavior_
    }

    #[inline]
    pub unsafe fn external_reference_map(this: *const Self) -> *mut AddressToIndexHashMap {
        (*this).external_reference_map_
    }

    #[inline]
    pub unsafe fn external_script_source_size(this: *const Self) -> i32 { (*this).external_script_source_size_ }

    #[inline]
    pub unsafe fn formatting_stack_trace(this: *const Self) -> bool { (*this).formatting_stack_trace_ }

    #[inline]
    pub unsafe fn inspector(this: *const Self) -> *mut V8Inspector { (*this).inspector_ }

    #[inline]
    pub unsafe fn javascript_execution_assert(this: *const Self) -> bool { (*this).javascript_execution_assert_ }

    #[inline]
    pub unsafe fn javascript_execution_dump(this: *const Self) -> bool { (*this).javascript_execution_dump_ }

    #[inline]
    pub unsafe fn javascript_execution_throws(this: *const Self) -> bool { (*this).javascript_execution_throws_ }

    #[inline]
    pub unsafe fn js_object_modification_assert(this: *const Self) -> bool { (*this).js_object_modification_assert_ }

    #[inline]
    pub unsafe fn last_console_context_id(this: *const Self) -> i32 { (*this).last_console_context_id_ }

    #[inline]
    pub unsafe fn modify_code_gen_callback(
        this: *const Self,
    ) -> Option<unsafe fn(usize, usize, bool) -> ModifyCodeGenerationFromStringsResult> {
        (*this).modify_code_gen_callback_
    }

    #[inline]
    pub unsafe fn no_exception_assert(this: *const Self) -> bool { (*this).no_exception_assert_ }

    #[inline]
    pub unsafe fn node_observer(this: *const Self) -> *mut NodeObserver { (*this).node_observer_ }

    #[inline]
    pub unsafe fn num_cpu_profilers(this: *const Self) -> usize { (*this).num_cpu_profilers_ }

    #[inline]
    pub unsafe fn oom_behavior(this: *const Self) -> Option<unsafe fn(*const i8, *const OOMDetails, *mut rt::c_void)> {
        (*this).oom_behavior_
    }

    #[inline]
    pub unsafe fn oom_callback_data(this: *const Self) -> *mut rt::c_void { (*this).oom_callback_data_ }

    #[inline]
    pub unsafe fn relocatable_top(this: *const Self) -> *mut Relocatable { (*this).relocatable_top_ }

    #[inline]
    pub unsafe fn root_index_map(this: *const Self) -> *mut HeapObjectToIndexHashMap { (*this).root_index_map_ }

    #[inline]
    pub unsafe fn set_allow_side_effects_in_interrupt_handler(this: *mut Self, value: bool) {
        (*this).allow_side_effects_in_interrupt_handler_ = value;
    }

    #[inline]
    pub unsafe fn set_allow_wasm_code_gen_callback(this: *mut Self, value: Option<unsafe fn(usize, usize) -> bool>) {
        (*this).allow_wasm_code_gen_callback_ = value;
    }

    #[inline]
    pub unsafe fn set_api_external_references(this: *mut Self, value: *const isize) {
        (*this).api_external_references_ = value;
    }

    #[inline]
    pub unsafe fn set_array_buffer_detach_callback(
        this: *mut Self,
        value: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, usize)>,
    ) {
        (*this).array_buffer_detach_callback_ = value;
    }

    #[inline]
    pub unsafe fn set_bytecode_and_metadata_size(this: *mut Self, value: i32) {
        (*this).bytecode_and_metadata_size_ = value;
    }

    #[inline]
    pub unsafe fn set_code_and_metadata_size(this: *mut Self, value: i32) { (*this).code_and_metadata_size_ = value; }

    #[inline]
    pub unsafe fn set_code_tracer(this: *mut Self, value: *mut CodeTracer) { (*this).code_tracer_ = value; }

    #[inline]
    pub unsafe fn set_compilation_assert(this: *mut Self, value: bool) { (*this).compilation_assert_ = value; }

    #[inline]
    pub unsafe fn set_deoptimization_assert(this: *mut Self, value: bool) { (*this).deoptimization_assert_ = value; }

    #[inline]
    pub unsafe fn set_deprecated_wasm_instance_callback(
        this: *mut Self,
        value: Option<unsafe fn(*const FunctionCallbackInfo_Value) -> bool>,
    ) {
        (*this).deprecated_wasm_instance_callback_ = value;
    }

    #[inline]
    pub unsafe fn set_deprecated_wasm_module_callback(
        this: *mut Self,
        value: Option<unsafe fn(*const FunctionCallbackInfo_Value) -> bool>,
    ) {
        (*this).deprecated_wasm_module_callback_ = value;
    }

    #[inline]
    pub unsafe fn set_disable_bytecode_flushing(this: *mut Self, value: bool) {
        (*this).disable_bytecode_flushing_ = value;
    }

    #[inline]
    pub unsafe fn set_dynamic_script_callback(this: *mut Self, value: Option<unsafe fn(usize, i32)>) {
        (*this).dynamic_script_callback_ = value;
    }

    #[inline]
    pub unsafe fn set_event_logger(this: *mut Self, value: Option<unsafe fn(*const i8, i32)>) {
        (*this).event_logger_ = value;
    }

    #[inline]
    pub unsafe fn set_exception_behavior(this: *mut Self, value: Option<unsafe fn(*const i8, *const i8)>) {
        (*this).exception_behavior_ = value;
    }

    #[inline]
    pub unsafe fn set_external_reference_map(this: *mut Self, value: *mut AddressToIndexHashMap) {
        (*this).external_reference_map_ = value;
    }

    #[inline]
    pub unsafe fn set_external_script_source_size(this: *mut Self, value: i32) {
        (*this).external_script_source_size_ = value;
    }

    #[inline]
    pub unsafe fn set_formatting_stack_trace(this: *mut Self, value: bool) { (*this).formatting_stack_trace_ = value; }

    #[inline]
    pub unsafe fn set_inspector(this: *mut Self, value: *mut V8Inspector) { (*this).inspector_ = value; }

    #[inline]
    pub unsafe fn set_is_js_api_wrapper_native_error_callback(
        this: *mut Self,
        value: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, usize) -> bool>,
    ) {
        (*this).is_js_api_wrapper_native_error_callback_ = value;
    }

    #[inline]
    pub unsafe fn set_javascript_execution_assert(this: *mut Self, value: bool) {
        (*this).javascript_execution_assert_ = value;
    }

    #[inline]
    pub unsafe fn set_javascript_execution_dump(this: *mut Self, value: bool) {
        (*this).javascript_execution_dump_ = value;
    }

    #[inline]
    pub unsafe fn set_javascript_execution_throws(this: *mut Self, value: bool) {
        (*this).javascript_execution_throws_ = value;
    }

    #[inline]
    pub unsafe fn set_js_object_modification_assert(this: *mut Self, value: bool) {
        (*this).js_object_modification_assert_ = value;
    }

    #[inline]
    pub unsafe fn set_last_console_context_id(this: *mut Self, value: i32) { (*this).last_console_context_id_ = value; }

    #[inline]
    pub unsafe fn set_modify_code_gen_callback(
        this: *mut Self,
        value: Option<unsafe fn(usize, usize, bool) -> ModifyCodeGenerationFromStringsResult>,
    ) {
        (*this).modify_code_gen_callback_ = value;
    }

    #[inline]
    pub unsafe fn set_no_exception_assert(this: *mut Self, value: bool) { (*this).no_exception_assert_ = value; }

    #[inline]
    pub unsafe fn set_node_observer(this: *mut Self, value: *mut NodeObserver) { (*this).node_observer_ = value; }

    #[inline]
    pub unsafe fn set_num_cpu_profilers(this: *mut Self, value: usize) { (*this).num_cpu_profilers_ = value; }

    #[inline]
    pub unsafe fn set_oom_behavior(
        this: *mut Self,
        value: Option<unsafe fn(*const i8, *const OOMDetails, *mut rt::c_void)>,
    ) {
        (*this).oom_behavior_ = value;
    }

    #[inline]
    pub unsafe fn set_oom_callback_data(this: *mut Self, value: *mut rt::c_void) { (*this).oom_callback_data_ = value; }

    #[inline]
    pub unsafe fn set_relocatable_top(this: *mut Self, value: *mut Relocatable) { (*this).relocatable_top_ = value; }

    #[inline]
    pub unsafe fn set_root_index_map(this: *mut Self, value: *mut HeapObjectToIndexHashMap) {
        (*this).root_index_map_ = value;
    }

    #[inline]
    pub unsafe fn set_sharedarraybuffer_constructor_enabled_callback(
        this: *mut Self,
        value: Option<unsafe fn(usize) -> bool>,
    ) {
        (*this).sharedarraybuffer_constructor_enabled_callback_ = value;
    }

    #[inline]
    pub unsafe fn set_snapshot_blob(this: *mut Self, value: *const StartupData) { (*this).snapshot_blob_ = value; }

    #[inline]
    pub unsafe fn set_string_stream_current_security_token(this: *mut Self, value: Tagged_Object) {
        (*this).string_stream_current_security_token_ = value;
    }

    #[inline]
    pub unsafe fn set_string_stream_debug_object_cache(this: *mut Self, value: *mut vector_Handle_HeapObject) {
        (*this).string_stream_debug_object_cache_ = value;
    }

    #[inline]
    pub unsafe fn set_wasm_async_resolve_promise_callback(
        this: *mut Self,
        value: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, usize, usize, usize, WasmAsyncSuccess)>,
    ) {
        (*this).wasm_async_resolve_promise_callback_ = value;
    }

    #[inline]
    pub unsafe fn set_wasm_custom_descriptors_enabled_callback(
        this: *mut Self,
        value: Option<unsafe fn(usize) -> bool>,
    ) {
        (*this).wasm_custom_descriptors_enabled_callback_ = value;
    }

    #[inline]
    pub unsafe fn set_wasm_instance_callback(
        this: *mut Self,
        value: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, usize) -> bool>,
    ) {
        (*this).wasm_instance_callback_ = value;
    }

    #[inline]
    pub unsafe fn set_wasm_load_source_map_callback(
        this: *mut Self,
        value: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, *const i8) -> Local_String_>,
    ) {
        (*this).wasm_load_source_map_callback_ = value;
    }

    #[inline]
    pub unsafe fn set_wasm_module_callback(
        this: *mut Self,
        value: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, usize) -> bool>,
    ) {
        (*this).wasm_module_callback_ = value;
    }

    #[inline]
    pub unsafe fn set_wasm_streaming_callback(
        this: *mut Self,
        value: Option<unsafe fn(*const FunctionCallbackInfo_Value)>,
    ) {
        (*this).wasm_streaming_callback_ = value;
    }

    #[inline]
    pub unsafe fn set_wasm_switch_to_the_central_stack_counter(this: *mut Self, value: u32) {
        (*this).wasm_switch_to_the_central_stack_counter_ = value;
    }

    #[inline]
    pub unsafe fn sharedarraybuffer_constructor_enabled_callback(
        this: *const Self,
    ) -> Option<unsafe fn(usize) -> bool> {
        (*this).sharedarraybuffer_constructor_enabled_callback_
    }

    #[inline]
    pub unsafe fn snapshot_blob(this: *const Self) -> *const StartupData { (*this).snapshot_blob_ }

    #[inline]
    pub unsafe fn string_stream_current_security_token(this: *const Self) -> Tagged_Object {
        (*this).string_stream_current_security_token_
    }

    #[inline]
    pub unsafe fn string_stream_debug_object_cache(this: *const Self) -> *mut vector_Handle_HeapObject {
        (*this).string_stream_debug_object_cache_
    }

    #[inline]
    pub unsafe fn wasm_async_resolve_promise_callback(
        this: *const Self,
    ) -> Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, usize, usize, usize, WasmAsyncSuccess)> {
        (*this).wasm_async_resolve_promise_callback_
    }

    #[inline]
    pub unsafe fn wasm_custom_descriptors_enabled_callback(this: *const Self) -> Option<unsafe fn(usize) -> bool> {
        (*this).wasm_custom_descriptors_enabled_callback_
    }

    #[inline]
    pub unsafe fn wasm_instance_callback(
        this: *const Self,
    ) -> Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, usize) -> bool> {
        (*this).wasm_instance_callback_
    }

    #[inline]
    pub unsafe fn wasm_load_source_map_callback(
        this: *const Self,
    ) -> Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, *const i8) -> Local_String_> {
        (*this).wasm_load_source_map_callback_
    }

    #[inline]
    pub unsafe fn wasm_module_callback(
        this: *const Self,
    ) -> Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, usize) -> bool> {
        (*this).wasm_module_callback_
    }

    #[inline]
    pub unsafe fn wasm_streaming_callback(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo_Value)> {
        (*this).wasm_streaming_callback_
    }

    #[inline]
    pub unsafe fn wasm_switch_to_the_central_stack_counter(this: *const Self) -> u32 {
        (*this).wasm_switch_to_the_central_stack_counter_
    }

    #[inline]
    pub unsafe fn SetDetailedSourcePositionsForProfiling(this: *mut Self, value: bool) {
        if value {
            Self::CollectSourcePositionsForAllBytecodeArrays(this);
        }
        (*this).detailed_source_positions_for_profiling_ = value;
    }

    #[inline]
    pub unsafe fn detailed_source_positions_for_profiling(this: *const Self) -> bool {
        (*this).detailed_source_positions_for_profiling_
    }

    #[inline]
    pub unsafe fn bad_char_shift_table(this: *mut Self) -> *mut i32 { &raw mut (*this).bad_char_shift_table_[0] }

    #[inline]
    pub unsafe fn good_suffix_shift_table(this: *mut Self) -> *mut i32 { &raw mut (*this).good_suffix_shift_table_[0] }

    #[inline]
    pub unsafe fn jsregexp_static_offsets_vector(this: *mut Self) -> *mut i32 {
        &raw mut (*this).jsregexp_static_offsets_vector_[0]
    }

    #[inline]
    pub unsafe fn suffix_table(this: *mut Self) -> *mut i32 { &raw mut (*this).suffix_table_[0] }

    #[inline]
    pub unsafe fn bootstrapper(this: *mut Self) -> *mut Bootstrapper { (*this).bootstrapper_ }

    // Use for updating counters on a foreground thread.
    #[inline]
    pub unsafe fn counters(this: *mut Self) -> *mut Counters { (*Self::async_counters(this)).get() }

    // Use for updating counters on a background thread.
    #[inline]
    pub unsafe fn async_counters(this: *mut Self) -> *const shared_ptr_Counters { &raw const (*this).async_counters_ }

    #[inline]
    pub unsafe fn metrics_recorder(this: *mut Self) -> *const __Cr_shared_ptr_Recorder_807f7 {
        &raw const (*this).metrics_recorder_
    }

    #[inline]
    pub unsafe fn tiering_manager(this: *mut Self) -> *mut TieringManager { (*this).tiering_manager_ }

    #[inline]
    pub unsafe fn compilation_cache(this: *mut Self) -> *mut CompilationCache { (*this).compilation_cache_ }

    #[inline]
    pub unsafe fn v8_file_logger(this: *const Self) -> *mut V8FileLogger { (*this).v8_file_logger_ }

    #[inline]
    pub unsafe fn stack_guard(this: *mut Self) -> *mut StackGuard { IsolateData::stack_guard(Self::isolate_data(this)) }

    #[inline]
    pub unsafe fn heap(this: *mut Self) -> *mut Heap { &raw mut (*this).heap_ }

    #[inline]
    pub unsafe fn heap_const(this: *const Self) -> *const Heap { &raw const (*this).heap_ }

    #[inline]
    pub unsafe fn read_only_heap(this: *const Self) -> *mut ReadOnlyHeap { (*this).read_only_heap_ }

    #[inline]
    pub unsafe fn FromHeap(heap: *const Heap) -> *mut Self {
        (heap as usize).wrapping_sub(offset_of!(Self, heap_)) as *mut Self
    }

    #[inline]
    pub unsafe fn FromHandleScopeImplementer(handle_scope_implementer: *const HandleScopeImplementer) -> *mut Self {
        let hsi_addr = handle_scope_implementer as usize;
        let isolate_addr: usize = hsi_addr
            .wrapping_sub(IsolateData::kHandleScopeImplementerOffset as usize)
            .wrapping_sub(offset_of!(Self, isolate_data_));
        isolate_addr as *mut Self
    }

    #[inline]
    pub unsafe fn isolate_data_const(this: *const Self) -> *const IsolateData { &raw const (*this).isolate_data_ }

    #[inline]
    pub unsafe fn isolate_data(this: *mut Self) -> *mut IsolateData { &raw mut (*this).isolate_data_ }

    // When pointer compression is on, this is the base address of the pointer
    // compression cage, and the kPtrComprCageBaseRegister is set to this
    // value. When pointer compression is off, this is always kNullAddress.
    #[inline]
    pub unsafe fn cage_base(this: *const Self) -> usize { IsolateData::cage_base(Self::isolate_data_const(this)) }

    // When pointer compression and external code space are on, this is the base
    // address of the cage where the code space is allocated. Otherwise, it
    // defaults to cage_base().
    #[inline]
    pub unsafe fn code_cage_base(this: *const Self) -> usize { (*this).code_cage_base_ }

    #[inline]
    pub unsafe fn trusted_cage_base(this: *const Self) -> usize { (*Self::isolate_data_const(this)).trusted_cage_base_ }

    #[inline]
    pub unsafe fn isolate_group(this: *const Self) -> *mut IsolateGroup { (*this).isolate_group_ }

    // Generated code can embed this address to get access to the isolate-specific
    // data (for example, roots, external references, builtins, etc.).
    // The kRootRegister is set to this value.
    #[inline]
    pub unsafe fn isolate_root(this: *const Self) -> usize { IsolateData::isolate_root(Self::isolate_data_const(this)) }

    #[inline]
    pub unsafe fn roots_table(this: *mut Self) -> *mut RootsTable { IsolateData::roots(Self::isolate_data(this)) }

    #[inline]
    pub unsafe fn roots_table_const(this: *const Self) -> *const RootsTable {
        IsolateData::roots_const(Self::isolate_data_const(this))
    }

    // A sub-region of the Isolate object that has "predictable" layout which
    // depends only on the pointer size and therefore it's guaranteed that there
    // will be no compatibility issues because of different compilers used for
    // snapshot generator and actual V8 code.
    // Thus, kRootRegister may be used to address any location that falls into
    // this region.
    // See IsolateData::AssertPredictableLayout() for details.
    #[inline]
    pub unsafe fn root_register_addressable_region(this: *const Self) -> AddressRegion {
        AddressRegion::new_usize(&raw const (*this).isolate_data_ as usize, size_of::<IsolateData>())
    }

    #[inline]
    pub unsafe fn root(this: *const Self, index: RootIndex) -> Tagged_Object {
        Tagged_Object::new_usize(*RootsTable::op_index_const(Self::roots_table_const(this), index))
    }

    #[inline]
    pub unsafe fn root_handle(this: *mut Self, index: RootIndex) -> Handle_Object {
        Handle_Object::new_usize_ptr(RootsTable::op_index(Self::roots_table(this), index))
    }

    #[inline]
    pub unsafe fn external_reference_table(this: *mut Self) -> *mut ExternalReferenceTable {
        IsolateData::external_reference_table(Self::isolate_data(this))
    }

    #[inline]
    pub unsafe fn external_reference_table_unsafe(this: *mut Self) -> *mut ExternalReferenceTable {
        // The table may only be partially initialized at this point.
        IsolateData::external_reference_table(Self::isolate_data(this))
    }

    #[inline]
    pub unsafe fn builtin_entry_table(this: *mut Self) -> *mut usize {
        IsolateData::builtin_entry_table(&raw mut (*this).isolate_data_)
    }

    #[inline(always)]
    pub unsafe fn builtin_dispatch_handle(this: *mut Self, idx: JSBuiltinDispatchHandleRoot_Idx) -> JSDispatchHandle {
        JSDispatchTable::GetStaticHandleForReadOnlySegmentEntry(idx as i32)
    }

    #[inline(always)]
    pub unsafe fn builtin_dispatch_handle_Builtin(this: *mut Self, builtin: Builtin) -> JSDispatchHandle {
        Self::builtin_dispatch_handle(this, JSBuiltinDispatchHandleRoot::to_idx(builtin))
    }

    #[inline]
    pub unsafe fn GetJSDispatchTableSpaceFor(
        this: *mut Self,
        owning_slot: usize,
    ) -> *mut ExternalEntityTable_JSDispatchEntry_536870912_Space {
        Heap::js_dispatch_table_space(Self::heap(this))
    }

    #[inline(always)]
    pub unsafe fn builtin_table(this: *mut Self) -> *mut usize {
        IsolateData::builtin_table(&raw mut (*this).isolate_data_)
    }

    #[inline(always)]
    pub unsafe fn builtin_tier0_table(this: *mut Self) -> *mut usize {
        IsolateData::builtin_tier0_table(&raw mut (*this).isolate_data_)
    }

    #[inline]
    pub unsafe fn load_stub_cache(this: *const Self) -> *mut StubCache { (*this).load_stub_cache_ }

    #[inline]
    pub unsafe fn store_stub_cache(this: *const Self) -> *mut StubCache { (*this).store_stub_cache_ }

    #[inline]
    pub unsafe fn define_own_stub_cache(this: *const Self) -> *mut StubCache { (*this).define_own_stub_cache_ }

    #[inline]
    pub unsafe fn has_stub_cache(this: *const Self) -> *mut StubCache { (*this).has_stub_cache_ }

    #[inline]
    pub unsafe fn GetAndClearCurrentDeoptimizer(this: *mut Self) -> *mut Deoptimizer {
        let result = (*this).current_deoptimizer_;
        rt::check!(!result.is_null(), V8_Fatal, c"(result) != nullptr");
        (*this).current_deoptimizer_ = std::ptr::null_mut::<Deoptimizer>();
        result
    }

    #[inline]
    pub unsafe fn set_current_deoptimizer(this: *mut Self, deoptimizer: *mut Deoptimizer) {
        (*this).current_deoptimizer_ = deoptimizer;
    }

    #[inline]
    pub unsafe fn deoptimizer_lazy_throw(this: *const Self) -> bool { (*this).deoptimizer_lazy_throw_ }

    #[inline]
    pub unsafe fn set_deoptimizer_lazy_throw(this: *mut Self, value: bool) { (*this).deoptimizer_lazy_throw_ = value; }

    #[inline]
    pub unsafe fn thread_local_top(this: *mut Self) -> *mut ThreadLocalTop {
        &raw mut (*this).isolate_data_.thread_local_top_
    }

    #[inline]
    pub unsafe fn thread_local_top_const(this: *const Self) -> *const ThreadLocalTop {
        &raw const (*this).isolate_data_.thread_local_top_
    }

    #[inline]
    pub unsafe fn error_message_param(this: *mut Self) -> u8 { (*this).isolate_data_.error_message_param_ }

    #[inline]
    pub unsafe fn materialized_object_store(this: *const Self) -> *mut MaterializedObjectStore {
        (*this).materialized_object_store_
    }

    #[inline]
    pub unsafe fn descriptor_lookup_cache(this: *const Self) -> *mut DescriptorLookupCache {
        (*this).descriptor_lookup_cache_
    }

    #[inline]
    pub unsafe fn allocation_site_cache(this: *const Self) -> *mut AllocationSiteCache {
        IsolateData::allocation_site_cache(&raw const (*this).isolate_data_)
    }

    #[inline(always)]
    pub unsafe fn handle_scope_data(this: *mut Self) -> *mut HandleScopeData {
        &raw mut (*this).isolate_data_.handle_scope_data_
    }

    #[inline]
    pub unsafe fn handle_scope_implementer(this: *mut Self) -> *mut HandleScopeImplementer {
        IsolateData::handle_scope_implementer(&raw mut (*this).isolate_data_)
    }

    #[inline]
    pub unsafe fn inner_pointer_to_code_cache(this: *mut Self) -> *mut InnerPointerToCodeCache {
        (*this).inner_pointer_to_code_cache_
    }

    #[inline]
    pub unsafe fn wasm_code_look_up_cache(this: *mut Self) -> *mut WasmCodeLookupCache {
        (*this).wasm_code_look_up_cache_
    }

    #[inline]
    pub unsafe fn stack_pool(this: *mut Self) -> *mut StackPool { &raw mut (*this).stack_pool_ }

    #[inline]
    pub unsafe fn global_handles(this: *const Self) -> *mut GlobalHandles { (*this).global_handles_ }

    #[inline]
    pub unsafe fn traced_handles(this: *mut Self) -> *mut TracedHandles { &raw mut (*this).traced_handles_ }

    #[inline]
    pub unsafe fn eternal_handles(this: *const Self) -> *mut EternalHandles { (*this).eternal_handles_ }

    #[inline]
    pub unsafe fn thread_manager(this: *const Self) -> *mut ThreadManager { (*this).thread_manager_ }

    #[inline]
    pub unsafe fn bigint_processor(this: *mut Self) -> *mut Processor { (*this).bigint_processor_ }

    #[inline]
    pub unsafe fn runtime_state(this: *mut Self) -> *mut RuntimeState { &raw mut (*this).runtime_state_ }

    #[inline]
    pub unsafe fn builtins(this: *mut Self) -> *mut Builtins { &raw mut (*this).builtins_ }

    #[inline]
    pub unsafe fn builtins_effects_analyzer(this: *mut Self) -> *mut BuiltinsEffectsAnalyzer {
        (*this).builtins_effects_analyzer_
    }

    #[inline]
    pub unsafe fn set_builtins_effects_analyzer(
        this: *mut Self,
        builtins_effects_analyzer: *mut BuiltinsEffectsAnalyzer,
    ) {
        (*this).builtins_effects_analyzer_ = builtins_effects_analyzer;
    }

    #[inline]
    pub unsafe fn regexp_stack(this: *const Self) -> *mut crate::src::regexp::regexp_stack::Stack {
        (*this).regexp_stack_
    }

    // Either points to jsregexp_static_offsets_vector, or nullptr if the static
    // vector is in use.
    #[inline]
    pub unsafe fn regexp_static_result_offsets_vector(this: *const Self) -> *mut i32 {
        IsolateData::regexp_static_result_offsets_vector(Self::isolate_data_const(this))
    }

    #[inline]
    pub unsafe fn set_regexp_static_result_offsets_vector(this: *mut Self, value: *mut i32) {
        IsolateData::set_regexp_static_result_offsets_vector(Self::isolate_data(this), value);
    }

    #[inline]
    pub unsafe fn address_of_regexp_static_result_offsets_vector(this: *const Self) -> usize {
        IsolateData::regexp_static_result_offsets_vector_address(Self::isolate_data_const(this))
    }

    #[inline]
    pub unsafe fn active_dynamic_regexp_result_vectors(this: *mut Self) -> *mut unordered_set_i32_ptr {
        &raw mut (*this).active_dynamic_regexp_result_vectors_
    }

    // This data structure is only used for an optimization in StringSplit.
    // TODO(jgruber): Consider removing it.
    #[inline]
    pub unsafe fn regexp_indices(this: *mut Self) -> *mut vector_i32 { &raw mut (*this).regexp_indices_ }

    #[inline]
    pub unsafe fn debug(this: *const Self) -> *mut Debug { (*this).debug_ }

    #[inline]
    pub unsafe fn is_profiling(this: *const Self) -> bool {
        let mut t_1 = rt::room!(Flags_63e2);
        op_and_Flags_63e2_ref_IsolateExecutionModeFlag(
            &raw mut t_1,
            &raw const (*this).isolate_data_.execution_mode_,
            isolate_execution_mode_flag::kIsProfiling,
        );
        Flags_63e2::to_u8(&raw mut t_1) != 0
    }

    #[inline]
    pub unsafe fn SetIsProfiling(this: *mut Self, enabled: bool) {
        if enabled {
            Self::CollectSourcePositionsForAllBytecodeArrays(this);
            Self::RequestInvalidateNoProfilingProtector(this);
        }
        Flags_63e2::set_IsolateExecutionModeFlag(
            &raw mut (*this).isolate_data_.execution_mode_,
            isolate_execution_mode_flag::kIsProfiling,
            enabled,
        );
        Self::UpdateLogObjectRelocation(this);
    }

    // Perform side effect checks on function calls and API callbacks.
    // See Debug::StartSideEffectCheckMode().
    #[inline]
    pub unsafe fn should_check_side_effects(this: *const Self) -> bool {
        let mut t_1 = rt::room!(Flags_63e2);
        op_and_Flags_63e2_ref_IsolateExecutionModeFlag(
            &raw mut t_1,
            &raw const (*this).isolate_data_.execution_mode_,
            isolate_execution_mode_flag::kCheckSideEffects,
        );
        Flags_63e2::to_u8(&raw mut t_1) != 0
    }

    #[inline]
    pub unsafe fn debug_execution_mode(this: *const Self) -> DebugInfo_ExecutionMode {
        if Self::should_check_side_effects(this) { DebugInfo::kSideEffects } else { DebugInfo::kBreakpoints }
    }

    #[inline]
    pub unsafe fn set_debug_execution_mode(this: *mut Self, debug_execution_mode: DebugInfo_ExecutionMode) {
        let check_side_effects: bool = debug_execution_mode == DebugInfo::kSideEffects;
        Flags_63e2::set_IsolateExecutionModeFlag(
            &raw mut (*this).isolate_data_.execution_mode_,
            isolate_execution_mode_flag::kCheckSideEffects,
            check_side_effects,
        );
    }

    #[inline]
    pub unsafe fn logger(this: *const Self) -> *mut Logger { (*this).logger_ }

    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut Factory {
        // Upcast to the privately inherited base-class using c-style casts to avoid
        // undefined behavior (as static_cast cannot cast across private bases).
        this as *mut Factory
    }

    pub const kJSRegexpStaticOffsetsVectorSize: i32 = 128;

    #[inline]
    pub unsafe fn external_callback_scope(this: *const Self) -> *mut ExternalCallbackScope {
        (*Self::thread_local_top_const(this)).external_callback_scope_
    }

    #[inline]
    pub unsafe fn set_external_callback_scope(this: *mut Self, v: *mut ExternalCallbackScope) {
        (*Self::thread_local_top(this)).external_callback_scope_ = v;
    }

    #[inline]
    pub unsafe fn current_vm_state(this: *const Self) -> StateTag {
        (*Self::thread_local_top_const(this)).current_vm_state_
    }

    #[inline]
    pub unsafe fn set_current_vm_state(this: *mut Self, v: StateTag) {
        (*Self::thread_local_top(this)).current_vm_state_ = v;
    }

    #[inline]
    pub unsafe fn current_embedder_state(this: *const Self) -> *mut EmbedderState {
        (*Self::thread_local_top_const(this)).current_embedder_state_
    }

    #[inline]
    pub unsafe fn set_current_embedder_state(this: *mut Self, v: *mut EmbedderState) {
        (*Self::thread_local_top(this)).current_embedder_state_ = v;
    }

    #[inline]
    pub unsafe fn GetData(this: *const Self, slot: u32) -> *mut rt::c_void {
        *(&raw const (*this).isolate_data_.embedder_data_ as *const *mut rt::c_void).offset(slot as isize)
    }

    #[inline]
    pub unsafe fn serializer_enabled(this: *const Self) -> bool { (*this).serializer_enabled_ }

    #[inline]
    pub unsafe fn enable_serializer(this: *mut Self) { (*this).serializer_enabled_ = true; }

    #[inline]
    pub unsafe fn snapshot_available(this: *const Self) -> bool {
        !(*this).snapshot_blob_.is_null() && (*(*this).snapshot_blob_).raw_size != 0
    }

    #[inline]
    pub unsafe fn IsDead(this: *const Self) -> bool { (*this).has_fatal_error_ }

    #[inline]
    pub unsafe fn SignalFatalError(this: *mut Self) { (*this).has_fatal_error_ = true; }

    #[inline]
    pub unsafe fn initialized_from_snapshot(this: *mut Self) -> bool { (*this).initialized_from_snapshot_ }

    #[inline]
    pub unsafe fn is_best_effort_code_coverage(this: *const Self) -> bool {
        Self::code_coverage_mode(this) == coverage_mode::kBestEffort
    }

    #[inline]
    pub unsafe fn requires_bytecode_for_code_coverage(this: *const Self) -> bool {
        !Self::is_best_effort_code_coverage(this)
    }

    #[inline]
    pub unsafe fn is_precise_count_code_coverage(this: *const Self) -> bool {
        Self::code_coverage_mode(this) == coverage_mode::kPreciseCount
    }

    #[inline]
    pub unsafe fn is_precise_binary_code_coverage(this: *const Self) -> bool {
        Self::code_coverage_mode(this) == coverage_mode::kPreciseBinary
    }

    #[inline]
    pub unsafe fn is_block_count_code_coverage(this: *const Self) -> bool {
        Self::code_coverage_mode(this) == coverage_mode::kBlockCount
    }

    #[inline]
    pub unsafe fn is_block_binary_code_coverage(this: *const Self) -> bool {
        Self::code_coverage_mode(this) == coverage_mode::kBlockBinary
    }

    #[inline]
    pub unsafe fn is_block_code_coverage(this: *const Self) -> bool {
        Self::is_block_count_code_coverage(this) || Self::is_block_binary_code_coverage(this)
    }

    #[inline]
    pub unsafe fn time_millis_since_init(this: *const Self) -> f64 {
        Heap::MonotonicallyIncreasingTimeInMs(&raw const (*this).heap_) - (*this).time_millis_at_init_
    }

    #[inline]
    pub unsafe fn date_cache(this: *const Self) -> *mut DateCache { (*this).date_cache_ }

    // Cache stamp used for invalidating caches in JSDate.
    // We increment the stamp each time when the timezone information changes.
    // JSDate objects perform stamp check and invalidate their caches if
    // their saved stamp is not equal to the current stamp.
    // See v8::Isolate::DateTimeConfigurationChangeNotification(..).
    #[inline]
    pub unsafe fn date_cache_stamp(this: *const Self) -> Tagged_Smi {
        Smi::FromInt((*Self::isolate_data_const(this)).date_cache_stamp_)
    }

    // Returns current date_cache_stamp value and records the fact that the
    // date cache is used (i.e. there are JSDate instances created).
    #[inline]
    pub unsafe fn GetDateCacheStampAndRecordUsage(this: *mut Self) -> Tagged_Smi {
        (*Self::isolate_data(this)).is_date_cache_used_ = true as u8;
        Self::date_cache_stamp(this)
    }

    #[inline]
    pub unsafe fn DefaultLocaleMayRequireSpecialCaseMapping(this: *const Self) -> bool {
        (*this).isolate_data_.default_locale_may_require_special_case_mapping_ != 0
    }
}

pub type Isolate_ICUObjectCacheType = i32;
pub mod isolate_icu_object_cache_type {
    pub const kDefaultCollator: i32 = 0;
    pub const kDefaultNumberFormat: i32 = 1;
    pub const kDefaultSimpleDateFormat: i32 = 2;
    pub const kDefaultSimpleDateFormatForTime: i32 = 3;
    pub const kDefaultSimpleDateFormatForDate: i32 = 4;
}

impl Isolate {
    pub const kICUObjectCacheTypeCount: i32 = 5;
}

pub type Isolate_KnownPrototype = i32;
pub mod isolate_known_prototype {
    pub const kNone: i32 = 0;
    pub const kObject: i32 = 1;
    pub const kArray: i32 = 2;
    pub const kString: i32 = 3;
}

impl Isolate {
    #[inline]
    pub unsafe fn UpdateNoElementsProtectorOnSetLength(this: *mut Self, object: DirectHandle_JSObject) {
        Self::UpdateNoElementsProtectorOnSetElement(this, object);
    }

    #[inline]
    pub unsafe fn UpdateNoElementsProtectorOnSetPrototype(this: *mut Self, object: DirectHandle_JSObject) {
        Self::UpdateNoElementsProtectorOnSetElement(this, object);
    }

    #[inline]
    pub unsafe fn UpdateNoElementsProtectorOnNormalizeElements(this: *mut Self, object: DirectHandle_JSObject) {
        Self::UpdateNoElementsProtectorOnSetElement(this, object);
    }

    #[inline]
    pub unsafe fn persistent_handles_list(this: *const Self) -> *mut PersistentHandlesList {
        (*this).persistent_handles_list_.get()
    }

    #[inline]
    pub unsafe fn baseline_batch_compiler(this: *const Self) -> *mut BaselineBatchCompiler {
        (*this).baseline_batch_compiler_
    }

    #[inline]
    pub unsafe fn maglev_concurrent_dispatcher(this: *mut Self) -> *mut MaglevConcurrentDispatcher {
        (*this).maglev_concurrent_dispatcher_
    }

    #[inline]
    pub unsafe fn concurrent_recompilation_enabled(this: *mut Self) -> bool {
        !(*this).optimizing_compile_dispatcher_.is_null()
    }

    #[inline]
    pub unsafe fn optimizing_compile_dispatcher(this: *mut Self) -> *mut OptimizingCompileDispatcher {
        (*this).optimizing_compile_dispatcher_
    }

    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 { (*this).id_ }

    #[inline]
    pub unsafe fn was_locker_ever_used(this: *const Self) -> bool {
        __atomic_base_bool_0::load(&raw const (*this).was_locker_ever_used_.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn set_was_locker_ever_used(this: *mut Self) {
        __atomic_base_bool_0::store(&raw mut (*this).was_locker_ever_used_.base, true, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn set_force_slow_path(this: *mut Self, v: bool) { (*this).force_slow_path_ = v; }

    #[inline]
    pub unsafe fn force_slow_path(this: *const Self) -> bool { (*this).force_slow_path_ }

    #[inline]
    pub unsafe fn force_slow_path_address(this: *mut Self) -> *mut bool { &raw mut (*this).force_slow_path_ }

    #[inline]
    pub unsafe fn stack_size(this: *mut Self) -> usize { (*this).stack_size_ }

    #[inline]
    pub unsafe fn NextOptimizationId(this: *mut Self) -> i32 {
        let mut id =
            __atomic_base_i32_0::load(&raw const (*this).next_optimization_id_.base.base, memory_order_seq_cst);
        loop {
            let mut next_id: i32 = id.wrapping_add(1);
            if !Smi::IsValid_i32(next_id) {
                next_id = 0;
            }
            if __atomic_base_i32_0::compare_exchange_strong(
                &raw mut (*this).next_optimization_id_.base.base,
                &raw mut id,
                next_id,
                memory_order_seq_cst,
            ) {
                return id;
            }
        }
    }

    // https://tc39.es/ecma262/#sec-async-module-execution-fulfilled step 10
    //
    // According to the spec, modules that depend on async modules (i.e. modules
    // with top-level await) must be evaluated in order in which their
    // [[AsyncEvaluation]] flags were set to true. V8 tracks this global total
    // order with next_module_async_evaluation_ordinal_. Each module that sets its
    // [[AsyncEvaluation]] to true grabs the next ordinal.
    #[inline]
    pub unsafe fn NextModuleAsyncEvaluationOrdinal(this: *mut Self) -> u32 {
        // For simplicity, V8 allows this ordinal to overflow. Overflow will result
        // in incorrect module loading behavior for module graphs with top-level
        // await.
        let v_1 = (*this).next_module_async_evaluation_ordinal_;
        (*this).next_module_async_evaluation_ordinal_ = v_1.wrapping_add(1);
        v_1
    }

    #[inline]
    pub unsafe fn FireCallCompletedCallback(this: *mut Self, microtask_queue: *mut MicrotaskQueue) {
        if !ThreadLocalTop::CallDepthIsZero(Self::thread_local_top(this)) {
            return;
        }
        Self::FireCallCompletedCallbackInternal(this, microtask_queue);
    }

    #[inline]
    pub unsafe fn next_unique_sfi_id(this: *const Self) -> u32 {
        __atomic_base_u32_0::load(&raw const (*this).next_unique_sfi_id_.base.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn GetAndIncNextUniqueSfiId(this: *mut Self) -> u32 {
        __atomic_base_u32_1::fetch_add(&raw mut (*this).next_unique_sfi_id_.base, 1, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn InitializeNextUniqueSfiId(this: *mut Self, id: u32) {
        let mut expected: u32 = 0;
        let successfully_exchanged = __atomic_base_u32_0::compare_exchange_strong_memory_order(
            &raw mut (*this).next_unique_sfi_id_.base.base,
            &raw mut expected,
            id,
            memory_order_relaxed,
            memory_order_relaxed,
        );
        rt::check!(successfully_exchanged, V8_Fatal, c"successfully_exchanged");
    }

    #[inline]
    pub unsafe fn promise_hook_flags_address(this: *mut Self) -> usize { &raw mut (*this).promise_hook_flags_ as usize }

    #[inline]
    pub unsafe fn promise_hook_flags_offset() -> i32 { offset_of!(Self, promise_hook_flags_) as i32 }

    #[inline]
    pub unsafe fn promise_hook_address(this: *mut Self) -> usize { &raw mut (*this).promise_hook_ as usize }

    #[inline]
    pub unsafe fn async_event_delegate_address(this: *mut Self) -> usize {
        &raw mut (*this).async_event_delegate_ as usize
    }

    #[inline]
    pub unsafe fn IncrementJavascriptExecutionCounter(this: *mut Self) {
        (*this).javascript_execution_counter_ = (*this).javascript_execution_counter_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn startup_object_cache(this: *mut Self) -> *mut vector_Tagged_Object {
        &raw mut (*this).startup_object_cache_
    }

    // With a shared heap, this cache is shared among all isolates. Otherwise this
    // object cache is per-Isolate like the startup object cache. TODO(372493838):
    // This cache can only contain strings. Update name to reflect this.
    #[inline]
    pub unsafe fn shared_heap_object_cache(this: *mut Self) -> *mut vector_Tagged_Object {
        if Self::OwnsStringTables(this) {
            &raw mut (*this).shared_heap_object_cache_
        } else {
            &raw mut (*Self::shared_space_isolate(this)).shared_heap_object_cache_
        }
    }

    #[inline]
    pub unsafe fn IsGeneratingEmbeddedBuiltins(this: *const Self) -> bool {
        !Self::builtins_constants_table_builder(this).is_null()
    }

    #[inline]
    pub unsafe fn builtins_constants_table_builder(this: *const Self) -> *mut BuiltinsConstantsTableBuilder {
        (*this).builtins_constants_table_builder_
    }

    // Returns true if short builtin calls optimization is enabled for the
    // Isolate.
    #[inline]
    pub unsafe fn is_short_builtin_calls_enabled(this: *const Self) -> bool { (*this).is_short_builtin_calls_enabled_ }

    #[inline]
    pub unsafe fn set_array_buffer_allocator(this: *mut Self, allocator: *mut ArrayBuffer_Allocator) {
        (*this).array_buffer_allocator_ = allocator;
    }

    #[inline]
    pub unsafe fn array_buffer_allocator(this: *const Self) -> *mut ArrayBuffer_Allocator {
        (*this).array_buffer_allocator_
    }

    #[inline]
    pub unsafe fn set_array_buffer_allocator_shared(this: *mut Self, mut allocator: __Cr_shared_ptr_Allocator_b4011) {
        let _allocator = rt::guard(&raw mut allocator);
        __Cr_shared_ptr_Allocator_b4011::__Cr_op_assign_shared_ptr_Allocator_ref_efcd9(
            &raw mut (*this).array_buffer_allocator_shared_,
            &raw mut allocator,
        );
    }

    #[inline]
    pub unsafe fn array_buffer_allocator_shared(this: *const Self) -> __Cr_shared_ptr_Allocator_b4011 {
        __Cr_shared_ptr_Allocator_b4011::__Cr_new_shared_ptr_Allocator_ref_27440((*this).array_buffer_allocator_shared_)
    }

    #[inline]
    pub unsafe fn array_buffer_max_size_address(this: *mut Self) -> *mut usize {
        if (*this).array_buffer_max_size_ == 0 {
            (*this).array_buffer_max_size_ = ((**((*this).array_buffer_allocator_
                as *const *const ArrayBuffer_Allocator_vtable))
                .MaxAllocationSize)((*this).array_buffer_allocator_);
        }
        &raw mut (*this).array_buffer_max_size_
    }

    #[inline]
    pub unsafe fn futex_wait_list_node(this: *mut Self) -> *mut FutexWaitListNode {
        &raw mut (*this).futex_wait_list_node_
    }

    #[inline]
    pub unsafe fn cancelable_task_manager(this: *mut Self) -> *mut CancelableTaskManager {
        (*this).cancelable_task_manager_
    }

    #[inline]
    pub unsafe fn ast_string_constants(this: *const Self) -> *const AstStringConstants { (*this).ast_string_constants_ }

    #[inline]
    pub unsafe fn interpreter(this: *const Self) -> *mut Interpreter { (*this).interpreter_ }

    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut AccountingAllocator { (*this).allocator_ }

    #[inline]
    pub unsafe fn lazy_compile_dispatcher(this: *const Self) -> *mut LazyCompileDispatcher {
        (*this).lazy_compile_dispatcher_.get()
    }

    #[inline]
    pub unsafe fn RegisterEmbeddedFileWriter(this: *mut Self, writer: *mut EmbeddedFileWriterInterface) {
        (*this).embedded_file_writer_ = writer;
    }

    #[inline]
    pub unsafe fn interpreted_frames_native_stack(this: *const Self) -> bool {
        (*v8_flags.p()).interpreted_frames_native_stack.to_bool()
    }

    #[inline]
    pub unsafe fn set_code_coverage_mode(this: *mut Self, coverage_mode: CoverageMode) {
        __atomic_base_CoverageMode_0::store(
            &raw mut (*this).code_coverage_mode_.base,
            coverage_mode,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn code_coverage_mode(this: *const Self) -> CoverageMode {
        __atomic_base_CoverageMode_0::load(&raw const (*this).code_coverage_mode_.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn priority(this: *mut Self) -> Isolate_Priority {
        __atomic_base_Priority_0::to_Priority(&raw const (*this).priority_.base)
    }

    #[inline]
    pub unsafe fn is_backgrounded(this: *mut Self) -> bool {
        __atomic_base_Priority_0::to_Priority(&raw const (*this).priority_.base) == isolate_priority::kBestEffort
    }

    // When efficiency mode is enabled we can favor single core throughput without
    // latency requirements. Any decision based on this flag must be quickly
    // reversible as we have to expect to migrate out of efficiency mode on short
    // notice. E.g., it would not be advisable to generate worse code in
    // efficiency mode. The decision when to enable efficiency mode is steered by
    // the embedder. Currently the only signal (potentially) being considered is
    // if an isolate is in foreground or background mode.
    #[inline]
    pub unsafe fn EfficiencyModeEnabled(this: *mut Self) -> bool {
        if (*v8_flags.p()).efficiency_mode.value().base.base.base.base.base.has_value() {
            return *optional_bool::__Cr_op_deref_5be19(&mut (*v8_flags.p()).efficiency_mode.value());
        }
        __atomic_base_Priority_0::to_Priority(&raw const (*this).priority_.base) != isolate_priority::kUserBlocking
    }

    // In battery saver mode we optimize to reduce total cpu cycles spent. Battery
    // saver mode is opt-in by the embedder. As with efficiency mode we must
    // expect that the mode is toggled off again and we should be able to ramp up
    // quickly after that.
    #[inline]
    pub unsafe fn BatterySaverModeEnabled(this: *mut Self) -> bool {
        if (*v8_flags.p()).battery_saver_mode.value().base.base.base.base.base.has_value() {
            return *optional_bool::__Cr_op_deref_5be19(&mut (*v8_flags.p()).battery_saver_mode.value());
        }
        __atomic_base_bool_0::to_bool(&raw const (*this).battery_saver_mode_enabled_.base)
    }

    #[inline]
    pub unsafe fn MemorySaverModeEnabled(this: *mut Self) -> bool {
        if (*v8_flags.p()).optimize_for_size.to_bool() {
            return true;
        }
        if (*v8_flags.p()).memory_saver_mode.value().base.base.base.base.base.has_value() {
            return *optional_bool::__Cr_op_deref_5be19(&mut (*v8_flags.p()).memory_saver_mode.value());
        }
        __atomic_base_bool_0::to_bool(&raw const (*this).memory_saver_mode_enabled_.base)
    }

    #[inline]
    pub unsafe fn set_allow_atomics_wait(this: *mut Self, set: bool) { (*this).allow_atomics_wait_ = set; }

    #[inline]
    pub unsafe fn allow_atomics_wait(this: *mut Self) -> bool { (*this).allow_atomics_wait_ }

    #[inline]
    pub unsafe fn elements_deletion_counter(this: *mut Self) -> usize { (*this).elements_deletion_counter_ }

    #[inline]
    pub unsafe fn set_elements_deletion_counter(this: *mut Self, value: usize) {
        (*this).elements_deletion_counter_ = value;
    }

    #[inline]
    pub unsafe fn top_backup_incumbent_scope(this: *const Self) -> *const Context_BackupIncumbentScope {
        (*Self::thread_local_top_const(this)).top_backup_incumbent_scope_
    }

    #[inline]
    pub unsafe fn set_top_backup_incumbent_scope(
        this: *mut Self,
        top_backup_incumbent_scope: *const Context_BackupIncumbentScope,
    ) {
        (*Self::thread_local_top(this)).top_backup_incumbent_scope_ = top_backup_incumbent_scope;
    }

    #[inline]
    pub unsafe fn main_thread_local_isolate(this: *mut Self) -> *mut LocalIsolate {
        (*this).main_thread_local_isolate_.get()
    }

    #[inline]
    pub unsafe fn AsIsolate(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn AsLocalIsolate(this: *mut Self) -> *mut LocalIsolate { Self::main_thread_local_isolate(this) }

    #[inline]
    pub unsafe fn GetMainThreadIsolateUnsafe(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn external_pointer_table(this: *mut Self) -> *mut ExternalPointerTable {
        &raw mut (*this).isolate_data_.external_pointer_table_
    }

    #[inline]
    pub unsafe fn shared_external_pointer_table(this: *mut Self) -> *mut ExternalPointerTable {
        (*this).isolate_data_.shared_external_pointer_table_
    }

    #[inline]
    pub unsafe fn shared_external_pointer_space(this: *mut Self) -> *mut ExternalPointerTable_Space {
        (*this).shared_external_pointer_space_
    }

    #[inline]
    pub unsafe fn shared_external_pointer_table_address_address(this: *mut Self) -> usize {
        &raw mut (*this).isolate_data_.shared_external_pointer_table_ as usize
    }

    #[inline]
    pub unsafe fn cpp_heap_pointer_table(this: *mut Self) -> *mut CppHeapPointerTable {
        &raw mut (*this).isolate_data_.cpp_heap_pointer_table_
    }

    #[inline]
    pub unsafe fn trusted_pointer_table(this: *mut Self) -> *mut TrustedPointerTable {
        &raw mut (*this).isolate_data_.trusted_pointer_table_
    }

    #[inline]
    pub unsafe fn shared_trusted_pointer_table(this: *mut Self) -> *mut TrustedPointerTable {
        (*this).isolate_data_.shared_trusted_pointer_table_
    }

    #[inline]
    pub unsafe fn shared_trusted_pointer_space(this: *mut Self) -> *mut ExternalEntityTable_cae5_Space {
        (*this).shared_trusted_pointer_space_
    }

    #[inline]
    pub unsafe fn trusted_pointer_publishing_scope(this: *const Self) -> *mut TrustedPointerPublishingScope {
        (*this).isolate_data_.trusted_pointer_publishing_scope_
    }

    #[inline]
    pub unsafe fn set_trusted_pointer_publishing_scope(this: *mut Self, scope: *mut TrustedPointerPublishingScope) {
        (*this).isolate_data_.trusted_pointer_publishing_scope_ = scope;
    }

    #[inline]
    pub unsafe fn js_dispatch_table(this: *mut Self) -> *mut JSDispatchTable {
        &raw mut (*this).isolate_data_.js_dispatch_table_
    }

    #[inline]
    pub unsafe fn continuation_preserved_embedder_data_address(this: *mut Self) -> usize {
        &raw mut (*this).isolate_data_.continuation_preserved_embedder_data_ as usize
    }

    #[inline]
    pub unsafe fn current_microtask_native_context(this: *const Self) -> Tagged_Object {
        (*this).isolate_data_.current_microtask_native_context_
    }

    #[inline]
    pub unsafe fn set_current_microtask_native_context(this: *mut Self, context: Tagged_Object) {
        (*this).isolate_data_.current_microtask_native_context_ = context;
    }

    #[inline]
    pub unsafe fn current_microtask_native_context_address(this: *mut Self) -> usize {
        &raw mut (*this).isolate_data_.current_microtask_native_context_ as usize
    }

    // Returns true when this isolate contains the shared spaces.
    #[inline]
    pub unsafe fn is_shared_space_isolate(this: *const Self) -> bool { (*this).is_shared_space_isolate_ }

    // Returns the isolate that owns the shared spaces.
    #[inline]
    pub unsafe fn shared_space_isolate(this: *const Self) -> *mut Self {
        *optional_Isolate_ptr::value(&raw const (*this).shared_space_isolate_)
    }

    // Returns true when this isolate supports allocation in shared spaces.
    #[inline]
    pub unsafe fn has_shared_space(this: *const Self) -> bool {
        !(*optional_Isolate_ptr::value(&raw const (*this).shared_space_isolate_)).is_null()
    }

    #[inline]
    pub unsafe fn global_safepoint(this: *const Self) -> *mut GlobalSafepoint {
        IsolateGroup::global_safepoint(Self::isolate_group(this))
    }

    #[inline]
    pub unsafe fn owns_shareable_data(this: *mut Self) -> bool { (*this).owns_shareable_data_ }

    #[inline]
    pub unsafe fn log_object_relocation(this: *const Self) -> bool { (*this).log_object_relocation_ }

    // TODO(pthier): Unify with owns_shareable_data() once the flag
    // --shared-string-table is removed.
    #[inline]
    pub unsafe fn OwnsStringTables(this: *const Self) -> bool {
        !FlagValues::shared_string_table.to_bool() || Self::is_shared_space_isolate(this)
    }

    #[inline]
    pub unsafe fn wasm_stacks(this: *mut Self) -> *mut vector_unique_ptr_StackMemory { &raw mut (*this).wasm_stacks_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate_EnableRoAllocationForSnapshotScope {
    pub isolate_: *mut Isolate,
}

impl rt::Destroy for Isolate_EnableRoAllocationForSnapshotScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Isolate_EnableRoAllocationForSnapshotScope) {
        Isolate_EnableRoAllocationForSnapshotScope::dtor(this)
    }
}

impl Isolate_EnableRoAllocationForSnapshotScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let this = Self { isolate_: isolate };
        rt::check!(
            !(*this.isolate_).enable_ro_allocation_for_snapshot_,
            V8_Fatal,
            c"!isolate_->enable_ro_allocation_for_snapshot_"
        );
        (*this.isolate_).enable_ro_allocation_for_snapshot_ = true;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(
            (*(*this).isolate_).enable_ro_allocation_for_snapshot_,
            V8_Fatal,
            c"isolate_->enable_ro_allocation_for_snapshot_"
        );
        (*(*this).isolate_).enable_ro_allocation_for_snapshot_ = false;
    }
}

impl Isolate {
    #[inline]
    pub unsafe fn enable_ro_allocation_for_snapshot(this: *const Self) -> bool {
        (*this).enable_ro_allocation_for_snapshot_
    }

    #[inline]
    pub unsafe fn set_battery_saver_mode_enabled(this: *mut Self, battery_saver_mode_enabled: bool) {
        atomic_bool::op_assign(&raw mut (*this).battery_saver_mode_enabled_, battery_saver_mode_enabled);
    }

    #[inline]
    pub unsafe fn set_memory_saver_mode_enabled(this: *mut Self, memory_saver_mode_enabled: bool) {
        atomic_bool::op_assign(&raw mut (*this).memory_saver_mode_enabled_, memory_saver_mode_enabled);
    }

    // Returns true if the debugger has mutated a context slot marked as
    // kNotAssigned in ScopeInfo, making the kNotAssigned flag unreliable for
    // constant-folding optimizations in this isolate.
    #[inline]
    pub unsafe fn is_context_slot_not_assigned_unreliable(this: *const Self) -> bool {
        __atomic_base_bool_0::load(
            &raw const (*this).context_slot_not_assigned_is_unreliable_.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn set_wasm_revec_verifier_for_test(this: *mut Self, verifier: *mut WasmRevecVerifier) {
        (*this).wasm_revec_verifier_for_test_ = verifier;
    }

    #[inline]
    pub unsafe fn wasm_revec_verifier_for_test(this: *const Self) -> *mut WasmRevecVerifier {
        (*this).wasm_revec_verifier_for_test_
    }

    #[inline]
    pub unsafe fn IsFrozen(this: *const Self) -> bool { (*this).is_frozen_ }

    #[inline]
    pub unsafe fn Freeze(this: *mut Self, is_frozen: bool) {
        (*this).is_frozen_ = is_frozen;
        if (*v8_flags.p()).freeze_forces_marking_finalization.to_bool() && Self::IsFrozen(this) {
            // We will either finalize an ongoing GC, or simply do a GC to reclaim
            // any unreachable memory.
            Heap::FinalizeIncrementalMarkingAtomicallyIfRunning(Self::heap(this), garbage_collection_reason::kFrozen);
        }
    }

    #[inline]
    pub unsafe fn task_runner(this: *const Self) -> shared_ptr_TaskRunner {
        shared_ptr_TaskRunner::__Cr_new_shared_ptr_TaskRunner_ref_d9fb6((*this).task_runner_)
    }

    // See IsolateForSandbox.
    #[inline]
    pub unsafe fn ForSandbox(this: *mut Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate_ThreadDataTable {
    pub table_: unordered_map_ThreadId_76b7,
}

impl Isolate_ThreadDataTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unordered_map_ThreadId_76b7::dtor(&raw mut (*this).table_); }

    #[inline]
    pub unsafe fn new() -> Self { Self { table_: unordered_map_ThreadId_76b7::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate_ThreadDataTable_Hasher {
    pub _empty: u8,
}

impl Isolate_ThreadDataTable_Hasher {
    #[inline]
    pub unsafe fn call(self, t: ThreadId) -> usize {
        (*(&mut rt::zeroed!(hash_i32) as *mut hash_i32 as *const __hash_impl_i32)).call(t.ToInteger())
    }
}

// These items form a stack synchronously with threads Enter'ing and Exit'ing
// the Isolate. The top of the stack points to a thread which is currently
// running the Isolate. When the stack is empty, the Isolate is considered
// not entered by any thread and can be Disposed.
// If the same thread enters the Isolate more than once, the entry_count_
// is incremented rather then a new item pushed to the stack.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate_EntryStackItem {
    pub entry_count: i32,
    pub previous_thread_data: *mut Isolate_PerIsolateThreadData,
    pub previous_isolate: *mut Isolate,
    pub previous_item: *mut Isolate_EntryStackItem,
}

impl Isolate_EntryStackItem {
    #[inline]
    pub unsafe fn new(
        previous_thread_data: *mut Isolate_PerIsolateThreadData,
        previous_isolate: *mut Isolate,
        previous_item: *mut Self,
    ) -> Self {
        Self { entry_count: 1, previous_thread_data, previous_isolate, previous_item }
    }
}

impl Isolate {
    #[inline]
    pub unsafe fn HasIsolatePromiseHooks(this: *const Self) -> bool {
        BitField_bool_1_1::decode((*this).promise_hook_flags_)
    }

    #[inline]
    pub unsafe fn HasAsyncEventDelegate(this: *const Self) -> bool {
        BitField_bool_2_1::decode((*this).promise_hook_flags_)
    }
}

// The cache stores the most recently accessed {locales,obj} pair for each
// cache type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate_ICUObjectCacheEntry {
    pub locales: string,
    pub obj: shared_ptr_UMemory,
}

impl rt::Destroy for Isolate_ICUObjectCacheEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut Isolate_ICUObjectCacheEntry) { Isolate_ICUObjectCacheEntry::dtor(this) }
}

impl Isolate_ICUObjectCacheEntry {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).locales, &raw mut (*p1).locales);
        shared_ptr_UMemory::op_assign(&raw mut (*this).obj, &raw mut (*p1).obj);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr_UMemory::dtor(&raw mut (*this).obj);
        string::dtor(&raw mut (*this).locales);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        string::ctor(&raw mut (*this).locales);
        (*this).obj = shared_ptr_UMemory::new();
    }

    #[inline]
    pub unsafe fn ctor_string(this: *mut Self, locales: *mut string, mut obj: shared_ptr_UMemory) {
        let _obj = rt::guard(&raw mut obj);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).locales, locales);
        (*this).obj = shared_ptr_UMemory::__Cr_new_shared_ptr_UMemory_ref_22a06(&raw mut obj);
    }
}

impl Isolate {
    // Delete new/delete operators to ensure that Isolate::New() and
    // Isolate::Delete() are used for Isolate creation and deletion.
    #[inline]
    pub unsafe fn op_new(p1: usize, ptr: *mut rt::c_void) -> *mut rt::c_void { ptr }
}

// SaveContext scopes save the current context on the Isolate on creation, and
// restore it on destruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaveContext {
    pub isolate_: *mut Isolate,
    pub context_: Handle_Context,
    pub topmost_script_having_context_: Handle_Context,
}

impl rt::Destroy for SaveContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut SaveContext) { SaveContext::dtor(this) }
}

// Like SaveContext, but also switches the Context to a new one in the
// constructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaveAndSwitchContext {
    pub base: SaveContext,
}

impl rt::Destroy for SaveAndSwitchContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut SaveAndSwitchContext) { SaveAndSwitchContext::dtor(this) }
}

impl SaveAndSwitchContext {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SaveContext::dtor(this as *mut SaveContext); }
}

// A scope which sets the given isolate's context to null for its lifetime to
// ensure that code does not make assumptions on a context being available.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullContextScope {
    pub base: SaveAndSwitchContext,
}

impl rt::Destroy for NullContextScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NullContextScope) { NullContextScope::dtor(this) }
}

impl NullContextScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SaveAndSwitchContext::dtor(this as *mut SaveAndSwitchContext); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        SaveAndSwitchContext::ctor(this as *mut SaveAndSwitchContext, isolate, Tagged_Context::new());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionAccess {
    pub isolate_: *mut Isolate,
}

impl rt::Destroy for ExecutionAccess {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExecutionAccess) { ExecutionAccess::dtor(this) }
}

impl ExecutionAccess {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let this = Self { isolate_: isolate };
        Self::Lock(isolate);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Unlock((*this).isolate_); }

    #[inline]
    pub unsafe fn Lock(isolate: *mut Isolate) { RecursiveMutex::Lock(Isolate::break_access(isolate)); }

    #[inline]
    pub unsafe fn Unlock(isolate: *mut Isolate) { RecursiveMutex::Unlock(Isolate::break_access(isolate)); }
}

// Support for checking for stack-overflows.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackLimitCheck {
    pub isolate_: *mut Isolate,
}

impl StackLimitCheck {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { isolate_: isolate } }

    // Use this to check for stack-overflows in C++ code.
    #[inline]
    pub unsafe fn HasOverflowed(self) -> bool {
        let stack_guard = Isolate::stack_guard(self.isolate_);
        GetCurrentStackPosition() < StackGuard::real_climit(stack_guard)
    }

    #[inline(always)]
    pub unsafe fn InterruptRequested(this: *mut Self, level_: StackGuard_InterruptLevel) -> bool {
        let stack_guard = Isolate::stack_guard((*this).isolate_);
        if level_ == stack_guard_interrupt_level::kAnyEffect {
            return GetCurrentStackPosition() < StackGuard::climit(stack_guard);
        }
        StackGuard::CheckInterrupt(stack_guard, StackGuard::InterruptLevelMask(level_))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceFailureMessage {
    pub start_marker_: usize,
    pub isolate_: *mut Isolate,
    pub ptrs_: [usize; 64],
    pub middle_marker_: usize,
    pub code_objects_: [usize; 4],
    pub js_stack_trace_: [i8; 32768],
    pub end_marker_: usize,
}

pub type StackTraceFailureMessage_StackTraceMode = u32;
impl StackTraceFailureMessage {
    pub const kIncludeStackTrace: StackTraceFailureMessage_StackTraceMode = 0;
    pub const kDontIncludeStackTrace: StackTraceFailureMessage_StackTraceMode = 1;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        mode: StackTraceFailureMessage_StackTraceMode,
        ptrs: initializer_list_void_ptr,
    ) {
        Self::ctor_usize_ptr(this, isolate, mode, ptrs.begin() as *const usize, ptrs.size());
    }

    pub const kStartMarker: usize = 0xdecade30;

    pub const kMiddleMarker: usize = 0xdecade33;

    pub const kEndMarker: usize = 0xdecade36;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexGuardIfOffThread_Isolate {
    pub _empty: u8,
}

impl MutexGuardIfOffThread_Isolate {
    #[inline]
    pub unsafe fn new(mutex: *mut Mutex, isolate: *mut Isolate) -> Self { Self { _empty: 0 } }
}

// Set the current isolate for the thread *without* entering the isolate. Used
// e.g. by background GC threads to be able to access pointer tables.
// This subsumes a `PtrComprCageAccessScope` which is needed in the same
// contexts in order to be able to access on-heap objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetCurrentIsolateScope {
    pub previous_isolate_: *mut Isolate,
}

impl rt::Destroy for SetCurrentIsolateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetCurrentIsolateScope) { SetCurrentIsolateScope::dtor(this) }
}
