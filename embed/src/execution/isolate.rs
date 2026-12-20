// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/isolate-inl.h, src/execution/isolate.cc, src/execution/isolate.h
// What libv8.so has in another form than src/execution/isolate.rs, or alone.

use super::*;
use crate::include::{v8_context, v8_platform, v8_primitive};
use crate::include::v8_array_buffer::ArrayBufferAllocatorVtable;
use crate::include::v8_platform::{AllocatorVtable, PlatformVtable};
use crate::include::v8_weak_callback_info::WeakCallbackInfoVoid;
use crate::lib::algorithm::find_fn;
use crate::lib::atomic::AtomicPtrMemoryRange;
use crate::lib::functional::function_8_2;
use crate::lib::iterator::{WrapIterFnPtr, eq_wrap_iter_fn};
use crate::lib::utility::PairFn_3;
use crate::lib::vector::VectorFn_4;
use crate::src::base::logging::unreachable;
use crate::src::bigint::bigint::Platform;
use crate::src::objects::objects::print;

pub unsafe extern "C" fn default_wasm_async_resolve_promise_callback_c(
    p0: *mut v8_isolate::Isolate,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: i32,
) {
    default_wasm_async_resolve_promise_callback(
        p0,
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        WasmAsyncSuccess::from_raw(p4),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate {
    /// This class contains a collection of data accessible from both C++ runtime
    /// and compiled code (including assembly stubs, builtins, interpreter bytecode
    /// handlers and optimized code).
    pub isolate_data: IsolateData,
    /// Set to true if this isolate is used as main isolate with a shared space.
    pub is_shared_space_isolate: bool,
    pub isolate_group: *mut IsolateGroup,
    pub heap: Heap,
    pub read_only_heap: *mut ReadOnlyHeap,
    /// These are guaranteed empty when !owns_string_tables().
    pub string_table: unique_ptr<StringTable, default_delete<StringTable>>,
    pub string_forwarding_table: unique_ptr<StringForwardingTable, default_delete<StringForwardingTable>>,
    pub id: i32,
    pub entry_stack: AtomicPtr<*mut EntryStackItem, __cxx_atomic_base_impl<*mut EntryStackItem>>,
    pub stack_trace_nesting_level: i32,
    pub was_locker_ever_used: AtomicBool,
    pub incomplete_message: *mut StringStream,
    pub bootstrapper: *mut Bootstrapper,
    pub tiering_manager: *mut TieringManager,
    pub compilation_cache: *mut CompilationCache,
    pub async_counters: shared_ptr<Counters>,
    pub break_access: RecursiveMutex,
    pub feedback_vector_access: Mutex,
    pub internalized_string_access: Mutex,
    pub full_transition_array_access: Mutex,
    pub shared_function_info_access: Mutex,
    pub map_updater_access: Mutex,
    pub boilerplate_migration_access: Mutex,
    pub v8_file_logger: *mut V8FileLogger,
    pub load_stub_cache: *mut StubCache,
    pub store_stub_cache: *mut StubCache,
    pub define_own_stub_cache: *mut StubCache,
    pub has_stub_cache: *mut StubCache,
    pub current_deoptimizer: *mut Deoptimizer,
    pub deoptimizer_lazy_throw: bool,
    pub materialized_object_store: *mut MaterializedObjectStore,
    pub capture_stack_trace_for_uncaught_exceptions: bool,
    pub stack_trace_for_uncaught_exceptions_frame_limit: i32,
    pub stack_trace_for_uncaught_exceptions_options: StackTraceOptions,
    pub descriptor_lookup_cache: *mut DescriptorLookupCache,
    pub unicode_cache: *mut UnicodeCache,
    pub allocator: *mut AccountingAllocator,
    pub inner_pointer_to_code_cache: *mut InnerPointerToCodeCache,
    pub global_handles: *mut GlobalHandles,
    pub traced_handles: TracedHandles,
    pub eternal_handles: *mut EternalHandles,
    pub thread_manager: *mut ThreadManager,
    pub bigint_processor: *mut Processor,
    pub runtime_state: RuntimeState,
    pub builtins: Builtins,
    pub builtins_effects_analyzer: *mut BuiltinsEffectsAnalyzer,
    pub setup_delegate: *mut SetupIsolateDelegate,
    pub num_active_deserializers: atomic<i32, AtomicBaseTrue<i32>>,
    pub regexp_stack: *mut Stack,
    pub regexp_indices: vector<i32, allocator<i32>>,
    /// Necessary in order to avoid memory leaks in the presence of
    /// TerminateExecution exceptions.
    pub active_dynamic_regexp_result_vectors: UnorderedSetI32Ptr,
    pub date_cache: *mut DateCache,
    pub random_number_generator: *mut RandomNumberGenerator,
    pub fuzzer_rng: *mut RandomNumberGenerator,
    pub release_cpp_heap_callback: Option<unsafe extern "C" fn(usize)>,
    pub promise_hook: Option<unsafe extern "C" fn(i32, usize, usize)>,
    pub host_import_module_dynamically_callback:
        Option<unsafe extern "C" fn(usize, usize, usize, usize, usize) -> usize>,
    pub host_import_module_with_phase_dynamically_callback:
        Option<unsafe extern "C" fn(usize, usize, usize, usize, i32, usize) -> usize>,
    pub code_coverage_mode: AtomicCoverageMode,
    pub battery_saver_mode_enabled: AtomicBool,
    pub memory_saver_mode_enabled: AtomicBool,
    pub context_slot_not_assigned_is_unreliable: AtomicBool,
    pub host_initialize_import_meta_object_callback: Option<unsafe extern "C" fn(usize, usize, usize)>,
    pub host_create_shadow_realm_context_callback: Option<unsafe extern "C" fn(usize) -> usize>,
    pub default_locale: string,
    pub icu_object_cache: [ICUObjectCacheEntry; Isolate::ICU_OBJECT_CACHE_TYPE_COUNT as usize],
    /// Whether the isolate has been created for snapshotting.
    pub serializer_enabled: bool,
    /// True if fatal error has been signaled for this isolate.
    pub has_fatal_error: bool,
    /// True if this isolate was initialized from a snapshot.
    pub initialized_from_snapshot: bool,
    /// True if short builtin calls optimization is enabled.
    pub is_short_builtin_calls_enabled: bool,
    /// The isolate current's priority. This flag is used to prioritize
    /// between memory usage and latency.
    pub priority: AtomicIsolatePriority,
    /// Indicates whether the isolate owns shareable data.
    /// Only false for client isolates attached to a shared isolate.
    pub owns_shareable_data: bool,
    pub log_object_relocation: bool,
    /// Base address of the pointer compression cage containing external code
    /// space, when external code space is enabled.
    pub code_cage_base: usize,
    /// Time stamp at initialization.
    pub time_millis_at_init: f64,
    pub debug: *mut Debug,
    pub logger: *mut Logger,
    pub ast_string_constants: *const AstStringConstants,
    pub interpreter: *mut Interpreter,
    pub compiler_cache: *mut PerIsolateCompilerCache,
    /// The following zone is for compiler-related objects that should live
    /// through all compilations (and thus all JSHeapBroker instances).
    pub compiler_zone: *mut Zone,
    pub lazy_compile_dispatcher: unique_ptr<LazyCompileDispatcher, default_delete<LazyCompileDispatcher>>,
    pub baseline_batch_compiler: *mut BaselineBatchCompiler,
    pub maglev_concurrent_dispatcher: *mut MaglevConcurrentDispatcher,
    pub api_interrupts_queue: QueueFn,
    pub api_interrupt_depth: i32,
    pub exception_behavior: Option<unsafe extern "C" fn(*const i8, *const i8)>,
    pub oom_behavior: Option<unsafe extern "C" fn(*const i8, *const OOMDetails, *mut rt::c_void)>,
    pub oom_callback_data: *mut rt::c_void,
    pub event_logger: Option<unsafe extern "C" fn(*const i8, i32)>,
    pub modify_code_gen_callback:
        Option<unsafe extern "C" fn(usize, usize, bool) -> ModifyCodeGenerationFromStringsResult>,
    pub dynamic_script_callback: Option<unsafe extern "C" fn(usize, i32)>,
    pub allow_wasm_code_gen_callback: Option<unsafe extern "C" fn(usize, usize) -> bool>,
    pub wasm_module_callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize) -> bool>,
    pub deprecated_wasm_module_callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>) -> bool>,
    pub wasm_instance_callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize) -> bool>,
    pub deprecated_wasm_instance_callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>) -> bool>,
    pub sharedarraybuffer_constructor_enabled_callback: Option<unsafe extern "C" fn(usize) -> bool>,
    pub wasm_streaming_callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
    pub wasm_async_resolve_promise_callback:
        Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize, usize, usize, i32)>,
    pub wasm_load_source_map_callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *const i8) -> usize>,
    pub wasm_custom_descriptors_enabled_callback: Option<unsafe extern "C" fn(usize) -> bool>,
    pub is_js_api_wrapper_native_error_callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize) -> bool>,
    pub array_buffer_detach_callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize)>,
    pub relocatable_top: *mut Relocatable,
    pub string_stream_debug_object_cache: *mut VectorHeapObjectHandle,
    pub string_stream_current_security_token: TaggedObject,
    pub api_external_references: *const isize,
    pub external_reference_map: *mut AddressToIndexHashMap,
    pub root_index_map: *mut HeapObjectToIndexHashMap,
    pub code_tracer: *mut CodeTracer,
    pub promise_reject_callback: Option<unsafe extern "C" fn(PromiseRejectMessage)>,
    pub exception_propagation_callback: Option<unsafe extern "C" fn(ExceptionPropagationMessage)>,
    pub snapshot_blob: *const StartupData,
    pub code_and_metadata_size: i32,
    pub bytecode_and_metadata_size: i32,
    pub external_script_source_size: i32,
    pub num_cpu_profilers: usize,
    pub formatting_stack_trace: bool,
    pub disable_bytecode_flushing: bool,
    pub last_console_context_id: i32,
    pub inspector: *mut V8Inspector,
    pub node_observer: *mut NodeObserver,
    pub javascript_execution_assert: bool,
    pub javascript_execution_throws: bool,
    pub javascript_execution_dump: bool,
    pub javascript_execution_counter: u32,
    pub deoptimization_assert: bool,
    pub compilation_assert: bool,
    pub no_exception_assert: bool,
    pub js_object_modification_assert: bool,
    pub allow_side_effects_in_interrupt_handler: bool,
    pub wasm_switch_to_the_central_stack_counter: u32,
    pub jsregexp_static_offsets_vector: [i32; Isolate::JS_REGEXP_STATIC_OFFSETS_VECTOR_SIZE as usize],
    pub bad_char_shift_table: [i32; Isolate::UC16_ALPHABET_SIZE as usize],
    pub good_suffix_shift_table: [i32; (Isolate::BM_MAX_SHIFT + 1) as usize],
    pub suffix_table: [i32; (Isolate::BM_MAX_SHIFT + 1) as usize],
    pub default_microtask_queue: BasicPersistent<MicrotaskQueue, StrongPersistentPolicy>,
    /// This list is used for visiting Microtask objects within live
    /// microtask queues during atomic pause.
    pub microtask_queues: VectorMicrotaskQueue,
    pub detailed_source_positions_for_profiling: bool,
    pub preprocessing_exception: bool,
    pub optimizing_compile_dispatcher: *mut OptimizingCompileDispatcher,
    pub persistent_handles_list: unique_ptr<PersistentHandlesList, default_delete<PersistentHandlesList>>,
    pub force_slow_path: bool,
    /// Certain objects may be allocated in RO space if suitable for the snapshot.
    pub enable_ro_allocation_for_snapshot: bool,
    pub initialized: bool,
    pub jitless: bool,
    pub next_optimization_id: atomic<i32, AtomicBaseTrue<i32>>,
    pub next_unique_sfi_id: atomic<u32, AtomicBaseTrue<u32>>,
    pub next_module_async_evaluation_ordinal: u32,
    /// Vector of callbacks before a Call starts execution.
    pub before_call_entered_callbacks: VectorFn_4,
    /// Vector of callbacks when a Call completes.
    pub call_completed_callbacks: VectorFn_4,
    pub use_counter_callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u32)>,
    pub turbo_statistics: shared_ptr<CompilationStatistics>,
    pub maglev_statistics: shared_ptr<CompilationStatistics>,
    pub metrics_recorder: shared_ptr<Recorder>,
    pub last_recorder_context_id: usize,
    pub recorder_context_id_map: UnorderedMapContext,
    pub last_long_task_stats_counter: usize,
    pub long_task_stats: LongTaskStats,
    pub startup_object_cache: vector<TaggedObject, allocator<TaggedObject>>,
    /// When sharing data among Isolates (e.g. v8_flags.shared_string_table), only
    /// the shared Isolate populates this and client Isolates reference that copy.
    ///
    /// Otherwise this is populated for all Isolates.
    pub shared_heap_object_cache: vector<TaggedObject, allocator<TaggedObject>>,
    /// Used during builtins compilation to build the builtins constants table,
    /// which is stored on the root list prior to serialization.
    pub builtins_constants_table_builder: *mut BuiltinsConstantsTableBuilder,
    pub embedded_blob_code: *const u8,
    pub embedded_blob_code_size: u32,
    pub embedded_blob_data: *const u8,
    pub embedded_blob_data_size: u32,
    pub array_buffer_allocator: *mut ArrayBufferAllocator,
    pub array_buffer_allocator_shared: shared_ptr<ArrayBufferAllocator>,
    pub array_buffer_max_size: usize,
    pub task_runner: shared_ptr<TaskRunner>,
    pub futex_wait_list_node: FutexWaitListNode,
    pub cancelable_task_manager: *mut CancelableTaskManager,
    pub console_delegate: BasicPersistent<ConsoleDelegate, StrongPersistentPolicy>,
    pub async_event_delegate: *mut AsyncEventDelegate,
    pub promise_hook_flags: u32,
    pub current_async_task_id: u32,
    pub main_thread_local_isolate: unique_ptr<LocalIsolate, default_delete<LocalIsolate>>,
    pub abort_on_uncaught_exception_callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> bool>,
    pub allow_atomics_wait: bool,
    pub managed_ptr_destructors_mutex: Mutex,
    pub managed_ptr_destructors_head: *mut ManagedPtrDestructor,
    /// This is only maintained by the shared-space isolate, otherwise it is
    /// always null.
    pub shared_managed_ptr_destructors_head: *mut ManagedPtrDestructor,
    pub elements_deletion_counter: usize,
    pub tracing_cpu_profiler: unique_ptr<TracingCpuProfilerImpl, default_delete<TracingCpuProfilerImpl>>,
    pub embedded_file_writer: *mut EmbeddedFileWriterInterface,
    pub prepare_stack_trace_callback: Option<unsafe extern "C" fn(usize, usize, usize) -> usize>,
    /// TODO(kenton@cloudflare.com): This mutex can be removed if
    /// thread_data_table is always accessed under the isolate lock. I do not
    /// know if this is the case, so I'm preserving it for now.
    pub thread_data_table_mutex: Mutex,
    pub thread_data_table: ThreadDataTable,
    /// Stores the isolate containing the shared space.
    pub shared_space_isolate: optional<*mut Isolate>,
    /// Stores the external pointer table space for the shared external pointer
    /// table.
    pub shared_external_pointer_space: *mut ExternalPointerTableSpace,
    /// Stores the trusted pointer table space for the shared trusted pointer
    /// table.
    pub shared_trusted_pointer_space: *mut ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>,
    /// Client isolates list managed by GlobalSafepoint.
    pub global_safepoint_prev_client_isolate: *mut Isolate,
    pub global_safepoint_next_client_isolate: *mut Isolate,
    /// A signal-safe vector of heap pages containing code. Used with the
    /// v8::Unwinder API.
    pub code_pages: AtomicPtrMemoryRange,
    pub code_pages_buffer1: vector<MemoryRange, allocator<MemoryRange>>,
    pub code_pages_buffer2: vector<MemoryRange, allocator<MemoryRange>>,
    /// The mutex only guards adding pages, the retrieval is signal safe.
    pub code_pages_mutex: Mutex,
    /// Stack size set with ResourceConstraints or Isolate::set_stack_limit, in
    /// bytes. This is initialized with value of --stack-size.
    pub stack_size: usize,
    pub wasm_shared_canonical_types_mutex: Mutex,
    pub wasm_code_look_up_cache: *mut WasmCodeLookupCache,
    pub wasm_stacks: VectorStackMemory,
    pub wasm_orphaned_handle: *mut WasmOrphanedGlobalHandle,
    pub stack_pool: StackPool,
    pub allocate_crash_key_string_callback:
        function_8_2<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void>,
    pub set_crash_key_string_callback:
        function_8_2<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)>,
    pub wasm_revec_verifier_for_test: *mut WasmRevecVerifier,
    pub is_frozen: bool,
}

impl Isolate {
    /// Access to top context (where the current function object was created).
    #[inline]
    pub unsafe fn context(this: *const Self) -> Tagged<Context> { (*Self::thread_local_top(this)).context }

    #[inline]
    pub unsafe fn context_address(this: *mut Self) -> *mut Tagged<Context> {
        &raw mut (*Self::thread_local_top_mut(this)).context
    }

    /// The "topmost script-having execution context" from the Web IDL spec
    /// (i.e. the context of the topmost user JavaScript code, see
    /// https://html.spec.whatwg.org/multipage/webappapis.html#topmost-script-having-execution-context)
    /// if known or Context::NO_CONTEXT otherwise.
    #[inline]
    pub unsafe fn topmost_script_having_context(this: *const Self) -> Tagged<Context> {
        (*Self::thread_local_top(this)).topmost_script_having_context
    }

    #[inline]
    pub unsafe fn topmost_script_having_context_address(this: *mut Self) -> *mut Tagged<Context> {
        &raw mut (*Self::thread_local_top_mut(this)).topmost_script_having_context
    }

    #[inline]
    pub unsafe fn allow_wasm_code_gen_callback(
        this: *const Self,
    ) -> Option<unsafe extern "C" fn(usize, usize) -> bool> {
        (*this).allow_wasm_code_gen_callback
    }

    #[inline]
    pub unsafe fn array_buffer_detach_callback(
        this: *const Self,
    ) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize)> {
        (*this).array_buffer_detach_callback
    }

    #[inline]
    pub unsafe fn deprecated_wasm_instance_callback(
        this: *const Self,
    ) -> Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>) -> bool> {
        (*this).deprecated_wasm_instance_callback
    }

    #[inline]
    pub unsafe fn deprecated_wasm_module_callback(
        this: *const Self,
    ) -> Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>) -> bool> {
        (*this).deprecated_wasm_module_callback
    }

    #[inline]
    pub unsafe fn dynamic_script_callback(this: *const Self) -> Option<unsafe extern "C" fn(usize, i32)> {
        (*this).dynamic_script_callback
    }

    #[inline]
    pub unsafe fn event_logger(this: *const Self) -> Option<unsafe extern "C" fn(*const i8, i32)> {
        (*this).event_logger
    }

    #[inline]
    pub unsafe fn exception_behavior(this: *const Self) -> Option<unsafe extern "C" fn(*const i8, *const i8)> {
        (*this).exception_behavior
    }

    #[inline]
    pub unsafe fn modify_code_gen_callback(
        this: *const Self,
    ) -> Option<unsafe extern "C" fn(usize, usize, bool) -> ModifyCodeGenerationFromStringsResult> {
        (*this).modify_code_gen_callback
    }

    #[inline]
    pub unsafe fn oom_behavior(
        this: *const Self,
    ) -> Option<unsafe extern "C" fn(*const i8, *const OOMDetails, *mut rt::c_void)> {
        (*this).oom_behavior
    }

    #[inline]
    pub unsafe fn set_allow_wasm_code_gen_callback(
        this: *mut Self,
        value: Option<unsafe extern "C" fn(usize, usize) -> bool>,
    ) {
        (*this).allow_wasm_code_gen_callback = value;
    }

    #[inline]
    pub unsafe fn set_array_buffer_detach_callback(
        this: *mut Self,
        value: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize)>,
    ) {
        (*this).array_buffer_detach_callback = value;
    }

    #[inline]
    pub unsafe fn set_deprecated_wasm_instance_callback(
        this: *mut Self,
        value: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>) -> bool>,
    ) {
        (*this).deprecated_wasm_instance_callback = value;
    }

    #[inline]
    pub unsafe fn set_deprecated_wasm_module_callback(
        this: *mut Self,
        value: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>) -> bool>,
    ) {
        (*this).deprecated_wasm_module_callback = value;
    }

    #[inline]
    pub unsafe fn set_dynamic_script_callback(this: *mut Self, value: Option<unsafe extern "C" fn(usize, i32)>) {
        (*this).dynamic_script_callback = value;
    }

    #[inline]
    pub unsafe fn set_event_logger(this: *mut Self, value: Option<unsafe extern "C" fn(*const i8, i32)>) {
        (*this).event_logger = value;
    }

    #[inline]
    pub unsafe fn set_exception_behavior(this: *mut Self, value: Option<unsafe extern "C" fn(*const i8, *const i8)>) {
        (*this).exception_behavior = value;
    }

    #[inline]
    pub unsafe fn set_is_js_api_wrapper_native_error_callback(
        this: *mut Self,
        value: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize) -> bool>,
    ) {
        (*this).is_js_api_wrapper_native_error_callback = value;
    }

    #[inline]
    pub unsafe fn set_modify_code_gen_callback(
        this: *mut Self,
        value: Option<unsafe extern "C" fn(usize, usize, bool) -> ModifyCodeGenerationFromStringsResult>,
    ) {
        (*this).modify_code_gen_callback = value;
    }

    #[inline]
    pub unsafe fn set_oom_behavior(
        this: *mut Self,
        value: Option<unsafe extern "C" fn(*const i8, *const OOMDetails, *mut rt::c_void)>,
    ) {
        (*this).oom_behavior = value;
    }

    #[inline]
    pub unsafe fn set_sharedarraybuffer_constructor_enabled_callback(
        this: *mut Self,
        value: Option<unsafe extern "C" fn(usize) -> bool>,
    ) {
        (*this).sharedarraybuffer_constructor_enabled_callback = value;
    }

    #[inline]
    pub unsafe fn set_wasm_async_resolve_promise_callback(
        this: *mut Self,
        value: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize, usize, usize, i32)>,
    ) {
        (*this).wasm_async_resolve_promise_callback = value;
    }

    #[inline]
    pub unsafe fn set_wasm_custom_descriptors_enabled_callback(
        this: *mut Self,
        value: Option<unsafe extern "C" fn(usize) -> bool>,
    ) {
        (*this).wasm_custom_descriptors_enabled_callback = value;
    }

    #[inline]
    pub unsafe fn set_wasm_instance_callback(
        this: *mut Self,
        value: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize) -> bool>,
    ) {
        (*this).wasm_instance_callback = value;
    }

    #[inline]
    pub unsafe fn set_wasm_load_source_map_callback(
        this: *mut Self,
        value: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *const i8) -> usize>,
    ) {
        (*this).wasm_load_source_map_callback = value;
    }

    #[inline]
    pub unsafe fn set_wasm_module_callback(
        this: *mut Self,
        value: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize) -> bool>,
    ) {
        (*this).wasm_module_callback = value;
    }

    #[inline]
    pub unsafe fn set_wasm_streaming_callback(
        this: *mut Self,
        value: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
    ) {
        (*this).wasm_streaming_callback = value;
    }

    #[inline]
    pub unsafe fn sharedarraybuffer_constructor_enabled_callback(
        this: *const Self,
    ) -> Option<unsafe extern "C" fn(usize) -> bool> {
        (*this).sharedarraybuffer_constructor_enabled_callback
    }

    #[inline]
    pub unsafe fn wasm_async_resolve_promise_callback(
        this: *const Self,
    ) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize, usize, usize, i32)> {
        (*this).wasm_async_resolve_promise_callback
    }

    #[inline]
    pub unsafe fn wasm_custom_descriptors_enabled_callback(
        this: *const Self,
    ) -> Option<unsafe extern "C" fn(usize) -> bool> {
        (*this).wasm_custom_descriptors_enabled_callback
    }

    #[inline]
    pub unsafe fn wasm_instance_callback(
        this: *const Self,
    ) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize) -> bool> {
        (*this).wasm_instance_callback
    }

    #[inline]
    pub unsafe fn wasm_load_source_map_callback(
        this: *const Self,
    ) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *const i8) -> usize> {
        (*this).wasm_load_source_map_callback
    }

    #[inline]
    pub unsafe fn wasm_module_callback(
        this: *const Self,
    ) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize) -> bool> {
        (*this).wasm_module_callback
    }

    #[inline]
    pub unsafe fn wasm_streaming_callback(
        this: *const Self,
    ) -> Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)> {
        (*this).wasm_streaming_callback
    }
}

impl Isolate {
    #[inline]
    pub unsafe fn array_buffer_max_size_address(this: *mut Self) -> *mut usize {
        if (*this).array_buffer_max_size == 0 {
            (*this).array_buffer_max_size = ((**((*this).array_buffer_allocator
                as *const *const ArrayBufferAllocatorVtable))
                .max_allocation_size)((*this).array_buffer_allocator);
        }
        &raw mut (*this).array_buffer_max_size
    }

    pub unsafe extern "C" fn remove_context_id_callback_c(p0: *const WeakCallbackInfoVoid) {
        Self::remove_context_id_callback(p0)
    }
}

/// SaveContext scopes save the current context on the Isolate on creation, and
/// restore it on destruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaveContext {
    pub isolate: *mut Isolate,
    pub context: Handle<Context>,
    pub topmost_script_having_context: Handle<Context>,
}

impl NullContextScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        SaveAndSwitchContext::construct(this as *mut SaveAndSwitchContext, isolate, <Tagged<Context>>::new());
    }
}

impl Isolate {
    #[inline]
    pub unsafe fn set_context(this: *mut Self, context: Tagged<Context>) {
        (*Self::thread_local_top_mut(this)).context = context;
    }

    /// Returns the current native context.
    #[inline]
    pub unsafe fn native_context(this: *mut Self) -> Handle<NativeContext> {
        handle::<Tagged<NativeContext>, NativeContext>(Context::native_context(Self::context(this).arrow()), this)
    }

    #[inline]
    pub unsafe fn raw_native_context(this: *mut Self) -> Tagged<NativeContext> {
        Context::native_context(Self::context(this).arrow())
    }

    #[inline]
    pub unsafe fn set_topmost_script_having_context(this: *mut Self, context: Tagged<Context>) {
        (*Self::thread_local_top_mut(this)).topmost_script_having_context = context;
    }

    #[inline]
    pub unsafe fn clear_topmost_script_having_context(this: *mut Self) {
        const { assert!(Context::NO_CONTEXT == 0) };
        (*Self::thread_local_top_mut(this)).topmost_script_having_context = <Tagged<Context>>::new();
    }

    #[inline]
    pub unsafe fn get_incumbent_context(this: *mut Self) -> DirectHandle<NativeContext> {
        let maybe_topmost_script_having_context = Self::topmost_script_having_context(this);
        if !maybe_topmost_script_having_context.base.is_null() {
            // The topmost script-having context value is guaranteed to be valid only
            // inside the Api callback however direct calls of Api callbacks from
            // builtins or optimized code do not change the current VM state, so we
            // allow JS VM state too.
            let incumbent_context = Context::native_context(maybe_topmost_script_having_context.arrow());
            return direct_handle_tagged::<Tagged<NativeContext>, NativeContext>(incumbent_context, this);
        }
        Self::get_incumbent_context_slow(this)
    }

    #[inline]
    pub unsafe fn fire_before_call_entered_callback(this: *mut Self) {
        for callback in rt::each(
            VectorFn_4::begin_mut(&raw mut (*this).before_call_entered_callbacks).__i,
            VectorFn_4::end_mut(&raw mut (*this).before_call_entered_callbacks).__i,
        ) {
            rt::known(*callback)(this as *mut v8_isolate::Isolate);
        }
    }

    /// Returns the global object of the current context. It could be
    /// a builtin object, or a JS global object.
    #[inline]
    pub unsafe fn global_object(this: *mut Self) -> Handle<JSGlobalObject> {
        handle::<Tagged<JSGlobalObject>, JSGlobalObject>(Context::global_object(Self::context(this).arrow()), this)
    }

    /// Returns the global proxy object of the current context.
    #[inline]
    pub unsafe fn global_proxy(this: *mut Self) -> Handle<JSGlobalProxy> {
        handle::<Tagged<JSGlobalProxy>, JSGlobalProxy>(Context::global_proxy(Self::context(this).arrow()), this)
    }
}

impl Isolate {
    #[inline]
    pub unsafe fn accessor_property_descriptor_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::accessor_property_descriptor_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn aggregate_error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::aggregate_error_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn array_buffer_fun(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::array_buffer_fun(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn array_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::array_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn async_function_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::async_function_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn async_function_with_name_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::async_function_with_name_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn bigint_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::bigint_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn block_context_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::block_context_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn boolean_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::boolean_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn bound_function_with_constructor_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::bound_function_with_constructor_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn bound_function_without_constructor_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::bound_function_without_constructor_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn callsite_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::callsite_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn catch_context_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::catch_context_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn class_function_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::class_function_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn context_extension_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::context_extension_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn data_property_descriptor_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::data_property_descriptor_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn date_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::date_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn debug_evaluate_context_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::debug_evaluate_context_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn empty_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::empty_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::error_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn error_to_string(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::error_to_string(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn eval_context_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::eval_context_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn eval_error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::eval_error_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn function_context_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::function_context_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn function_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::function_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn function_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::function_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn function_prototype_apply(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::function_prototype_apply(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn function_to_string(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::function_to_string(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn function_with_name_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::function_with_name_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn function_with_readonly_prototype_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::function_with_readonly_prototype_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn function_without_prototype_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::function_without_prototype_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn global_parse_float_fun(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::global_parse_float_fun(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn global_parse_int_fun(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::global_parse_int_fun(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn initial_array_prototype(this: *mut Self) -> Handle<JSObject> {
        Handle::<JSObject>::with_object(
            Context::initial_array_prototype(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn initial_object_prototype(this: *mut Self) -> Handle<JSObject> {
        Handle::<JSObject>::with_object(
            Context::initial_object_prototype(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn intl_date_time_format_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::intl_date_time_format_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn intl_number_format_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::intl_number_format_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn js_deferred_module_namespace_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::js_deferred_module_namespace_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn js_module_namespace_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::js_module_namespace_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn js_raw_json_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::js_raw_json_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn map_delete(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::map_delete(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn map_get(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::map_get(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn map_has(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::map_has(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn map_set(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::map_set(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn meta_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(Context::meta_map(Self::raw_native_context(this).arrow() as *const Context), this)
    }

    #[inline]
    pub unsafe fn module_context_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::module_context_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn number_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::number_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn object_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::object_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn object_function_prototype(this: *mut Self) -> Handle<JSObject> {
        Handle::<JSObject>::with_object(
            Context::object_function_prototype(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn object_function_prototype_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::object_function_prototype_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn object_to_string(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::object_to_string(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn perform_promise_then(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::perform_promise_then(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn promise_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::promise_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn promise_resolve(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::promise_resolve(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn proxy_callable_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::proxy_callable_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn proxy_constructor_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::proxy_constructor_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn proxy_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(Context::proxy_map(Self::raw_native_context(this).arrow() as *const Context), this)
    }

    #[inline]
    pub unsafe fn range_error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::range_error_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn reference_error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::reference_error_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn regexp_exec_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::regexp_exec_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn regexp_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::regexp_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn regexp_last_match_info(this: *mut Self) -> Handle<RegExpMatchInfo> {
        Handle::<RegExpMatchInfo>::with_object(
            Context::regexp_last_match_info(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn regexp_prototype_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::regexp_prototype_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn regexp_result_indices_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::regexp_result_indices_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn set_add(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::set_add(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn set_delete(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::set_delete(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn set_has(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::set_has(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn shared_array_buffer_fun(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::shared_array_buffer_fun(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn sloppy_arguments_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::sloppy_arguments_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn slow_object_with_null_prototype_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::slow_object_with_null_prototype_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn slow_object_with_object_prototype_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::slow_object_with_object_prototype_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn strict_arguments_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::strict_arguments_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn string_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::string_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn syntax_error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::syntax_error_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn type_error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::type_error_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn typed_array_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::typed_array_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn typed_array_prototype(this: *mut Self) -> Handle<JSObject> {
        Handle::<JSObject>::with_object(
            Context::typed_array_prototype(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn uri_error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::uri_error_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn wasm_compile_error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::wasm_compile_error_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn wasm_debug_maps(this: *mut Self) -> Handle<FixedArray> {
        Handle::<FixedArray>::with_object(
            Context::wasm_debug_maps(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn wasm_exported_function_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::wasm_exported_function_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn wasm_link_error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::wasm_link_error_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn wasm_module_constructor(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::wasm_module_constructor(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn wasm_runtime_error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::wasm_runtime_error_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn wasm_suspend_error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            Context::wasm_suspend_error_function(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }

    #[inline]
    pub unsafe fn with_context_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            Context::with_context_map(Self::raw_native_context(this).arrow() as *const Context),
            this,
        )
    }
}

pub static CURRENT_EMBEDDED_BLOB_CODE: rt::Global<AtomicPtr<*const u8, __cxx_atomic_base_impl<*const u8>>> =
    rt::Global::zeroed();

pub static CURRENT_EMBEDDED_BLOB_DATA: rt::Global<AtomicPtr<*const u8, __cxx_atomic_base_impl<*const u8>>> =
    rt::Global::zeroed();

impl Isolate {
    pub unsafe fn iterate_with_thread_storage(
        this: *mut Self,
        v: *mut RootVisitor,
        thread_storage: *mut i8,
    ) -> *mut i8 {
        let thread = thread_storage as *mut ThreadLocalTop;
        Self::iterate_with_thread(this, v, thread);
        // Normally, ThreadLocalTop::topmost_script_having_context is visited weakly
        // but in order to simplify handling of frozen threads we just clear it.
        // Otherwise, we'd need to traverse the thread_storage again just to find this
        // one field.
        (*thread).topmost_script_having_context = <Tagged<Context>>::new();
        thread_storage.add(size_of::<ThreadLocalTop>())
    }

    pub unsafe fn stack_trace_string(this: *mut Self) -> DirectHandle<String> {
        if (*this).stack_trace_nesting_level == 0 {
            (*this).stack_trace_nesting_level = (*this).stack_trace_nesting_level.wrapping_add(1);
            rt::scoped!(HeapStringAllocator, allocator = HeapStringAllocator::new());
            StringStream::clear_mentioned_object_cache(this);
            let mut accumulator =
                StringStream::new(&raw mut allocator as *mut StringAllocator, ObjectPrintMode::PrintObjectVerbose);
            (*this).incomplete_message = &raw mut accumulator;
            Self::print_stack_string_stream(
                this,
                &raw mut accumulator,
                PrintStackMode::PrintStackVerbose,
                AllowAllocation::new(true),
            );
            let stack_trace = StringStream::to_string(&raw mut accumulator, this);
            (*this).incomplete_message = std::ptr::null_mut::<StringStream>();
            (*this).stack_trace_nesting_level = 0;
            stack_trace
        } else if (*this).stack_trace_nesting_level == 1 {
            (*this).stack_trace_nesting_level = (*this).stack_trace_nesting_level.wrapping_add(1);
            OS::print_error(c"\n\nAttempt to print stack while printing stack (double fault)\n".as_ptr(), rt::va!());
            OS::print_error(c"If you are lucky you may find a partial stack dump on stdout.\n\n".as_ptr(), rt::va!());
            StringStream::output_to_std_out((*this).incomplete_message);
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
            ))
        } else {
            OS::abort()
        }
    }
}

impl Isolate {
    /// Like push_stack_trace_and_die but uses dump_without_crashing to continue
    /// execution.
    #[inline(never)]
    pub unsafe fn push_stack_trace_and_continue(
        this: *mut Self,
        ptr1: *mut rt::c_void,
        ptr2: *mut rt::c_void,
        ptr3: *mut rt::c_void,
        ptr4: *mut rt::c_void,
        ptr5: *mut rt::c_void,
        ptr6: *mut rt::c_void,
    ) {
        rt::local!(
            message = StackTraceFailureMessage::construct(
                this,
                StackTraceMode::IncludeStackTrace,
                initializer_list::of(&[ptr1, ptr2, ptr3, ptr4, ptr5, ptr6])
            )
        );
        StackTraceFailureMessage::print(message);
        let object = V8::get_current_platform();
        ((**(object as *const *const PlatformVtable)).dump_without_crashing)(object);
    }

    /// Like push_params_and_die but uses dump_without_crashing to continue
    /// execution.
    #[inline(never)]
    pub unsafe fn push_params_and_continue(
        this: *mut Self,
        ptr1: *mut rt::c_void,
        ptr2: *mut rt::c_void,
        ptr3: *mut rt::c_void,
        ptr4: *mut rt::c_void,
        ptr5: *mut rt::c_void,
        ptr6: *mut rt::c_void,
    ) {
        rt::local!(
            message = StackTraceFailureMessage::construct(
                this,
                StackTraceMode::DontIncludeStackTrace,
                initializer_list::of(&[ptr1, ptr2, ptr3, ptr4, ptr5, ptr6])
            )
        );
        StackTraceFailureMessage::print(message);
        let object = V8::get_current_platform();
        ((**(object as *const *const PlatformVtable)).dump_without_crashing)(object);
    }
}

pub unsafe fn try_get_async_generator(
    isolate: *mut Isolate,
    reaction: DirectHandle<PromiseReaction>,
) -> MaybeHandle<JSGeneratorObject> {
    let fulfill_handler = PromiseReaction::fulfill_handler(reaction.arrow().arrow().arrow()).base;
    if is_js_generator_object_heap_object(fulfill_handler) {
        return MaybeHandle::from_handle::<JSGeneratorObject>(handle::<Tagged<JSGeneratorObject>, JSGeneratorObject>(
            cast::<TaggedHeapObject, Tagged<JSGeneratorObject>, JSGeneratorObject, HeapObject>(fulfill_handler),
            isolate,
        ));
    }
    // Check if the {reaction} has one of the known async function or
    // async generator continuations as its fulfill handler.
    if is_builtin_async_fulfill_handler(isolate, fulfill_handler) {
        // Now peek into the handlers' AwaitContext to get to
        // the JSGeneratorObject for the async function.
        let context = JSFunction::context(
            cast::<TaggedHeapObject, Tagged<JSFunction>, JSFunction, HeapObject>(fulfill_handler).arrow(),
        );
        let generator_object = Handle::<JSGeneratorObject>::with_object(
            cast::<TaggedHeapObject, Tagged<JSGeneratorObject>, JSGeneratorObject, HeapObject>(Context::extension(
                context.arrow(),
            )),
            isolate,
        );
        return MaybeHandle::from_handle::<JSGeneratorObject>(generator_object);
    }
    MaybeHandle::new()
}

impl CallSiteBuilder {
    #[inline]
    pub unsafe fn append_promise_combinator_frame(
        this: *mut Self,
        element_function: DirectHandle<JSFunction>,
        combinator: DirectHandle<JSFunction>,
    ) {
        if !Self::is_visible_in_stack_trace(this, combinator) {
            (*this).skipped_prev_frame = true;
            return;
        }
        let flags = CallSiteInfoFlag::IsAsync as i32 | CallSiteInfoFlag::IsSourcePositionComputed as i32;
        let receiver = DirectHandle::<JSFunction>::with_object(
            Context::promise_function(
                JSFunction::native_context(combinator.arrow().arrow().arrow()).arrow() as *const Context
            ),
            (*this).isolate,
        );
        let code = DirectHandle::<Code>::with_object(
            JSFunction::code(combinator.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)),
            (*this).isolate,
        );
        // TODO(mmarchini) save Promises list from the Promise combinator

        // We store the offset of the promise into the element function's
        // hash field for element callbacks.
        let promise_index = Smi::to_int(JSReceiver::get_identity_hash(
            cast::<DirectHandle<JSFunction>, DirectHandle<JSReceiver>, JSReceiver, JSFunction>(element_function)
                .arrow()
                .arrow()
                .arrow(),
        ))
        .wrapping_sub(1);
        Self::append_frame(
            this,
            DirectHandle::<UnionStringHole>::from_direct_handle_js_function(receiver),
            DirectHandle::<Union<Smi, JSFunction>>::from_direct_handle_js_function(combinator),
            DirectHandle::<Union3<Code, BytecodeArray, Undefined>>::from_direct_handle_code(code),
            promise_index,
            flags,
        );
    }
}

pub unsafe fn capture_async_stack_trace_js_promise(
    isolate: *mut Isolate,
    mut promise: DirectHandle<JSPromise>,
    builder: *mut CallSiteBuilder,
) {
    while !CallSiteBuilder::full(builder) {
        // Check that the {promise} is not settled.
        if !matches!(JSPromise::status(promise.arrow().arrow().arrow()), PromiseState::Pending) {
            return;
        }
        // Check that we have exactly one PromiseReaction on the {promise}.
        if !is_promise_reaction(JSPromise::reactions(promise.arrow().arrow().arrow())) {
            return;
        }
        let reaction = DirectHandle::<PromiseReaction>::with_object(
            cast::<TaggedObject, Tagged<PromiseReaction>, PromiseReaction, Object>(JSPromise::reactions(
                promise.arrow().arrow().arrow(),
            )),
            isolate,
        );
        if !is_smi_object(PromiseReaction::next(reaction.arrow().arrow().arrow()).base) {
            return;
        }
        let mut generator_object = Handle::<JSGeneratorObject>::new();
        if try_get_async_generator(isolate, reaction).to_handle(&raw mut generator_object) {
            check!(
                JSGeneratorObject::is_suspended(generator_object.arrow().arrow()),
                c"generator_object->is_suspended()"
            );
            // Append async frame corresponding to the {generator_object}.
            CallSiteBuilder::append_async_frame(
                builder,
                DirectHandle::<JSGeneratorObject>::from_handle(generator_object),
            );
            // Try to continue from here.
            if is_js_async_function_object(generator_object.deref().base) {
                let async_function_object = cast::<
                    Handle<JSGeneratorObject>,
                    Handle<JSAsyncFunctionObject>,
                    JSAsyncFunctionObject,
                    JSGeneratorObject,
                >(generator_object);
                promise = direct_handle_tagged::<Tagged<JSPromise>, JSPromise>(
                    JSAsyncFunctionObject::promise(async_function_object.arrow().arrow()),
                    isolate,
                );
            } else {
                let async_generator_object = cast::<
                    Handle<JSGeneratorObject>,
                    Handle<JSAsyncGeneratorObject>,
                    JSAsyncGeneratorObject,
                    JSGeneratorObject,
                >(generator_object);
                if is_undefined(JSAsyncGeneratorObject::queue(async_generator_object.arrow().arrow()).base) {
                    return;
                }
                let async_generator_request = DirectHandle::<AsyncGeneratorRequest>::with_object(
                    cast::<
                        TaggedUnion<Union<AsyncGeneratorRequest, Undefined>>,
                        Tagged<AsyncGeneratorRequest>,
                        AsyncGeneratorRequest,
                        Union<AsyncGeneratorRequest, Undefined>,
                    >(JSAsyncGeneratorObject::queue(async_generator_object.arrow().arrow())),
                    isolate,
                );
                promise = direct_handle_tagged::<Tagged<JSPromise>, JSPromise>(
                    cast::<Tagged<JSPromise>, Tagged<JSPromise>, JSPromise, JSPromise>(AsyncGeneratorRequest::promise(
                        async_generator_request.arrow().arrow().arrow(),
                    )),
                    isolate,
                );
            }
        } else if is_builtin_function(
            isolate,
            PromiseReaction::fulfill_handler(reaction.arrow().arrow().arrow()).base,
            builtin::PromiseAllResolveElementClosure,
        ) {
            let function = DirectHandle::<JSFunction>::with_object(
                cast::<
                    TaggedUnion<UnionJSProxyJSGeneratorObject>,
                    Tagged<JSFunction>,
                    JSFunction,
                    UnionJSProxyJSGeneratorObject,
                >(PromiseReaction::fulfill_handler(reaction.arrow().arrow().arrow())),
                isolate,
            );
            let context =
                DirectHandle::<Context>::with_object(JSFunction::context(function.arrow().arrow().arrow()), isolate);
            let combinator = DirectHandle::<JSFunction>::with_object(
                Context::promise_all(Context::native_context(context.arrow().arrow().arrow()).arrow() as *const Context),
                isolate,
            );
            CallSiteBuilder::append_promise_combinator_frame(builder, function, combinator);
            if is_native_context_heap_object(context.deref().base) {
                // NativeContext is used as a marker that the closure was already
                // called. We can't access the reject element context any more.
                return;
            }
            // Now peek into the Promise.all() resolve element context to
            // find the promise capability that's being resolved when all
            // the concurrent promises resolve.
            let index = PromiseBuiltins::PROMISE_ALL_RESOLVE_ELEMENT_CAPABILITY_SLOT as i32;
            let capability = DirectHandle::<PromiseCapability>::with_object(
                cast::<TaggedObject, Tagged<PromiseCapability>, PromiseCapability, Object>(Context::get_no_cell(
                    context.arrow().arrow().arrow(),
                    index,
                )),
                isolate,
            );
            if !is_js_promise_heap_object(PromiseCapability::promise(capability.arrow().arrow().arrow()).base) {
                return;
            }
            promise = direct_handle_tagged::<Tagged<JSPromise>, JSPromise>(
                cast::<
                    TaggedUnion<Union<JSReceiver, Undefined>>,
                    Tagged<JSPromise>,
                    JSPromise,
                    Union<JSReceiver, Undefined>,
                >(PromiseCapability::promise(capability.arrow().arrow().arrow())),
                isolate,
            );
        } else if is_builtin_function(
            isolate,
            PromiseReaction::fulfill_handler(reaction.arrow().arrow().arrow()).base,
            builtin::PromiseAllSettledResolveElementClosure,
        ) {
            let function = DirectHandle::<JSFunction>::with_object(
                cast::<
                    TaggedUnion<UnionJSProxyJSGeneratorObject>,
                    Tagged<JSFunction>,
                    JSFunction,
                    UnionJSProxyJSGeneratorObject,
                >(PromiseReaction::fulfill_handler(reaction.arrow().arrow().arrow())),
                isolate,
            );
            let context =
                DirectHandle::<Context>::with_object(JSFunction::context(function.arrow().arrow().arrow()), isolate);
            let combinator = DirectHandle::<JSFunction>::with_object(
                Context::promise_all_settled(
                    Context::native_context(context.arrow().arrow().arrow()).arrow() as *const Context
                ),
                isolate,
            );
            CallSiteBuilder::append_promise_combinator_frame(builder, function, combinator);
            if is_native_context_heap_object(context.deref().base) {
                // NativeContext is used as a marker that the closure was already
                // called. We can't access the reject element context any more.
                return;
            }
            // Now peek into the Promise.allSettled() resolve element context to
            // find the promise capability that's being resolved when all
            // the concurrent promises resolve.
            let index = PromiseBuiltins::PROMISE_ALL_RESOLVE_ELEMENT_CAPABILITY_SLOT as i32;
            let capability = DirectHandle::<PromiseCapability>::with_object(
                cast::<TaggedObject, Tagged<PromiseCapability>, PromiseCapability, Object>(Context::get_no_cell(
                    context.arrow().arrow().arrow(),
                    index,
                )),
                isolate,
            );
            if !is_js_promise_heap_object(PromiseCapability::promise(capability.arrow().arrow().arrow()).base) {
                return;
            }
            promise = direct_handle_tagged::<Tagged<JSPromise>, JSPromise>(
                cast::<
                    TaggedUnion<Union<JSReceiver, Undefined>>,
                    Tagged<JSPromise>,
                    JSPromise,
                    Union<JSReceiver, Undefined>,
                >(PromiseCapability::promise(capability.arrow().arrow().arrow())),
                isolate,
            );
        } else if is_builtin_function(
            isolate,
            PromiseReaction::reject_handler(reaction.arrow().arrow().arrow()).base,
            builtin::PromiseAnyRejectElementClosure,
        ) {
            let function = DirectHandle::<JSFunction>::with_object(
                cast::<
                    TaggedUnion<UnionJSProxyJSGeneratorObject>,
                    Tagged<JSFunction>,
                    JSFunction,
                    UnionJSProxyJSGeneratorObject,
                >(PromiseReaction::reject_handler(reaction.arrow().arrow().arrow())),
                isolate,
            );
            let context =
                DirectHandle::<Context>::with_object(JSFunction::context(function.arrow().arrow().arrow()), isolate);
            let combinator = DirectHandle::<JSFunction>::with_object(
                Context::promise_any(Context::native_context(context.arrow().arrow().arrow()).arrow() as *const Context),
                isolate,
            );
            CallSiteBuilder::append_promise_combinator_frame(builder, function, combinator);
            if is_native_context_heap_object(context.deref().base) {
                // NativeContext is used as a marker that the closure was already
                // called. We can't access the reject element context any more.
                return;
            }
            // Now peek into the Promise.any() reject element context to
            // find the promise capability that's being resolved when any of
            // the concurrent promises resolve.
            let index = PromiseBuiltins::PROMISE_ANY_REJECT_ELEMENT_CAPABILITY_SLOT as i32;
            let capability = DirectHandle::<PromiseCapability>::with_object(
                cast::<TaggedObject, Tagged<PromiseCapability>, PromiseCapability, Object>(Context::get_no_cell(
                    context.arrow().arrow().arrow(),
                    index,
                )),
                isolate,
            );
            if !is_js_promise_heap_object(PromiseCapability::promise(capability.arrow().arrow().arrow()).base) {
                return;
            }
            promise = direct_handle_tagged::<Tagged<JSPromise>, JSPromise>(
                cast::<
                    TaggedUnion<Union<JSReceiver, Undefined>>,
                    Tagged<JSPromise>,
                    JSPromise,
                    Union<JSReceiver, Undefined>,
                >(PromiseCapability::promise(capability.arrow().arrow().arrow())),
                isolate,
            );
        } else if is_builtin_function(
            isolate,
            PromiseReaction::fulfill_handler(reaction.arrow().arrow().arrow()).base,
            builtin::PromiseCapabilityDefaultResolve,
        ) {
            let function = DirectHandle::<JSFunction>::with_object(
                cast::<
                    TaggedUnion<UnionJSProxyJSGeneratorObject>,
                    Tagged<JSFunction>,
                    JSFunction,
                    UnionJSProxyJSGeneratorObject,
                >(PromiseReaction::fulfill_handler(reaction.arrow().arrow().arrow())),
                isolate,
            );
            let context =
                DirectHandle::<Context>::with_object(JSFunction::context(function.arrow().arrow().arrow()), isolate);
            let promise_or_undefined = Context::get_no_cell(
                context.arrow().arrow().arrow(),
                PromiseBuiltins::PROMISE_IF_NOT_RESOLVED_SLOT as i32,
            );
            if !try_cast_object_direct_handle::<JSPromise, (), (), (), ()>(
                direct_handle_tagged::<TaggedObject, Object>(promise_or_undefined, isolate),
                &raw mut promise,
            ) {
                return;
            }
        } else {
            let mut suspender = DirectHandle::<WasmSuspenderObject>::new();
            if try_get_wasm_suspender(isolate, PromiseReaction::fulfill_handler(reaction.arrow().arrow().arrow()).base)
                .to_handle(&raw mut suspender)
            {
                let _cmp = cmp_ne_impl_stack_memory(
                    WasmSuspenderObject::stack(suspender.arrow().arrow().arrow()),
                    std::ptr::null_mut::<rt::c_void>(),
                );
                rt::check!(_cmp, v8_fatal, c"suspender->stack() != nullptr");
                let _cmp = cmp_eq_impl_stack_state(
                    (*StackMemory::jmpbuf(WasmSuspenderObject::stack(suspender.arrow().arrow().arrow()))).state,
                    StackState::Suspended,
                );
                rt::check!(_cmp, v8_fatal, c"suspender->stack()->jmpbuf()->state == wasm::JumpBuffer::Suspended");
                {
                    rt::local!(
                        it = StackFrameIterator::construct_with_stack(
                            isolate,
                            WasmSuspenderObject::stack(suspender.arrow().arrow().arrow())
                        )
                    );
                    while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                        let frame = StackFrameIterator::frame(it);
                        if StackFrame::is_wasm(frame) {
                            rt::local!(summaries, FrameSummaries);
                            CommonFrame::dyn_summarize(summaries, CommonFrame::cast(frame), AllowAllocation::new(true));
                            let _summaries = rt::guard(summaries);
                            let range = reversed::<
                                *mut SmallVector<FrameSummary, 3>,
                                reverse_iterator<*mut FrameSummary>,
                                SmallVector<FrameSummary, 3>,
                            >(&raw mut (*summaries).frames);
                            let mut begin = range.begin();
                            let end = range.end();
                            while ne::<FrameSummary>(begin, end) {
                                'next: {
                                    let summary = begin.deref();
                                    if !NativeContext::has_same_security_token_as(
                                        FrameSummary::native_context(summary).arrow().arrow().arrow(),
                                        Isolate::raw_native_context(isolate),
                                    ) {
                                        break 'next;
                                    }
                                    if !CallSiteBuilder::visit(builder, summary) {
                                        return;
                                    }
                                }
                                reverse_iterator::<*mut FrameSummary>::inc(&raw mut begin);
                            }
                        }
                        StackFrameIterator::advance(it);
                    }
                }
                let promise_obj = TaggedObject::from_tagged_impl(
                    WasmSuspenderObject::promise(suspender.arrow().arrow().arrow()).base.base,
                );
                if is_js_promise(promise_obj) {
                    promise = direct_handle_tagged::<Tagged<JSPromise>, JSPromise>(
                        cast::<TaggedObject, Tagged<JSPromise>, JSPromise, Object>(promise_obj),
                        isolate,
                    );
                } else {
                    return;
                }
            } else {
                // We have some generic promise chain here, so try to
                // continue with the chained promise on the reaction
                // (only works for native promise chains).
                let promise_or_capability = Handle::<HeapObject>::with_object_heap_object(
                    PromiseReaction::promise_or_capability(reaction.arrow().arrow().arrow()).base,
                    isolate,
                );
                if is_js_promise_heap_object(promise_or_capability.deref_heap_object()) {
                    promise = DirectHandle::<JSPromise>::from_handle(cast::<
                        Handle<HeapObject>,
                        Handle<JSPromise>,
                        JSPromise,
                        HeapObject,
                    >(promise_or_capability));
                } else if is_promise_capability_heap_object(promise_or_capability.deref_heap_object()) {
                    let capability = cast::<Handle<HeapObject>, Handle<PromiseCapability>, PromiseCapability, HeapObject>(
                        promise_or_capability,
                    );
                    if !is_js_promise_heap_object(PromiseCapability::promise(capability.arrow().arrow()).base) {
                        return;
                    }
                    promise = direct_handle_tagged::<Tagged<JSPromise>, JSPromise>(
                        cast::<
                            TaggedUnion<Union<JSReceiver, Undefined>>,
                            Tagged<JSPromise>,
                            JSPromise,
                            Union<JSReceiver, Undefined>,
                        >(PromiseCapability::promise(capability.arrow().arrow())),
                        isolate,
                    );
                } else {
                    // Otherwise the {promise_or_capability} must be undefined here.
                    check!(
                        is_undefined(promise_or_capability.deref_heap_object()),
                        c"IsUndefined(*promise_or_capability)"
                    );
                    return;
                }
            }
        }
    }
}

pub unsafe fn try_get_current_task_promise(isolate: *mut Isolate) -> MaybeDirectHandle<JSPromise> {
    let current_microtask =
        Handle::<Object>::from_handle::<HeapObject>(Factory::current_microtask(Isolate::factory(isolate)));
    if is_promise_reaction_job_task(current_microtask.deref_object()) {
        let promise_reaction_job_task =
            cast::<Handle<Object>, Handle<PromiseReactionJobTask>, PromiseReactionJobTask, Object>(current_microtask);
        // Check if the {reaction} has one of the known async function or
        // async generator continuations as its fulfill handler.
        let mut generator_object = <Tagged<JSGeneratorObject>>::new();
        if is_js_generator_object_heap_object(
            PromiseReactionJobTask::handler(promise_reaction_job_task.arrow().arrow()).base,
        ) {
            generator_object =
                cast::<TaggedUnion<UnionJSFunction>, Tagged<JSGeneratorObject>, JSGeneratorObject, UnionJSFunction>(
                    PromiseReactionJobTask::handler(promise_reaction_job_task.arrow().arrow()),
                );
        } else if is_builtin_async_fulfill_handler(
            isolate,
            PromiseReactionJobTask::handler(promise_reaction_job_task.arrow().arrow()).base,
        ) || is_builtin_async_reject_handler(
            isolate,
            PromiseReactionJobTask::handler(promise_reaction_job_task.arrow().arrow()).base,
        ) {
            // Now peek into the handlers' AwaitContext to get to
            // the JSGeneratorObject for the async function.
            let context = JSFunction::context(
                cast::<TaggedUnion<UnionJSFunction>, Tagged<JSFunction>, JSFunction, UnionJSFunction>(
                    PromiseReactionJobTask::handler(promise_reaction_job_task.arrow().arrow()),
                )
                .arrow(),
            );
            generator_object = cast::<TaggedHeapObject, Tagged<JSGeneratorObject>, JSGeneratorObject, HeapObject>(
                Context::extension(context.arrow()),
            );
        }
        if !generator_object.base.is_null() {
            if JSGeneratorObject::is_executing(generator_object.arrow()) {
                if is_js_async_function_object(generator_object.base) {
                    let async_function_object = cast::<
                        Tagged<JSGeneratorObject>,
                        Tagged<JSAsyncFunctionObject>,
                        JSAsyncFunctionObject,
                        JSGeneratorObject,
                    >(generator_object);
                    let promise = DirectHandle::<JSPromise>::with_object(
                        JSAsyncFunctionObject::promise(async_function_object.arrow()),
                        isolate,
                    );
                    return MaybeDirectHandle::from_direct_handle(promise);
                } else {
                    let async_generator_object = cast::<
                        Tagged<JSGeneratorObject>,
                        Tagged<JSAsyncGeneratorObject>,
                        JSAsyncGeneratorObject,
                        JSGeneratorObject,
                    >(generator_object);
                    let queue = TaggedObject::from_tagged_impl(
                        JSAsyncGeneratorObject::queue(async_generator_object.arrow()).base.base,
                    );
                    if !is_undefined_object(queue) {
                        let async_generator_request =
                            cast::<TaggedObject, Tagged<AsyncGeneratorRequest>, AsyncGeneratorRequest, Object>(queue);
                        let promise = DirectHandle::<JSPromise>::with_object(
                            cast::<Tagged<JSPromise>, Tagged<JSPromise>, JSPromise, JSPromise>(
                                AsyncGeneratorRequest::promise(async_generator_request.arrow()),
                            ),
                            isolate,
                        );
                        return MaybeDirectHandle::from_direct_handle(promise);
                    }
                }
            }
        } else {
            let mut suspender = DirectHandle::<WasmSuspenderObject>::new();
            if try_get_wasm_suspender(
                isolate,
                PromiseReactionJobTask::handler(promise_reaction_job_task.arrow().arrow()).base,
            )
            .to_handle(&raw mut suspender)
            {
                // The {promise_reaction_job_task} belongs to a suspended Wasm stack
                return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<Tagged<JSPromise>, JSPromise>(
                    cast::<
                        TaggedUnion<Union<JSPromise, Undefined>>,
                        Tagged<JSPromise>,
                        JSPromise,
                        Union<JSPromise, Undefined>,
                    >(WasmSuspenderObject::promise(suspender.arrow().arrow().arrow())),
                    isolate,
                ));
            }
            // The {promise_reaction_job_task} doesn't belong to an await (or
            // yield inside an async generator) or a suspended Wasm stack,
            // but we might still be able to find an async frame if we follow
            // along the chain of promises on the {promise_reaction_job_task}.
            let promise_or_capability = DirectHandle::<HeapObject>::with_object_heap_object(
                PromiseReactionJobTask::promise_or_capability(promise_reaction_job_task.arrow().arrow()).base,
                isolate,
            );
            if is_js_promise_heap_object(promise_or_capability.deref_heap_object()) {
                let promise = cast::<DirectHandle<HeapObject>, DirectHandle<JSPromise>, JSPromise, HeapObject>(
                    promise_or_capability,
                );
                return MaybeDirectHandle::from_direct_handle(promise);
            }
        }
    } else if is_promise_resolve_thenable_job_task(current_microtask.deref_object()) {
        let promise_resolve_thenable_job_task =
            cast::<Handle<Object>, Handle<PromiseResolveThenableJobTask>, PromiseResolveThenableJobTask, Object>(
                current_microtask,
            );
        let promise = DirectHandle::<JSPromise>::with_object(
            PromiseResolveThenableJobTask::promise_to_resolve(promise_resolve_thenable_job_task.arrow().arrow()),
            isolate,
        );
        return MaybeDirectHandle::from_direct_handle(promise);
    } else if is_async_resume_task(current_microtask.deref_object()) {
        let async_resume_task =
            cast::<Handle<Object>, Handle<AsyncResumeTask>, AsyncResumeTask, Object>(current_microtask);
        let mut generator_object = AsyncResumeTask::generator(async_resume_task.arrow().arrow());
        if JSGeneratorObject::is_executing(generator_object.arrow()) {
            let kind = AsyncResumeTask::kind(async_resume_task.arrow().arrow());
            if kind == AsyncResumeTaskKind::AsyncFunctionAwait as i32 {
                let async_function_object = cast::<
                    Tagged<JSGeneratorObject>,
                    Tagged<JSAsyncFunctionObject>,
                    JSAsyncFunctionObject,
                    JSGeneratorObject,
                >(generator_object);
                let promise = DirectHandle::<JSPromise>::with_object(
                    JSAsyncFunctionObject::promise(async_function_object.arrow()),
                    isolate,
                );
                return MaybeDirectHandle::from_direct_handle(promise);
            } else {
                let async_generator_object = cast::<
                    Tagged<JSGeneratorObject>,
                    Tagged<JSAsyncGeneratorObject>,
                    JSAsyncGeneratorObject,
                    JSGeneratorObject,
                >(generator_object);
                let queue = TaggedObject::from_tagged_impl(
                    JSAsyncGeneratorObject::queue(async_generator_object.arrow()).base.base,
                );
                // The queue may legitimately be empty here. The Yield dispatch calls
                // async_generator_resolve (which pops the yield request) followed by
                // AsyncGeneratorResumeNext, which may immediately resume the generator
                // with a subsequent queued throw/return. That resumed execution pops
                // its own request via AsyncGeneratorReject/Resolve before reject_promise
                // triggers this stack capture. V8 has no separate ~draining-queue~
                // state (spec sec-asyncgeneratorstart), so is_executing() remains true
                // throughout; the empty queue is the tell that we're in that phase.
                if is_undefined_object(queue) {
                    return MaybeDirectHandle::new();
                }
                let async_generator_request =
                    cast::<TaggedObject, Tagged<AsyncGeneratorRequest>, AsyncGeneratorRequest, Object>(queue);
                let promise = DirectHandle::<JSPromise>::with_object(
                    cast::<Tagged<JSPromise>, Tagged<JSPromise>, JSPromise, JSPromise>(AsyncGeneratorRequest::promise(
                        async_generator_request.arrow(),
                    )),
                    isolate,
                );
                return MaybeDirectHandle::from_direct_handle(promise);
            }
        }
    }
    MaybeDirectHandle::new()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentScriptNameStackVisitor {
    pub isolate: *mut Isolate,
    pub name_or_url: Handle<String>,
}

impl CurrentScriptNameStackVisitor {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { isolate, name_or_url: Handle::<String>::new() } }

    #[inline]
    pub unsafe fn visit(this: *mut Self, summary: *mut FrameSummary) -> bool {
        // Skip frames that aren't subject to debugging. Keep this in sync with
        // StackFrameBuilder::Visit so both visitors visit the same frames.
        if !FrameSummary::is_subject_to_debugging(summary) {
            return true;
        }
        // Frames that are subject to debugging always have a valid script object.
        let script = cast::<Handle<Object>, Handle<Script>, Script, Object>(FrameSummary::script(summary));
        let name_or_url_obj = Handle::<Object>::with_object_object(
            Script::get_name_or_source_url(script.arrow().arrow()),
            (*this).isolate,
        );
        if !is_string(name_or_url_obj.deref_object()) {
            return true;
        }
        let name_or_url = cast::<Handle<Object>, Handle<String>, String, Object>(name_or_url_obj);
        if String::length(name_or_url.arrow().arrow()) == 0 {
            return true;
        }
        (*this).name_or_url = name_or_url;
        false
    }

    #[inline]
    pub unsafe fn current_script_name_or_source_url(self) -> DirectHandle<String> {
        DirectHandle::<String>::from_handle(self.name_or_url)
    }
}

impl CurrentScriptIdsAndContextsStackVisitor {
    #[inline]
    pub unsafe fn visit(this: *mut Self, summary: *mut FrameSummary) -> bool {
        if !FrameSummary::is_subject_to_debugging(summary) {
            return true;
        }
        // Frames that are subject to debugging always have a valid script object. A
        // valid script object should have a valid id.
        let script_handle = cast::<Handle<Object>, Handle<Script>, Script, Object>(FrameSummary::script(summary));
        let script_id = Self::get_root_script_id(this, script_handle.deref());
        let context = handle::<Tagged<NativeContext>, NativeContext>(
            Context::native_context(FrameSummary::native_context(summary).arrow().arrow().arrow() as *const Context),
            (*this).isolate,
        );
        if context.base.is_null() || script_id <= 0 {
            return true;
        }
        (*(*this).frame_data.index((*this).cur_frame)).context =
            Utils::to_local::<NativeContext, v8_context::Context>(context).as__2();
        (*(*this).frame_data.index((*this).cur_frame)).id = script_id;
        (*this).cur_frame = (*this).cur_frame.wrapping_add(1);
        (*this).cur_frame < (*this).frame_data.size()
    }
}

impl CurrentScriptDataStackVisitor {
    #[inline]
    pub unsafe fn visit(this: *mut Self, summary: *mut FrameSummary) -> bool {
        if !FrameSummary::is_java_script(summary) {
            return true;
        }
        if !FrameSummary::is_subject_to_debugging(summary) {
            return true;
        }
        let script_handle = cast::<Handle<Object>, Handle<Script>, Script, Object>(FrameSummary::script(summary));
        let script_id = Self::get_root_script_id(this, script_handle.deref());
        let context = DirectHandle::<NativeContext>::from_handle(handle::<Tagged<NativeContext>, NativeContext>(
            Context::native_context(FrameSummary::native_context(summary).arrow().arrow().arrow() as *const Context),
            (*this).isolate,
        ));
        if context.is_null() || script_id <= 0 {
            return true;
        }
        (*(*this).frame_data.index((*this).cur_frame)).function = Utils::to_local::<JSFunction, Function>(
            JavaScriptFrameSummary::function(FrameSummary::as_java_script(summary)),
        );
        (*(*this).frame_data.index((*this).cur_frame)).context = Utils::to_local_native_context(context).as__2();
        (*(*this).frame_data.index((*this).cur_frame)).id = script_id;
        (*this).cur_frame = (*this).cur_frame.wrapping_add(1);
        (*this).cur_frame < (*this).frame_data.size()
    }
}

impl Isolate {
    /// Walks the JS stack to find the first frame with a script name or
    /// source URL. The inspected frames are the same as for the detailed stack
    /// trace.
    pub unsafe fn current_script_name_or_source_url(this: *mut Self) -> DirectHandle<String> {
        let mut visitor = CurrentScriptNameStackVisitor::new(this);
        visit_stack::<CurrentScriptNameStackVisitor>(
            this,
            &raw mut visitor,
            StackTrace::DETAILED,
            AllowAllocation::new(true),
        );
        visitor.current_script_name_or_source_url()
    }

    pub unsafe fn get_stack_trace_limit(this: *mut Self, isolate: *mut Self, result: *mut i32) -> bool {
        if V8_FLAGS.correctness_fuzzer_suppressions.to_bool() {
            return false;
        }
        let error = DirectHandle::<JSObject>::from_handle_js_function(Self::error_function(isolate));
        let key = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::stack_trace_limit_string::<Self>(
                Self::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        let stack_trace_limit = DirectHandle::<Object>::from_handle(JSReceiver::get_data_property_isolate(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(error),
            DirectHandle::<Name>::from_direct_handle(key),
            AllowAllocation::new(true),
        ));
        if !is_number(stack_trace_limit.deref_object()) {
            return false;
        }
        // Ensure that limit is not negative.
        *result = fast_d2_i_checked(Object::number_value(cast::<
            TaggedObject,
            TaggedUnion<Number, TaggedObject>,
            Number,
            Object,
        >(stack_trace_limit.deref_object())))
        .max(0);
        if *result != V8_FLAGS.stack_trace_limit.to_i32() {
            Self::count_usage(isolate, UseCounterFeature::ErrorStackTraceLimit);
        }
        true
    }
}

impl MinimalStackPrinter {
    #[inline]
    pub unsafe fn visit(this: *mut Self, summary: *mut FrameSummary) -> bool {
        if FrameSummary::is_java_script(summary) {
            let js_summary = FrameSummary::as_java_script(summary);
            let name = SharedFunctionInfo::name(
                JSFunction::shared(JavaScriptFrameSummary::function(js_summary).arrow().arrow()).arrow(),
            );
            if String::length(name.arrow()) == 0 {
                print_str(
                    (&raw mut (*this).out as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    *UNKNOWN_NAME.p(),
                );
            } else {
                Self::append(this, name);
            }
            let script = JavaScriptFrameSummary::script(js_summary);
            Self::print_script(this, script);
            let mut s = <Tagged<Script>>::new();
            if JavaScriptFrameSummary::are_source_positions_available(js_summary)
                && try_cast::<TaggedObject, Tagged<Script>, Script, Object, (), (), (), (), (), (), false>(
                    script.deref_object(),
                    &raw mut s,
                )
            {
                let pos = JavaScriptFrameSummary::source_position(js_summary);
                let line = Script::get_line_number(s.arrow(), pos).wrapping_add(1);
                let column = Script::get_column_number(s.arrow(), pos).wrapping_add(1);
                ostream::shl_i32(
                    print_str(
                        ostream::shl_i32(
                            print_str(
                                (&raw mut (*this).out as *mut u8).add(offset_of!(stringstream, vptr_16))
                                    as *mut ostream,
                                c":".as_ptr(),
                            ),
                            line,
                        ),
                        c":".as_ptr(),
                    ),
                    column,
                );
            }
            print_str(
                (&raw mut (*this).out as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"\n".as_ptr(),
            );
        } else if FrameSummary::is_wasm(summary) {
            let wasm_summary = FrameSummary::as_wasm(summary);
            Self::print_wasm_frame(
                this,
                WasmFrameSummary::function_index(wasm_summary) as i32,
                Handle::<Object>::from_handle::<Script>(WasmFrameSummary::script(wasm_summary)),
                WasmFrameSummary::source_position(wasm_summary),
            );
        } else if FrameSummary::is_wasm_inlined(summary) {
            let wasm_inlined_summary = FrameSummary::as_wasm_inlined(summary);
            Self::print_wasm_frame(
                this,
                WasmInlinedFrameSummary::function_index(wasm_inlined_summary) as i32,
                Handle::<Object>::from_handle::<Script>(WasmInlinedFrameSummary::script(wasm_inlined_summary)),
                WasmInlinedFrameSummary::source_position(wasm_inlined_summary),
            );
        }
        // Stop iterating when we emitted too many characters.
        Self::has_more_space(this)
    }

    #[inline]
    pub unsafe fn print_script(this: *mut Self, script: Handle<Object>) {
        if is_script(script.deref_object()) {
            let name_or_url = Script::get_name_or_source_url(
                cast::<Handle<Object>, Handle<Script>, Script, Object>(script).arrow().arrow(),
            );
            if is_string(name_or_url) {
                rt::object!(
                    string,
                    current_name = String::to_std_string(
                        cast::<TaggedObject, Tagged<String>, String, Object>(name_or_url).arrow()
                    )
                );
                if eq(current_name, &raw const (*this).prev_script_name) {
                    print_str(
                        print_str(
                            (&raw mut (*this).out as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" in ".as_ptr(),
                        ),
                        *REPEAT_MARKER.p(),
                    );
                } else {
                    print_str(
                        (&raw mut (*this).out as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c" in ".as_ptr(),
                    );
                    print_string(
                        (&raw mut (*this).out as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        current_name,
                    );
                    string::assign_move(&raw mut (*this).prev_script_name, current_name);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn append(this: *mut Self, value: Tagged<String>) {
        {
            rt::temp!(t, string);
            print_string((&raw mut (*this).out as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, {
                String::to_std_string(t.p(), value.arrow());
                t.live()
            });
        }
    }
}

impl Isolate {
    pub unsafe fn set_failed_access_check_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize, u32, usize)>,
    ) {
        (*Self::thread_local_top_mut(this)).failed_access_check_callback = callback;
    }

    pub unsafe fn request_interrupt(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let _access = rt::scoped(ExecutionAccess::new(this));
        QueueFn::push_move::<32>(&raw mut (*this).api_interrupts_queue, &mut PairFn_3::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>::with_u1(callback, data));
        StackGuard::request_api_interrupt(Self::stack_guard(this));
    }

    pub unsafe fn invoke_api_interrupt_callbacks(this: *mut Self) {
        let _scope = rt::scoped(ApiInterruptScope::new(this));
        // Note: callback below should be called outside of execution access lock.
        loop {
            let mut entry = PairFn_3::<
                Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>,
                *mut rt::c_void,
            >::new_fn_2();
            {
                let _access = rt::scoped(ExecutionAccess::new(this));
                if QueueFn::empty(&raw const (*this).api_interrupts_queue) {
                    return;
                }
                PairFn_3::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>::assign(&raw mut entry, QueueFn::front::<32>(&raw mut (*this).api_interrupts_queue));
                QueueFn::pop_2::<32>(&raw mut (*this).api_interrupts_queue);
            }
            let _state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new(this));
            let _handle_scope = rt::scoped(HandleScope::new(this));
            // API interrupt callbacks are forbidden from executing JavaScript on the
            // interrupted Isolate (see v8::Isolate::request_interrupt contract in
            // v8-isolate.h: "Registered |callback| must not reenter interrupted
            // Isolate.").

            rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(this));
            rt::known(entry.first)(this as *mut v8_isolate::Isolate, entry.second);
        }
    }
}

impl Isolate {
    pub unsafe fn request_invalidate_no_profiling_protector(this: *mut Self) {
        // This request might be triggered from arbitrary thread but protector
        // invalidation must happen on the main thread, so use Api interrupt
        // to achieve that.
        Self::request_interrupt(
            this,
            RequestInvalidateNoProfilingProtectorClosure::to_fn(&RequestInvalidateNoProfilingProtectorClosure {
                _empty: 0,
            }),
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequestInvalidateNoProfilingProtectorClosure {
    pub _empty: u8,
}

impl RequestInvalidateNoProfilingProtectorClosure {
    #[inline]
    pub unsafe fn __invoke(isolate: *mut v8_isolate::Isolate, p2: *mut rt::c_void) {
        Self::call(std::ptr::null::<Self>(), isolate, p2);
    }

    pub unsafe extern "C" fn __invoke_c(p0: *mut v8_isolate::Isolate, p1: *mut rt::c_void) { Self::__invoke(p0, p1) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)> {
        Some(Self::__invoke_c)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut v8_isolate::Isolate, p2: *mut rt::c_void) {
        let i_isolate = isolate as *mut Isolate;
        if Protectors::is_no_profiling_intact(i_isolate) {
            Protectors::invalidate_no_profiling(i_isolate);
        }
    }
}

pub unsafe fn report_bootstrapping_exception(exception: DirectHandle<Object>, location: *mut MessageLocation) {
    OS::print_error(c"Exception thrown during bootstrapping\n".as_ptr(), rt::va!());
    if location.is_null() || MessageLocation::script(location).base.is_null() {
        return;
    }
    // We are bootstrapping and caught an error where the location is set
    // and we have a script for the location.
    // In this case we could have an extension (or an internal error
    // somewhere) and we print out the line number at which the error occurred
    // to the console for easier debugging.
    let line_number = Script::get_line_number(
        MessageLocation::script(location).arrow().arrow(),
        MessageLocation::start_pos(location),
    )
    .wrapping_add(1);
    if is_string(exception.deref_object()) && is_string(Script::name(MessageLocation::script(location).arrow().arrow()))
    {
        OS::print_error(
            c"Extension or internal compilation error: %s in %s at line %d.\n".as_ptr(),
            rt::va!(
                rt::scoped(String::to_c_string(
                    cast::<TaggedObject, Tagged<String>, String, Object>(exception.deref_object()).arrow(),
                    std::ptr::null_mut::<usize>()
                ))
                .0
                .get(),
                rt::scoped(String::to_c_string(
                    cast::<TaggedObject, Tagged<String>, String, Object>(Script::name(
                        MessageLocation::script(location).arrow().arrow()
                    ))
                    .arrow(),
                    std::ptr::null_mut::<usize>()
                ))
                .0
                .get(),
                line_number
            ),
        );
    } else if is_string(Script::name(MessageLocation::script(location).arrow().arrow())) {
        OS::print_error(
            c"Extension or internal compilation error in %s at line %d.\n".as_ptr(),
            rt::va!(
                rt::scoped(String::to_c_string(
                    cast::<TaggedObject, Tagged<String>, String, Object>(Script::name(
                        MessageLocation::script(location).arrow().arrow()
                    ))
                    .arrow(),
                    std::ptr::null_mut::<usize>()
                ))
                .0
                .get(),
                line_number
            ),
        );
    } else if is_string(exception.deref_object()) {
        OS::print_error(
            c"Extension or internal compilation error: %s.\n".as_ptr(),
            rt::va!(
                rt::scoped(String::to_c_string(
                    cast::<TaggedObject, Tagged<String>, String, Object>(exception.deref_object()).arrow(),
                    std::ptr::null_mut::<usize>()
                ))
                .0
                .get()
            ),
        );
    } else {
        OS::print_error(c"Extension or internal compilation error.\n".as_ptr(), rt::va!());
    }
}

impl Isolate {
    /// Exception throwing support. The caller should use the result of Throw() as
    /// its return value. Returns the Exception sentinel.
    pub unsafe fn throw(
        this: *mut Self,
        raw_exception: TaggedObject,
        mut location: *mut MessageLocation,
        is_stack_overflow: bool,
    ) -> TaggedObject {
        if Self::has_exception(this) {
            // A termination exception may have been thrown while preparing
            // {raw_exception}, e.g. by the near heap limit callback
            // (crbug.com/409487530).
            // In this case ignore the current error and propagate the termination
            // exception instead. Any other kind of exception is unexpected.
            return TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_heap(Self::heap_mut(this)).exception().base.base.base,
            );
        }
        check!(Self::is_on_central_stack(this), c"IsOnCentralStack()");
        let _scope = rt::scoped(HandleScope::new(this));
        let exception = DirectHandle::<Object>::with_object_object(raw_exception, this);
        if V8_FLAGS.print_all_exceptions.to_bool() {
            print_f(c"=========================================================\n".as_ptr(), rt::va!());
            print_f(c"Exception thrown:\n".as_ptr(), rt::va!());
            if !location.is_null() {
                let script = DirectHandle::<Script>::from_handle(MessageLocation::script(location));
                let name = DirectHandle::<Object>::with_object_object(
                    Script::get_name_or_source_url(script.arrow().arrow().arrow()),
                    this,
                );
                print_f(c"at ".as_ptr(), rt::va!());
                if is_string(name.deref_object())
                    && String::length(cast::<TaggedObject, Tagged<String>, String, Object>(name.deref_object()).arrow())
                        > 0
                {
                    String::print_on(
                        cast::<TaggedObject, Tagged<String>, String, Object>(name.deref_object()).arrow(),
                        *stdout.p(),
                    );
                } else {
                    print_f(c"<anonymous>".as_ptr(), rt::va!());
                }
                print_f(
                    c", line %d\n".as_ptr(),
                    rt::va!(
                        Script::get_line_number(script.arrow().arrow().arrow(), MessageLocation::start_pos(location))
                            .wrapping_add(1)
                    ),
                );
            }
            print(exception.deref_object());
            print_f(c"Stack Trace:\n".as_ptr(), rt::va!());
            Self::print_stack(this, *stdout.p(), PrintStackMode::PrintStackVerbose, AllowAllocation::new(true));
            print_f(c"=========================================================\n".as_ptr(), rt::va!());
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
        let requires_message = Self::is_catchable_by_javascript(this, exception.deref_object())
            && (Self::try_catch_handler(this).is_null()
                || TryCatch::is_verbose(Self::try_catch_handler(this))
                || TryCatch::capture_message(Self::try_catch_handler(this)));
        let rethrowing_message = (*Self::thread_local_top_mut(this)).rethrowing_message != 0;
        (*Self::thread_local_top_mut(this)).rethrowing_message = false as u8;
        // Notify debugger of exception.
        if Self::is_catchable_by_javascript(this, exception.deref_object()) {
            let message = DirectHandle::<Object>::with_object_object(Self::pending_message(this), this);
            let mut maybe_exception = Debug::on_throw(Self::debug(this), exception, is_stack_overflow);
            if maybe_exception.base.base.base.base.base.has_value() {
                return *optional::<TaggedObject>::deref_mut(&raw mut maybe_exception);
            }
            // Restore the message in case it was clobbered by debugger.
            Self::set_pending_message(this, message.deref_object());
        }
        // Generate the message if required.
        if requires_message && !rethrowing_message {
            rt::local!(computed_location = MessageLocation::construct());
            // If no location was specified we try to use a computed one instead.
            if location.is_null() && Self::compute_location(this, computed_location) {
                location = computed_location;
            }
            if Bootstrapper::is_active(Self::bootstrapper(this)) {
                // It's not safe to try to make message objects or collect stack traces
                // while the bootstrapper is active since the infrastructure may not have
                // been properly initialized.
                report_bootstrapping_exception(exception, location);
            } else {
                let message_obj = DirectHandle::<Object>::from_direct_handle_js_message_object(
                    Self::create_message_or_abort(this, exception, location),
                );
                Self::set_pending_message(this, message_obj.deref_object());
            }
        }
        // Set the exception being thrown.
        Self::set_exception(this, exception.deref_object());
        Self::propagate_exception_to_external_try_catch(
            this,
            Self::top_exception_handler_type(this, exception.deref_object()),
        );
        if V8_FLAGS.experimental_report_exceptions_from_callbacks.to_bool()
            && (*this).exception_propagation_callback.is_some()
            && !rethrowing_message
            && !(*this).preprocessing_exception
        {
            // Don't preprocess exceptions that might happen inside
            // |exception_propagation_callback|.
            (*this).preprocessing_exception = true;
            Self::notify_exception_propagation_callback(this);
            (*this).preprocessing_exception = false;
        }
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_heap(Self::heap_mut(this)).exception().base.base.base)
    }

    /// Find the correct handler for the current exception. This also
    /// clears and returns the current exception.
    /// namespace internal
    pub unsafe fn unwind_and_find_handler(this: *mut Self) -> TaggedObject {
        // TODO(v8:12676): Fix gcmole failures in this function.
        // The topmost_script_having_context value becomes outdated after frames
        // unwinding.
        Self::clear_topmost_script_having_context(this);
        let exception = Self::exception(this);
        let found_handler = move |iter: *mut StackFrameIterator,
                                  context: Tagged<Context>,
                                  instruction_start: usize,
                                  handler_offset: isize,
                                  constant_pool_address: usize,
                                  handler_sp: usize,
                                  handler_fp: usize,
                                  num_frames_above_handler: i32|
              -> TaggedObject {
            // Store information to be consumed by the c_entry.
            (*Self::thread_local_top_mut(this)).pending_handler_context = context;
            (*Self::thread_local_top_mut(this)).pending_handler_entrypoint =
                instruction_start.wrapping_add(handler_offset as usize);
            (*Self::thread_local_top_mut(this)).pending_handler_constant_pool = constant_pool_address;
            (*Self::thread_local_top_mut(this)).pending_handler_fp = handler_fp;
            (*Self::thread_local_top_mut(this)).pending_handler_sp = handler_sp;
            (*Self::thread_local_top_mut(this)).num_frames_above_pending_handler = num_frames_above_handler as usize;
            // If the exception was caught in a different stack, process all
            // intermediate stack switches.
            // This cannot be done during unwinding because the stack switching state
            // must stay consistent with the thread local top (see crbug.com/406053619).
            let mut active_stack = IsolateData::active_stack(&raw mut (*this).isolate_data);
            if !active_stack.is_null() {
                let mut parent: *mut StackMemory = std::ptr::null_mut::<StackMemory>();
                let mut suspender = IsolateData::active_suspender(Self::isolate_data_mut(this));
                while active_stack != StackFrameIteratorBase::wasm_stack(iter as *const StackFrameIteratorBase) {
                    parent = (*StackMemory::jmpbuf(active_stack)).parent;
                    let _cmp = cmp_eq_impl_stack_state((*StackMemory::jmpbuf(parent)).state, StackState::Inactive);
                    rt::check!(_cmp, v8_fatal, c"parent->jmpbuf()->state == wasm::JumpBuffer::Inactive");
                    if FlagValues::TRACE_WASM_STACK_SWITCHING.to_bool() {
                        print_f(
                            c"Switch from stack %d to %d (throw)\n".as_ptr(),
                            rt::va!(StackMemory::id(active_stack), StackMemory::id(parent)),
                        );
                    }
                    Self::switch_stacks_retired(this, active_stack, parent, NULL_ADDRESS, NULL_ADDRESS, NULL_ADDRESS);
                    if WasmSuspenderObject::has_parent(suspender.arrow())
                        && parent == WasmSuspenderObject::stack(WasmSuspenderObject::parent(suspender.arrow()).arrow())
                    {
                        // Exception escapes the current suspender, unwind to the parent.
                        suspender = WasmSuspenderObject::parent(suspender.arrow());
                        WasmSuspenderObject::set_stack(suspender.arrow(), std::ptr::null_mut::<StackMemory>());
                    }
                    Self::retire_wasm_stack(this, active_stack);
                    active_stack = parent;
                }
                if !parent.is_null() {
                    // We switched at least once, update the active continuation.
                    IsolateData::set_active_stack(&raw mut (*this).isolate_data, active_stack);
                    IsolateData::set_active_suspender(Self::isolate_data_mut(this), suspender);
                }
            }
            // The unwinder is running on the central stack. If the target frame is in a
            // secondary stack, update the central stack flags and the stack limit.
            let stack_address: usize = if handler_sp != NULL_ADDRESS { handler_sp } else { handler_fp };
            if !Self::is_on_central_stack_with_addr(this, stack_address) {
                (*Self::thread_local_top_mut(this)).is_on_central_stack_flag = false as u8;
                StackMemory::shrink_to(
                    StackFrameIteratorBase::wasm_stack(iter as *const StackFrameIteratorBase),
                    stack_address,
                );
                let limit =
                    StackMemory::jslimit(StackFrameIteratorBase::wasm_stack(iter as *const StackFrameIteratorBase))
                        as usize;
                StackGuard::set_stack_limit_for_stack_switching(Self::stack_guard(this), limit);
                StackMemory::clear_stack_switch_info(StackFrameIteratorBase::wasm_stack(
                    iter as *const StackFrameIteratorBase,
                ));
            }
            // Return and clear exception. The contract is that:
            // (1) the exception is stored in one place (no duplication), and
            // (2) within generated-code land, that one place is the return register.
            // If/when we unwind back into C++ (returning to the js_entry stub,
            // or to Execution::call_wasm), the returned exception will be sent
            // back to isolate->set_exception(...).
            Self::clear_internal_exception(this);
            exception
        };
        // Special handling of termination exceptions, uncatchable by JavaScript and
        // Wasm code, we unwind the handlers until the top ENTRY handler is found.
        let catchable_by_js = Self::is_catchable_by_javascript(this, exception);
        if !catchable_by_js && !Self::context(this).base.is_null() {
            // Because the array join stack will not pop the elements when throwing the
            // uncatchable terminate exception, we need to clear the array join stack to
            // avoid leaving the stack in an invalid state.
            // See also CycleProtectedArrayJoin.
            Context::set_array_join_stack(
                Self::raw_native_context(this).arrow() as *mut Context,
                ReadOnlyRoots::from_isolate(this).undefined_value().base.base,
            );
        }
        // Compute handler and stack unwinding information by performing a full walk
        // over the stack and dispatching according to the frame type.
        let mut ignore_next_frame = false;
        {
            rt::local!(iter = StackFrameIterator::construct_with_t(this, Self::thread_local_top_mut(this)));
            loop {
                'next: {
                    if ignore_next_frame {
                        ignore_next_frame = false;
                        // Since we are skipping the next frame, we must manually perform the
                        // unwinding cleanup for it here, as the 'continue' will bypass the
                        // cleanup at the end of the loop body.
                        if StackFrame::is_optimized_js(StackFrameIterator::frame(iter)) {
                            MaterializedObjectStore::remove(
                                (*this).materialized_object_store,
                                StackFrame::fp(StackFrameIterator::frame(iter)),
                            );
                        }
                        break 'next;
                    }
                    let visited_frames = StackFrame::iteration_depth(StackFrameIterator::frame(iter)) as i32;
                    if StackFrame::type_(StackFrameIterator::frame(iter)) == StackFrame::WASM_JSPI {
                        if catchable_by_js
                            && Code::builtin_id(StackFrame::lookup_code(StackFrameIterator::frame(iter)).arrow())
                                != builtin::JSToWasmStressSwitchStacksAsm
                        {
                            let code = Builtins::code(Self::builtins(this), builtin::WasmReturnPromiseOnSuspendAsm);
                            rt::local!(table = HandlerTable::construct(code));
                            let instruction_start = Code::instruction_start_with_isolate(
                                code.arrow(),
                                this,
                                StackFrame::pc(StackFrameIterator::frame(iter)),
                            );
                            let handler_offset = HandlerTable::lookup_return(table, 0);
                            return found_handler(
                                iter,
                                <Tagged<Context>>::new(),
                                instruction_start,
                                handler_offset as isize,
                                NULL_ADDRESS,
                                StackFrame::sp(StackFrameIterator::frame(iter)),
                                StackFrame::fp(StackFrameIterator::frame(iter)),
                                visited_frames,
                            );
                        } else {
                            // Just walk across the stack switch here. We only process it once we
                            // have reached the handler.
                            break 'next;
                        }
                    }
                    // Handler must exist.
                    let frame = StackFrameIterator::frame(iter);
                    // The debugger implements the "restart frame" feature by throwing a
                    // terminate exception. Check and if we need to restart `frame`,
                    // jump into the `RestartFrameTrampoline` builtin instead of
                    // a catch handler.
                    // Optimized frames take a detour via the deoptimizer before also jumping
                    // to the `RestartFrameTrampoline` builtin.
                    if Debug::should_restart_frame(Self::debug(this), StackFrame::id(frame)) {
                        Self::cancel_terminate_execution(this);
                        check!(!catchable_by_js, c"!catchable_by_js");
                        check!(StackFrame::is_javascript(frame), c"frame->is_javascript()");
                        if StackFrame::is_optimized_js(frame) {
                            let code = StackFrame::lookup_code(frame);
                            // The debugger triggers lazy deopt for the "to-be-restarted" frame
                            // immediately when the CDP event arrives while paused.
                            check!(Code::marked_for_deoptimization(code.arrow()), c"code->marked_for_deoptimization()");
                            Self::set_deoptimizer_lazy_throw(this, true);
                            // Jump directly to the optimized frames return, to immediately fall
                            // into the deoptimizer.
                            let mut offset =
                                StackFrame::pc(frame).wrapping_sub(Code::instruction_start(code.arrow())) as i32;
                            // Compute the stack pointer from the frame pointer. This ensures that
                            // argument slots on the stack are dropped as returning would.
                            // Note: Needed by the deoptimizer to rematerialize frames.
                            let return_sp = StackFrame::fp(frame)
                                .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
                                .wrapping_sub(
                                    Code::stack_slots(code.arrow()).wrapping_mul(SYSTEM_POINTER_SIZE as u32) as usize
                                );
                            return found_handler(
                                iter,
                                <Tagged<Context>>::new(),
                                Code::instruction_start(code.arrow()),
                                offset as isize,
                                Code::constant_pool(code.arrow()),
                                return_sp,
                                StackFrame::fp(frame),
                                visited_frames,
                            );
                        }
                        Debug::clear_restart_frame(Self::debug(this));
                        let code = Builtins::code_handle(Self::builtins(this), builtin::RestartFrameTrampoline).deref();
                        return found_handler(
                            iter,
                            <Tagged<Context>>::new(),
                            Code::instruction_start(code.arrow()),
                            0,
                            Code::constant_pool(code.arrow()),
                            NULL_ADDRESS,
                            StackFrame::fp(frame),
                            visited_frames,
                        );
                    }
                    match StackFrame::type_(frame) {
                        StackFrame::ENTRY | StackFrame::CONSTRUCT_ENTRY => {
                            // For js_entry frames we always have a handler.
                            let handler = StackFrame::top_handler(frame);
                            // Restore the next handler.
                            (*Self::thread_local_top_mut(this)).handler = StackHandler::next_address(handler);
                            // Gather information from the handler.
                            let code = StackFrame::lookup_code(frame);
                            rt::local!(table = HandlerTable::construct(code));
                            return found_handler(
                                iter,
                                <Tagged<Context>>::new(),
                                Code::instruction_start_with_isolate(code.arrow(), this, StackFrame::pc(frame)),
                                HandlerTable::lookup_return(table, 0) as isize,
                                Code::constant_pool(code.arrow()),
                                StackHandler::address(handler).wrapping_add(StackHandlerConstants::SIZE as usize),
                                0,
                                visited_frames,
                            );
                        }
                        StackFrame::C_WASM_ENTRY => {
                            let handler = StackFrame::top_handler(frame);
                            (*Self::thread_local_top_mut(this)).handler = StackHandler::next_address(handler);
                            let code = StackFrame::lookup_code(frame);
                            rt::local!(table = HandlerTable::construct(code));
                            let instruction_start = Code::instruction_start(code.arrow());
                            let return_offset = StackFrame::pc(frame).wrapping_sub(instruction_start) as i32;
                            let handler_offset = HandlerTable::lookup_return(table, return_offset);
                            // Compute the stack pointer from the frame pointer. This ensures that
                            // argument slots on the stack are dropped as returning would.
                            let return_sp = StackFrame::fp(frame)
                                .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
                                .wrapping_sub(
                                    Code::stack_slots(code.arrow()).wrapping_mul(SYSTEM_POINTER_SIZE as u32) as usize
                                );
                            return found_handler(
                                iter,
                                <Tagged<Context>>::new(),
                                instruction_start,
                                handler_offset as isize,
                                Code::constant_pool(code.arrow()),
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
                            let wasm_code = WasmCodeManager::lookup_code_isolate(
                                get_wasm_code_manager(),
                                this,
                                StackFrame::pc(frame),
                            );
                            let mut offset = WasmFrame::lookup_exception_handler_in_table(wasm_frame);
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
                            let stack_slots =
                                WasmCode::stack_slots(wasm_code).wrapping_sub(WasmCode::ool_spills(wasm_code));
                            let return_sp = StackFrame::fp(frame)
                                .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
                                .wrapping_sub(stack_slots.wrapping_mul(SYSTEM_POINTER_SIZE) as usize);
                            return found_handler(
                                iter,
                                <Tagged<Context>>::new(),
                                WasmCode::instruction_start(wasm_code),
                                offset as isize,
                                WasmCode::constant_pool(wasm_code),
                                return_sp,
                                StackFrame::fp(frame),
                                visited_frames,
                            );
                        }
                        StackFrame::WASM_LIFTOFF_SETUP => {
                            // The WasmLiftoffFrameSetup builtin doesn't throw, and doesn't call
                            // out to user code that could throw.
                            unreachable!();
                        }
                        StackFrame::MAGLEV | StackFrame::TURBOFAN_JS => 'switch: {
                            // For optimized frames we perform a lookup in the handler table.
                            if !catchable_by_js {
                                break 'switch;
                            }
                            let opt_frame = frame as *mut OptimizedJSFrame;
                            let mut offset = OptimizedJSFrame::lookup_exception_handler_in_table(
                                opt_frame,
                                std::ptr::null_mut::<i32>(),
                                std::ptr::null_mut::<CatchPrediction>(),
                            );
                            if offset < 0 {
                                break 'switch;
                            }
                            // The code might be an optimized code or a turbofanned builtin.
                            let code = StackFrame::lookup_code(frame);
                            // Compute the stack pointer from the frame pointer. This ensures
                            // that argument slots on the stack are dropped as returning would.
                            let return_sp = StackFrame::fp(frame)
                                .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
                                .wrapping_sub(
                                    Code::stack_slots(code.arrow()).wrapping_mul(SYSTEM_POINTER_SIZE as u32) as usize
                                );
                            // TODO(bmeurer): Turbofanned BUILTIN frames appear as TURBOFAN_JS,
                            // but do not have a code kind of TURBOFAN_JS.
                            if code_kind_can_deoptimize(Code::kind(code.arrow()))
                                && Code::marked_for_deoptimization(code.arrow())
                            {
                                // If the target code is lazy deoptimized, we jump to the original
                                // return address, but we make a note that we are throwing, so
                                // that the deoptimizer can do the right thing.
                                offset =
                                    StackFrame::pc(frame).wrapping_sub(Code::instruction_start(code.arrow())) as i32;
                                Self::set_deoptimizer_lazy_throw(this, true);
                            }
                            return found_handler(
                                iter,
                                <Tagged<Context>>::new(),
                                Code::instruction_start_with_isolate(code.arrow(), this, StackFrame::pc(frame)),
                                offset as isize,
                                Code::constant_pool(code.arrow()),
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
                            let code = StackFrame::lookup_code(stub_frame as *const StackFrame);
                            if !Code::is_turbofanned(code.arrow()) || !Code::has_handler_table(code.arrow()) {
                                break 'switch;
                            }
                            let mut offset = StubFrame::lookup_exception_handler_in_table(stub_frame);
                            if offset < 0 {
                                break 'switch;
                            }
                            // Compute the stack pointer from the frame pointer. This ensures
                            // that argument slots on the stack are dropped as returning would.
                            let return_sp = StackFrame::fp(frame)
                                .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
                                .wrapping_sub(
                                    Code::stack_slots(code.arrow()).wrapping_mul(SYSTEM_POINTER_SIZE as u32) as usize
                                );
                            return found_handler(
                                iter,
                                <Tagged<Context>>::new(),
                                Code::instruction_start_with_isolate(code.arrow(), this, StackFrame::pc(frame)),
                                offset as isize,
                                Code::constant_pool(code.arrow()),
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
                            let js_frame = UnoptimizedJSFrame::cast_mut(frame);
                            let register_slots = UnoptimizedFrameConstants::register_stack_slot_count(
                                BytecodeArray::register_count(UnoptimizedJSFrame::get_bytecode_array(js_frame).arrow()),
                            );
                            let mut context_reg: i32 = 0; // Will contain register index holding context.
                            let mut offset = UnoptimizedJSFrame::lookup_exception_handler_in_table(
                                js_frame,
                                &raw mut context_reg,
                                std::ptr::null_mut::<CatchPrediction>(),
                            );
                            if offset < 0 {
                                break 'switch;
                            }
                            // Compute the stack pointer from the frame pointer. This ensures that
                            // argument slots on the stack are dropped as returning would.
                            // Note: This is only needed for interpreted frames that have been
                            //       materialized by the deoptimizer. If there is a handler frame
                            //       in between then {frame->sp()} would already be correct.
                            let return_sp = StackFrame::fp(frame)
                                .wrapping_sub(UnoptimizedFrameConstants::FIXED_FRAME_SIZE_FROM_FP as usize)
                                .wrapping_sub(register_slots.wrapping_mul(SYSTEM_POINTER_SIZE) as usize);
                            // Patch the bytecode offset in the interpreted frame to reflect the
                            // position of the exception handler. The special builtin below will
                            // take care of continuing to dispatch at that position. Also restore
                            // the correct context for the handler from the interpreter register.
                            let context = cast::<TaggedObject, Tagged<Context>, Context, Object>(
                                UnoptimizedJSFrame::read_interpreter_register(js_frame, context_reg),
                            );
                            if StackFrame::is_baseline(frame) {
                                let sp_frame = BaselineFrame::cast_mut(js_frame as *mut StackFrame);
                                let code = StackFrame::lookup_code(sp_frame as *const StackFrame);
                                let pc_offset = BaselineFrame::get_pc_for_bytecode_offset(sp_frame, offset);
                                // Patch the context register directly on the frame, so that we don't
                                // need to have a context read + write in the baseline code.
                                BaselineFrame::patch_context(sp_frame, context);
                                return found_handler(
                                    iter,
                                    <Tagged<Context>>::new(),
                                    Code::instruction_start(code.arrow()),
                                    pc_offset,
                                    Code::constant_pool(code.arrow()),
                                    return_sp,
                                    StackFrame::fp(sp_frame as *const StackFrame),
                                    visited_frames,
                                );
                            } else {
                                InterpretedFrame::patch_bytecode_offset(
                                    InterpretedFrame::cast_mut(js_frame as *mut StackFrame),
                                    offset,
                                );
                                let code =
                                    Builtins::code_handle(Self::builtins(this), builtin::InterpreterEnterAtBytecode)
                                        .deref();
                                // We subtract a frame from visited_frames because otherwise the
                                // shadow stack will drop the underlying interpreter entry trampoline
                                // in which the handler runs.
                                //
                                // An interpreted frame cannot be the first frame we look at
                                // because at a minimum, an exit frame into C++ has to separate
                                // it and the context in which this C++ code runs.
                                check_ge!(visited_frames, 1, c"visited_frames >= 1");
                                return found_handler(
                                    iter,
                                    context,
                                    Code::instruction_start(code.arrow()),
                                    0,
                                    Code::constant_pool(code.arrow()),
                                    return_sp,
                                    StackFrame::fp(frame),
                                    visited_frames.wrapping_sub(1),
                                );
                            }
                        }
                        StackFrame::BUILTIN => {
                            // For builtin frames we are guaranteed not to find a handler.
                            if catchable_by_js {
                                check_eq!(-1, CommonFrameWithJSLinkage::lookup_exception_handler_in_table(BuiltinFrame::cast(frame) as *mut CommonFrameWithJSLinkage, std::ptr::null_mut::<i32>(), std::ptr::null_mut::<CatchPrediction>()), c"-1 == BuiltinFrame::cast(frame)->LookupExceptionHandlerInTable( nullptr, nullptr)");
                            }
                        }
                        StackFrame::INTERNAL => 'switch: {
                            if !catchable_by_js {
                                break 'switch;
                            }
                            let code = StackFrame::gc_safe_lookup_code(frame);
                            if GcSafeCode::builtin_id(code.arrow()) == builtin::DeoptimizationEntry_LazyAfterFastCall {
                                // Deoptimization Entry builtin does the exception handling for the
                                // fast API if the fast API caller was marked for deoptimization.
                                // Therefore, even though `frame->fp()` says that we are coming from
                                // the Deoptimization Entry builtin, we have to do the stack unwinding
                                // as if we come from the fast call. The return address of the fast
                                // call is still stored in the isolate, so we can just load it from
                                // there.
                                let fast_call_pc = IsolateData::fast_c_call_caller_pc(Self::isolate_data_mut(this));
                                let mut result = (*InnerPointerToCodeCache::get_cache_entry(
                                    Self::inner_pointer_to_code_cache(this),
                                    fast_call_pc,
                                ))
                                .code;
                                check!(
                                    !(*optional::<Tagged<GcSafeCode>>::arrow_mut_2(&raw mut result)).base.is_null(),
                                    c"!result->is_null()"
                                );
                                let caller_code = *optional::<Tagged<GcSafeCode>>::value_mut(&raw mut result);
                                let caller_offset = GcSafeCode::get_offset_from_instruction_start(
                                    caller_code.arrow(),
                                    this,
                                    fast_call_pc,
                                );
                                // Check if there is actually an exception handler registered at the
                                // return address of the fast call. If so, then we tell the
                                // deoptimizer of the exception and just return the Deoptimization
                                // Entry. Otherwise we iterate the stack further to find a handler.
                                rt::local!(
                                    table = HandlerTable::construct(trusted_cast::<
                                        Tagged<GcSafeCode>,
                                        Tagged<Code>,
                                        Code,
                                        GcSafeCode,
                                    >(caller_code))
                                );
                                let handler_offset = HandlerTable::lookup_return(table, caller_offset);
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
                                    .wrapping_sub(GcSafeCode::instruction_start(code.arrow()))
                                    as i32;
                                Self::set_deoptimizer_lazy_throw(this, true);
                                return found_handler(
                                    iter,
                                    <Tagged<Context>>::new(),
                                    GcSafeCode::instruction_start_with_isolate(
                                        code.arrow(),
                                        this,
                                        StackFrame::pc(frame),
                                    ),
                                    offset as isize,
                                    GcSafeCode::constant_pool(code.arrow()),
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
                            JavaScriptBuiltinContinuationWithCatchFrame::set_exception(js_frame, exception);
                            // Reconstruct the stack pointer from the frame pointer.
                            let return_sp = StackFrame::fp(js_frame as *const StackFrame).wrapping_sub(
                                JavaScriptBuiltinContinuationFrame::get_sp_to_fp_delta(
                                    js_frame as *const JavaScriptBuiltinContinuationFrame,
                                ) as usize,
                            );
                            let code = StackFrame::lookup_code(js_frame as *const StackFrame);
                            return found_handler(
                                iter,
                                <Tagged<Context>>::new(),
                                Code::instruction_start(code.arrow()),
                                0,
                                Code::constant_pool(code.arrow()),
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
                        MaterializedObjectStore::remove((*this).materialized_object_store, StackFrame::fp(frame));
                        // If there were any materialized objects, the code should be
                        // marked for deopt.
                    }
                }
                StackFrameIterator::advance(iter);
            }
        }
    }
}

impl Isolate {
    pub unsafe fn print_current_stack_trace(
        this: *mut Self,
        out: *mut ostream,
        should_include_frame_callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize) -> bool>,
    ) {
        let mut frames = capture_simple_stack_trace(
            this,
            FixedArray::MAX_LENGTH as i32,
            FrameSkipMode::SKIP_NONE,
            Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                Self::factory(this) as *mut FactoryBase<Factory>
            )),
        );
        frames = CallSiteInfo::expand_deferred_frames(this, frames);
        let frame_count = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            frames.arrow().arrow() as *const FixedArrayBase
        )) / CallSiteInfoFields::Count as u32;
        for i in 0..frame_count {
            let frame =
                CallSiteInfo::construct_from_raw_data(this, DirectHandle::<FixedArray>::from_handle(frames), i as i32);
            let mut include_frame = true;
            if should_include_frame_callback.is_some() {
                let raw_script_name = CallSiteInfo::get_script_name_or_source_url(frame.arrow().arrow().arrow());
                let v8_isolate = this as *mut v8_isolate::Isolate;
                let script_name_local: Local<v8_primitive::String> = if is_string(raw_script_name) {
                    let script_name = DirectHandle::<String>::from_handle(Handle::<String>::with_object(
                        cast::<TaggedObject, Tagged<String>, String, Object>(raw_script_name),
                        this,
                    ));
                    Utils::to_local_string(script_name)
                } else {
                    v8_primitive::String::empty(v8_isolate)
                };
                include_frame = rt::known(should_include_frame_callback)(v8_isolate, rt::same_bytes(script_name_local));
            }
            if include_frame {
                let mut serialized_frame = DirectHandle::<String>::new();
                if serialize_call_site_info_should_throw(this, frame, ShouldThrow::DontThrow)
                    .to_handle(&raw mut serialized_frame)
                {
                    String::print_on_ostream(serialized_frame.arrow().arrow().arrow(), out);
                } else {
                    print_str(out, c"<error>".as_ptr());
                }
            } else {
                print_str(out, c"<redacted>".as_ptr());
            }
            if i != frame_count - 1 {
                print_i8(out, b'\n' as i8);
            }
        }
    }
}

pub unsafe fn walk_promise_tree_internal(
    isolate: *mut Isolate,
    promise: DirectHandle<JSPromise>,
    callback: *const function<*const __policy_storage, *mut PromiseHandler>,
) -> bool {
    if !matches!(JSPromise::status(promise.arrow().arrow().arrow()), PromiseState::Pending) {
        // If a rejection reaches an exception that isn't pending, it will be
        // treated as caught.
        return true;
    }
    let mut any_caught = false;
    let mut any_uncaught = false;
    let mut current =
        DirectHandle::<Object>::with_object_object(JSPromise::reactions(promise.arrow().arrow().arrow()), isolate);
    while !is_smi_object(current.deref_object()) {
        let reaction = cast::<DirectHandle<Object>, DirectHandle<PromiseReaction>, PromiseReaction, Object>(current);
        let mut promise_or_capability = DirectHandle::<HeapObject>::with_object_heap_object(
            PromiseReaction::promise_or_capability(reaction.arrow().arrow().arrow()).base,
            isolate,
        );
        if !is_undefined(promise_or_capability.deref_heap_object()) {
            if !is_js_promise_heap_object(promise_or_capability.deref_heap_object()) {
                promise_or_capability =
                    DirectHandle::<HeapObject>::from_direct_handle_js_receiver_union(direct_handle_tagged::<
                        TaggedUnion<Union<JSReceiver, Undefined>>,
                        Union<JSReceiver, Undefined>,
                    >(
                        PromiseCapability::promise(
                            cast::<
                                DirectHandle<HeapObject>,
                                DirectHandle<PromiseCapability>,
                                PromiseCapability,
                                HeapObject,
                            >(promise_or_capability)
                            .arrow()
                            .arrow()
                            .arrow(),
                        ),
                        isolate,
                    ));
            }
            if is_js_promise_heap_object(promise_or_capability.deref_heap_object()) {
                let next_promise = cast::<DirectHandle<HeapObject>, DirectHandle<JSPromise>, JSPromise, HeapObject>(
                    promise_or_capability,
                );
                let mut caught = false;
                let mut reject_handler = DirectHandle::<JSReceiver>::new();
                if !is_undefined(PromiseReaction::reject_handler(reaction.arrow().arrow().arrow()).base) {
                    reject_handler = direct_handle_tagged::<Tagged<JSReceiver>, JSReceiver>(
                        cast::<
                            TaggedUnion<UnionJSProxyJSGeneratorObject>,
                            Tagged<JSReceiver>,
                            JSReceiver,
                            UnionJSProxyJSGeneratorObject,
                        >(PromiseReaction::reject_handler(reaction.arrow().arrow().arrow())),
                        isolate,
                    );
                    if !receiver_is_forwarding_handler(isolate, reject_handler)
                        && !is_builtin_forwarding_reject_handler(isolate, reject_handler.deref().base)
                    {
                        caught = true;
                    }
                }
                // Pass each handler to the callback
                let mut async_function = DirectHandle::<JSGeneratorObject>::new();
                if try_get_async_generator(isolate, reaction).to_handle_direct_handle(&raw mut async_function) {
                    caught = caught
                        || matches!(predict_exception_from_generator(async_function, isolate), CatchPrediction::CAUGHT);
                    // Look at the async function, not the individual handlers
                    function::<*const __policy_storage, *mut PromiseHandler>::call(
                        callback,
                        PromiseHandler {
                            function_info: JSFunction::shared(
                                JSGeneratorObject::function(async_function.arrow().arrow().arrow()).arrow(),
                            ),
                            async_: true,
                        },
                    );
                } else {
                    // Not an async function, look at individual handlers
                    if !is_undefined(PromiseReaction::fulfill_handler(reaction.arrow().arrow().arrow()).base) {
                        let mut fulfill_handler = DirectHandle::<JSReceiver>::with_object(
                            cast::<
                                TaggedUnion<UnionJSProxyJSGeneratorObject>,
                                Tagged<JSReceiver>,
                                JSReceiver,
                                UnionJSProxyJSGeneratorObject,
                            >(PromiseReaction::fulfill_handler(
                                reaction.arrow().arrow().arrow(),
                            )),
                            isolate,
                        );
                        if !receiver_is_forwarding_handler(isolate, fulfill_handler) {
                            if is_builtin_function(isolate, fulfill_handler.deref().base, builtin::PromiseThenFinally) {
                                // If this is the finally handler, get the wrapped callback
                                // from the context to use instead
                                let context = DirectHandle::<Context>::with_object(
                                    JSFunction::context(
                                        cast::<
                                            TaggedUnion<UnionJSProxyJSGeneratorObject>,
                                            Tagged<JSFunction>,
                                            JSFunction,
                                            UnionJSProxyJSGeneratorObject,
                                        >(PromiseReaction::fulfill_handler(
                                            reaction.arrow().arrow().arrow(),
                                        ))
                                        .arrow(),
                                    ),
                                    isolate,
                                );
                                let index = PromiseBuiltins::ON_FINALLY_SLOT as i32;
                                fulfill_handler = direct_handle_tagged::<Tagged<JSReceiver>, JSReceiver>(
                                    cast::<TaggedObject, Tagged<JSReceiver>, JSReceiver, Object>(Context::get_no_cell(
                                        context.arrow().arrow().arrow(),
                                        index,
                                    )),
                                    isolate,
                                );
                            }
                            if is_js_function_heap_object(fulfill_handler.deref().base) {
                                function::<*const __policy_storage, *mut PromiseHandler>::call(
                                    callback,
                                    PromiseHandler {
                                        function_info: JSFunction::shared(
                                            cast::<
                                                DirectHandle<JSReceiver>,
                                                DirectHandle<JSFunction>,
                                                JSFunction,
                                                JSReceiver,
                                            >(fulfill_handler)
                                            .arrow()
                                            .arrow()
                                            .arrow(),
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
                        if is_js_function_heap_object(reject_handler.deref().base) {
                            function::<*const __policy_storage, *mut PromiseHandler>::call(
                                callback,
                                PromiseHandler {
                                    function_info: JSFunction::shared(
                                        cast::<
                                            DirectHandle<JSReceiver>,
                                            DirectHandle<JSFunction>,
                                            JSFunction,
                                            JSReceiver,
                                        >(reject_handler)
                                        .arrow()
                                        .arrow()
                                        .arrow(),
                                    ),
                                    async_: true,
                                },
                            );
                        }
                    }
                }
                caught = caught || walk_promise_tree_internal(isolate, next_promise, callback);
                any_caught = any_caught || caught;
                any_uncaught = any_uncaught || !caught;
            }
        } else {
            let mut suspender = DirectHandle::<WasmSuspenderObject>::new();
            if try_get_wasm_suspender(isolate, PromiseReaction::fulfill_handler(reaction.arrow().arrow().arrow()).base)
                .to_handle(&raw mut suspender)
            {
                // If in the future we support Wasm exceptions or ignore listing in
                // Wasm, we will need to iterate through these frames. For now, we
                // only care about the resulting promise.
                let next_promise = DirectHandle::<JSPromise>::with_object(
                    cast::<
                        TaggedUnion<Union<JSPromise, Undefined>>,
                        Tagged<JSPromise>,
                        JSPromise,
                        Union<JSPromise, Undefined>,
                    >(WasmSuspenderObject::promise(suspender.arrow().arrow().arrow())),
                    isolate,
                );
                let mut caught = walk_promise_tree_internal(isolate, next_promise, callback);
                any_caught = any_caught || caught;
                any_uncaught = any_uncaught || !caught;
            }
        }
        current = DirectHandle::<Object>::from_direct_handle_smi_union_4(direct_handle_tagged::<
            TaggedUnion<Union<Smi, PromiseReaction>, TaggedObject>,
            Union<Smi, PromiseReaction>,
        >(
            PromiseReaction::next(reaction.arrow().arrow().arrow()),
            isolate,
        ));
    }
    let mut caught = any_caught && !any_uncaught;
    if !caught {
        // If there is an outer promise, follow that to see if it is caught.
        let key = DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::promise_handled_by_symbol::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        let outer_promise_obj = DirectHandle::<Object>::from_handle(JSReceiver::get_data_property_isolate(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_promise(promise),
            DirectHandle::<Name>::from_direct_handle_symbol(key),
            AllowAllocation::new(true),
        ));
        if is_js_promise(outer_promise_obj.deref_object()) {
            return walk_promise_tree_internal(
                isolate,
                cast::<DirectHandle<Object>, DirectHandle<JSPromise>, JSPromise, Object>(outer_promise_obj),
                callback,
            );
        }
    }
    caught
}

/// Requires the iterator to be on a get_named_property instruction
pub unsafe fn get_promise_method(isolate: *mut Isolate, iterator: *const BytecodeArrayIterator) -> PromiseMethod {
    let object =
        DirectHandle::<Object>::from_handle(BytecodeArrayIterator::get_constant_for_operand(iterator, 1, isolate));
    if !is_string(object.deref_object()) {
        return PromiseMethod::Invalid;
    }
    let str_ = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(object);
    if String::equals(
        str_.arrow().arrow().arrow(),
        <Tagged<String>>::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).then_string()),
    ) {
        PromiseMethod::Then
    } else if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        str_.arrow().arrow().arrow(),
        string_view::of(c"catch"),
    ) {
        PromiseMethod::Catch
    } else if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        str_.arrow().arrow().arrow(),
        string_view::of(c"finally"),
    ) {
        PromiseMethod::Finally
    } else {
        PromiseMethod::Invalid
    }
}

impl Isolate {
    pub unsafe fn set_abort_on_uncaught_exception_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> bool>,
    ) {
        (*this).abort_on_uncaught_exception_callback = callback;
    }

    pub unsafe fn install_conditional_features(this: *mut Self, context: DirectHandle<NativeContext>) {
        let global = direct_handle_tagged::<Tagged<JSGlobalObject>, JSGlobalObject>(
            NativeContext::global_object(context.arrow().arrow().arrow()),
            this,
        );
        // If some fuzzer decided to make the global object non-extensible, then
        // we can't install any features (and would CHECK-fail if we tried).
        if !Map::is_extensible(HeapObject::map(global.arrow().arrow().arrow() as *const HeapObject).arrow()) {
            return;
        }
        let sab_name = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::shared_array_buffer_string::<Self>(Self::factory(this) as *mut FactoryBase<Factory>),
        );
        if Self::is_shared_array_buffer_constructor_enabled(this, context) {
            if !JSObject::has_real_named_property(
                this,
                DirectHandle::<JSObject>::from_direct_handle_js_global_object(global),
                DirectHandle::<Name>::from_direct_handle(sab_name),
            )
            .from_maybe(&true)
            {
                JSObject::add_property(
                    this,
                    DirectHandle::<JSObject>::from_direct_handle_js_global_object(global),
                    DirectHandle::<Name>::from_handle_internalized_string(
                        FactoryBase::<Factory>::shared_array_buffer_string::<Self>(
                            Self::factory(this) as *mut FactoryBase<Factory>
                        ),
                    ),
                    DirectHandle::<Object>::from_handle_js_function(Self::shared_array_buffer_fun(this)),
                    DONT_ENUM,
                );
            }
        }
    }

    pub unsafe fn get_incumbent_context_slow(this: *mut Self) -> DirectHandle<NativeContext> {
        rt::local!(it = JavaScriptStackFrameIterator::construct(this));
        // 1st candidate: most-recently-entered author function's context
        // if it's newer than the last Context::BackupIncumbentScope entry.
        //
        // NOTE: This code assumes that the stack grows downward. Compare against
        // fp() rather than sp(), because sp() is NULL_ADDRESS on reconstructed
        // Fast C API caller frames whereas fp() is valid and BackupIncumbentScope
        // always resides outside JS frames.
        let top_backup_incumbent: usize = if !Self::top_backup_incumbent_scope(this).is_null() {
            BackupIncumbentScope::js_stack_comparable_address_private(Self::top_backup_incumbent_scope(this))
        } else {
            0
        };
        if !JavaScriptStackFrameIterator::done(it)
            && (top_backup_incumbent == 0
                || StackFrame::fp(JavaScriptStackFrameIterator::frame(it) as *const StackFrame) < top_backup_incumbent)
        {
            let context = cast::<TaggedObject, Tagged<Context>, Context, Object>(JavaScriptFrame::context(
                JavaScriptStackFrameIterator::frame(it),
            ));
            // If the topmost_script_having_context is set then it must be correct.
            return DirectHandle::with_object(Context::native_context(context.arrow()), this);
        }
        // 2nd candidate: the last Context::Scope's incumbent context if any.
        if !Self::top_backup_incumbent_scope(this).is_null() {
            let incumbent_context = (*Self::top_backup_incumbent_scope(this)).backup_incumbent_context;
            return Utils::open_direct_handle_context(Local::<v8_context::Context>::deref(
                &raw const incumbent_context,
            ));
        }
        // Last candidate: the entered context or microtask context.
        // Given that there is no other author function is running, there must be
        // no cross-context function running, then the incumbent realm must match
        // the entry realm.
        let entered_context = v8_isolate::Isolate::get_entered_or_microtask_context(this as *mut v8_isolate::Isolate);
        Utils::open_direct_handle_context(Local::<v8_context::Context>::deref(&raw const entered_context))
    }
}

impl Isolate {
    pub unsafe fn construct(this: *mut Self, isolate_group: *mut IsolateGroup) {
        IsolateData::construct(&raw mut (*this).isolate_data, this, isolate_group);
        (*this).is_shared_space_isolate = false;
        (*this).isolate_group = isolate_group;
        Heap::construct(&raw mut (*this).heap);
        (*this).read_only_heap = std::ptr::null_mut::<ReadOnlyHeap>();
        (*this).string_table = unique_ptr::<StringTable, default_delete<StringTable>>::new();
        (*this).string_forwarding_table =
            unique_ptr::<StringForwardingTable, default_delete<StringForwardingTable>>::new();
        (*this).id =
            AtomicBaseTrue::<i32>::fetch_add(ISOLATE_COUNTER.p() as *mut AtomicBaseTrue<i32>, 1, MEMORY_ORDER_RELAXED);
        (*this).entry_stack = AtomicPtr::<*mut EntryStackItem, __cxx_atomic_base_impl<*mut EntryStackItem>>::from_d(
            std::ptr::null_mut::<EntryStackItem>(),
        );
        (*this).stack_trace_nesting_level = 0;
        (*this).was_locker_ever_used = AtomicBool::from_d(false);
        (*this).incomplete_message = std::ptr::null_mut::<StringStream>();
        (*this).bootstrapper = std::ptr::null_mut::<Bootstrapper>();
        (*this).tiering_manager = std::ptr::null_mut::<TieringManager>();
        (*this).compilation_cache = std::ptr::null_mut::<CompilationCache>();
        (*this).async_counters = <shared_ptr<Counters>>::new();
        RecursiveMutex::construct(&raw mut (*this).break_access);
        Mutex::construct(&raw mut (*this).feedback_vector_access);
        Mutex::construct(&raw mut (*this).internalized_string_access);
        Mutex::construct(&raw mut (*this).full_transition_array_access);
        Mutex::construct(&raw mut (*this).shared_function_info_access);
        Mutex::construct(&raw mut (*this).map_updater_access);
        Mutex::construct(&raw mut (*this).boilerplate_migration_access);
        (*this).v8_file_logger = std::ptr::null_mut::<V8FileLogger>();
        (*this).load_stub_cache = std::ptr::null_mut::<StubCache>();
        (*this).store_stub_cache = std::ptr::null_mut::<StubCache>();
        (*this).define_own_stub_cache = std::ptr::null_mut::<StubCache>();
        (*this).has_stub_cache = std::ptr::null_mut::<StubCache>();
        (*this).current_deoptimizer = std::ptr::null_mut::<Deoptimizer>();
        (*this).deoptimizer_lazy_throw = false;
        (*this).materialized_object_store = std::ptr::null_mut::<MaterializedObjectStore>();
        (*this).capture_stack_trace_for_uncaught_exceptions = false;
        (*this).stack_trace_for_uncaught_exceptions_frame_limit = 0;
        (*this).stack_trace_for_uncaught_exceptions_options = StackTrace::OVERVIEW;
        (*this).descriptor_lookup_cache = std::ptr::null_mut::<DescriptorLookupCache>();
        (*this).unicode_cache = std::ptr::null_mut::<UnicodeCache>();
        let p = rt::operator_new(size_of::<TracingAccountingAllocator>()) as *mut TracingAccountingAllocator;
        TracingAccountingAllocator::construct(p, this);
        (*this).allocator = p as *mut AccountingAllocator;
        (*this).inner_pointer_to_code_cache = std::ptr::null_mut::<InnerPointerToCodeCache>();
        (*this).global_handles = std::ptr::null_mut::<GlobalHandles>();
        TracedHandles::construct(&raw mut (*this).traced_handles, this);
        (*this).eternal_handles = std::ptr::null_mut::<EternalHandles>();
        (*this).thread_manager = std::ptr::null_mut::<ThreadManager>();
        (*this).bigint_processor = std::ptr::null_mut::<Processor>();
        (*this).runtime_state = RuntimeState::new();
        (*this).builtins = Builtins::new(this);
        (*this).builtins_effects_analyzer = std::ptr::null_mut::<BuiltinsEffectsAnalyzer>();
        (*this).setup_delegate = std::ptr::null_mut::<SetupIsolateDelegate>();
        (*this).num_active_deserializers = atomic::<i32, AtomicBaseTrue<i32>>::new();
        (*this).regexp_stack = std::ptr::null_mut::<Stack>();
        (*this).regexp_indices = vector::<i32, allocator<i32>>::new();
        (*this).active_dynamic_regexp_result_vectors = UnorderedSetI32Ptr::new();
        (*this).date_cache = std::ptr::null_mut::<DateCache>();
        (*this).random_number_generator = std::ptr::null_mut::<RandomNumberGenerator>();
        (*this).fuzzer_rng = std::ptr::null_mut::<RandomNumberGenerator>();
        (*this).release_cpp_heap_callback = None;
        (*this).promise_hook = None;
        (*this).host_import_module_dynamically_callback = None;
        (*this).host_import_module_with_phase_dynamically_callback = None;
        (*this).code_coverage_mode = AtomicCoverageMode::from_d(CoverageMode::BestEffort);
        (*this).battery_saver_mode_enabled = AtomicBool::from_d(false);
        (*this).memory_saver_mode_enabled = AtomicBool::from_d(false);
        (*this).context_slot_not_assigned_is_unreliable = AtomicBool::from_d(false);
        (*this).host_initialize_import_meta_object_callback = None;
        (*this).host_create_shadow_realm_context_callback = None;
        (*this).default_locale = string::new();
        rt::construct_array(
            &raw mut (*this).icu_object_cache as *mut ICUObjectCacheEntry,
            rt::len(&raw const (*this).icu_object_cache),
            |e_2| *e_2 = ICUObjectCacheEntry::new(),
        );
        (*this).serializer_enabled = false;
        (*this).has_fatal_error = false;
        (*this).initialized_from_snapshot = false;
        (*this).is_short_builtin_calls_enabled = false;
        (*this).priority = AtomicIsolatePriority::from_d(IsolatePriority::UserBlocking);
        (*this).owns_shareable_data = true;
        (*this).log_object_relocation = false;
        (*this).code_cage_base = 0;
        (*this).time_millis_at_init = 0.0;
        (*this).debug = std::ptr::null_mut::<Debug>();
        let p_2 = rt::operator_new(size_of::<Logger>()) as *mut Logger;
        *p_2 = rt::zeroed!(Logger);
        Logger::construct(p_2);
        (*this).logger = p_2;
        (*this).ast_string_constants = std::ptr::null::<AstStringConstants>();
        (*this).interpreter = std::ptr::null_mut::<Interpreter>();
        (*this).compiler_cache = std::ptr::null_mut::<PerIsolateCompilerCache>();
        (*this).compiler_zone = std::ptr::null_mut::<Zone>();
        (*this).lazy_compile_dispatcher =
            unique_ptr::<LazyCompileDispatcher, default_delete<LazyCompileDispatcher>>::new();
        (*this).baseline_batch_compiler = std::ptr::null_mut::<BaselineBatchCompiler>();
        (*this).maglev_concurrent_dispatcher = std::ptr::null_mut::<MaglevConcurrentDispatcher>();
        (*this).api_interrupts_queue = QueueFn::new();
        (*this).api_interrupt_depth = 0;
        (*this).string_stream_current_security_token = TaggedObject::new();
        (*this).default_microtask_queue =
            BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::new(SourceLocation::current(source_location {
                __ptr: SOURCE_LOCATION_IMPL_366_VALUE.p(),
            }));
        (*this).microtask_queues = VectorMicrotaskQueue::new();
        (*this).detailed_source_positions_for_profiling = V8_FLAGS.detailed_line_info.to_bool();
        (*this).preprocessing_exception = false;
        (*this).optimizing_compile_dispatcher = std::ptr::null_mut::<OptimizingCompileDispatcher>();
        let p_3 = rt::operator_new(size_of::<PersistentHandlesList>()) as *mut PersistentHandlesList;
        PersistentHandlesList::construct(p_3);
        (*this).persistent_handles_list =
            unique_ptr::<PersistentHandlesList, default_delete<PersistentHandlesList>>::with_p(p_3);
        (*this).force_slow_path = false;
        (*this).enable_ro_allocation_for_snapshot = false;
        (*this).initialized = false;
        (*this).jitless = V8_FLAGS.jitless.to_bool();
        (*this).next_optimization_id = atomic::<i32, AtomicBaseTrue<i32>>::from_d(0);
        (*this).next_unique_sfi_id = atomic::<u32, AtomicBaseTrue<u32>>::from_d(0);
        (*this).next_module_async_evaluation_ordinal = SourceTextModule::FIRST_ASYNC_EVALUATION_ORDINAL;
        (*this).before_call_entered_callbacks = VectorFn_4::new();
        (*this).call_completed_callbacks = VectorFn_4::new();
        (*this).use_counter_callback = None;
        (*this).turbo_statistics = <shared_ptr<CompilationStatistics>>::new();
        (*this).maglev_statistics = <shared_ptr<CompilationStatistics>>::new();
        (*this).metrics_recorder = <shared_ptr<Recorder>>::new();
        (*this).last_recorder_context_id = 0;
        (*this).recorder_context_id_map = UnorderedMapContext::new();
        (*this).last_long_task_stats_counter = 0;
        (*this).long_task_stats = LongTaskStats::new();
        (*this).startup_object_cache = vector::<TaggedObject, allocator<TaggedObject>>::new();
        (*this).shared_heap_object_cache = vector::<TaggedObject, allocator<TaggedObject>>::new();
        (*this).builtins_constants_table_builder = std::ptr::null_mut::<BuiltinsConstantsTableBuilder>();
        (*this).embedded_blob_code = std::ptr::null::<u8>();
        (*this).embedded_blob_code_size = 0;
        (*this).embedded_blob_data = std::ptr::null::<u8>();
        (*this).embedded_blob_data_size = 0;
        (*this).array_buffer_allocator = std::ptr::null_mut::<ArrayBufferAllocator>();
        (*this).array_buffer_allocator_shared = <shared_ptr<ArrayBufferAllocator>>::new();
        (*this).array_buffer_max_size = 0;
        (*this).task_runner = <shared_ptr<TaskRunner>>::new();
        FutexWaitListNode::construct(&raw mut (*this).futex_wait_list_node);
        let p_4 = rt::operator_new(size_of::<CancelableTaskManager>()) as *mut CancelableTaskManager;
        CancelableTaskManager::construct(p_4);
        (*this).cancelable_task_manager = p_4;
        (*this).console_delegate =
            BasicPersistent::<ConsoleDelegate, StrongPersistentPolicy>::new(SourceLocation::current(source_location {
                __ptr: SOURCE_LOCATION_IMPL_366_VALUE.p(),
            }));
        (*this).async_event_delegate = std::ptr::null_mut::<AsyncEventDelegate>();
        (*this).promise_hook_flags = 0;
        (*this).current_async_task_id = 0;
        (*this).main_thread_local_isolate = unique_ptr::<LocalIsolate, default_delete<LocalIsolate>>::new();
        (*this).abort_on_uncaught_exception_callback = None;
        (*this).allow_atomics_wait = true;
        Mutex::construct(&raw mut (*this).managed_ptr_destructors_mutex);
        (*this).managed_ptr_destructors_head = std::ptr::null_mut::<ManagedPtrDestructor>();
        (*this).shared_managed_ptr_destructors_head = std::ptr::null_mut::<ManagedPtrDestructor>();
        (*this).elements_deletion_counter = 0;
        (*this).tracing_cpu_profiler =
            unique_ptr::<TracingCpuProfilerImpl, default_delete<TracingCpuProfilerImpl>>::new();
        (*this).embedded_file_writer = std::ptr::null_mut::<EmbeddedFileWriterInterface>();
        (*this).prepare_stack_trace_callback = None;
        Mutex::construct(&raw mut (*this).thread_data_table_mutex);
        (*this).thread_data_table = ThreadDataTable::new();
        (*this).shared_space_isolate = optional::<*mut Self>::new_2();
        (*this).shared_external_pointer_space = std::ptr::null_mut::<ExternalPointerTableSpace>();
        (*this).shared_trusted_pointer_space =
            std::ptr::null_mut::<ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>>();
        (*this).global_safepoint_prev_client_isolate = std::ptr::null_mut::<Self>();
        (*this).global_safepoint_next_client_isolate = std::ptr::null_mut::<Self>();
        (*this).code_pages =
            AtomicPtrMemoryRange::from_d(std::ptr::null_mut::<vector<MemoryRange, allocator<MemoryRange>>>());
        (*this).code_pages_buffer1 = vector::<MemoryRange, allocator<MemoryRange>>::new();
        (*this).code_pages_buffer2 = vector::<MemoryRange, allocator<MemoryRange>>::new();
        Mutex::construct(&raw mut (*this).code_pages_mutex);
        (*this).stack_size = V8_FLAGS.stack_size.to_i32().wrapping_mul(KB) as usize;
        Mutex::construct(&raw mut (*this).wasm_shared_canonical_types_mutex);
        (*this).wasm_code_look_up_cache = std::ptr::null_mut::<WasmCodeLookupCache>();
        (*this).wasm_stacks = VectorStackMemory::new();
        (*this).wasm_orphaned_handle = std::ptr::null_mut::<WasmOrphanedGlobalHandle>();
        (*this).stack_pool = StackPool::new();
        (*this).allocate_crash_key_string_callback =
            function_8_2::<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void>::new();
        (*this).set_crash_key_string_callback =
            function_8_2::<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)>::new();
        (*this).wasm_revec_verifier_for_test = std::ptr::null_mut::<WasmRevecVerifier>();
        (*this).is_frozen = false;
        Self::check_isolate_layout(this);
        // ThreadManager is initialized early to support locking an isolate
        // before it is entered.
        let p_5 = rt::operator_new(size_of::<ThreadManager>()) as *mut ThreadManager;
        ThreadManager::construct(p_5, this);
        (*this).thread_manager = p_5;
        HandleScopeData::initialize(Self::handle_scope_data(this));
        (*this).exception_behavior = None;
        (*this).oom_behavior = None;
        (*this).oom_callback_data = std::ptr::null_mut::<rt::c_void>();
        (*this).event_logger = None;
        (*this).modify_code_gen_callback = None;
        (*this).dynamic_script_callback = None;
        (*this).allow_wasm_code_gen_callback = None;
        (*this).wasm_module_callback = None;
        (*this).deprecated_wasm_module_callback = None;
        (*this).wasm_instance_callback = None;
        (*this).deprecated_wasm_instance_callback = None;
        (*this).sharedarraybuffer_constructor_enabled_callback = None;
        (*this).wasm_streaming_callback = None;
        (*this).wasm_async_resolve_promise_callback = Some(default_wasm_async_resolve_promise_callback_c);
        (*this).wasm_load_source_map_callback = None;
        (*this).wasm_custom_descriptors_enabled_callback = None;
        (*this).is_js_api_wrapper_native_error_callback = None;
        (*this).array_buffer_detach_callback = None;
        (*this).relocatable_top = std::ptr::null_mut::<Relocatable>();
        (*this).string_stream_debug_object_cache = std::ptr::null_mut::<VectorHeapObjectHandle>();
        (*this).string_stream_current_security_token = TaggedObject::new();
        (*this).api_external_references = std::ptr::null::<isize>();
        (*this).external_reference_map = std::ptr::null_mut::<AddressToIndexHashMap>();
        (*this).root_index_map = std::ptr::null_mut::<HeapObjectToIndexHashMap>();
        (*this).code_tracer = std::ptr::null_mut::<CodeTracer>();
        (*this).promise_reject_callback = None;
        (*this).exception_propagation_callback = None;
        (*this).snapshot_blob = std::ptr::null::<StartupData>();
        (*this).code_and_metadata_size = 0;
        (*this).bytecode_and_metadata_size = 0;
        (*this).external_script_source_size = 0;
        (*this).num_cpu_profilers = 0;
        (*this).formatting_stack_trace = false;
        (*this).disable_bytecode_flushing = false;
        (*this).last_console_context_id = 0;
        (*this).inspector = std::ptr::null_mut::<V8Inspector>();
        (*this).node_observer = std::ptr::null_mut::<NodeObserver>();
        (*this).javascript_execution_assert = true;
        (*this).javascript_execution_throws = true;
        (*this).javascript_execution_dump = true;
        (*this).javascript_execution_counter = 0;
        (*this).deoptimization_assert = true;
        (*this).compilation_assert = true;
        (*this).no_exception_assert = true;
        (*this).js_object_modification_assert = true;
        (*this).allow_side_effects_in_interrupt_handler = true;
        (*this).wasm_switch_to_the_central_stack_counter = 0;
        rt::memset_inline(
            &raw mut (*this).jsregexp_static_offsets_vector as *mut rt::c_void,
            0i32,
            size_of::<i32>() * Self::JS_REGEXP_STATIC_OFFSETS_VECTOR_SIZE as usize,
        );
        rt::memset_inline(
            &raw mut (*this).bad_char_shift_table as *mut rt::c_void,
            0i32,
            size_of::<i32>() * Self::UC16_ALPHABET_SIZE as usize,
        );
        rt::memset_inline(
            &raw mut (*this).good_suffix_shift_table as *mut rt::c_void,
            0i32,
            size_of::<i32>() * (Self::BM_MAX_SHIFT + 1) as usize,
        );
        rt::memset_inline(
            &raw mut (*this).suffix_table as *mut rt::c_void,
            0i32,
            size_of::<i32>() * (Self::BM_MAX_SHIFT + 1) as usize,
        );
        Self::initialize_logging_and_counters(this);
        let p_6 = rt::operator_new(size_of::<Debug>()) as *mut Debug;
        Debug::construct(p_6, this);
        (*this).debug = p_6;
        Self::initialize_default_embedded_blob(this);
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
        if Self::current_embedded_blob_code_size() != 0 && !FlagValues::WASM_JITLESS.to_bool() {
            let landing_pad = Builtins::EmbeddedEntryOf(builtin::WasmTrapHandlerLandingPad);
            set_landing_pad(landing_pad);
        }
    }
}

impl Isolate {
    pub unsafe fn deinit(this: *mut Self) {
        // All client isolates should already be detached when the shared heap isolate
        // tears down.
        if Self::is_shared_space_isolate(this) {
            GlobalSafepoint::assert_no_clients_on_tear_down(Self::global_safepoint(this));
        }
        let safepoint = Self::global_safepoint(this);
        if !safepoint.is_null() && this != GlobalSafepoint::shared_space_isolate(safepoint) {
            let _ignore_gc_requests = rt::scoped(IgnoreLocalGCRequests::new(Self::heap_mut(this)));
            LocalHeap::execute_main_thread_while_parked::<DeinitClosure>(
                Self::main_thread_local_heap(this),
                DeinitClosure { safepoint },
            );
        }
        // We start with the heap tear down so that releasing managed objects does
        // not cause a GC.
        Heap::start_tear_down(&raw mut (*this).heap);
        let _ignore_gc_requests = rt::scoped(IgnoreLocalGCRequests::new(Self::heap_mut(this)));
        unique_ptr::<TracingCpuProfilerImpl, default_delete<TracingCpuProfilerImpl>>::reset_tracing_cpu_profiler_impl(
            &raw mut (*this).tracing_cpu_profiler,
            std::ptr::null_mut::<TracingCpuProfilerImpl>(),
        );
        if V8_FLAGS.stress_sampling_allocation_profiler.to_i32() > 0 {
            HeapProfiler::stop_sampling_heap_profiler(Heap::heap_profiler(Self::heap_mut(this)));
        }
        Recorder::notify_isolate_disposal((*this).metrics_recorder.arrow());
        UnorderedMapContext::clear(&raw mut (*this).recorder_context_id_map);
        FutexEmulation::isolate_deinit(this);
        Debug::unload(Self::debug(this));
        WasmEngine::delete_compile_jobs_on_isolate(get_wasm_engine(), this);
        BackingStore::remove_shared_wasm_memory_objects(this);
        if Self::concurrent_recompilation_enabled(this) {
            OptimizingCompileDispatcher::start_tear_down((*this).optimizing_compile_dispatcher);
        }
        if V8_FLAGS.print_deopt_stress.to_bool() {
            print_f_io_file(
                *stdout.p(),
                c"=== Stress deopt counter: %lu\n".as_ptr(),
                rt::va!((*this).isolate_data.stress_deopt_count),
            );
        }
        // We must stop the logger before we tear down other components.
        let sampler = V8FileLogger::sampler((*this).v8_file_logger);
        if !sampler.is_null() && Sampler::is_active(sampler) {
            Sampler::stop(sampler);
        }
        V8FileLogger::stop_profiler_thread((*this).v8_file_logger);
        Self::free_thread_resources(this);
        // Stop concurrent tasks before destroying resources since they might still
        // use those.
        CancelableTaskManager::cancel_and_wait(Self::cancelable_task_manager(this));
        // Delete any remaining regexp::ResultVector instances.
        let mut begin = UnorderedSetI32Ptr::begin_mut(&raw mut (*this).active_dynamic_regexp_result_vectors);
        let end = UnorderedSetI32Ptr::end_mut(&raw mut (*this).active_dynamic_regexp_result_vectors);
        while ne_hash_const_iterator::<*mut i32, *mut i32>(begin, end) {
            let v = *begin.deref();
            if !v.is_null() {
                rt::operator_delete_array(v as *mut rt::c_void);
            }
            __hash_const_iterator::<*mut __hash_node<*mut i32, *mut i32>>::inc(&raw mut begin);
        }
        UnorderedSetI32Ptr::clear_2(&raw mut (*this).active_dynamic_regexp_result_vectors);
        // Cancel all compiler tasks.

        if !(*this).baseline_batch_compiler.is_null() {
            BaselineBatchCompiler::destroy((*this).baseline_batch_compiler);
            rt::operator_delete((*this).baseline_batch_compiler as *mut rt::c_void);
        }
        (*this).baseline_batch_compiler = std::ptr::null_mut::<BaselineBatchCompiler>();
        if !(*this).maglev_concurrent_dispatcher.is_null() {
            MaglevConcurrentDispatcher::destroy((*this).maglev_concurrent_dispatcher);
            rt::operator_delete((*this).maglev_concurrent_dispatcher as *mut rt::c_void);
        }
        (*this).maglev_concurrent_dispatcher = std::ptr::null_mut::<MaglevConcurrentDispatcher>();
        if (*this).lazy_compile_dispatcher.to_bool() {
            LazyCompileDispatcher::abort_all((*this).lazy_compile_dispatcher.arrow());
            unique_ptr::<LazyCompileDispatcher, default_delete<LazyCompileDispatcher>>::reset::<()>(
                &raw mut (*this).lazy_compile_dispatcher,
                std::ptr::null_mut::<LazyCompileDispatcher>(),
            );
        }
        if Self::concurrent_recompilation_enabled(this) {
            OptimizingCompileDispatcher::finish_tear_down((*this).optimizing_compile_dispatcher);
            if !(*this).optimizing_compile_dispatcher.is_null() {
                OptimizingCompileDispatcher::destroy((*this).optimizing_compile_dispatcher);
                rt::operator_delete((*this).optimizing_compile_dispatcher as *mut rt::c_void);
            }
            (*this).optimizing_compile_dispatcher = std::ptr::null_mut::<OptimizingCompileDispatcher>();
        }
        // At this point there are no more background threads left in this isolate.
        IsolateSafepoint::assert_main_thread_is_only_thread(Heap::safepoint(&raw mut (*this).heap));
        // Tear down data that requires the shared heap before detaching.
        Heap::tear_down_with_shared_heap(&raw mut (*this).heap);
        Self::dump_and_reset_builtins_profile_data(this);
        // Detach from the isolate group and then unlock the mutex.
        let safepoint = Self::global_safepoint(this);
        if !safepoint.is_null() && this != GlobalSafepoint::shared_space_isolate(safepoint) {
            GlobalSafepoint::remove_client(safepoint, this);
            RecursiveMutex::unlock(&raw mut (*safepoint).clients_mutex);
        }
        OptionalDestructBaseTrue::<*mut Self>::reset(
            &raw mut (*this).shared_space_isolate.base.base.base.base.base.base,
        );
        // Since there are no other threads left, we can lock this mutex without any
        // ceremony. This signals to the tear down code that we are in a safepoint.
        let _safepoint =
            rt::scoped(RecursiveMutexGuard::new(&raw mut (*Heap::safepoint(&raw mut (*this).heap)).local_heaps_mutex));
        Self::release_shared_ptrs(this);
        Builtins::TearDown(&raw mut (*this).builtins);
        Bootstrapper::tear_down((*this).bootstrapper);
        if !(*this).tiering_manager.is_null() {
            if !(*this).tiering_manager.is_null() {
                rt::operator_delete((*this).tiering_manager as *mut rt::c_void);
            }
            (*this).tiering_manager = std::ptr::null_mut::<TieringManager>();
        }
        // After all concurrent tasks are stopped, we know for sure that stats aren't
        // updated anymore.
        Self::dump_and_reset_stats(this);
        // Contains zones that should be released to the page pool before the heap is
        // torn down.
        if !((*this).ast_string_constants as *mut AstStringConstants).is_null() {
            AstStringConstants::destroy((*this).ast_string_constants as *mut AstStringConstants);
            rt::operator_delete((*this).ast_string_constants as *mut rt::c_void);
        }
        (*this).ast_string_constants = std::ptr::null::<AstStringConstants>();
        Heap::tear_down(&raw mut (*this).heap);
        IsolateGroup::remove_isolate(Self::isolate_group(this), this);
        if !(*this).inner_pointer_to_code_cache.is_null() {
            InnerPointerToCodeCache::destroy((*this).inner_pointer_to_code_cache);
            rt::operator_delete((*this).inner_pointer_to_code_cache as *mut rt::c_void);
        }
        (*this).inner_pointer_to_code_cache = std::ptr::null_mut::<InnerPointerToCodeCache>();
        unique_ptr::<LocalIsolate, default_delete<LocalIsolate>>::reset::<()>(
            &raw mut (*this).main_thread_local_isolate,
            std::ptr::null_mut::<LocalIsolate>(),
        );
        let logfile = V8FileLogger::tear_down_and_get_log_file((*this).v8_file_logger);
        if !logfile.is_null() {
            fclose(logfile);
        }
        WasmEngine::remove_isolate(get_wasm_engine(), this);
        if !(*this).wasm_code_look_up_cache.is_null() {
            WasmCodeLookupCache::destroy((*this).wasm_code_look_up_cache);
            rt::operator_delete((*this).wasm_code_look_up_cache as *mut rt::c_void);
        }
        (*this).wasm_code_look_up_cache = std::ptr::null_mut::<WasmCodeLookupCache>();
        Self::tear_down_embedded_blob(this);
        if !(*this).interpreter.is_null() {
            Interpreter::delete((*this).interpreter);
        }
        (*this).interpreter = std::ptr::null_mut::<Interpreter>();
        if !(*this).logger.is_null() {
            Logger::destroy((*this).logger);
            rt::operator_delete((*this).logger as *mut rt::c_void);
        }
        (*this).logger = std::ptr::null_mut::<Logger>();
        if !(*this).root_index_map.is_null() {
            HeapObjectToIndexHashMap::destroy((*this).root_index_map);
            rt::operator_delete((*this).root_index_map as *mut rt::c_void);
        }
        (*this).root_index_map = std::ptr::null_mut::<HeapObjectToIndexHashMap>();
        if !(*this).compiler_zone.is_null() {
            Zone::destroy((*this).compiler_zone);
            rt::operator_delete((*this).compiler_zone as *mut rt::c_void);
        }
        (*this).compiler_zone = std::ptr::null_mut::<Zone>();
        (*this).compiler_cache = std::ptr::null_mut::<PerIsolateCompilerCache>();
        Self::set_code_pages(this, std::ptr::null_mut::<vector<MemoryRange, allocator<MemoryRange>>>());
        Self::clear_serializer_data(this);
        if Self::owns_string_tables(this) {
            StringForwardingTable::tear_down(Self::string_forwarding_table(this));
        }
        ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::tear_down_space(
            &raw mut (*Self::external_pointer_table(this)).base.base,
            Heap::young_external_pointer_space(Self::heap_mut(this))
                as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
        );
        ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::tear_down_space(
            &raw mut (*Self::external_pointer_table(this)).base.base,
            Heap::old_external_pointer_space(Self::heap_mut(this))
                as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
        );
        ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::detach_space_from_read_only_segments(
            &raw mut (*Self::external_pointer_table(this)).base.base,
            Heap::read_only_external_pointer_space(Self::heap_mut(this))
                as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
        );
        ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::tear_down_space(
            &raw mut (*Self::external_pointer_table(this)).base.base,
            Heap::read_only_external_pointer_space(Self::heap_mut(this))
                as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
        );
        ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::tear_down(
            &raw mut (*Self::external_pointer_table(this)).base.base,
        );
        if Self::owns_shareable_data(this) {
            ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::tear_down_space(
                &raw mut (*Self::shared_external_pointer_table(this)).base.base,
                Self::shared_external_pointer_space(this)
                    as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
            );
            ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::tear_down(
                &raw mut (*Self::shared_external_pointer_table(this)).base.base,
            );
            if !(*this).isolate_data.shared_external_pointer_table.is_null() {
                rt::operator_delete((*this).isolate_data.shared_external_pointer_table as *mut rt::c_void);
            }
            (*this).isolate_data.shared_external_pointer_table = std::ptr::null_mut::<ExternalPointerTable>();
            if !(*this).shared_external_pointer_space.is_null() {
                ExternalPointerTableSpace::destroy((*this).shared_external_pointer_space);
                rt::operator_delete((*this).shared_external_pointer_space as *mut rt::c_void);
            }
            (*this).shared_external_pointer_space = std::ptr::null_mut::<ExternalPointerTableSpace>();
        }
        ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::tear_down_space(
            &raw mut (*Self::cpp_heap_pointer_table(this)).base.base,
            Heap::cpp_heap_pointer_space(Self::heap_mut(this))
                as *mut ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>,
        );
        ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::tear_down(
            &raw mut (*Self::cpp_heap_pointer_table(this)).base.base,
        );
        ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::tear_down_space(
            Self::trusted_pointer_table(this) as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>,
            Heap::trusted_pointer_space(Self::heap_mut(this)),
        );
        ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::detach_space_from_read_only_segments(
            Self::trusted_pointer_table(this) as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>,
            Heap::read_only_trusted_pointer_space(Self::heap_mut(this)),
        );
        ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::tear_down_space(
            Self::trusted_pointer_table(this) as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>,
            Heap::read_only_trusted_pointer_space(Self::heap_mut(this)),
        );
        ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::tear_down(
            Self::trusted_pointer_table(this) as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>
        );
        if Self::owns_shareable_data(this) {
            ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::tear_down_space(
                Self::shared_trusted_pointer_table(this)
                    as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>,
                Self::shared_trusted_pointer_space(this),
            );
            ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::tear_down(Self::shared_trusted_pointer_table(
                this,
            )
                as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>);
            if !(*this).isolate_data.shared_trusted_pointer_table.is_null() {
                rt::operator_delete((*this).isolate_data.shared_trusted_pointer_table as *mut rt::c_void);
            }
            (*this).isolate_data.shared_trusted_pointer_table = std::ptr::null_mut::<TrustedPointerTable>();
            if !(*this).shared_trusted_pointer_space.is_null() {
                ExternalEntityTableSpace::<TrustedPointerTableEntry, 67108864>::destroy(
                    (*this).shared_trusted_pointer_space,
                );
                rt::operator_delete((*this).shared_trusted_pointer_space as *mut rt::c_void);
            }
            (*this).shared_trusted_pointer_space =
                std::ptr::null_mut::<ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>>();
        }
        ExternalEntityTable::<JSDispatchEntry, 536870912>::tear_down_space(
            Self::js_dispatch_table(this) as *mut ExternalEntityTable<JSDispatchEntry, 536870912>,
            Heap::js_dispatch_table_space(Self::heap_mut(this)),
        );
        ExternalEntityTable::<JSDispatchEntry, 536870912>::detach_space_from_read_only_segments(
            Self::js_dispatch_table(this) as *mut ExternalEntityTable<JSDispatchEntry, 536870912>,
            Heap::read_only_js_dispatch_table_space(Self::heap_mut(this)),
        );
        ExternalEntityTable::<JSDispatchEntry, 536870912>::tear_down_space(
            Self::js_dispatch_table(this) as *mut ExternalEntityTable<JSDispatchEntry, 536870912>,
            Heap::read_only_js_dispatch_table_space(Self::heap_mut(this)),
        );
        ExternalEntityTable::<JSDispatchEntry, 536870912>::tear_down(
            Self::js_dispatch_table(this) as *mut ExternalEntityTable<JSDispatchEntry, 536870912>
        );
        {
            let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).thread_data_table_mutex));
            ThreadDataTable::remove_all_threads(&raw mut (*this).thread_data_table);
        }
    }
}

impl Isolate {
    pub unsafe fn destroy(this: *mut Self) {
        // The entry stack must be empty when we get here.
        let p =
            __atomic_base::<*mut EntryStackItem, __cxx_atomic_base_impl<*mut EntryStackItem>>::to_entry_stack_item_ptr(
                &raw const (*this).entry_stack.base,
            );
        if !p.is_null() {
            rt::operator_delete(p as *mut rt::c_void);
        }
        AtomicPtr::<*mut EntryStackItem, __cxx_atomic_base_impl<*mut EntryStackItem>>::assign(
            &raw mut (*this).entry_stack,
            std::ptr::null_mut::<EntryStackItem>(),
        );
        if !(*this).date_cache.is_null() {
            DateCache::delete((*this).date_cache);
        }
        (*this).date_cache = std::ptr::null_mut::<DateCache>();
        Stack::delete((*this).regexp_stack);
        (*this).regexp_stack = std::ptr::null_mut::<Stack>();
        if !(*this).descriptor_lookup_cache.is_null() {
            rt::operator_delete((*this).descriptor_lookup_cache as *mut rt::c_void);
        }
        (*this).descriptor_lookup_cache = std::ptr::null_mut::<DescriptorLookupCache>();
        let p_2 = IsolateData::allocation_site_cache(&raw const (*this).isolate_data);
        if !p_2.is_null() {
            rt::operator_delete(p_2 as *mut rt::c_void);
        }
        IsolateData::set_allocation_site_cache(
            &raw mut (*this).isolate_data,
            std::ptr::null_mut::<AllocationSiteCache>(),
        );
        if !(*this).load_stub_cache.is_null() {
            rt::operator_delete((*this).load_stub_cache as *mut rt::c_void);
        }
        (*this).load_stub_cache = std::ptr::null_mut::<StubCache>();
        if !(*this).store_stub_cache.is_null() {
            rt::operator_delete((*this).store_stub_cache as *mut rt::c_void);
        }
        (*this).store_stub_cache = std::ptr::null_mut::<StubCache>();
        if !(*this).define_own_stub_cache.is_null() {
            rt::operator_delete((*this).define_own_stub_cache as *mut rt::c_void);
        }
        (*this).define_own_stub_cache = std::ptr::null_mut::<StubCache>();
        if !(*this).has_stub_cache.is_null() {
            rt::operator_delete((*this).has_stub_cache as *mut rt::c_void);
        }
        (*this).has_stub_cache = std::ptr::null_mut::<StubCache>();
        if !(*this).materialized_object_store.is_null() {
            MaterializedObjectStore::destroy((*this).materialized_object_store);
            rt::operator_delete((*this).materialized_object_store as *mut rt::c_void);
        }
        (*this).materialized_object_store = std::ptr::null_mut::<MaterializedObjectStore>();
        if !(*this).v8_file_logger.is_null() {
            V8FileLogger::delete((*this).v8_file_logger);
        }
        (*this).v8_file_logger = std::ptr::null_mut::<V8FileLogger>();
        let p_3 = Self::code_tracer(this);
        if !p_3.is_null() {
            CodeTracer::destroy(p_3);
            Malloced::operator_delete(p_3 as *mut rt::c_void);
        }
        Self::set_code_tracer(this, std::ptr::null_mut::<CodeTracer>());
        if !(*this).compilation_cache.is_null() {
            rt::operator_delete((*this).compilation_cache as *mut rt::c_void);
        }
        (*this).compilation_cache = std::ptr::null_mut::<CompilationCache>();
        if !(*this).bootstrapper.is_null() {
            rt::operator_delete((*this).bootstrapper as *mut rt::c_void);
        }
        (*this).bootstrapper = std::ptr::null_mut::<Bootstrapper>();
        if !(*this).thread_manager.is_null() {
            ThreadManager::destroy((*this).thread_manager);
            rt::operator_delete((*this).thread_manager as *mut rt::c_void);
        }
        (*this).thread_manager = std::ptr::null_mut::<ThreadManager>();
        Processor::dispose((*this).bigint_processor);
        if !(*this).global_handles.is_null() {
            GlobalHandles::destroy((*this).global_handles);
            rt::operator_delete((*this).global_handles as *mut rt::c_void);
        }
        (*this).global_handles = std::ptr::null_mut::<GlobalHandles>();
        if !(*this).eternal_handles.is_null() {
            EternalHandles::destroy((*this).eternal_handles);
            rt::operator_delete((*this).eternal_handles as *mut rt::c_void);
        }
        (*this).eternal_handles = std::ptr::null_mut::<EternalHandles>();
        WasmEngine::free_all_orphaned_global_handles((*this).wasm_orphaned_handle);
        if !(*this).string_stream_debug_object_cache.is_null() {
            VectorHeapObjectHandle::destroy((*this).string_stream_debug_object_cache);
            rt::operator_delete((*this).string_stream_debug_object_cache as *mut rt::c_void);
        }
        (*this).string_stream_debug_object_cache = std::ptr::null_mut::<VectorHeapObjectHandle>();
        if !(*this).random_number_generator.is_null() {
            rt::operator_delete((*this).random_number_generator as *mut rt::c_void);
        }
        (*this).random_number_generator = std::ptr::null_mut::<RandomNumberGenerator>();
        if !(*this).fuzzer_rng.is_null() {
            rt::operator_delete((*this).fuzzer_rng as *mut rt::c_void);
        }
        (*this).fuzzer_rng = std::ptr::null_mut::<RandomNumberGenerator>();
        if !(*this).debug.is_null() {
            Debug::destroy((*this).debug);
            rt::operator_delete((*this).debug as *mut rt::c_void);
        }
        (*this).debug = std::ptr::null_mut::<Debug>();
        if !(*this).cancelable_task_manager.is_null() {
            CancelableTaskManager::destroy((*this).cancelable_task_manager);
            rt::operator_delete((*this).cancelable_task_manager as *mut rt::c_void);
        }
        (*this).cancelable_task_manager = std::ptr::null_mut::<CancelableTaskManager>();
        if !(*this).allocator.is_null() {
            AccountingAllocator::delete((*this).allocator);
        }
        (*this).allocator = std::ptr::null_mut::<AccountingAllocator>();
        // Assert that |default_microtask_queue| is the last MicrotaskQueue instance.
        Self::compact_microtask_queues(this);
        BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::assign_mutrtcvoid(
            &raw mut (*this).default_microtask_queue,
            std::ptr::null_mut::<rt::c_void>(),
        );
        // isolate_group released in caller, to ensure that all member destructors
        // run before potentially unmapping the isolate's VirtualMemoryArea.
        function_8_2::<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)>::destroy(
            &raw mut (*this).set_crash_key_string_callback,
        );
        function_8_2::<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void>::destroy(
            &raw mut (*this).allocate_crash_key_string_callback,
        );
        StackPool::destroy(&raw mut (*this).stack_pool);
        VectorStackMemory::destroy_7(&raw mut (*this).wasm_stacks);
        Mutex::destroy(&raw mut (*this).wasm_shared_canonical_types_mutex);
        Mutex::destroy(&raw mut (*this).code_pages_mutex);
        vector::<MemoryRange, allocator<MemoryRange>>::destroy(&raw mut (*this).code_pages_buffer2);
        vector::<MemoryRange, allocator<MemoryRange>>::destroy(&raw mut (*this).code_pages_buffer1);
        ThreadDataTable::destroy(&raw mut (*this).thread_data_table);
        Mutex::destroy(&raw mut (*this).thread_data_table_mutex);
        unique_ptr::<TracingCpuProfilerImpl, default_delete<TracingCpuProfilerImpl>>::destroy_tracing_cpu_profiler_impl(
            &raw mut (*this).tracing_cpu_profiler,
        );
        Mutex::destroy(&raw mut (*this).managed_ptr_destructors_mutex);
        unique_ptr::<LocalIsolate, default_delete<LocalIsolate>>::destroy_2::<()>(
            &raw mut (*this).main_thread_local_isolate,
        );
        BasicPersistent::<ConsoleDelegate, StrongPersistentPolicy>::destroy(&raw mut (*this).console_delegate);
        FutexWaitListNode::destroy(&raw mut (*this).futex_wait_list_node);
        <shared_ptr<TaskRunner>>::destroy(&raw mut (*this).task_runner);
        <shared_ptr<ArrayBufferAllocator>>::destroy(&raw mut (*this).array_buffer_allocator_shared);
        vector::<TaggedObject, allocator<TaggedObject>>::destroy(&raw mut (*this).shared_heap_object_cache);
        vector::<TaggedObject, allocator<TaggedObject>>::destroy(&raw mut (*this).startup_object_cache);
        UnorderedMapContext::destroy_2(&raw mut (*this).recorder_context_id_map);
        <shared_ptr<Recorder>>::destroy(&raw mut (*this).metrics_recorder);
        <shared_ptr<CompilationStatistics>>::destroy(&raw mut (*this).maglev_statistics);
        <shared_ptr<CompilationStatistics>>::destroy(&raw mut (*this).turbo_statistics);
        VectorFn_4::destroy(&raw mut (*this).call_completed_callbacks);
        VectorFn_4::destroy(&raw mut (*this).before_call_entered_callbacks);
        unique_ptr::<PersistentHandlesList, default_delete<PersistentHandlesList>>::destroy_2::<()>(
            &raw mut (*this).persistent_handles_list,
        );
        VectorMicrotaskQueue::destroy_2(&raw mut (*this).microtask_queues);
        BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::destroy(&raw mut (*this).default_microtask_queue);
        QueueFn::destroy_2::<32, 32>(&raw mut (*this).api_interrupts_queue);
        unique_ptr::<LazyCompileDispatcher, default_delete<LazyCompileDispatcher>>::destroy_2::<()>(
            &raw mut (*this).lazy_compile_dispatcher,
        );
        rt::destroy_array(
            &raw mut (*this).icu_object_cache as *mut ICUObjectCacheEntry,
            rt::len(&raw const (*this).icu_object_cache),
        );
        string::destroy(&raw mut (*this).default_locale);
        UnorderedSetI32Ptr::destroy(&raw mut (*this).active_dynamic_regexp_result_vectors);
        vector::<i32, allocator<i32>>::destroy(&raw mut (*this).regexp_indices);
        RuntimeState::destroy(&raw mut (*this).runtime_state);
        TracedHandles::destroy(&raw mut (*this).traced_handles);
        Mutex::destroy(&raw mut (*this).boilerplate_migration_access);
        Mutex::destroy(&raw mut (*this).map_updater_access);
        Mutex::destroy(&raw mut (*this).shared_function_info_access);
        Mutex::destroy(&raw mut (*this).full_transition_array_access);
        Mutex::destroy(&raw mut (*this).internalized_string_access);
        Mutex::destroy(&raw mut (*this).feedback_vector_access);
        RecursiveMutex::destroy(&raw mut (*this).break_access);
        <shared_ptr<Counters>>::destroy(&raw mut (*this).async_counters);
        unique_ptr::<StringForwardingTable, default_delete<StringForwardingTable>>::destroy_2::<()>(
            &raw mut (*this).string_forwarding_table,
        );
        unique_ptr::<StringTable, default_delete<StringTable>>::destroy_2::<()>(&raw mut (*this).string_table);
        Heap::destroy(&raw mut (*this).heap);
        IsolateData::destroy(&raw mut (*this).isolate_data);
    }
}

impl Isolate {
    pub unsafe fn report_exception_function_callback(
        this: *mut Self,
        receiver: DirectHandle<JSReceiver>,
        function: DirectHandle<FunctionTemplateInfo>,
        mut exception_context: ExceptionContext,
    ) {
        // Ignore exceptions that we can't extend.
        if !is_js_receiver(Self::exception(this)) {
            return;
        }
        let exception = DirectHandle::<JSReceiver>::with_object(
            cast::<TaggedObject, Tagged<JSReceiver>, JSReceiver, Object>(Self::exception(this)),
            this,
        );
        let maybe_message = DirectHandle::<Object>::with_object_object(Self::pending_message(this), this);
        let property_name = DirectHandle::<String>::from_handle(
            if is_undefined(FunctionTemplateInfo::class_name(function.arrow().arrow().arrow()).base) {
                Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                ))
            } else {
                Handle::<String>::with_object(
                    cast::<TaggedUnion<Union<String, Undefined>>, Tagged<String>, String, Union<String, Undefined>>(
                        FunctionTemplateInfo::class_name(function.arrow().arrow().arrow()),
                    ),
                    this,
                )
            },
        );
        let interface_name = DirectHandle::<String>::from_handle(
            if is_undefined(FunctionTemplateInfo::interface_name(function.arrow().arrow().arrow()).base) {
                Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                ))
            } else {
                Handle::<String>::with_object(
                    cast::<TaggedUnion<Union<String, Undefined>>, Tagged<String>, String, Union<String, Undefined>>(
                        FunctionTemplateInfo::interface_name(function.arrow().arrow().arrow()),
                    ),
                    this,
                )
            },
        );
        if !matches!(exception_context, ExceptionContext::Constructor) {
            exception_context =
                ExceptionContext::from_raw(FunctionTemplateInfo::exception_context(function.arrow().arrow().arrow()));
        }
        {
            let v8_isolate = this as *mut v8_isolate::Isolate;
            // Ignore any exceptions thrown inside the callback and rethrow the
            // original exception/message.
            rt::object!(try_catch = TryCatch::construct(v8_isolate));
            rt::known((*this).exception_propagation_callback)(ExceptionPropagationMessage::new(
                v8_isolate,
                Utils::to_local_js_receiver(exception),
                Utils::to_local_string(interface_name),
                Utils::to_local_string(property_name),
                exception_context,
            ));
            TryCatch::reset(try_catch);
        }
        Self::re_throw_with_message(
            this,
            TaggedObject::from_tagged_impl(exception.deref().base.base),
            maybe_message.deref_object(),
        );
    }

    pub unsafe fn report_exception_property_callback(
        this: *mut Self,
        holder: DirectHandle<JSReceiver>,
        name: DirectHandle<Name>,
        exception_context: ExceptionContext,
    ) {
        if !is_js_receiver(Self::exception(this)) {
            return;
        }
        let exception = DirectHandle::<JSReceiver>::with_object(
            cast::<TaggedObject, Tagged<JSReceiver>, JSReceiver, Object>(Self::exception(this)),
            this,
        );
        let maybe_message = DirectHandle::<Object>::with_object_object(Self::pending_message(this), this);
        let mut property_name = DirectHandle::<String>::new();
        __ignore_type::assign::<bool>(
            IGNORE_STATIC.p(),
            &Name::to_function_name(this, name).to_handle(&raw mut property_name),
        );
        let interface_name = JSReceiver::get_constructor_name(this, holder);
        {
            let v8_isolate = this as *mut v8_isolate::Isolate;
            // Ignore any exceptions thrown inside the callback and rethrow the
            // original exception/message.
            rt::object!(try_catch = TryCatch::construct(v8_isolate));
            rt::known((*this).exception_propagation_callback)(ExceptionPropagationMessage::new(
                v8_isolate,
                Utils::to_local_js_receiver(exception),
                Utils::to_local_string(interface_name),
                Utils::to_local_string(property_name),
                exception_context,
            ));
            TryCatch::reset(try_catch);
        }
        Self::re_throw_with_message(
            this,
            TaggedObject::from_tagged_impl(exception.deref().base.base),
            maybe_message.deref_object(),
        );
    }

    pub unsafe fn set_exception_propagation_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(ExceptionPropagationMessage)>,
    ) {
        (*this).exception_propagation_callback = callback;
    }
}

impl Isolate {
    pub unsafe fn maybe_remap_embedded_builtins_into_code_range(this: *mut Self) {
        if !Self::is_short_builtin_calls_enabled(this) || !Self::requires_code_range(this) {
            return;
        }
        if Self::get_short_builtins_call_region().contains_address_region(*Heap::code_region(&raw mut (*this).heap)) {
            // The embedded builtins are within the pc-relative reach from the code
            // range, so there's no need to remap embedded builtins.
            return;
        }
        check_not_null!((*this).embedded_blob_code, c"(embedded_blob_code_) != nullptr");
        let _cmp = cmp_ne_impl_u32::<u32>((*this).embedded_blob_code_size, 0);
        rt::check!(_cmp, v8_fatal, c"embedded_blob_code_size_ != 0");
        (*this).embedded_blob_code = CodeRange::remap_embedded_builtins(
            (*this).heap.code_range,
            this,
            (*this).embedded_blob_code,
            (*this).embedded_blob_code_size as usize,
        );
        check_not_null!((*this).embedded_blob_code, c"(embedded_blob_code_) != nullptr");
        // The un-embedded code blob is already a part of the registered code range
        // so it's not necessary to register it again.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntPlatform {
    pub base: Platform,
    pub isolate: *mut Isolate,
    pub allocator: *mut Allocator,
}

impl BigIntPlatform {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Platform::destroy(this as *mut Platform); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self {
            base: Platform::new(),
            isolate,
            allocator: IsolateGroup::get_in_sandbox_allocator(IsolateGroup::current()),
        };
        this.base.vptr = rt::table!(BIGINT_PLATFORM_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, count: usize) -> *mut usize {
        ((**((*this).allocator as *const *const AllocatorVtable)).allocate_uninitialized_or_crash)(
            (*this).allocator,
            count.wrapping_mul(size_of::<usize>()),
        ) as *mut usize
    }

    #[inline]
    pub unsafe fn free(this: *mut Self, ptr: *mut usize) {
        ((**((*this).allocator as *const *const AllocatorVtable)).free)((*this).allocator, ptr as *mut rt::c_void);
    }
}

impl Isolate {
    pub unsafe fn init(
        this: *mut Self,
        startup_snapshot_data: *mut SnapshotData,
        read_only_snapshot_data: *mut SnapshotData,
        shared_heap_snapshot_data: *mut SnapshotData,
        can_rehash: bool,
    ) -> bool {
        check_eq_3!(
            V8HeapCompressionScheme::base(),
            Self::cage_base(this),
            c"V8HeapCompressionScheme::base() == cage_base()"
        );
        let create_heap_objects = shared_heap_snapshot_data.is_null();
        // We either have both or none.
        let _enable_ro_allocation = rt::scoped(EnableRoAllocationForSnapshotScope::new(this));
        let mut timer = ElapsedTimer::new();
        if create_heap_objects && V8_FLAGS.profile_deserialization.to_bool() {
            ElapsedTimer::start(&raw mut timer);
        }
        (*this).time_millis_at_init = Heap::monotonically_increasing_time_in_ms(&raw const (*this).heap);
        <shared_ptr<TaskRunner>>::assign_move(
            &raw mut (*this).task_runner,
            &mut rt::scoped(v8_platform::Platform::get_foreground_task_runner(
                V8::get_current_platform(),
                this as *mut v8_isolate::Isolate,
            ))
            .0,
        );
        IsolateGroup::add_isolate(Self::isolate_group(this), this);
        let use_shared_space_isolate = IsolateGroup::shared_space_isolate(Self::isolate_group(this));
        check_implies!(
            Self::is_shared_space_isolate(this),
            true,
            c"is_shared_space_isolate() implies V8_CAN_CREATE_SHARED_HEAP_BOOL"
        );
        (*this).force_slow_path = V8_FLAGS.force_slow_path.to_bool();
        (*this).has_fatal_error = false;
        // The initialization process does not handle memory exhaustion.
        let _always_allocate = rt::scoped(AlwaysAllocateScope::new(Self::heap_mut(this)));
        // We need to initialize code_pages before any on-heap code is allocated to
        // make sure we record all code allocations.
        Self::initialize_code_ranges(this);
        let p = rt::operator_new(size_of::<CompilationCache>()) as *mut CompilationCache;
        CompilationCache::construct(p, this);
        (*this).compilation_cache = p;
        let p_2 = rt::operator_new(size_of::<DescriptorLookupCache>()) as *mut DescriptorLookupCache;
        DescriptorLookupCache::construct(p_2);
        (*this).descriptor_lookup_cache = p_2;
        let p_3 = rt::operator_new(size_of::<AllocationSiteCache>()) as *mut AllocationSiteCache;
        AllocationSiteCache::construct(p_3);
        IsolateData::set_allocation_site_cache(&raw mut (*this).isolate_data, p_3);
        let p_4 = rt::operator_new(size_of::<GlobalHandles>()) as *mut GlobalHandles;
        GlobalHandles::construct(p_4, this);
        (*this).global_handles = p_4;
        (*this).eternal_handles =
            rt::new_at(rt::operator_new(size_of::<EternalHandles>()) as *mut EternalHandles, EternalHandles::new());
        let p_5 = rt::operator_new(size_of::<Bootstrapper>()) as *mut Bootstrapper;
        Bootstrapper::construct(p_5, this);
        (*this).bootstrapper = p_5;
        let p_6 = rt::operator_new(size_of::<StubCache>()) as *mut StubCache;
        StubCache::construct(p_6, this);
        (*this).load_stub_cache = p_6;
        let p_7 = rt::operator_new(size_of::<StubCache>()) as *mut StubCache;
        StubCache::construct(p_7, this);
        (*this).store_stub_cache = p_7;
        let p_8 = rt::operator_new(size_of::<StubCache>()) as *mut StubCache;
        StubCache::construct(p_8, this);
        (*this).define_own_stub_cache = p_8;
        let p_9 = rt::operator_new(size_of::<StubCache>()) as *mut StubCache;
        StubCache::construct(p_9, this);
        (*this).has_stub_cache = p_9;
        (*this).materialized_object_store = rt::new_at(
            rt::operator_new(size_of::<MaterializedObjectStore>()) as *mut MaterializedObjectStore,
            MaterializedObjectStore::new(this),
        );
        (*this).regexp_stack = Stack::make();
        IsolateData::set_regexp_static_result_offsets_vector(
            &raw mut (*this).isolate_data,
            Self::jsregexp_static_offsets_vector(this),
        );
        let p_10 = rt::operator_new(size_of::<DateCache>()) as *mut DateCache;
        DateCache::construct(p_10);
        (*this).date_cache = p_10;
        let p_11 = rt::operator_new(size_of::<Interpreter>()) as *mut Interpreter;
        Interpreter::construct(p_11, this);
        (*this).interpreter = p_11;
        (*this).bigint_processor = Processor::make(rt::new_at(
            rt::operator_new(size_of::<BigIntPlatform>()) as *mut BigIntPlatform,
            BigIntPlatform::new(this),
        ) as *mut Platform);
        if V8_FLAGS.lazy_compile_dispatcher.to_bool() {
            unique_ptr::<LazyCompileDispatcher, default_delete<LazyCompileDispatcher>>::assign_move_unique_ptr(
                &raw mut (*this).lazy_compile_dispatcher,
                &mut rt::scoped(make_unique_lazy_compile_dispatcher(
                    this,
                    V8::get_current_platform(),
                    V8_FLAGS.stack_size.to_i32() as usize,
                ))
                .0,
            );
        }
        let p_12 = rt::operator_new(size_of::<BaselineBatchCompiler>()) as *mut BaselineBatchCompiler;
        BaselineBatchCompiler::construct(p_12, this);
        (*this).baseline_batch_compiler = p_12;
        let p_13 = rt::operator_new(size_of::<MaglevConcurrentDispatcher>()) as *mut MaglevConcurrentDispatcher;
        MaglevConcurrentDispatcher::construct(p_13, this);
        (*this).maglev_concurrent_dispatcher = p_13;
        // Enable logging before setting up the heap
        V8FileLogger::set_up((*this).v8_file_logger, this);
        <shared_ptr<Recorder>>::assign_move(
            &raw mut (*this).metrics_recorder,
            &mut rt::scoped(make_shared_recorder()).0,
        );
        {
            // Ensure that the thread has a valid stack guard.  The v8::Locker object
            // will ensure this too, but we don't have to use lockers if we are only
            // using one thread.
            rt::scoped!(ExecutionAccess, lock = ExecutionAccess::new(this));
            StackGuard::init_thread(Self::stack_guard(this), &raw const lock);
        }
        // Create LocalIsolate/LocalHeap for the main thread and set state to Running.
        let p_14 = rt::operator_new(size_of::<LocalIsolate>()) as *mut LocalIsolate;
        LocalIsolate::construct(
            p_14,
            this,
            ThreadKind::Main,
            platform::Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address()),
        );
        unique_ptr::<LocalIsolate, default_delete<LocalIsolate>>::reset::<()>(
            &raw mut (*this).main_thread_local_isolate,
            p_14,
        );
        {
            let _ignore_gc_requests = rt::scoped(IgnoreLocalGCRequests::new(Self::heap_mut(this)));
            LocalHeap::unpark(Self::main_thread_local_heap(this));
        }
        // Requires a LocalHeap to be set up to register a GC epilogue callback.
        let p_15 = rt::operator_new(size_of::<InnerPointerToCodeCache>()) as *mut InnerPointerToCodeCache;
        InnerPointerToCodeCache::construct(p_15, this);
        (*this).inner_pointer_to_code_cache = p_15;
        let p_16 = rt::operator_new(size_of::<WasmCodeLookupCache>()) as *mut WasmCodeLookupCache;
        WasmCodeLookupCache::construct(p_16);
        (*this).wasm_code_look_up_cache = p_16;
        // Lock clients_mutex in order to prevent shared GCs from other clients
        // during deserialization.
        rt::scoped!(OptionalRecursiveMutexGuard, clients_guard = OptionalRecursiveMutexGuard::new());
        let safepoint = Self::global_safepoint(this);
        if !safepoint.is_null() && this != GlobalSafepoint::shared_space_isolate(safepoint) {
            OptionalRecursiveMutexGuard::emplace::<RecursiveMutex>(
                &raw mut clients_guard,
                &mut &raw mut (*safepoint).clients_mutex,
            );
            GlobalSafepoint::append_client(safepoint, this);
        }
        (*this).shared_space_isolate = optional::<*mut Self>::from_v_2(use_shared_space_isolate);
        (*this).isolate_data.is_shared_space_isolate_flag = Self::is_shared_space_isolate(this) as u8;
        (*this).isolate_data.uses_shared_heap_flag = Self::has_shared_space(this) as u8;
        (*this).isolate_data.stress_deopt_count = V8_FLAGS.deopt_every_n_times.to_i32() as usize;
        (*this).isolate_data.has_lazy_closures = V8_FLAGS.proto_assign_seq_lazy_func_opt.to_bool() as u8;
        if !use_shared_space_isolate.is_null()
            && !Self::is_shared_space_isolate(this)
            && IncrementalMarking::is_major_marking(Heap::incremental_marking(Self::heap_mut(use_shared_space_isolate)))
        {
            Heap::set_is_shared_marking_flag(&raw mut (*this).heap, true);
        }
        // Set up the object heap.
        Heap::set_up(&raw mut (*this).heap, Self::main_thread_local_heap(this));
        MicrotaskQueue::set_up_default_microtask_queue(this);
        Self::initialize_is_short_builtin_calls_enabled(this);
        if !create_heap_objects {
            // Must be done before deserializing RO space, since RO space may contain
            // builtin Code objects which point into the (potentially remapped)
            // embedded blob.
            Self::maybe_remap_embedded_builtins_into_code_range(this);
        }
        // Must be done before deserializing RO space since the deserialization
        // process refers to these data structures.
        ExternalReferenceTable::init_isolate_independent(
            IsolateData::external_reference_table(&raw mut (*this).isolate_data),
            IsolateGroup::external_ref_table(Self::isolate_group(this)),
        );
        ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::initialize::<
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::TAG_AND_MARK_BIT_MASK },
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::NUM_READ_ONLY_SEGMENTS },
            { ExternalPointerTableEntry::IS_WRITE_PROTECTED },
        >(&raw mut (*Self::external_pointer_table(this)).base.base);
        ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::attach_space_to_read_only_segments::<
            { SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::END_OF_READ_ONLY_INDEX },
        >(
            &raw mut (*Self::external_pointer_table(this)).base.base,
            Heap::read_only_external_pointer_space(Self::heap_mut(this))
                as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
        );
        ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::initialize::<
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::TAG_AND_MARK_BIT_MASK },
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::NUM_READ_ONLY_SEGMENTS },
            { CppHeapPointerTableEntry::IS_WRITE_PROTECTED },
        >(&raw mut (*Self::cpp_heap_pointer_table(this)).base.base);
        ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::initialize::<
            { ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::TAG_AND_MARK_BIT_MASK },
            { ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::NUM_READ_ONLY_SEGMENTS },
            { TrustedPointerTableEntry::IS_WRITE_PROTECTED },
        >(Self::trusted_pointer_table(this) as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>);
        ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::attach_space_to_read_only_segments::<
            { SegmentedTable::<TrustedPointerTableEntry, 67108864>::ENTRIES_PER_SEGMENT },
            { ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::END_OF_READ_ONLY_INDEX },
        >(
            Self::trusted_pointer_table(this) as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>,
            Heap::read_only_trusted_pointer_space(Self::heap_mut(this)),
        );
        {
            // LocalHeap initialization requires the TLS variable to be set already.
            // However, we can't move set_isolate_thread_locals here because the marking
            // barrier isn't setup yet.
            let _local_heap_scope = rt::scoped(SetCurrentLocalHeapScope::new(this));
            IsolateGroup::setup_read_only_heap(Self::isolate_group(this), this, read_only_snapshot_data, can_rehash);
            Heap::set_up_spaces(&raw mut (*this).heap);
        }
        let current_data = Self::current_per_isolate_thread_data();
        Self::set_isolate_thread_locals(this, current_data);
        if Self::owns_string_tables(this) {
            unique_ptr::<StringTable, default_delete<StringTable>>::assign_move_unique_ptr(
                &raw mut (*this).string_table,
                &mut rt::scoped(make_unique_isolate::<Self, StringTable>(this)).0,
            );
            unique_ptr::<StringForwardingTable, default_delete<StringForwardingTable>>::assign_move_unique_ptr(
                &raw mut (*this).string_forwarding_table,
                &mut rt::scoped(make_unique_isolate::<Self, StringForwardingTable>(this)).0,
            );
        } else {
            // Only refer to shared string table after attaching to the shared isolate.
        }
        let code_cage: *mut VirtualMemoryCage = if !Heap::code_range(&raw mut (*this).heap).is_null() {
            Heap::code_range(&raw mut (*this).heap) as *mut VirtualMemoryCage
        } else {
            check!((*this).jitless, c"jitless_");
            // In jitless mode the code space pages will be allocated in the main
            // pointer compression cage.
            IsolateGroup::get_ptr_compr_cage((*this).isolate_group)
        };
        (*this).code_cage_base =
            ExternalCodeCompressionScheme::prepare_cage_base_address(VirtualMemoryCage::base(code_cage));
        check_eq_3!(
            ExternalCodeCompressionScheme::base(),
            (*this).code_cage_base,
            c"ExternalCodeCompressionScheme::base() == code_cage_base_"
        );
        // Ensure that ExternalCodeCompressionScheme is applicable to all objects
        // stored in the code cage.
        let base = VirtualMemoryCage::base(code_cage).wrapping_add(HEAP_OBJECT_TAG as usize);
        let last = base.wrapping_add(VirtualMemoryCage::size(code_cage)).wrapping_sub(TAGGED_SIZE as usize);
        let upper_bound = base.wrapping_add(PTR_COMPR_CAGE_RESERVATION_SIZE).wrapping_sub(TAGGED_SIZE as usize);
        check_eq_3!(
            base,
            ExternalCodeCompressionScheme::decompress_tagged(ExternalCodeCompressionScheme::compress_any(base)),
            c"base == ComprScheme::DecompressTagged(ComprScheme::CompressAny(base))"
        );
        check_eq_3!(
            last,
            ExternalCodeCompressionScheme::decompress_tagged(ExternalCodeCompressionScheme::compress_any(last)),
            c"last == ComprScheme::DecompressTagged(ComprScheme::CompressAny(last))"
        );
        check_eq_3!(
            upper_bound,
            ExternalCodeCompressionScheme::decompress_tagged(ExternalCodeCompressionScheme::compress_any(upper_bound)),
            c"upper_bound == ComprScheme::DecompressTagged( ComprScheme::CompressAny(upper_bound))"
        );
        ExternalEntityTable::<JSDispatchEntry, 536870912>::initialize::<
            { ExternalEntityTable::<JSDispatchEntry, 536870912>::TAG_AND_MARK_BIT_MASK },
            { ExternalEntityTable::<JSDispatchEntry, 536870912>::NUM_READ_ONLY_SEGMENTS },
            { JSDispatchEntry::IS_WRITE_PROTECTED },
        >(Self::js_dispatch_table(this) as *mut ExternalEntityTable<JSDispatchEntry, 536870912>);
        ExternalReferenceTable::init(IsolateData::external_reference_table(&raw mut (*this).isolate_data), this);
        if Self::owns_shareable_data(this) {
            (*this).isolate_data.shared_external_pointer_table = rt::new_at(
                rt::operator_new(size_of::<ExternalPointerTable>()) as *mut ExternalPointerTable,
                ExternalPointerTable::new(),
            );
            let p_17 = rt::operator_new(size_of::<ExternalPointerTableSpace>()) as *mut ExternalPointerTableSpace;
            *p_17 = rt::zeroed!(ExternalPointerTableSpace);
            ExternalPointerTableSpace::construct(p_17);
            (*this).shared_external_pointer_space = p_17;
            ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::initialize::<
                { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::TAG_AND_MARK_BIT_MASK },
                { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::NUM_READ_ONLY_SEGMENTS },
                { ExternalPointerTableEntry::IS_WRITE_PROTECTED },
            >(&raw mut (*Self::shared_external_pointer_table(this)).base.base);
        } else {
            (*this).isolate_data.shared_external_pointer_table =
                (*Self::shared_space_isolate(this)).isolate_data.shared_external_pointer_table;
            (*this).shared_external_pointer_space = (*Self::shared_space_isolate(this)).shared_external_pointer_space;
        }
        if Self::owns_shareable_data(this) {
            (*this).isolate_data.shared_trusted_pointer_table = rt::new_at(
                rt::operator_new(size_of::<TrustedPointerTable>()) as *mut TrustedPointerTable,
                TrustedPointerTable::new(),
            );
            let p_17 = rt::operator_new(size_of::<ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>>())
                as *mut ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>;
            *p_17 = rt::zeroed!(ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>);
            ExternalEntityTableSpace::<TrustedPointerTableEntry, 67108864>::construct(p_17);
            (*this).shared_trusted_pointer_space = p_17;
            ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::initialize::<
                { ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::TAG_AND_MARK_BIT_MASK },
                { ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::NUM_READ_ONLY_SEGMENTS },
                { TrustedPointerTableEntry::IS_WRITE_PROTECTED },
            >(Self::shared_trusted_pointer_table(this)
                as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>);
        } else {
            (*this).isolate_data.shared_trusted_pointer_table =
                (*Self::shared_space_isolate(this)).isolate_data.shared_trusted_pointer_table;
            (*this).shared_trusted_pointer_space = (*Self::shared_space_isolate(this)).shared_trusted_pointer_space;
        }
        let read_only_js_dispatch_table_space = Heap::read_only_js_dispatch_table_space(Self::heap_mut(this));
        // To avoid marking trying to write to these read-only cells they are
        // allocated black. Target code objects in the read-only dispatch table are
        // read-only code objects.

        ExternalEntityTable::<JSDispatchEntry, 536870912>::attach_space_to_read_only_segments::<
            { SegmentedTable::<JSDispatchEntry, 536870912>::ENTRIES_PER_SEGMENT },
            { ExternalEntityTable::<JSDispatchEntry, 536870912>::END_OF_READ_ONLY_INDEX },
        >(
            Self::js_dispatch_table(this) as *mut ExternalEntityTable<JSDispatchEntry, 536870912>,
            read_only_js_dispatch_table_space,
        );
        WasmEngine::add_isolate(get_wasm_engine(), this);
        // Initialize the central stack for JSPI/WasmFX:
        let mut stack = StackMemory::get_central_stack_view(this);
        (*StackMemory::jmpbuf(stack)).state = StackState::Active;
        VectorStackMemory::emplace_back_14::<StackMemory, default_delete<StackMemory>, (), ()>(
            Self::wasm_stacks(this),
            &raw mut stack,
        );
        StackMemory::set_index(stack, 0);
        IsolateData::set_active_stack(
            &raw mut (*this).isolate_data,
            (*VectorStackMemory::index_mut(Self::wasm_stacks(this), 0)).get(),
        );
        if FlagValues::TRACE_WASM_STACK_SWITCHING.to_bool() {
            print_f(
                c"Set up central stack object (limit: %p, base: %p)\n".as_ptr(),
                rt::va!(StackMemory::jslimit(stack), StackMemory::base(stack) as *mut rt::c_void),
            );
        }
        (*this).isolate_data.cpu_features = CpuFeatures::supported_features();
        if (*this).setup_delegate.is_null() {
            (*this).setup_delegate = rt::new_at(
                rt::operator_new(size_of::<SetupIsolateDelegate>()) as *mut SetupIsolateDelegate,
                SetupIsolateDelegate::new(),
            );
        }
        if !V8_FLAGS.inline_new.to_bool() {
            Heap::disable_inline_allocation(&raw mut (*this).heap);
        }
        if !SetupIsolateDelegate::dyn_setup_heap((*this).setup_delegate, this, create_heap_objects) {
            V8::fatal_process_out_of_memory(this, c"heap object creation".as_ptr(), NO_OOM_DETAILS.p());
        }
        if create_heap_objects {
            // Terminate the startup and shared heap object caches so we can iterate.
            vector::<TaggedObject, allocator<TaggedObject>>::push_back_move(
                &raw mut (*this).startup_object_cache,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(this).undefined_value().base.base.base),
            );
            vector::<TaggedObject, allocator<TaggedObject>>::push_back_move(
                &raw mut (*this).shared_heap_object_cache,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(this).undefined_value().base.base.base),
            );
        }
        Self::initialize_thread_local(this);
        // Profiler has to be created after ThreadLocal is initialized
        // because it makes use of interrupts.
        let p_17 = rt::operator_new(size_of::<TracingCpuProfilerImpl>()) as *mut TracingCpuProfilerImpl;
        TracingCpuProfilerImpl::construct(p_17, this);
        unique_ptr::<TracingCpuProfilerImpl, default_delete<TracingCpuProfilerImpl>>::reset_tracing_cpu_profiler_impl(
            &raw mut (*this).tracing_cpu_profiler,
            p_17,
        );
        Bootstrapper::initialize((*this).bootstrapper, create_heap_objects);
        if create_heap_objects {
            let p_18 =
                rt::operator_new(size_of::<BuiltinsConstantsTableBuilder>()) as *mut BuiltinsConstantsTableBuilder;
            BuiltinsConstantsTableBuilder::construct(p_18, this);
            (*this).builtins_constants_table_builder = p_18;
            if V8_FLAGS.concurrent_builtin_generation.to_bool() {
                let p_19 =
                    rt::operator_new(size_of::<OptimizingCompileDispatcher>()) as *mut OptimizingCompileDispatcher;
                OptimizingCompileDispatcher::construct(
                    p_19,
                    this,
                    IsolateGroup::optimizing_compile_task_executor((*this).isolate_group),
                );
                (*this).optimizing_compile_dispatcher = p_19;
                OptimizingCompileDispatcher::set_finalize((*this).optimizing_compile_dispatcher, false);
            }
            SetupIsolateDelegate::dyn_setup_builtins((*this).setup_delegate, this, true);
            if V8_FLAGS.concurrent_builtin_generation.to_bool() {
                if !(*this).optimizing_compile_dispatcher.is_null() {
                    OptimizingCompileDispatcher::destroy((*this).optimizing_compile_dispatcher);
                    rt::operator_delete((*this).optimizing_compile_dispatcher as *mut rt::c_void);
                }
                (*this).optimizing_compile_dispatcher = std::ptr::null_mut::<OptimizingCompileDispatcher>();
            }
            BuiltinsConstantsTableBuilder::finalize((*this).builtins_constants_table_builder);
            if !(*this).builtins_constants_table_builder.is_null() {
                BuiltinsConstantsTableBuilder::destroy((*this).builtins_constants_table_builder);
                rt::operator_delete((*this).builtins_constants_table_builder as *mut rt::c_void);
            }
            (*this).builtins_constants_table_builder = std::ptr::null_mut::<BuiltinsConstantsTableBuilder>();
            Self::create_and_set_embedded_blob(this);
        } else {
            SetupIsolateDelegate::dyn_setup_builtins((*this).setup_delegate, this, false);
        }
        if (V8_FLAGS.trace_turbo.to_bool()
            || V8_FLAGS.trace_turbo_graph.to_bool()
            || V8_FLAGS.turbo_profiling.to_bool()
            || V8_FLAGS.print_turbolev_frontend.to_bool()
            || V8_FLAGS.print_turbolev_inline_functions.to_bool())
            && !V8_FLAGS.concurrent_turbo_tracing.to_bool()
        {
            print_f(c"Concurrent recompilation has been disabled for tracing.\n".as_ptr(), rt::va!());
        } else if OptimizingCompileDispatcher::enabled() {
            let p_18 = rt::operator_new(size_of::<OptimizingCompileDispatcher>()) as *mut OptimizingCompileDispatcher;
            OptimizingCompileDispatcher::construct(
                p_18,
                this,
                IsolateGroup::optimizing_compile_task_executor((*this).isolate_group),
            );
            (*this).optimizing_compile_dispatcher = p_18;
        }
        // Initialize before deserialization since collections may occur,
        // clearing/updating ICs (and thus affecting tiering decisions).
        (*this).tiering_manager =
            rt::new_at(rt::operator_new(size_of::<TieringManager>()) as *mut TieringManager, TieringManager::new(this));
        if !create_heap_objects {
            // If we are deserializing, read the state into the now-empty heap.
            rt::object!(
                shared_heap_deserializer =
                    SharedHeapDeserializer::construct(this, shared_heap_snapshot_data, can_rehash)
            );
            SharedHeapDeserializer::deserialize_into_isolate(shared_heap_deserializer);
            rt::object!(startup_deserializer = StartupDeserializer::construct(this, startup_snapshot_data, can_rehash));
            StartupDeserializer::deserialize_into_isolate(startup_deserializer);
        }
        Self::initialize_builtin_js_dispatch_table(this);
        Interpreter::initialize((*this).interpreter);
        Heap::notify_deserialization_complete(&raw mut (*this).heap);
        if !(*this).setup_delegate.is_null() {
            SetupIsolateDelegate::delete((*this).setup_delegate);
        }
        (*this).setup_delegate = std::ptr::null_mut::<SetupIsolateDelegate>();
        Builtins::InitializeIsolateDataTables(this);
        // Extra steps in the logger after the heap has been set up.
        V8FileLogger::late_setup((*this).v8_file_logger, this);
        if FlagValues::PRINT_BUILTIN_CODE.to_bool() {
            Builtins::PrintBuiltinCode(Self::builtins(this));
        }
        if V8_FLAGS.print_builtin_size.to_bool() {
            Builtins::PrintBuiltinSize(Self::builtins(this));
        }
        // Finish initialization of ThreadLocal after deserialization is done.
        Self::clear_exception(this);
        Self::clear_pending_message(this);
        // Quiet the heap NaN if needed on target platform.
        if V8_FLAGS.trace_turbo.to_bool() {
            // Create an empty file.
            {
                rt::temp!(t, string);
                rt::temp!(t_2, ofstream);
                ofstream::construct_with_s(
                    t_2.p(),
                    string::c_str({
                        Self::get_turbo_cfg_file_name(t.p(), this);
                        t.live()
                    }),
                    ios_base::TRUNC,
                );
                t_2.live();
            }
        }
        TaggedObject::assign(
            &raw mut (*this).isolate_data.continuation_preserved_embedder_data,
            FactoryBase::<Factory>::undefined_value(Self::factory(this) as *mut FactoryBase<Factory>).deref().base.base,
        );
        {
            let _scope = rt::scoped(HandleScope::new(this));
            let p_18 = rt::operator_new(size_of::<AstStringConstants>()) as *mut AstStringConstants;
            AstStringConstants::construct(p_18, this, HashSeed::from_isolate(this));
            (*this).ast_string_constants = p_18;
        }
        (*this).initialized_from_snapshot = !create_heap_objects;
        if V8_FLAGS.stress_sampling_allocation_profiler.to_i32() > 0 {
            let sample_interval = V8_FLAGS.stress_sampling_allocation_profiler.to_i32() as usize;
            let stack_depth: i32 = 128;
            let sampling_flags = v8_profiler::HeapProfiler::SAMPLING_FORCE_GC;
            HeapProfiler::start_sampling_heap_profiler(
                Heap::heap_profiler(Self::heap_mut(this)),
                sample_interval,
                stack_depth,
                sampling_flags,
                None,
            );
        }
        if create_heap_objects && V8_FLAGS.profile_deserialization.to_bool() {
            let ms = TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            print_f(c"[Initializing isolate from scratch took %0.3f ms]\n".as_ptr(), rt::va!(ms));
        }
        // A read-only heap deserialized from a snapshot was already protected when
        // it was set up. One created from scratch only has its holes now.
        if create_heap_objects {
            ReadOnlyHeap::decommit_guard_regions(Self::read_only_heap(this), this);
        }
        // Isolate initialization allocates long-lived objects directly in old space.
        // Crash keys are process-wide; only record pointer crash keys for the main
        // isolate so worker isolates do not overwrite them.
        if IsolateGroup::main_isolate(Self::isolate_group(this)) == this {
            Self::add_crash_keys_for_isolate_and_heap_pointers(this);
        }
        (*this).initialized = true;
        true
    }

    /// Initializes the current thread to run this Isolate.
    /// Not thread-safe. Multiple threads should not Enter/Exit the same isolate
    /// at the same time, this should be prevented using external locking.
    pub unsafe fn enter(this: *mut Self) {
        let mut current_isolate: *mut Self = std::ptr::null_mut::<Self>();
        let current_data = Self::current_per_isolate_thread_data();
        // Set the stack start for the main thread that enters the isolate.
        Heap::set_stack_start(Self::heap_mut(this));
        if !current_data.is_null() {
            current_isolate = (*current_data).isolate;
            if current_isolate == this {
                let entry_stack =
                    __atomic_base::<*mut EntryStackItem, __cxx_atomic_base_impl<*mut EntryStackItem>>::load(
                        &raw const (*this).entry_stack.base,
                        MEMORY_ORDER_SEQ_CST,
                    );
                // Same thread re-enters the isolate, no need to re-init anything.
                (*entry_stack).entry_count = (*entry_stack).entry_count.wrapping_add(1);
                return;
            }
        }
        let data = Self::find_or_allocate_per_thread_data_for_this_thread(this);
        let item = rt::new_at(rt::operator_new(size_of::<EntryStackItem>()) as *mut EntryStackItem, EntryStackItem::new(current_data, current_isolate, __atomic_base::<*mut EntryStackItem, __cxx_atomic_base_impl<*mut EntryStackItem>>::to_entry_stack_item_ptr(&raw const (*this).entry_stack.base)));
        AtomicPtr::<*mut EntryStackItem, __cxx_atomic_base_impl<*mut EntryStackItem>>::assign(
            &raw mut (*this).entry_stack,
            item,
        );
        Self::set_isolate_thread_locals(this, data);
        // In case it's the first time some thread enters the isolate.
        Self::set_thread_id(this, PerIsolateThreadData::thread_id(data));
    }

    /// Exits the current thread. The previously entered Isolate is restored
    /// for the thread.
    /// Not thread-safe. Multiple threads should not Enter/Exit the same isolate
    /// at the same time, this should be prevented using external locking.
    pub unsafe fn exit(this: *mut Self) {
        let current_entry_stack =
            __atomic_base::<*mut EntryStackItem, __cxx_atomic_base_impl<*mut EntryStackItem>>::load(
                &raw const (*this).entry_stack.base,
                MEMORY_ORDER_SEQ_CST,
            );
        (*current_entry_stack).entry_count = (*current_entry_stack).entry_count.wrapping_sub(1);
        if (*current_entry_stack).entry_count > 0 {
            return;
        }
        // Pop the stack.
        AtomicPtr::<*mut EntryStackItem, __cxx_atomic_base_impl<*mut EntryStackItem>>::assign(
            &raw mut (*this).entry_stack,
            (*current_entry_stack).previous_item,
        );
        let previous_thread_data = (*current_entry_stack).previous_thread_data;
        let previous_isolate = (*current_entry_stack).previous_isolate;
        if !current_entry_stack.is_null() {
            rt::operator_delete(current_entry_stack as *mut rt::c_void);
        }
        // Reinit the current thread for the isolate it was running before this one.
        Self::set_isolate_thread_locals(previous_isolate, previous_thread_data);
    }

    pub unsafe fn is_array_or_object_or_string_prototype(this: *mut Self, object: Tagged<JSObject>) -> KnownPrototype {
        let metamap =
            HeapObject::map(HeapObject::map(object.arrow() as *const HeapObject).arrow() as *const HeapObject);
        let native_context = Map::native_context(metamap.arrow());
        if Context::initial_object_prototype(native_context.arrow() as *const Context).base.base.eq(object.base.base) {
            return KnownPrototype::Object;
        } else if Context::initial_array_prototype(native_context.arrow() as *const Context)
            .base
            .base
            .eq(object.base.base)
        {
            return KnownPrototype::Array;
        } else if Context::initial_string_prototype(native_context.arrow() as *const Context)
            .base
            .base
            .eq(object.base.base)
        {
            return KnownPrototype::String;
        }
        KnownPrototype::None
    }

    pub unsafe fn is_in_creation_context(this: *mut Self, object: Tagged<JSObject>, index: u32) -> bool {
        let metamap =
            HeapObject::map(HeapObject::map(object.arrow() as *const HeapObject).arrow() as *const HeapObject);
        // Filter out native-context independent objects.
        if metamap.base.base.eq(ReadOnlyRoots::from_isolate(this).meta_map().base.base.base) {
            return false;
        }
        let native_context = Map::native_context(metamap.arrow());
        Context::get_no_cell(native_context.arrow() as *mut Context, index as i32).base.eq(object.base.base)
    }
}

impl Isolate {
    pub unsafe fn symbol_for(
        this: *mut Self,
        dictionary_index: RootIndex,
        name: Handle<String>,
        private_symbol: bool,
    ) -> DirectHandle<Symbol> {
        let key = DirectHandle::<String>::from_handle(Factory::internalize_string_string(Self::factory(this), name));
        let mut dictionary = cast::<Handle<Object>, Handle<RegisteredSymbolTable>, RegisteredSymbolTable, Object>(
            Self::root_handle(this, dictionary_index),
        );
        let entry = HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::find_entry::<
            DirectHandle<String>,
            { RegisteredSymbolTableShape::MATCH_NEEDS_HOLE_CHECK },
            RegisteredSymbolTableShape,
            RegisteredSymbolTableShape,
        >(
            dictionary.arrow().arrow() as *mut HashTable<RegisteredSymbolTable, RegisteredSymbolTableShape>,
            this,
            key,
        );
        let symbol: DirectHandle<Symbol>;
        if entry.is_not_found() {
            symbol = DirectHandle::<Symbol>::from_handle(if private_symbol {
                Factory::new_private_symbol(Self::factory(this), AllocationType::Old)
            } else {
                Factory::new_symbol(Self::factory(this), AllocationType::Old)
            });
            Symbol::set_description(
                symbol.arrow().arrow().arrow(),
                <TaggedUnion<Union<String, Undefined>>>::from_tagged::<String>(key.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            dictionary = RegisteredSymbolTable::add(this, dictionary, key, symbol);
            match dictionary_index {
                RootIndex::PublicSymbolTable => {
                    Symbol::set_is_in_public_symbol_table(symbol.arrow().arrow().arrow(), true);
                    Heap::set_public_symbol_table(Self::heap_mut(this), dictionary.deref());
                }
                RootIndex::ApiSymbolTable => {
                    Heap::set_api_symbol_table(Self::heap_mut(this), dictionary.deref());
                }
                RootIndex::ApiPrivateSymbolTable => {
                    Heap::set_api_private_symbol_table(Self::heap_mut(this), dictionary.deref());
                }
                _ => {
                    unreachable!();
                }
            }
        } else {
            symbol = DirectHandle::<Symbol>::with_object(
                cast::<TaggedObject, Tagged<Symbol>, Symbol, Object>(RegisteredSymbolTable::value_at(
                    dictionary.arrow().arrow(),
                    entry,
                )),
                this,
            );
        }
        symbol
    }

    pub unsafe fn add_before_call_entered_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) {
        let pos = find_fn(
            VectorFn_4::begin_mut(&raw mut (*this).before_call_entered_callbacks),
            VectorFn_4::end_mut(&raw mut (*this).before_call_entered_callbacks),
            &raw const callback,
        );
        if !eq_wrap_iter_fn(pos, VectorFn_4::end_mut(&raw mut (*this).before_call_entered_callbacks)) {
            return;
        }
        VectorFn_4::push_back_copy(&raw mut (*this).before_call_entered_callbacks, callback);
    }

    pub unsafe fn remove_before_call_entered_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) {
        let pos = find_fn(
            VectorFn_4::begin_mut(&raw mut (*this).before_call_entered_callbacks),
            VectorFn_4::end_mut(&raw mut (*this).before_call_entered_callbacks),
            &raw const callback,
        );
        if eq_wrap_iter_fn(pos, VectorFn_4::end_mut(&raw mut (*this).before_call_entered_callbacks)) {
            return;
        }
        VectorFn_4::erase_ptr(
            &raw mut (*this).before_call_entered_callbacks,
            WrapIterFnPtr::<*const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>::from_ptr(pos),
        );
    }

    pub unsafe fn add_call_completed_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) {
        let pos = find_fn(
            VectorFn_4::begin_mut(&raw mut (*this).call_completed_callbacks),
            VectorFn_4::end_mut(&raw mut (*this).call_completed_callbacks),
            &raw const callback,
        );
        if !eq_wrap_iter_fn(pos, VectorFn_4::end_mut(&raw mut (*this).call_completed_callbacks)) {
            return;
        }
        VectorFn_4::push_back_copy(&raw mut (*this).call_completed_callbacks, callback);
    }

    pub unsafe fn remove_call_completed_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) {
        let pos = find_fn(
            VectorFn_4::begin_mut(&raw mut (*this).call_completed_callbacks),
            VectorFn_4::end_mut(&raw mut (*this).call_completed_callbacks),
            &raw const callback,
        );
        if eq_wrap_iter_fn(pos, VectorFn_4::end_mut(&raw mut (*this).call_completed_callbacks)) {
            return;
        }
        VectorFn_4::erase_ptr(
            &raw mut (*this).call_completed_callbacks,
            WrapIterFnPtr::<*const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>::from_ptr(pos),
        );
    }

    pub unsafe fn fire_call_completed_callback_internal(this: *mut Self, microtask_queue: *mut MicrotaskQueue) {
        let perform_checkpoint = !microtask_queue.is_null()
            && matches!(MicrotaskQueue::microtasks_policy(microtask_queue), MicrotasksPolicy::Auto)
            && !Self::is_execution_terminating(this);
        let isolate = this as *mut v8_isolate::Isolate;
        if perform_checkpoint {
            MicrotaskQueue::perform_checkpoint(microtask_queue, isolate);
        }
        if VectorFn_4::empty(&raw const (*this).call_completed_callbacks) {
            return;
        }
        // Fire callbacks.  Increase call depth to prevent recursive callbacks.
        rt::object!(
            suppress = SuppressMicrotaskExecutionScope::construct(
                isolate,
                std::ptr::null_mut::<v8_microtask_queue::MicrotaskQueue>()
            )
        );
        rt::scoped!(VectorFn_4, callbacks = VectorFn_4::new_copy(&raw const (*this).call_completed_callbacks));
        for callback in
            rt::each(VectorFn_4::begin_mut(&raw mut callbacks).__i, VectorFn_4::end_mut(&raw mut callbacks).__i)
        {
            rt::known(*callback)(this as *mut v8_isolate::Isolate);
        }
    }
}

pub unsafe fn new_rejected_promise(
    isolate: *mut Isolate,
    api_context: Local<v8_context::Context>,
    exception: DirectHandle<Object>,
) -> MaybeDirectHandle<JSPromise> {
    let mut resolver = Local::<PromiseResolver>::new();
    if !MaybeLocal::<PromiseResolver>::to_local(&PromiseResolver::make(api_context), &raw mut resolver) {
        return MaybeDirectHandle::<JSPromise>::new();
    }
    if PromiseResolver::reject(
        Local::<PromiseResolver>::arrow(&raw const resolver),
        api_context,
        Utils::to_local_object(exception),
    )
    .is_empty()
    {
        return MaybeDirectHandle::<JSPromise>::new();
    }
    let promise = PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(&raw const resolver));
    MaybeDirectHandle::from_direct_handle(Utils::open_direct_handle_promise(Local::<Promise>::deref(
        &raw const promise,
    )))
}

impl Isolate {
    pub unsafe fn run_host_import_module_dynamically_callback(
        this: *mut Self,
        maybe_referrer: MaybeDirectHandle<Script>,
        specifier: Handle<Object>,
        phase: ModuleImportPhase,
        maybe_import_options_argument: MaybeDirectHandle<Object>,
    ) -> MaybeDirectHandle<JSPromise> {
        let api_context = Utils::to_local::<NativeContext, v8_context::Context>(Self::native_context(this));
        match phase {
            ModuleImportPhase::Defer | ModuleImportPhase::Evaluation => {
                if (*this).host_import_module_dynamically_callback.is_none()
                    && (*this).host_import_module_with_phase_dynamically_callback.is_none()
                {
                    let exception = DirectHandle::<Object>::from_direct_handle_js_object(
                        Factory::new_error_js_function_js_function(
                            Self::factory(this),
                            DirectHandle::<JSFunction>::from_handle(Self::error_function(this)),
                            MessageTemplate::Unsupported,
                        ),
                    );
                    return new_rejected_promise(this, api_context, exception);
                }
            }
            ModuleImportPhase::Source => {
                if (*this).host_import_module_with_phase_dynamically_callback.is_none() {
                    let exception = DirectHandle::<Object>::from_direct_handle_js_object(
                        Factory::new_error_js_function_js_function(
                            Self::factory(this),
                            DirectHandle::<JSFunction>::from_handle(Self::error_function(this)),
                            MessageTemplate::Unsupported,
                        ),
                    );
                    return new_rejected_promise(this, api_context, exception);
                }
            }
        }
        let mut specifier_str = DirectHandle::<String>::new();
        let maybe_specifier =
            MaybeDirectHandle::<String>::from_maybe_handle(Object::to_string_object_handle(this, specifier));
        if !maybe_specifier.to_handle(&raw mut specifier_str) {
            if Self::is_execution_terminating(this) {
                return MaybeDirectHandle::new();
            }
            let exception = DirectHandle::<Object>::with_object_object(Self::exception(this), this);
            Self::clear_exception(this);
            return new_rejected_promise(this, api_context, exception);
        }
        let mut promise = Local::<Promise>::new();
        let mut import_attributes_array = DirectHandle::<FixedArray>::new();
        if !Self::get_import_attributes_from_argument(this, maybe_import_options_argument)
            .to_handle(&raw mut import_attributes_array)
        {
            if Self::is_execution_terminating(this) {
                return MaybeDirectHandle::new();
            }
            let exception = DirectHandle::<Object>::with_object_object(Self::exception(this), this);
            Self::clear_exception(this);
            return new_rejected_promise(this, api_context, exception);
        }
        let host_defined_options: DirectHandle<FixedArray>;
        let resource_name: DirectHandle<Object>;
        if maybe_referrer.is_null() {
            host_defined_options = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::empty_fixed_array(
                Self::factory(this) as *mut FactoryBase<Factory>,
            ));
            resource_name = DirectHandle::<Object>::from_handle_null(FactoryBase::<Factory>::null_value(
                Self::factory(this) as *mut FactoryBase<Factory>,
            ));
        } else {
            let referrer = maybe_referrer.to_handle_checked();
            host_defined_options = direct_handle_tagged::<Tagged<FixedArray>, FixedArray>(
                Script::host_defined_options(referrer.arrow().arrow().arrow()),
                this,
            );
            resource_name =
                direct_handle_tagged::<TaggedObject, Object>(Script::name(referrer.arrow().arrow().arrow()), this);
        }
        match phase {
            ModuleImportPhase::Evaluation => {
                // TODO(42204365): Deprecate host_import_module_dynamically_callback once
                // host_import_module_with_phase_dynamically_callback is stable.
                if (*this).host_import_module_with_phase_dynamically_callback.is_some() {
                    if !MaybeLocal::<Promise>::to_local(
                        &rt::same_bytes::<_, MaybeLocal<Promise>>(rt::known(
                            (*this).host_import_module_with_phase_dynamically_callback,
                        )(
                            rt::same_bytes(api_context),
                            rt::same_bytes(Local::<Data>::from_local_value(Utils::to_local_object(
                                DirectHandle::<Object>::from_direct_handle_fixed_array(host_defined_options),
                            ))),
                            rt::same_bytes(Utils::to_local_object(resource_name)),
                            rt::same_bytes(Utils::to_local_string(specifier_str)),
                            phase as i32,
                            rt::same_bytes(to_api_handle::<v8_data::FixedArray>(
                                DirectHandle::<Object>::from_direct_handle_fixed_array(import_attributes_array),
                            )),
                        )),
                        &raw mut promise,
                    ) {
                        return MaybeDirectHandle::<JSPromise>::new();
                    }
                } else if !MaybeLocal::<Promise>::to_local(
                    &rt::same_bytes::<_, MaybeLocal<Promise>>(rt::known(
                        (*this).host_import_module_dynamically_callback,
                    )(
                        rt::same_bytes(api_context),
                        rt::same_bytes(Local::<Data>::from_local_value(Utils::to_local_object(
                            DirectHandle::<Object>::from_direct_handle_fixed_array(host_defined_options),
                        ))),
                        rt::same_bytes(Utils::to_local_object(resource_name)),
                        rt::same_bytes(Utils::to_local_string(specifier_str)),
                        rt::same_bytes(to_api_handle::<v8_data::FixedArray>(
                            DirectHandle::<Object>::from_direct_handle_fixed_array(import_attributes_array),
                        )),
                    )),
                    &raw mut promise,
                ) {
                    return MaybeDirectHandle::<JSPromise>::new();
                }
            }
            ModuleImportPhase::Defer | ModuleImportPhase::Source => {
                check!(
                    V8_FLAGS.js_source_phase_imports.to_bool() || V8_FLAGS.js_defer_import_eval.to_bool(),
                    c"v8_flags.js_source_phase_imports || v8_flags.js_defer_import_eval"
                );
                rt::check!(
                    (*this).host_import_module_with_phase_dynamically_callback.is_some(),
                    v8_fatal,
                    c"(host_import_module_with_phase_dynamically_callback_) != nullptr"
                );
                if !MaybeLocal::<Promise>::to_local(
                    &rt::same_bytes::<_, MaybeLocal<Promise>>(rt::known(
                        (*this).host_import_module_with_phase_dynamically_callback,
                    )(
                        rt::same_bytes(api_context),
                        rt::same_bytes(Local::<Data>::from_local_value(Utils::to_local_object(
                            DirectHandle::<Object>::from_direct_handle_fixed_array(host_defined_options),
                        ))),
                        rt::same_bytes(Utils::to_local_object(resource_name)),
                        rt::same_bytes(Utils::to_local_string(specifier_str)),
                        phase as i32,
                        rt::same_bytes(to_api_handle::<v8_data::FixedArray>(
                            DirectHandle::<Object>::from_direct_handle_fixed_array(import_attributes_array),
                        )),
                    )),
                    &raw mut promise,
                ) {
                    return MaybeDirectHandle::<JSPromise>::new();
                }
            }
        }
        MaybeDirectHandle::from_direct_handle(Utils::open_direct_handle_promise(Local::<Promise>::deref(
            &raw const promise,
        )))
    }

    /// Helper function for run_host_import_module_dynamically_callback.
    /// Unpacks import attributes, if present, from the second argument to dynamic
    /// import() and returns them in a FixedArray, sorted by code point order of
    /// the keys, in the form [key1, value1, key2, value2, ...]. Returns an empty
    /// MaybeHandle if an error was thrown.  In this case, the host callback should
    /// not be called and instead the caller should use the exception to
    /// reject the import() call's Promise.
    pub unsafe fn get_import_attributes_from_argument(
        this: *mut Self,
        maybe_import_options_argument: MaybeDirectHandle<Object>,
    ) -> MaybeDirectHandle<FixedArray> {
        let mut import_attributes_array = DirectHandle::<FixedArray>::from_handle(
            FactoryBase::<Factory>::empty_fixed_array(Self::factory(this) as *mut FactoryBase<Factory>),
        );
        let mut import_options_argument = DirectHandle::<Object>::new();
        if !maybe_import_options_argument.to_handle(&raw mut import_options_argument)
            || is_undefined_object(import_options_argument.deref_object())
        {
            return MaybeDirectHandle::from_direct_handle(import_attributes_array);
        }
        // The parser shouldn't have allowed the second argument to import() if
        // the flag wasn't enabled.
        if !is_js_receiver(import_options_argument.deref_object()) {
            Self::throw(
                this,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Self::factory(this), MessageTemplate::NonObjectImportArgument)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::new();
        }
        let import_options_argument_receiver =
            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(import_options_argument);
        let mut import_attributes_object = DirectHandle::<Object>::new();
        if V8_FLAGS.harmony_import_attributes.to_bool() {
            let with_key = DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::with_string::<Self>(Self::factory(this) as *mut FactoryBase<Factory>),
            );
            if !JSReceiver::get_property(this, import_options_argument_receiver, with_key)
                .to_handle_direct_handle(&raw mut import_attributes_object)
            {
                // This can happen if the property has a getter function that throws
                // an error.
                return MaybeDirectHandle::new();
            }
        }
        // If there is no 'with' option in the options bag, it's not an error. Just do
        // the import() as if no attributes were provided.
        if is_undefined_object(import_attributes_object.deref_object()) {
            return MaybeDirectHandle::from_direct_handle(import_attributes_array);
        }
        if !is_js_receiver(import_attributes_object.deref_object()) {
            Self::throw(
                this,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Self::factory(this), MessageTemplate::NonObjectAttributesOption)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::new();
        }
        let import_attributes_object_receiver =
            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(import_attributes_object);
        let mut attribute_keys = DirectHandle::<FixedArray>::new();
        if !KeyAccumulator::get_keys_isolate(
            this,
            import_attributes_object_receiver,
            KeyCollectionMode::OwnOnly,
            ENUMERABLE_STRINGS,
            GetKeysConversion::ConvertToString,
            false,
            false,
        )
        .to_handle_direct_handle(&raw mut attribute_keys)
        {
            // This happens if the attributes object is a Proxy whose ownKeys() or
            // getOwnPropertyDescriptor() trap throws.
            return MaybeDirectHandle::new();
        }
        let mut has_non_string_attribute = false;
        // The attributes will be passed to the host in the form: [key1,
        // value1, key2, value2, ...].
        let attribute_entry_size_for_dynamic_import: u32 = 2;
        let attributes_keys_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            attribute_keys.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        import_attributes_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Self::factory(this) as *mut FactoryBase<Factory>,
            attributes_keys_len.wrapping_mul(attribute_entry_size_for_dynamic_import),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        for i in 0..attributes_keys_len {
            let attribute_key = DirectHandle::<String>::with_object(
                cast::<TaggedObject, Tagged<String>, String, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                    attribute_keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )),
                this,
            );
            let mut attribute_value = DirectHandle::<Object>::new();
            if !Object::get_property_or_element(
                this,
                DirectHandle::<JSAny>::from_direct_handle_js_receiver(import_attributes_object_receiver),
                DirectHandle::<Name>::from_direct_handle(attribute_key),
            )
            .to_handle_direct_handle(&raw mut attribute_value)
            {
                // This can happen if the property has a getter function that throws
                // an error.
                return MaybeDirectHandle::new();
            }
            if !is_string(attribute_value.deref_object()) {
                has_non_string_attribute = true;
            }
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                import_attributes_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i.wrapping_mul(attribute_entry_size_for_dynamic_import),
                TaggedObject::from_tagged_impl(attribute_key.deref().base.base),
                DEFAULT_MODE,
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                import_attributes_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i.wrapping_mul(attribute_entry_size_for_dynamic_import).wrapping_add(1),
                attribute_value.deref_object(),
                DEFAULT_MODE,
            );
        }
        if has_non_string_attribute {
            Self::throw(
                this,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Self::factory(this), MessageTemplate::NonStringImportAttributeValue)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(import_attributes_array)
    }

    pub unsafe fn set_host_import_module_dynamically_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize, usize, usize, usize, usize) -> usize>,
    ) {
        (*this).host_import_module_dynamically_callback = callback;
    }

    pub unsafe fn set_host_import_module_with_phase_dynamically_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize, usize, usize, usize, i32, usize) -> usize>,
    ) {
        (*this).host_import_module_with_phase_dynamically_callback = callback;
    }

    pub unsafe fn run_host_initialize_import_meta_object_callback(
        this: *mut Self,
        module: DirectHandle<SourceTextModule>,
    ) -> MaybeHandle<JSObject> {
        check!(
            is_the_hole_tagged(SourceTextModule::import_meta(module.arrow().arrow().arrow(), ACQUIRE_LOAD).base),
            c"IsTheHole(module->import_meta(kAcquireLoad))"
        );
        let import_meta = Factory::new_js_object_with_null_proto(Self::factory(this));
        if (*this).host_initialize_import_meta_object_callback.is_some() {
            let api_context = Utils::to_local::<NativeContext, v8_context::Context>(Self::native_context(this));
            rt::known((*this).host_initialize_import_meta_object_callback)(
                rt::same_bytes(api_context),
                rt::same_bytes(Utils::to_local_module(cast::<
                    DirectHandle<SourceTextModule>,
                    DirectHandle<Module>,
                    Module,
                    SourceTextModule,
                >(module))),
                rt::same_bytes(Local::<v8_object::Object>::cast_2(Utils::to_local::<JSObject, v8_object::Object>(
                    import_meta,
                ))),
            );
            if Self::has_exception(this) {
                return MaybeHandle::new();
            }
        }
        MaybeHandle::from_handle::<JSObject>(import_meta)
    }

    pub unsafe fn set_host_initialize_import_meta_object_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize, usize, usize)>,
    ) {
        (*this).host_initialize_import_meta_object_callback = callback;
    }

    pub unsafe fn set_host_create_shadow_realm_context_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize) -> usize>,
    ) {
        (*this).host_create_shadow_realm_context_callback = callback;
    }

    pub unsafe fn run_host_create_shadow_realm_context_callback(this: *mut Self) -> MaybeDirectHandle<NativeContext> {
        if (*this).host_create_shadow_realm_context_callback.is_none() {
            let exception =
                DirectHandle::<Object>::from_direct_handle_js_object(Factory::new_error_js_function_js_function(
                    Self::factory(this),
                    DirectHandle::<JSFunction>::from_handle(Self::error_function(this)),
                    MessageTemplate::Unsupported,
                ));
            Self::throw(this, exception.deref_object(), std::ptr::null_mut::<MessageLocation>(), false);
            return MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
        }
        let api_context = Utils::to_local::<NativeContext, v8_context::Context>(Self::native_context(this));
        let mut shadow_realm_context = Local::<v8_context::Context>::new();
        if !MaybeLocal::<v8_context::Context>::to_local(
            &rt::same_bytes::<_, MaybeLocal<v8_context::Context>>(rt::known(
                (*this).host_create_shadow_realm_context_callback,
            )(rt::same_bytes(api_context))),
            &raw mut shadow_realm_context,
        ) {
            return MaybeDirectHandle::<NativeContext>::new();
        }
        let shadow_realm_context_handle =
            DirectHandle::<Context>::from_direct_handle_native_context(Utils::open_direct_handle_context(Local::<
                v8_context::Context,
            >::deref(
                &raw const shadow_realm_context,
            )));
        Context::set_scope_info(
            shadow_realm_context_handle.arrow().arrow().arrow(),
            <Tagged<ScopeInfo>>::from_tagged_read_only(ReadOnlyRoots::from_isolate(this).shadow_realm_scope_info()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle::from_direct_handle(cast::<
            DirectHandle<Context>,
            DirectHandle<NativeContext>,
            NativeContext,
            Context,
        >(shadow_realm_context_handle))
    }

    pub unsafe fn run_prepare_stack_trace_callback(
        this: *mut Self,
        context: DirectHandle<NativeContext>,
        error: DirectHandle<JSObject>,
        sites: DirectHandle<JSArray>,
    ) -> MaybeDirectHandle<Object> {
        let api_context = Utils::to_local_native_context(context);
        let mut stack = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &rt::same_bytes::<_, MaybeLocal<Value>>(rt::known((*this).prepare_stack_trace_callback)(
                rt::same_bytes(api_context),
                rt::same_bytes(Local::<Value>::from_local_object(Utils::to_local_js_object(error))),
                rt::same_bytes(Utils::to_local_js_array(sites)),
            )),
            &raw mut stack,
        ) {
            return MaybeDirectHandle::<Object>::new();
        }
        MaybeDirectHandle::from_direct_handle(Utils::open_direct_handle_data(
            Local::<Value>::deref(&raw const stack) as *const Data
        ))
    }

    pub unsafe fn set_prepare_stack_trace_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize, usize, usize) -> usize>,
    ) {
        (*this).prepare_stack_trace_callback = callback;
    }

    /// Deprecated - to be deleted once embedders migrate to
    /// v8::V8::set_crash_key_callbacks.
    pub unsafe fn set_crash_key_string_callbacks(
        this: *mut Self,
        allocate_callback: *mut function_8_2<
            unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void,
        >,
        set_callback: *mut function_8_2<
            unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view),
        >,
    ) {
        function_8_2::<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void>::assign(
            &raw mut (*this).allocate_crash_key_string_callback,
            allocate_callback,
        );
        function_8_2::<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)>::assign(
            &raw mut (*this).set_crash_key_string_callback,
            set_callback,
        );
    }

    pub unsafe fn has_crash_key_string_callbacks(this: *mut Self) -> bool {
        if V8::has_crash_key_callbacks() {
            return true;
        }
        function_8_2::<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void>::to_bool(
            &raw const (*this).allocate_crash_key_string_callback,
        )
    }

    pub unsafe fn allocate_crash_key_string(this: *mut Self, key: *const i8, size: CrashKeySize) -> *mut rt::c_void {
        if V8::has_crash_key_callbacks() {
            return V8::allocate_crash_key(key, size);
        }
        check!(Self::has_crash_key_string_callbacks(this), c"HasCrashKeyStringCallbacks()");
        function_8_2::<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void>::call_str(
            &raw const (*this).allocate_crash_key_string_callback,
            key,
            size,
        )
    }

    pub unsafe fn set_crash_key_string(this: *mut Self, key: *mut rt::c_void, value: string_view) {
        if key.is_null() {
            return;
        }
        if V8::has_crash_key_callbacks() {
            V8::set_crash_key(key, value);
            return;
        }
        if !function_8_2::<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)>::to_bool(
            &raw const (*this).set_crash_key_string_callback,
        ) {
            return;
        }
        function_8_2::<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)>::call_4(
            &raw const (*this).set_crash_key_string_callback,
            key,
            value,
        );
    }

    pub unsafe fn set_release_cpp_heap_callback(this: *mut Self, callback: Option<unsafe extern "C" fn(usize)>) {
        (*this).release_cpp_heap_callback = callback;
    }

    pub unsafe fn set_promise_hook(this: *mut Self, hook: Option<unsafe extern "C" fn(i32, usize, usize)>) {
        (*this).promise_hook = hook;
        Self::promise_hook_state_updated(this);
    }

    pub unsafe fn set_promise_reject_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(PromiseRejectMessage)>,
    ) {
        (*this).promise_reject_callback = callback;
    }

    pub unsafe fn set_use_counter_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u32)>,
    ) {
        (*this).use_counter_callback = callback;
    }

    /// Heap::detached_contexts tracks detached contexts as pairs
    /// (the context, number of GC since the context was detached).
    pub unsafe fn add_detached_context(this: *mut Self, context: DirectHandle<Context>) {
        let _scope = rt::scoped(HandleScope::new(this));
        let mut detached_contexts = Factory::detached_contexts(Self::factory(this));
        detached_contexts = WeakArrayList::add_to_end_with_value2(
            this,
            detached_contexts,
            MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_context(context)),
            Smi::zero(),
        );
        Heap::set_detached_contexts(Self::heap_mut(this), detached_contexts.deref());
    }

    /// Detach the environment from its outer global object.
    pub unsafe fn detach_global(this: *mut Self, env: DirectHandle<NativeContext>) {
        if NativeContext::is_detached(env.arrow().arrow().arrow()) {
            // Respective global_proxy_for_api object must be "attached" to the
            // global object.
            return;
        }
        // Create a copy of JSGlobalProxy that will be used as holder for contextual
        // accesses to global properties in detached context that involve Api
        // callbacks (both accessor and interceptor).
        // This JSGlobalProxy keeps 1:1 relationship to JSGlobalObject but looses
        // the global object identity and looses connection to respective embedder
        // fields and Api wrappers.
        let _cmp = cmp_eq_impl_tagged::<JSGlobalProxy, JSGlobalProxy>(
            JSGlobalObject::global_proxy_for_api(NativeContext::global_object(env.arrow().arrow().arrow()).arrow()),
            JSGlobalObject::global_proxy(NativeContext::global_object(env.arrow().arrow().arrow()).arrow()),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"env->global_object()->global_proxy_for_api() == env->global_object()->global_proxy()"
        );
        let map = DirectHandle::<Map>::with_object(
            HeapObject::map(
                JSGlobalObject::global_proxy_for_api(NativeContext::global_object(env.arrow().arrow().arrow()).arrow())
                    .arrow() as *const HeapObject,
            ),
            this,
        );
        let global_proxy_for_api =
            DirectHandle::<JSGlobalProxy>::from_handle(cast::<
                Handle<JSObject>,
                Handle<JSGlobalProxy>,
                JSGlobalProxy,
                JSObject,
            >(Factory::new_js_object_from_map(
                Self::factory(this),
                map,
                AllocationType::Old,
                MaybeDirectHandle::<AllocationSite>::new(),
                NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
            )));
        JSGlobalObject::set_global_proxy_for_api(
            NativeContext::global_object(env.arrow().arrow().arrow()).arrow(),
            global_proxy_for_api.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let global_proxy =
            DirectHandle::<JSGlobalProxy>::with_object(NativeContext::global_proxy(env.arrow().arrow().arrow()), this);
        JSGlobalProxy::migrate_to_contextless_map(
            this,
            global_proxy,
            DirectHandle::<JSPrototype>::from_handle_null(FactoryBase::<Factory>::null_value(
                Self::factory(this) as *mut FactoryBase<Factory>
            )),
            DirectHandle::<Union<FunctionTemplateInfo, Null>>::from_handle_null(FactoryBase::<Factory>::null_value(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            c"DetachGlobal".as_ptr(),
        );
        if V8_FLAGS.track_detached_contexts.to_bool() {
            Self::add_detached_context(this, DirectHandle::<Context>::from_direct_handle_native_context(env));
        }
        NativeContext::set_microtask_queue(
            env.arrow().arrow().arrow(),
            IsolateForPointerCompression::new(this),
            std::ptr::null_mut::<MicrotaskQueue>(),
        );
        // Invalidate the enqueue_microtask cache if it references this context.
        if Self::current_microtask_native_context(this).base.eq(env.deref().base.base) {
            Self::set_current_microtask_native_context(this, TaggedObject::from_tagged_impl(Smi::zero().base));
        }
        // Set security token back to default (unique) state making sure that only
        // accesses from the same native context are allowed.
        Context::set_security_token(
            env.arrow().arrow().arrow() as *mut Context,
            TaggedObject::from_tagged_impl(NativeContext::global_object(env.arrow().arrow().arrow()).base.base),
        );
        // Invalidate LoadGlobalIC/StoreGlobalIC handlers to enforce access checks
        // for the rewired global proxy from the detached context.
        JSObject::invalidate_prototype_validity_cell(NativeContext::global_object(env.arrow().arrow().arrow()));
    }
}

impl Isolate {
    pub unsafe fn print_with_timestamp(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let _guard = rt::scoped(MutexGuard::new(LazyMutex::pointer::<8>(PRINT_WITH_TIMESTAMP_MUTEX.p())));
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(&raw mut arguments as *mut rt::VaList, va_);
        vsnprintf(OUTPUT_BUFFER.p() as *mut i8, BUFFER_SIZE, format, &raw mut arguments as *mut __va_list_tag);
        OS::print(
            c"[%d:%p:%d] %8.0f ms: %s".as_ptr(),
            rt::va!(
                OS::get_current_process_id(),
                this as *mut rt::c_void,
                Self::id(this),
                Self::time_millis_since_init(this),
                OUTPUT_BUFFER.p() as *mut i8
            ),
        );
    }
}

pub unsafe fn get_string_from_locales(ret: *mut string, isolate: *mut Isolate, locales: DirectHandle<Object>) {
    if is_undefined_object(locales.deref_object()) {
        *ret = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    *ret = {
        string::with_s(
            rt::scoped(String::to_c_string(
                cast::<TaggedObject, Tagged<String>, String, Object>(locales.deref_object()).arrow(),
                std::ptr::null_mut::<usize>(),
            ))
            .0
            .get(),
            rt::zeroed!(allocator<i8>),
        )
    };
}

pub unsafe fn string_equals_locales(isolate: *mut Isolate, str_: *const string, locales: DirectHandle<Object>) -> bool {
    if is_undefined_object(locales.deref_object()) {
        return string::empty(str_);
    }
    String::is_equal_to::<i8, { EqualityType::WholeString as i32 }>(
        cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(locales).arrow().arrow().arrow(),
        vector_of_with_size::<*const i8, ConstVector<i8>>(string::c_str(str_), string::length(str_)),
    )
}

impl SaveContext {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).context = Handle::<Context>::new();
        (*this).topmost_script_having_context = Handle::<Context>::new();
        if !Isolate::context(isolate).base.is_null() {
            (*this).context = Handle::<Context>::with_object(Isolate::context(isolate), isolate);
        }
        if !Isolate::topmost_script_having_context(isolate).base.is_null() {
            (*this).topmost_script_having_context =
                Handle::<Context>::with_object(Isolate::topmost_script_having_context(isolate), isolate);
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        Isolate::set_context(
            (*this).isolate,
            if (*this).context.base.is_null() { <Tagged<Context>>::new() } else { (*this).context.deref() },
        );
        Isolate::set_topmost_script_having_context(
            (*this).isolate,
            if (*this).topmost_script_having_context.base.is_null() {
                <Tagged<Context>>::new()
            } else {
                (*this).topmost_script_having_context.deref()
            },
        );
    }
}

impl SaveAndSwitchContext {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, new_context: Tagged<Context>) {
        SaveContext::construct(this as *mut SaveContext, isolate);
        Isolate::set_context(isolate, new_context);
    }
}

impl Isolate {
    pub unsafe fn get_or_register_recorder_context_id(
        this: *mut Self,
        context: DirectHandle<NativeContext>,
    ) -> RecorderContextId {
        if (*this).serializer_enabled {
            return RecorderContextId::empty();
        }
        let id = Context::recorder_context_id(context.arrow().arrow().arrow() as *const Context);
        if is_null_or_undefined(id) {
            let _cmp = cmp_lt_impl_lhs::<usize>((*this).last_recorder_context_id, Smi::MAX_VALUE);
            rt::check!(_cmp, v8_fatal, c"last_recorder_context_id_ < i::Smi::kMaxValue");
            Context::set_recorder_context_id(
                context.arrow().arrow().arrow() as *mut Context,
                TaggedObject::from_tagged_impl(
                    Smi::from_intptr({
                        (*this).last_recorder_context_id = (*this).last_recorder_context_id.wrapping_add(1);
                        (*this).last_recorder_context_id
                    } as isize)
                    .base,
                ),
            );
            let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(this as *mut v8_isolate::Isolate));
            let result = UnorderedMapContext::emplace_usize_ref(
                &raw mut (*this).recorder_context_id_map,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*mut usize, tuple_1_2<*mut usize>>(&raw mut (*this).last_recorder_context_id),
                &mut forward_as_tuple_2::<
                    *mut *mut v8_isolate::Isolate,
                    Local<v8_context::Context>,
                    tuple_2<*mut *mut v8_isolate::Isolate, *mut Local<v8_context::Context>>,
                    *mut v8_isolate::Isolate,
                    Local<v8_context::Context>,
                >(
                    &mut (this as *mut v8_isolate::Isolate),
                    &mut to_api_handle::<v8_context::Context>(
                        DirectHandle::<Object>::from_direct_handle_native_context(context),
                    ),
                ),
            );
            PersistentBase::<v8_context::Context>::set_weak_with_parameter_void(
                &raw mut (*result.first.arrow()).second as *mut PersistentBase<v8_context::Context>,
                (*this).last_recorder_context_id as *mut rt::c_void,
                Some(Self::remove_context_id_callback_c),
                WeakCallbackType::Parameter,
            );
            RecorderContextId::with_id((*this).last_recorder_context_id)
        } else {
            RecorderContextId::with_id(Smi::to_int(id) as usize)
        }
    }

    pub unsafe fn get_context_from_recorder_context_id(
        this: *mut Self,
        id: RecorderContextId,
    ) -> MaybeLocal<v8_context::Context> {
        let result = UnorderedMapContext::find_mut_usize(&raw mut (*this).recorder_context_id_map, &raw const id.id);
        if unordered_map::eq::<usize, Global<v8_context::Context>>(
            result,
            UnorderedMapContext::end_mut(&raw mut (*this).recorder_context_id_map),
        ) || (*result.arrow()).second.base.base.is_empty()
        {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(PersistentBase::<v8_context::Context>::get(
            &raw mut (*result.arrow()).second as *const PersistentBase<v8_context::Context>,
            this as *mut v8_isolate::Isolate,
        ))
    }

    pub unsafe fn remove_context_id_callback(data: *const WeakCallbackInfoVoid) {
        let isolate = WeakCallbackInfoVoid::get_isolate(data) as *mut Self;
        let context_id = WeakCallbackInfoVoid::get_parameter(data) as usize;
        UnorderedMapContext::erase_k_usize(&raw mut (*isolate).recorder_context_id_map, &raw const context_id);
    }
}

pub unsafe fn default_wasm_async_resolve_promise_callback(
    isolate: *mut v8_isolate::Isolate,
    context: Local<v8_context::Context>,
    resolver: Local<PromiseResolver>,
    result: Local<Value>,
    success: WasmAsyncSuccess,
) {
    rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
    let ret_: Maybe<bool> = if matches!(success, WasmAsyncSuccess::Success) {
        PromiseResolver::resolve(Local::<PromiseResolver>::arrow(&raw const resolver), context, result)
    } else {
        PromiseResolver::reject(Local::<PromiseResolver>::arrow(&raw const resolver), context, result)
    };
    // It's guaranteed that no exceptions will be thrown by these
    // operations, but execution might be terminating.
    check!(
        (if ret_.is_just() {
            Maybe::<bool>::from_just(&raw const ret_)
        } else {
            v8_isolate::Isolate::is_execution_terminating(isolate)
        }),
        c"ret.IsJust() ? ret.FromJust() : isolate->IsExecutionTerminating()"
    );
}
