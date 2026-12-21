// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/isolate-inl.h, src/execution/isolate.cc, src/execution/isolate.h
// What libv8.so has in another form than src/execution/isolate.rs, or alone.

use super::*;
use crate::include::{v8_context, v8_primitive};
use crate::include::v8_array_buffer::ArrayBufferAllocatorVtable;
use crate::include::v8_platform::{AllocatorVtable, PlatformVtable};
use crate::include::v8_weak_callback_info::WeakCallbackInfoVoid;
use crate::lib::algorithm::find_fn;
use crate::lib::atomic::{AtomicBaseMemoryRange, AtomicPtrMemoryRange};
use crate::lib::functional::{function_14_2, function_15_2};
use crate::lib::iterator::{WrapIterFnPtr, eq_wrap_iter_fn};
use crate::lib::utility::PairFn;
use crate::lib::vector::VectorFn_4;
use crate::src::base::logging::unreachable;
use crate::src::objects::objects::print;

pub unsafe extern "C" fn default_wasm_async_resolve_promise_callback_c(
    p0: *mut v8_isolate::Isolate,
    p1: u64,
    p2: u64,
    p3: u64,
    p4: i32,
) {
    default_wasm_async_resolve_promise_callback(
        Ptr::new(p0),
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
    pub isolate_group: Ptr<IsolateGroup>,
    pub heap: Heap,
    pub read_only_heap: Ptr<ReadOnlyHeap>,
    /// These are guaranteed empty when !owns_string_tables().
    pub string_table: unique_ptr<StringTable, default_delete<StringTable>>,
    pub string_forwarding_table: unique_ptr<StringForwardingTable, default_delete<StringForwardingTable>>,
    pub id: i32,
    pub entry_stack: AtomicPtr<Ptr<EntryStackItem>, __cxx_atomic_base_impl<Ptr<EntryStackItem>>>,
    pub stack_trace_nesting_level: i32,
    pub was_locker_ever_used: AtomicBool,
    pub incomplete_message: Ptr<StringStream>,
    pub bootstrapper: Ptr<Bootstrapper>,
    pub tiering_manager: Ptr<TieringManager>,
    pub compilation_cache: Ptr<CompilationCache>,
    pub async_counters: shared_ptr<Counters>,
    pub break_access: RecursiveMutex,
    pub feedback_vector_access: Mutex,
    pub internalized_string_access: Mutex,
    pub full_transition_array_access: Mutex,
    pub shared_function_info_access: Mutex,
    pub map_updater_access: Mutex,
    pub boilerplate_migration_access: Mutex,
    pub v8_file_logger: Ptr<V8FileLogger>,
    pub load_stub_cache: Ptr<StubCache>,
    pub store_stub_cache: Ptr<StubCache>,
    pub define_own_stub_cache: Ptr<StubCache>,
    pub has_stub_cache: Ptr<StubCache>,
    pub current_deoptimizer: Ptr<Deoptimizer>,
    pub deoptimizer_lazy_throw: bool,
    pub materialized_object_store: Ptr<MaterializedObjectStore>,
    pub capture_stack_trace_for_uncaught_exceptions: bool,
    pub stack_trace_for_uncaught_exceptions_frame_limit: i32,
    pub stack_trace_for_uncaught_exceptions_options: StackTraceOptions,
    pub descriptor_lookup_cache: Ptr<DescriptorLookupCache>,
    pub unicode_cache: Ptr<UnicodeCache>,
    pub allocator: Ptr<AccountingAllocator>,
    pub inner_pointer_to_code_cache: Ptr<InnerPointerToCodeCache>,
    pub global_handles: Ptr<GlobalHandles>,
    pub traced_handles: TracedHandles,
    pub eternal_handles: Ptr<EternalHandles>,
    pub thread_manager: Ptr<ThreadManager>,
    pub bigint_processor: Ptr<Processor>,
    pub runtime_state: RuntimeState,
    pub builtins: Builtins,
    pub builtins_effects_analyzer: Ptr<BuiltinsEffectsAnalyzer>,
    pub setup_delegate: Ptr<SetupIsolateDelegate>,
    pub num_active_deserializers: atomic<i32, __atomic_base<i32>>,
    pub regexp_stack: Ptr<Stack>,
    pub regexp_indices: vector<i32, allocator<i32>>,
    /// Necessary in order to avoid memory leaks in the presence of
    /// TerminateExecution exceptions.
    pub active_dynamic_regexp_result_vectors: UnorderedSetI32Ptr,
    pub date_cache: Ptr<DateCache>,
    pub random_number_generator: Ptr<RandomNumberGenerator>,
    pub fuzzer_rng: Ptr<RandomNumberGenerator>,
    pub release_cpp_heap_callback: Option<unsafe extern "C" fn(u64)>,
    pub promise_hook: Option<unsafe extern "C" fn(i32, u64, u64)>,
    pub host_import_module_dynamically_callback: Option<unsafe extern "C" fn(u64, u64, u64, u64, u64) -> u64>,
    pub host_import_module_with_phase_dynamically_callback:
        Option<unsafe extern "C" fn(u64, u64, u64, u64, i32, u64) -> u64>,
    pub code_coverage_mode: AtomicCoverageMode,
    pub battery_saver_mode_enabled: AtomicBool,
    pub memory_saver_mode_enabled: AtomicBool,
    pub context_slot_not_assigned_is_unreliable: AtomicBool,
    pub host_initialize_import_meta_object_callback: Option<unsafe extern "C" fn(u64, u64, u64)>,
    pub host_create_shadow_realm_context_callback: Option<unsafe extern "C" fn(u64) -> u64>,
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
    pub debug: Ptr<Debug>,
    pub logger: Ptr<Logger>,
    pub ast_string_constants: Ptr<AstStringConstants>,
    pub interpreter: Ptr<Interpreter>,
    pub compiler_cache: Ptr<PerIsolateCompilerCache>,
    /// The following zone is for compiler-related objects that should live
    /// through all compilations (and thus all JSHeapBroker instances).
    pub compiler_zone: Ptr<Zone>,
    pub lazy_compile_dispatcher: unique_ptr<LazyCompileDispatcher, default_delete<LazyCompileDispatcher>>,
    pub baseline_batch_compiler: Ptr<BaselineBatchCompiler>,
    pub maglev_concurrent_dispatcher: Ptr<MaglevConcurrentDispatcher>,
    pub api_interrupts_queue: QueueFn,
    pub api_interrupt_depth: i32,
    pub exception_behavior: Option<unsafe extern "C" fn(*const i8, *const i8)>,
    pub oom_behavior: Option<unsafe extern "C" fn(*const i8, *const OOMDetails, *mut rt::c_void)>,
    pub oom_callback_data: Ptr<rt::c_void>,
    pub event_logger: Option<unsafe extern "C" fn(*const i8, i32)>,
    pub modify_code_gen_callback: Option<unsafe extern "C" fn(u64, u64, bool) -> rt::Words<u64, u64>>,
    pub dynamic_script_callback: Option<unsafe extern "C" fn(u64, i32)>,
    pub allow_wasm_code_gen_callback: Option<unsafe extern "C" fn(u64, u64) -> bool>,
    pub wasm_module_callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64) -> bool>,
    pub deprecated_wasm_module_callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>) -> bool>,
    pub wasm_instance_callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64) -> bool>,
    pub deprecated_wasm_instance_callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>) -> bool>,
    pub sharedarraybuffer_constructor_enabled_callback: Option<unsafe extern "C" fn(u64) -> bool>,
    pub wasm_streaming_callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
    pub wasm_async_resolve_promise_callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64, u64, u64, i32)>,
    pub wasm_load_source_map_callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *const i8) -> u64>,
    pub wasm_custom_descriptors_enabled_callback: Option<unsafe extern "C" fn(u64) -> bool>,
    pub is_js_api_wrapper_native_error_callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64) -> bool>,
    pub array_buffer_detach_callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64)>,
    pub relocatable_top: Ptr<Relocatable>,
    pub string_stream_debug_object_cache: Ptr<VectorHeapObjectHandle>,
    pub string_stream_current_security_token: TaggedObject,
    pub api_external_references: Ptr<isize>,
    pub external_reference_map: Ptr<AddressToIndexHashMap>,
    pub root_index_map: Ptr<HeapObjectToIndexHashMap>,
    pub code_tracer: Ptr<CodeTracer>,
    pub promise_reject_callback: Option<unsafe extern "C" fn(rt::InMemory<[u64; 3]>)>,
    pub exception_propagation_callback: Option<unsafe extern "C" fn(rt::InMemory<[u64; 5]>)>,
    pub snapshot_blob: Ptr<StartupData>,
    pub code_and_metadata_size: i32,
    pub bytecode_and_metadata_size: i32,
    pub external_script_source_size: i32,
    pub num_cpu_profilers: usize,
    pub formatting_stack_trace: bool,
    pub disable_bytecode_flushing: bool,
    pub last_console_context_id: i32,
    pub inspector: Ptr<V8Inspector>,
    pub node_observer: Ptr<NodeObserver>,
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
    pub optimizing_compile_dispatcher: Ptr<OptimizingCompileDispatcher>,
    pub persistent_handles_list: unique_ptr<PersistentHandlesList, default_delete<PersistentHandlesList>>,
    pub force_slow_path: bool,
    /// Certain objects may be allocated in RO space if suitable for the snapshot.
    pub enable_ro_allocation_for_snapshot: bool,
    pub initialized: bool,
    pub jitless: bool,
    pub next_optimization_id: atomic<i32, __atomic_base<i32>>,
    pub next_unique_sfi_id: atomic<u32, __atomic_base<u32>>,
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
    pub builtins_constants_table_builder: Ptr<BuiltinsConstantsTableBuilder>,
    pub embedded_blob_code: Ptr<u8>,
    pub embedded_blob_code_size: u32,
    pub embedded_blob_data: Ptr<u8>,
    pub embedded_blob_data_size: u32,
    pub array_buffer_allocator: Ptr<ArrayBufferAllocator>,
    pub array_buffer_allocator_shared: shared_ptr<ArrayBufferAllocator>,
    pub array_buffer_max_size: usize,
    pub task_runner: shared_ptr<TaskRunner>,
    pub futex_wait_list_node: FutexWaitListNode,
    pub cancelable_task_manager: Ptr<CancelableTaskManager>,
    pub console_delegate: BasicPersistent<ConsoleDelegate, StrongPersistentPolicy>,
    pub async_event_delegate: Ptr<AsyncEventDelegate>,
    pub promise_hook_flags: u32,
    pub current_async_task_id: u32,
    pub main_thread_local_isolate: unique_ptr<LocalIsolate, default_delete<LocalIsolate>>,
    pub abort_on_uncaught_exception_callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> bool>,
    pub allow_atomics_wait: bool,
    pub managed_ptr_destructors_mutex: Mutex,
    pub managed_ptr_destructors_head: Ptr<ManagedPtrDestructor>,
    /// This is only maintained by the shared-space isolate, otherwise it is
    /// always null.
    pub shared_managed_ptr_destructors_head: Ptr<ManagedPtrDestructor>,
    pub elements_deletion_counter: usize,
    pub tracing_cpu_profiler: unique_ptr<TracingCpuProfilerImpl, default_delete<TracingCpuProfilerImpl>>,
    pub embedded_file_writer: Ptr<EmbeddedFileWriterInterface>,
    pub prepare_stack_trace_callback: Option<unsafe extern "C" fn(u64, u64, u64) -> u64>,
    /// TODO(kenton@cloudflare.com): This mutex can be removed if
    /// thread_data_table is always accessed under the isolate lock. I do not
    /// know if this is the case, so I'm preserving it for now.
    pub thread_data_table_mutex: Mutex,
    pub thread_data_table: ThreadDataTable,
    /// Stores the isolate containing the shared space.
    pub shared_space_isolate: optional_2<Ptr<Isolate>>,
    /// Stores the external pointer table space for the shared external pointer
    /// table.
    pub shared_external_pointer_space: Ptr<ExternalPointerTableSpace>,
    /// Stores the trusted pointer table space for the shared trusted pointer
    /// table.
    pub shared_trusted_pointer_space: Ptr<ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>>,
    /// Client isolates list managed by GlobalSafepoint.
    pub global_safepoint_prev_client_isolate: Ptr<Isolate>,
    pub global_safepoint_next_client_isolate: Ptr<Isolate>,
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
    pub wasm_code_look_up_cache: Ptr<WasmCodeLookupCache>,
    pub wasm_stacks: VectorStackMemory,
    pub wasm_orphaned_handle: Ptr<WasmOrphanedGlobalHandle>,
    pub stack_pool: StackPool,
    pub allocate_crash_key_string_callback: function_15_2,
    pub set_crash_key_string_callback: function_14_2,
    pub wasm_revec_verifier_for_test: Ptr<WasmRevecVerifier>,
    pub is_frozen: bool,
}

impl Isolate {
    /// Access to top context (where the current function object was created).
    #[inline]
    pub unsafe fn context(&self) -> Tagged<Context> { self.thread_local_top().context }

    #[inline]
    pub unsafe fn context_address(&self) -> Ptr<Tagged<Context>> { self.thread_local_top_mut().context.p() }

    /// The "topmost script-having execution context" from the Web IDL spec
    /// (i.e. the context of the topmost user JavaScript code, see
    /// https://html.spec.whatwg.org/multipage/webappapis.html#topmost-script-having-execution-context)
    /// if known or Context::NO_CONTEXT otherwise.
    #[inline]
    pub unsafe fn topmost_script_having_context(&self) -> Tagged<Context> {
        self.thread_local_top().topmost_script_having_context
    }

    #[inline]
    pub unsafe fn topmost_script_having_context_address(&self) -> Ptr<Tagged<Context>> {
        self.thread_local_top_mut().topmost_script_having_context.p()
    }

    #[inline]
    pub unsafe fn allow_wasm_code_gen_callback(&self) -> Option<unsafe extern "C" fn(u64, u64) -> bool> {
        self.allow_wasm_code_gen_callback
    }

    #[inline]
    pub unsafe fn array_buffer_detach_callback(&self) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64)> {
        self.array_buffer_detach_callback
    }

    #[inline]
    pub unsafe fn deprecated_wasm_instance_callback(
        &self,
    ) -> Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>) -> bool> {
        self.deprecated_wasm_instance_callback
    }

    #[inline]
    pub unsafe fn deprecated_wasm_module_callback(
        &self,
    ) -> Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>) -> bool> {
        self.deprecated_wasm_module_callback
    }

    #[inline]
    pub unsafe fn dynamic_script_callback(&self) -> Option<unsafe extern "C" fn(u64, i32)> {
        self.dynamic_script_callback
    }

    #[inline]
    pub unsafe fn event_logger(&self) -> Option<unsafe extern "C" fn(*const i8, i32)> { self.event_logger }

    #[inline]
    pub unsafe fn exception_behavior(&self) -> Option<unsafe extern "C" fn(*const i8, *const i8)> {
        self.exception_behavior
    }

    #[inline]
    pub unsafe fn modify_code_gen_callback(
        &self,
    ) -> Option<unsafe extern "C" fn(u64, u64, bool) -> rt::Words<u64, u64>> {
        self.modify_code_gen_callback
    }

    #[inline]
    pub unsafe fn oom_behavior(&self) -> Option<unsafe extern "C" fn(*const i8, *const OOMDetails, *mut rt::c_void)> {
        self.oom_behavior
    }

    #[inline]
    pub unsafe fn set_allow_wasm_code_gen_callback(&self, value: Option<unsafe extern "C" fn(u64, u64) -> bool>) {
        self.m().allow_wasm_code_gen_callback = value;
    }

    #[inline]
    pub unsafe fn set_array_buffer_detach_callback(
        &self,
        value: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64)>,
    ) {
        self.m().array_buffer_detach_callback = value;
    }

    #[inline]
    pub unsafe fn set_deprecated_wasm_instance_callback(
        &self,
        value: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>) -> bool>,
    ) {
        self.m().deprecated_wasm_instance_callback = value;
    }

    #[inline]
    pub unsafe fn set_deprecated_wasm_module_callback(
        &self,
        value: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>) -> bool>,
    ) {
        self.m().deprecated_wasm_module_callback = value;
    }

    #[inline]
    pub unsafe fn set_dynamic_script_callback(&self, value: Option<unsafe extern "C" fn(u64, i32)>) {
        self.m().dynamic_script_callback = value;
    }

    #[inline]
    pub unsafe fn set_event_logger(&self, value: Option<unsafe extern "C" fn(*const i8, i32)>) {
        self.m().event_logger = value;
    }

    #[inline]
    pub unsafe fn set_exception_behavior(&self, value: Option<unsafe extern "C" fn(*const i8, *const i8)>) {
        self.m().exception_behavior = value;
    }

    #[inline]
    pub unsafe fn set_is_js_api_wrapper_native_error_callback(
        &self,
        value: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64) -> bool>,
    ) {
        self.m().is_js_api_wrapper_native_error_callback = value;
    }

    #[inline]
    pub unsafe fn set_modify_code_gen_callback(
        &self,
        value: Option<unsafe extern "C" fn(u64, u64, bool) -> rt::Words<u64, u64>>,
    ) {
        self.m().modify_code_gen_callback = value;
    }

    #[inline]
    pub unsafe fn set_oom_behavior(
        &self,
        value: Option<unsafe extern "C" fn(*const i8, *const OOMDetails, *mut rt::c_void)>,
    ) {
        self.m().oom_behavior = value;
    }

    #[inline]
    pub unsafe fn set_sharedarraybuffer_constructor_enabled_callback(
        &self,
        value: Option<unsafe extern "C" fn(u64) -> bool>,
    ) {
        self.m().sharedarraybuffer_constructor_enabled_callback = value;
    }

    #[inline]
    pub unsafe fn set_wasm_async_resolve_promise_callback(
        &self,
        value: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64, u64, u64, i32)>,
    ) {
        self.m().wasm_async_resolve_promise_callback = value;
    }

    #[inline]
    pub unsafe fn set_wasm_custom_descriptors_enabled_callback(
        &self,
        value: Option<unsafe extern "C" fn(u64) -> bool>,
    ) {
        self.m().wasm_custom_descriptors_enabled_callback = value;
    }

    #[inline]
    pub unsafe fn set_wasm_instance_callback(
        &self,
        value: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64) -> bool>,
    ) {
        self.m().wasm_instance_callback = value;
    }

    #[inline]
    pub unsafe fn set_wasm_load_source_map_callback(
        &self,
        value: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *const i8) -> u64>,
    ) {
        self.m().wasm_load_source_map_callback = value;
    }

    #[inline]
    pub unsafe fn set_wasm_module_callback(
        &self,
        value: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64) -> bool>,
    ) {
        self.m().wasm_module_callback = value;
    }

    #[inline]
    pub unsafe fn set_wasm_streaming_callback(
        &self,
        value: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
    ) {
        self.m().wasm_streaming_callback = value;
    }

    #[inline]
    pub unsafe fn sharedarraybuffer_constructor_enabled_callback(&self) -> Option<unsafe extern "C" fn(u64) -> bool> {
        self.sharedarraybuffer_constructor_enabled_callback
    }

    #[inline]
    pub unsafe fn wasm_async_resolve_promise_callback(
        &self,
    ) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64, u64, u64, i32)> {
        self.wasm_async_resolve_promise_callback
    }

    #[inline]
    pub unsafe fn wasm_custom_descriptors_enabled_callback(&self) -> Option<unsafe extern "C" fn(u64) -> bool> {
        self.wasm_custom_descriptors_enabled_callback
    }

    #[inline]
    pub unsafe fn wasm_instance_callback(&self) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64) -> bool> {
        self.wasm_instance_callback
    }

    #[inline]
    pub unsafe fn wasm_load_source_map_callback(
        &self,
    ) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *const i8) -> u64> {
        self.wasm_load_source_map_callback
    }

    #[inline]
    pub unsafe fn wasm_module_callback(&self) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64) -> bool> {
        self.wasm_module_callback
    }

    #[inline]
    pub unsafe fn wasm_streaming_callback(&self) -> Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)> {
        self.wasm_streaming_callback
    }
}

impl Isolate {
    #[inline]
    pub unsafe fn array_buffer_max_size_address(&self) -> Ptr<usize> {
        if self.array_buffer_max_size == 0 {
            self.m().array_buffer_max_size = ((*self.array_buffer_allocator.cast::<Ptr<ArrayBufferAllocatorVtable>>())
                .max_allocation_size)(self.array_buffer_allocator.raw());
        }
        self.array_buffer_max_size.p()
    }

    pub unsafe extern "C" fn remove_context_id_callback_c(p0: *const WeakCallbackInfoVoid) {
        Self::remove_context_id_callback(Ptr::new(p0))
    }
}

/// SaveContext scopes save the current context on the Isolate on creation, and
/// restore it on destruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaveContext {
    pub isolate: Ptr<Isolate>,
    pub context: Handle_2<Context>,
    pub topmost_script_having_context: Handle_2<Context>,
}

impl Isolate {
    #[inline]
    pub unsafe fn set_context(&self, context: Tagged<Context>) { self.thread_local_top_mut().m().context = context; }

    #[inline]
    pub unsafe fn set_topmost_script_having_context(&self, context: Tagged<Context>) {
        self.thread_local_top_mut().m().topmost_script_having_context = context;
    }

    #[inline]
    pub unsafe fn clear_topmost_script_having_context(&self) {
        const { assert!(Context::NO_CONTEXT == 0) };
        self.thread_local_top_mut().m().topmost_script_having_context = <Tagged<Context>>::new();
    }
}

pub static CURRENT_EMBEDDED_BLOB_CODE: rt::Global<AtomicPtr<Ptr<u8>, __cxx_atomic_base_impl<Ptr<u8>>>> =
    rt::Global::zeroed();

pub static CURRENT_EMBEDDED_BLOB_DATA: rt::Global<AtomicPtr<Ptr<u8>, __cxx_atomic_base_impl<Ptr<u8>>>> =
    rt::Global::zeroed();

impl Isolate {
    pub unsafe fn iterate_with_thread_storage(&self, v: Ptr<RootVisitor>, thread_storage: Ptr<i8>) -> Ptr<i8> {
        let thread = thread_storage.cast::<ThreadLocalTop>();
        self.iterate_with_thread(v, thread);
        // Normally, ThreadLocalTop::topmost_script_having_context is visited weakly
        // but in order to simplify handling of frozen threads we just clear it.
        // Otherwise, we'd need to traverse the thread_storage again just to find this
        // one field.
        thread.m().topmost_script_having_context = <Tagged<Context>>::new();
        thread_storage.add(size_of::<ThreadLocalTop>())
    }

    pub unsafe fn stack_trace_string(&self) -> DirectHandle<String> {
        if self.stack_trace_nesting_level == 0 {
            self.m().stack_trace_nesting_level = self.stack_trace_nesting_level.wrapping_add(1);
            rt::scoped!(HeapStringAllocator, allocator = HeapStringAllocator::new());
            StringStream::clear_mentioned_object_cache(self.p());
            let mut accumulator = StringStream::new(allocator.p().cast(), ObjectPrintMode::PrintObjectVerbose);
            self.m().incomplete_message = accumulator.p();
            self.print_stack_string_stream(
                accumulator.p(),
                PrintStackMode::PrintStackVerbose,
                AllowAllocation::new(true),
            );
            let stack_trace = accumulator.to_string(self.p());
            self.m().incomplete_message = Ptr::null();
            self.m().stack_trace_nesting_level = 0;
            stack_trace
        } else if self.stack_trace_nesting_level == 1 {
            self.m().stack_trace_nesting_level = self.stack_trace_nesting_level.wrapping_add(1);
            OS::print_error(c"\n\nAttempt to print stack while printing stack (double fault)\n".p(), rt::va!());
            OS::print_error(c"If you are lucky you may find a partial stack dump on stdout.\n\n".p(), rt::va!());
            self.incomplete_message.output_to_std_out();
            <DirectHandle<String>>::from_handle_internalized_string(self.factory().empty_string())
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
        &self,
        ptr1: Ptr<rt::c_void>,
        ptr2: Ptr<rt::c_void>,
        ptr3: Ptr<rt::c_void>,
        ptr4: Ptr<rt::c_void>,
        ptr5: Ptr<rt::c_void>,
        ptr6: Ptr<rt::c_void>,
    ) {
        rt::local!(
            message = StackTraceFailureMessage::construct(
                self.p(),
                StackTraceMode::IncludeStackTrace,
                initializer_list::of(&[ptr1, ptr2, ptr3, ptr4, ptr5, ptr6])
            )
        );
        message.print();
        let object = V8::get_current_platform();
        ((*object.cast::<Ptr<PlatformVtable>>()).dump_without_crashing)(object.raw());
    }

    /// Like push_params_and_die but uses dump_without_crashing to continue
    /// execution.
    #[inline(never)]
    pub unsafe fn push_params_and_continue(
        &self,
        ptr1: Ptr<rt::c_void>,
        ptr2: Ptr<rt::c_void>,
        ptr3: Ptr<rt::c_void>,
        ptr4: Ptr<rt::c_void>,
        ptr5: Ptr<rt::c_void>,
        ptr6: Ptr<rt::c_void>,
    ) {
        rt::local!(
            message = StackTraceFailureMessage::construct(
                self.p(),
                StackTraceMode::DontIncludeStackTrace,
                initializer_list::of(&[ptr1, ptr2, ptr3, ptr4, ptr5, ptr6])
            )
        );
        message.print();
        let object = V8::get_current_platform();
        ((*object.cast::<Ptr<PlatformVtable>>()).dump_without_crashing)(object.raw());
    }
}

pub unsafe fn capture_async_stack_trace_js_promise(
    isolate: Ptr<Isolate>,
    mut promise: DirectHandle<JSPromise>,
    builder: Ptr<CallSiteBuilder>,
) {
    while !builder.full() {
        // Check that the {promise} is not settled.
        if !matches!(promise.status(), PromiseState::Pending) {
            return;
        }
        // Check that we have exactly one PromiseReaction on the {promise}.
        if !is_promise_reaction(promise.reactions()) {
            return;
        }
        let reaction = <DirectHandle<PromiseReaction>>::with_object(
            cast::<PromiseReaction, Object, _, Tagged<PromiseReaction>>(promise.reactions()),
            isolate,
        );
        if !is_smi_object(reaction.next().base) {
            return;
        }
        let mut generator_object = Handle_2::<JSGeneratorObject>::new();
        if try_get_async_generator(isolate, reaction).to_handle(generator_object.p()) {
            check!(generator_object.is_suspended(), c"generator_object->is_suspended()");
            // Append async frame corresponding to the {generator_object}.
            builder.append_async_frame(DirectHandle::from_handle(generator_object));
            // Try to continue from here.
            if is_js_async_function_object(generator_object.deref().base) {
                let async_function_object =
                    cast::<JSAsyncFunctionObject, JSGeneratorObject, _, Handle_2<JSAsyncFunctionObject>>(
                        generator_object,
                    );
                promise =
                    direct_handle_tagged::<JSPromise, _, Handle_2<JSPromise>>(async_function_object.promise(), isolate);
            } else {
                let async_generator_object =
                    cast::<JSAsyncGeneratorObject, JSGeneratorObject, _, Handle_2<JSAsyncGeneratorObject>>(
                        generator_object,
                    );
                if is_undefined(async_generator_object.queue().base) {
                    return;
                }
                let async_generator_request = <DirectHandle<AsyncGeneratorRequest>>::with_object(
                    cast::<
                        AsyncGeneratorRequest,
                        Union<AsyncGeneratorRequest, Undefined>,
                        _,
                        Tagged<AsyncGeneratorRequest>,
                    >(async_generator_object.queue()),
                    isolate,
                );
                promise = direct_handle_tagged::<JSPromise, _, Handle_2<JSPromise>>(
                    cast::<JSPromise, JSPromise, _, Tagged<JSPromise>>(async_generator_request.promise()),
                    isolate,
                );
            }
        } else if is_builtin_function(
            isolate,
            reaction.fulfill_handler().base,
            builtin::PromiseAllResolveElementClosure,
        ) {
            let function = <DirectHandle<JSFunction>>::with_object(
                cast::<JSFunction, UnionJSProxyJSGeneratorObject, _, Tagged<JSFunction>>(reaction.fulfill_handler()),
                isolate,
            );
            let context = <DirectHandle<Context>>::with_object(function.context(), isolate);
            let combinator = <DirectHandle<JSFunction>>::with_object(context.native_context().promise_all(), isolate);
            builder.append_promise_combinator_frame(function, combinator);
            if is_native_context_heap_object(context.deref().base) {
                // NativeContext is used as a marker that the closure was already
                // called. We can't access the reject element context any more.
                return;
            }
            // Now peek into the Promise.all() resolve element context to
            // find the promise capability that's being resolved when all
            // the concurrent promises resolve.
            let index = PromiseBuiltins::PROMISE_ALL_RESOLVE_ELEMENT_CAPABILITY_SLOT as i32;
            let capability = <DirectHandle<PromiseCapability>>::with_object(
                cast::<PromiseCapability, Object, _, Tagged<PromiseCapability>>(context.get_no_cell(index)),
                isolate,
            );
            if !is_js_promise_heap_object(capability.promise().base) {
                return;
            }
            promise = direct_handle_tagged::<JSPromise, _, Handle_2<JSPromise>>(
                cast::<JSPromise, Union<JSReceiver, Undefined>, _, Tagged<JSPromise>>(capability.promise()),
                isolate,
            );
        } else if is_builtin_function(
            isolate,
            reaction.fulfill_handler().base,
            builtin::PromiseAllSettledResolveElementClosure,
        ) {
            let function = <DirectHandle<JSFunction>>::with_object(
                cast::<JSFunction, UnionJSProxyJSGeneratorObject, _, Tagged<JSFunction>>(reaction.fulfill_handler()),
                isolate,
            );
            let context = <DirectHandle<Context>>::with_object(function.context(), isolate);
            let combinator =
                <DirectHandle<JSFunction>>::with_object(context.native_context().promise_all_settled(), isolate);
            builder.append_promise_combinator_frame(function, combinator);
            if is_native_context_heap_object(context.deref().base) {
                // NativeContext is used as a marker that the closure was already
                // called. We can't access the reject element context any more.
                return;
            }
            // Now peek into the Promise.allSettled() resolve element context to
            // find the promise capability that's being resolved when all
            // the concurrent promises resolve.
            let index = PromiseBuiltins::PROMISE_ALL_RESOLVE_ELEMENT_CAPABILITY_SLOT as i32;
            let capability = <DirectHandle<PromiseCapability>>::with_object(
                cast::<PromiseCapability, Object, _, Tagged<PromiseCapability>>(context.get_no_cell(index)),
                isolate,
            );
            if !is_js_promise_heap_object(capability.promise().base) {
                return;
            }
            promise = direct_handle_tagged::<JSPromise, _, Handle_2<JSPromise>>(
                cast::<JSPromise, Union<JSReceiver, Undefined>, _, Tagged<JSPromise>>(capability.promise()),
                isolate,
            );
        } else if is_builtin_function(isolate, reaction.reject_handler().base, builtin::PromiseAnyRejectElementClosure)
        {
            let function = <DirectHandle<JSFunction>>::with_object(
                cast::<JSFunction, UnionJSProxyJSGeneratorObject, _, Tagged<JSFunction>>(reaction.reject_handler()),
                isolate,
            );
            let context = <DirectHandle<Context>>::with_object(function.context(), isolate);
            let combinator = <DirectHandle<JSFunction>>::with_object(context.native_context().promise_any(), isolate);
            builder.append_promise_combinator_frame(function, combinator);
            if is_native_context_heap_object(context.deref().base) {
                // NativeContext is used as a marker that the closure was already
                // called. We can't access the reject element context any more.
                return;
            }
            // Now peek into the Promise.any() reject element context to
            // find the promise capability that's being resolved when any of
            // the concurrent promises resolve.
            let index = PromiseBuiltins::PROMISE_ANY_REJECT_ELEMENT_CAPABILITY_SLOT as i32;
            let capability = <DirectHandle<PromiseCapability>>::with_object(
                cast::<PromiseCapability, Object, _, Tagged<PromiseCapability>>(context.get_no_cell(index)),
                isolate,
            );
            if !is_js_promise_heap_object(capability.promise().base) {
                return;
            }
            promise = direct_handle_tagged::<JSPromise, _, Handle_2<JSPromise>>(
                cast::<JSPromise, Union<JSReceiver, Undefined>, _, Tagged<JSPromise>>(capability.promise()),
                isolate,
            );
        } else if is_builtin_function(
            isolate,
            reaction.fulfill_handler().base,
            builtin::PromiseCapabilityDefaultResolve,
        ) {
            let function = <DirectHandle<JSFunction>>::with_object(
                cast::<JSFunction, UnionJSProxyJSGeneratorObject, _, Tagged<JSFunction>>(reaction.fulfill_handler()),
                isolate,
            );
            let context = <DirectHandle<Context>>::with_object(function.context(), isolate);
            let promise_or_undefined = context.get_no_cell(PromiseBuiltins::PROMISE_IF_NOT_RESOLVED_SLOT as i32);
            if !try_cast_direct_handle::<
                _,
                _,
                _,
                _,
                TaggedObject,
                CastTraitsImpl<JSPromise>,
                CastTraitsJSPromise,
                CastTraitsJSPromise,
                (),
                _,
                _,
            >(
                direct_handle_tagged::<Object, _, Handle<Object>>(promise_or_undefined, isolate), promise.p()
            ) {
                return;
            }
        } else {
            let mut suspender = <DirectHandle<WasmSuspenderObject>>::new();
            if try_get_wasm_suspender(isolate, reaction.fulfill_handler().base).to_handle(suspender.p()) {
                let _cmp = !suspender.stack().is_null();
                rt::check!(_cmp, v8_fatal, c"suspender->stack() != nullptr");
                let _cmp = matches!(suspender.stack().jmpbuf().state, StackState::Suspended);
                rt::check!(_cmp, v8_fatal, c"suspender->stack()->jmpbuf()->state == wasm::JumpBuffer::Suspended");
                {
                    rt::local!(it = StackFrameIterator::construct_with_stack(isolate, suspender.stack()));
                    while !it.done() {
                        let frame = it.frame();
                        if frame.is_wasm() {
                            rt::local!(summaries, FrameSummaries);
                            CommonFrame::cast(frame).dyn_summarize(summaries, AllowAllocation::new(true));
                            let _summaries = rt::guard(summaries);
                            let range = reversed::<_, reverse_iterator<Ptr<FrameSummary>>, SmallVector<FrameSummary, 3>>(
                                summaries.frames.p(),
                            );
                            let begin = range.begin_2();
                            let end = range.end_2();
                            while ne(begin, end) {
                                'next: {
                                    let summary = begin.deref();
                                    if !summary
                                        .native_context()
                                        .has_same_security_token_as(isolate.raw_native_context())
                                    {
                                        break 'next;
                                    }
                                    if !builder.visit(summary) {
                                        return;
                                    }
                                }
                                begin.inc();
                            }
                        }
                        it.advance();
                    }
                }
                let promise_obj = TaggedObject::from_tagged_impl(suspender.promise().base.base);
                if is_js_promise(promise_obj) {
                    promise = direct_handle_tagged::<JSPromise, _, Handle_2<JSPromise>>(
                        cast::<JSPromise, Object, _, Tagged<JSPromise>>(promise_obj),
                        isolate,
                    );
                } else {
                    return;
                }
            } else {
                // We have some generic promise chain here, so try to
                // continue with the chained promise on the reaction
                // (only works for native promise chains).
                let promise_or_capability =
                    Handle_2::<HeapObject>::with_object_heap_object(reaction.promise_or_capability().base, isolate);
                if is_js_promise_heap_object(promise_or_capability.deref_heap_object()) {
                    promise =
                        <DirectHandle<JSPromise>>::from_handle(cast::<JSPromise, HeapObject, _, Handle_2<JSPromise>>(
                            promise_or_capability,
                        ));
                } else if is_promise_capability_heap_object(promise_or_capability.deref_heap_object()) {
                    let capability =
                        cast::<PromiseCapability, HeapObject, _, Handle_2<PromiseCapability>>(promise_or_capability);
                    if !is_js_promise_heap_object(capability.promise().base) {
                        return;
                    }
                    promise = direct_handle_tagged::<JSPromise, _, Handle_2<JSPromise>>(
                        cast::<JSPromise, Union<JSReceiver, Undefined>, _, Tagged<JSPromise>>(capability.promise()),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentScriptNameStackVisitor {
    pub isolate: Ptr<Isolate>,
    pub name_or_url: Handle_2<String>,
}

impl CurrentScriptNameStackVisitor {
    #[inline]
    pub unsafe fn visit(&self, summary: Ptr<FrameSummary>) -> bool {
        // Skip frames that aren't subject to debugging. Keep this in sync with
        // StackFrameBuilder::Visit so both visitors visit the same frames.
        if !summary.is_subject_to_debugging() {
            return true;
        }
        // Frames that are subject to debugging always have a valid script object.
        let script = cast::<Script, Object, _, Handle_2<Script>>(summary.script());
        let name_or_url_obj = Handle::<Object>::with_object_object(script.get_name_or_source_url(), self.isolate);
        if !is_string(name_or_url_obj.deref_object()) {
            return true;
        }
        let name_or_url = cast::<String, Object, _, Handle_2<String>>(name_or_url_obj);
        if name_or_url.length() == 0 {
            return true;
        }
        self.m().name_or_url = name_or_url;
        false
    }

    #[inline]
    pub unsafe fn current_script_name_or_source_url(self) -> DirectHandle<String> {
        DirectHandle::from_handle(self.name_or_url)
    }
}

impl CurrentScriptIdsAndContextsStackVisitor {
    #[inline]
    pub unsafe fn visit(&self, summary: Ptr<FrameSummary>) -> bool {
        if !summary.is_subject_to_debugging() {
            return true;
        }
        // Frames that are subject to debugging always have a valid script object. A
        // valid script object should have a valid id.
        let script_handle = cast::<Script, Object, _, Handle_2<Script>>(summary.script());
        let script_id = self.get_root_script_id(script_handle.deref());
        let context = handle::<_, Handle_2<NativeContext>>(summary.native_context().native_context(), self.isolate);
        if context.base.is_null() || script_id <= 0 {
            return true;
        }
        self.frame_data.index(self.cur_frame).m().context =
            Utils::to_local::<NativeContext, _, v8_context::Context>(context).as__2();
        self.frame_data.index(self.cur_frame).m().id = script_id;
        self.m().cur_frame = self.cur_frame.wrapping_add(1);
        self.cur_frame < self.frame_data.size()
    }
}

impl Isolate {
    /// Walks the JS stack to find the first frame with a script name or
    /// source URL. The inspected frames are the same as for the detailed stack
    /// trace.
    pub unsafe fn current_script_name_or_source_url(&self) -> DirectHandle<String> {
        let mut visitor = CurrentScriptNameStackVisitor::new(self.p());
        visit_stack_current_script_name_stack_visitor(
            self.p(),
            visitor.p(),
            StackTrace::DETAILED,
            AllowAllocation::new(true),
        );
        visitor.current_script_name_or_source_url()
    }

    pub unsafe fn get_stack_trace_limit(&self, isolate: Ptr<Self>, result: Ptr<i32>) -> bool {
        if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            return false;
        }
        let error = <DirectHandle<JSObject>>::from_handle_js_function(isolate.error_function());
        let key = <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().stack_trace_limit_string());
        let stack_trace_limit =
            DirectHandle::<Object, Handle<Object>>::from_handle(JSReceiver::get_data_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_object(error),
                DirectHandle::from_direct_handle(key),
                AllowAllocation::new(true),
            ));
        if !is_number(stack_trace_limit.deref_object()) {
            return false;
        }
        // Ensure that limit is not negative.
        *result.m() =
            fast_d2_i_checked(Object::number_value(cast::<Number, Object, _, _>(stack_trace_limit.deref_object())))
                .max(0);
        if *result != V8_FLAGS.stack_trace_limit.to_value() {
            isolate.count_usage(UseCounterFeature::ErrorStackTraceLimit);
        }
        true
    }
}

impl MinimalStackPrinter {
    #[inline]
    pub unsafe fn print_script(&self, script: Handle<Object>) {
        if is_script(script.deref_object()) {
            let name_or_url = cast::<Script, Object, _, Handle_2<Script>>(script).get_name_or_source_url();
            if is_string(name_or_url) {
                rt::object!(
                    string,
                    current_name = cast::<String, Object, _, Tagged<String>>(name_or_url).to_std_string()
                );
                if eq(current_name, self.prev_script_name.p()) {
                    print_str(
                        print_str(self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c" in ".p()),
                        *REPEAT_MARKER.p(),
                    );
                } else {
                    print_str(self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c" in ".p());
                    print_string(self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), current_name);
                    self.prev_script_name.assign_move(current_name);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn append(&self, value: Tagged<String>) {
        rt::temp!(t, string);
        print_string(self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
            value.to_std_string(t.p());
            t.live()
        });
    }
}

impl Isolate {
    pub unsafe fn set_failed_access_check_callback(&self, callback: Option<unsafe extern "C" fn(u64, u32, u64)>) {
        self.thread_local_top_mut().m().failed_access_check_callback = callback;
    }

    pub unsafe fn request_interrupt(
        &self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        let _access = rt::scoped(ExecutionAccess::new(self.p()));
        self.api_interrupts_queue.push_move::<32>(Ptr::to(&mut PairFn::<
            Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>,
        >::with_u1(callback, data)));
        self.stack_guard().request_api_interrupt();
    }

    pub unsafe fn invoke_api_interrupt_callbacks(&self) {
        let _scope = rt::scoped(ApiInterruptScope::new(self.p()));
        // Note: callback below should be called outside of execution access lock.
        loop {
            let entry = PairFn::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>::new_fn_2();
            {
                let _access = rt::scoped(ExecutionAccess::new(self.p()));
                if self.api_interrupts_queue.empty() {
                    return;
                }
                entry.assign(self.api_interrupts_queue.front::<32>());
                self.api_interrupts_queue.pop_2::<32>();
            }
            let _state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new(self.p()));
            let _handle_scope = rt::scoped(HandleScope::new(self.p()));
            // API interrupt callbacks are forbidden from executing JavaScript on the
            // interrupted Isolate (see v8::Isolate::request_interrupt contract in
            // v8-isolate.h: "Registered |callback| must not reenter interrupted
            // Isolate.").

            rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(self.p()));
            rt::known(entry.first)(self.p().raw() as *mut v8_isolate::Isolate, entry.second.raw());
        }
    }
}

impl Isolate {
    pub unsafe fn request_invalidate_no_profiling_protector(&self) {
        // This request might be triggered from arbitrary thread but protector
        // invalidation must happen on the main thread, so use Api interrupt
        // to achieve that.
        self.request_interrupt(RequestInvalidateNoProfilingProtectorClosure { _empty: 0 }.to_fn(), Ptr::null());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequestInvalidateNoProfilingProtectorClosure {
    pub _empty: u8,
}

impl RequestInvalidateNoProfilingProtectorClosure {
    #[inline]
    pub unsafe fn __invoke(isolate: Ptr<v8_isolate::Isolate>, p2: Ptr<rt::c_void>) {
        rt::zeroed!(Self).call(isolate, p2);
    }

    pub unsafe extern "C" fn __invoke_c(p0: *mut v8_isolate::Isolate, p1: *mut rt::c_void) {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)> {
        Some(Self::__invoke_c)
    }

    #[inline]
    pub unsafe fn call(&self, isolate: Ptr<v8_isolate::Isolate>, p2: Ptr<rt::c_void>) {
        let i_isolate = isolate.cast::<Isolate>();
        if Protectors::is_no_profiling_intact(i_isolate) {
            Protectors::invalidate_no_profiling(i_isolate);
        }
    }
}

pub unsafe fn report_bootstrapping_exception(
    exception: DirectHandle<Object, Handle<Object>>,
    location: Ptr<MessageLocation>,
) {
    OS::print_error(c"Exception thrown during bootstrapping\n".p(), rt::va!());
    if location.is_null() || location.script().base.is_null() {
        return;
    }
    // We are bootstrapping and caught an error where the location is set
    // and we have a script for the location.
    // In this case we could have an extension (or an internal error
    // somewhere) and we print out the line number at which the error occurred
    // to the console for easier debugging.
    let line_number = location.script().get_line_number(location.start_pos()).wrapping_add(1);
    if is_string(exception.deref_object()) && is_string(location.script().name()) {
        OS::print_error(
            c"Extension or internal compilation error: %s in %s at line %d.\n".p(),
            rt::va!(
                rt::scoped(
                    cast::<String, Object, _, Tagged<String>>(exception.deref_object()).to_c_string(Ptr::null())
                )
                .0
                .get(),
                rt::scoped(
                    cast::<String, Object, _, Tagged<String>>(location.script().name()).to_c_string(Ptr::null())
                )
                .0
                .get(),
                line_number
            ),
        );
    } else if is_string(location.script().name()) {
        OS::print_error(
            c"Extension or internal compilation error in %s at line %d.\n".p(),
            rt::va!(
                rt::scoped(
                    cast::<String, Object, _, Tagged<String>>(location.script().name()).to_c_string(Ptr::null())
                )
                .0
                .get(),
                line_number
            ),
        );
    } else if is_string(exception.deref_object()) {
        OS::print_error(
            c"Extension or internal compilation error: %s.\n".p(),
            rt::va!(
                rt::scoped(
                    cast::<String, Object, _, Tagged<String>>(exception.deref_object()).to_c_string(Ptr::null())
                )
                .0
                .get()
            ),
        );
    } else {
        OS::print_error(c"Extension or internal compilation error.\n".p(), rt::va!());
    }
}

impl Isolate {
    /// Exception throwing support. The caller should use the result of Throw() as
    /// its return value. Returns the Exception sentinel.
    pub unsafe fn throw(
        &self,
        raw_exception: TaggedObject,
        mut location: Ptr<MessageLocation>,
        is_stack_overflow: bool,
    ) -> TaggedObject {
        if self.has_exception() {
            // A termination exception may have been thrown while preparing
            // {raw_exception}, e.g. by the near heap limit callback
            // (crbug.com/409487530).
            // In this case ignore the current error and propagate the termination
            // exception instead. Any other kind of exception is unexpected.
            return TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_heap(self.heap_mut()).exception().base.base.base,
            );
        }
        check!(self.is_on_central_stack(), c"IsOnCentralStack()");
        let _scope = rt::scoped(HandleScope::new(self.p()));
        let exception = DirectHandle::<Object, Handle<Object>>::with_object_object(raw_exception, self.p());
        if V8_FLAGS.print_all_exceptions.to_value() {
            printf(c"=========================================================\n".p(), rt::va!());
            printf(c"Exception thrown:\n".p(), rt::va!());
            if !location.is_null() {
                let script = <DirectHandle<Script>>::from_handle(location.script());
                let name = DirectHandle::<Object, Handle<Object>>::with_object_object(
                    script.get_name_or_source_url(),
                    self.p(),
                );
                printf(c"at ".p(), rt::va!());
                if is_string(name.deref_object())
                    && cast::<String, Object, _, Tagged<String>>(name.deref_object()).length() > 0
                {
                    cast::<String, Object, _, Tagged<String>>(name.deref_object()).print_on(*stdout.p());
                } else {
                    printf(c"<anonymous>".p(), rt::va!());
                }
                printf(c", line %d\n".p(), rt::va!(script.get_line_number(location.start_pos()).wrapping_add(1)));
            }
            print(exception.deref_object());
            printf(c"Stack Trace:\n".p(), rt::va!());
            self.print_stack(*stdout.p(), PrintStackMode::PrintStackVerbose, AllowAllocation::new(true));
            printf(c"=========================================================\n".p(), rt::va!());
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
        let requires_message = self.is_catchable_by_javascript(exception.deref_object())
            && (self.try_catch_handler().is_null()
                || self.try_catch_handler().is_verbose()
                || self.try_catch_handler().capture_message());
        let rethrowing_message = self.thread_local_top_mut().rethrowing_message != 0;
        self.thread_local_top_mut().m().rethrowing_message = false as u8;
        // Notify debugger of exception.
        if self.is_catchable_by_javascript(exception.deref_object()) {
            let message = DirectHandle::<Object, Handle<Object>>::with_object_object(self.pending_message(), self.p());
            let maybe_exception = self.debug().on_throw(exception, is_stack_overflow);
            if maybe_exception.base.has_value() {
                return *maybe_exception.deref_mut_2();
            }
            // Restore the message in case it was clobbered by debugger.
            self.set_pending_message(message.deref_object());
        }
        // Generate the message if required.
        if requires_message && !rethrowing_message {
            rt::local!(computed_location = MessageLocation::construct());
            // If no location was specified we try to use a computed one instead.
            if location.is_null() && self.compute_location(computed_location) {
                location = computed_location;
            }
            if self.bootstrapper().is_active() {
                // It's not safe to try to make message objects or collect stack traces
                // while the bootstrapper is active since the infrastructure may not have
                // been properly initialized.
                report_bootstrapping_exception(exception, location);
            } else {
                let message_obj = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_message_object(
                    self.create_message_or_abort(exception, location),
                );
                self.set_pending_message(message_obj.deref_object());
            }
        }
        // Set the exception being thrown.
        self.set_exception(exception.deref_object());
        self.propagate_exception_to_external_try_catch(self.top_exception_handler_type(exception.deref_object()));
        if V8_FLAGS.experimental_report_exceptions_from_callbacks.to_value()
            && self.exception_propagation_callback.is_some()
            && !rethrowing_message
            && !self.preprocessing_exception
        {
            // Don't preprocess exceptions that might happen inside
            // |exception_propagation_callback|.
            self.m().preprocessing_exception = true;
            self.notify_exception_propagation_callback();
            self.m().preprocessing_exception = false;
        }
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_heap(self.heap_mut()).exception().base.base.base)
    }

    /// Find the correct handler for the current exception. This also
    /// clears and returns the current exception.
    /// namespace internal
    pub unsafe fn unwind_and_find_handler(&self) -> TaggedObject {
        // TODO(v8:12676): Fix gcmole failures in this function.
        // The topmost_script_having_context value becomes outdated after frames
        // unwinding.
        self.clear_topmost_script_having_context();
        let exception = self.exception();
        let found_handler = move |iter: Ptr<StackFrameIterator>,
                                  context: Tagged<Context>,
                                  instruction_start: usize,
                                  handler_offset: isize,
                                  constant_pool_address: usize,
                                  handler_sp: usize,
                                  handler_fp: usize,
                                  num_frames_above_handler: i32|
              -> TaggedObject {
            // Store information to be consumed by the c_entry.
            self.thread_local_top_mut().m().pending_handler_context = context;
            self.thread_local_top_mut().m().pending_handler_entrypoint =
                instruction_start.wrapping_add(handler_offset as usize);
            self.thread_local_top_mut().m().pending_handler_constant_pool = constant_pool_address;
            self.thread_local_top_mut().m().pending_handler_fp = handler_fp;
            self.thread_local_top_mut().m().pending_handler_sp = handler_sp;
            self.thread_local_top_mut().m().num_frames_above_pending_handler = num_frames_above_handler as usize;
            // If the exception was caught in a different stack, process all
            // intermediate stack switches.
            // This cannot be done during unwinding because the stack switching state
            // must stay consistent with the thread local top (see crbug.com/406053619).
            let mut active_stack = self.isolate_data.active_stack();
            if !active_stack.is_null() {
                let mut parent: Ptr<StackMemory> = Ptr::null();
                let mut suspender = self.isolate_data_mut().active_suspender();
                while active_stack != iter.wasm_stack() {
                    parent = active_stack.jmpbuf().parent;
                    let _cmp = matches!(parent.jmpbuf().state, StackState::Inactive);
                    rt::check!(_cmp, v8_fatal, c"parent->jmpbuf()->state == wasm::JumpBuffer::Inactive");
                    if FlagValues::TRACE_WASM_STACK_SWITCHING.to_value() {
                        printf(c"Switch from stack %d to %d (throw)\n".p(), rt::va!(active_stack.id(), parent.id()));
                    }
                    self.switch_stacks_retired(active_stack, parent, NULL_ADDRESS, NULL_ADDRESS, NULL_ADDRESS);
                    if suspender.has_parent() && parent == suspender.parent().stack() {
                        // Exception escapes the current suspender, unwind to the parent.
                        suspender = suspender.parent();
                        suspender.set_stack(Ptr::null());
                    }
                    self.retire_wasm_stack(active_stack);
                    active_stack = parent;
                }
                if !parent.is_null() {
                    // We switched at least once, update the active continuation.
                    self.isolate_data.set_active_stack(active_stack);
                    self.isolate_data_mut().set_active_suspender(suspender);
                }
            }
            // The unwinder is running on the central stack. If the target frame is in a
            // secondary stack, update the central stack flags and the stack limit.
            let stack_address: usize = if handler_sp != NULL_ADDRESS { handler_sp } else { handler_fp };
            if !self.is_on_central_stack_with_addr(stack_address) {
                self.thread_local_top_mut().m().is_on_central_stack_flag = false as u8;
                iter.wasm_stack().shrink_to(stack_address);
                let limit = iter.wasm_stack().jslimit().raw() as usize;
                self.stack_guard().set_stack_limit_for_stack_switching(limit);
                iter.wasm_stack().clear_stack_switch_info();
            }
            // Return and clear exception. The contract is that:
            // (1) the exception is stored in one place (no duplication), and
            // (2) within generated-code land, that one place is the return register.
            // If/when we unwind back into C++ (returning to the js_entry stub,
            // or to Execution::call_wasm), the returned exception will be sent
            // back to isolate->set_exception(...).
            self.clear_internal_exception();
            exception
        };
        // Special handling of termination exceptions, uncatchable by JavaScript and
        // Wasm code, we unwind the handlers until the top ENTRY handler is found.
        let catchable_by_js = self.is_catchable_by_javascript(exception);
        if !catchable_by_js && !self.context().base.is_null() {
            // Because the array join stack will not pop the elements when throwing the
            // uncatchable terminate exception, we need to clear the array join stack to
            // avoid leaving the stack in an invalid state.
            // See also CycleProtectedArrayJoin.
            self.raw_native_context()
                .set_array_join_stack(ReadOnlyRoots::from_isolate(self.p()).undefined_value().base.base);
        }
        // Compute handler and stack unwinding information by performing a full walk
        // over the stack and dispatching according to the frame type.
        let mut ignore_next_frame = false;
        rt::local!(iter = StackFrameIterator::construct_with_thread_local_top(self.p(), self.thread_local_top_mut()));
        loop {
            'next: {
                if ignore_next_frame {
                    ignore_next_frame = false;
                    // Since we are skipping the next frame, we must manually perform the
                    // unwinding cleanup for it here, as the 'continue' will bypass the
                    // cleanup at the end of the loop body.
                    if iter.frame().is_optimized_js() {
                        self.materialized_object_store.remove(iter.frame().fp());
                    }
                    break 'next;
                }
                let visited_frames = iter.frame().iteration_depth() as i32;
                if iter.frame().type_() == StackFrame::WASM_JSPI {
                    if catchable_by_js
                        && iter.frame().lookup_code().builtin_id() != builtin::JSToWasmStressSwitchStacksAsm
                    {
                        let code = self.builtins().code(builtin::WasmReturnPromiseOnSuspendAsm);
                        rt::local!(table = HandlerTable::construct(code));
                        let instruction_start = code.instruction_start_with_isolate(self.p(), iter.frame().pc());
                        let handler_offset = table.lookup_return(0);
                        return found_handler(
                            iter,
                            <Tagged<Context>>::new(),
                            instruction_start,
                            handler_offset as isize,
                            NULL_ADDRESS,
                            iter.frame().sp(),
                            iter.frame().fp(),
                            visited_frames,
                        );
                    } else {
                        // Just walk across the stack switch here. We only process it once we
                        // have reached the handler.
                        break 'next;
                    }
                }
                // Handler must exist.
                let frame = iter.frame();
                // The debugger implements the "restart frame" feature by throwing a
                // terminate exception. Check and if we need to restart `frame`,
                // jump into the `RestartFrameTrampoline` builtin instead of
                // a catch handler.
                // Optimized frames take a detour via the deoptimizer before also jumping
                // to the `RestartFrameTrampoline` builtin.
                if self.debug().should_restart_frame(frame.id()) {
                    self.cancel_terminate_execution();
                    check!(!catchable_by_js, c"!catchable_by_js");
                    check!(frame.is_javascript(), c"frame->is_javascript()");
                    if frame.is_optimized_js() {
                        let code = frame.lookup_code();
                        // The debugger triggers lazy deopt for the "to-be-restarted" frame
                        // immediately when the CDP event arrives while paused.
                        check!(code.marked_for_deoptimization(), c"code->marked_for_deoptimization()");
                        self.set_deoptimizer_lazy_throw(true);
                        // Jump directly to the optimized frames return, to immediately fall
                        // into the deoptimizer.
                        let mut offset = frame.pc().wrapping_sub(code.instruction_start()) as i32;
                        // Compute the stack pointer from the frame pointer. This ensures that
                        // argument slots on the stack are dropped as returning would.
                        // Note: Needed by the deoptimizer to rematerialize frames.
                        let return_sp = frame
                            .fp()
                            .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
                            .wrapping_sub(code.stack_slots().wrapping_mul(SYSTEM_POINTER_SIZE as u32) as usize);
                        return found_handler(
                            iter,
                            <Tagged<Context>>::new(),
                            code.instruction_start(),
                            offset as isize,
                            code.constant_pool(),
                            return_sp,
                            frame.fp(),
                            visited_frames,
                        );
                    }
                    self.debug().clear_restart_frame();
                    let code = self.builtins().code_handle(builtin::RestartFrameTrampoline).deref();
                    return found_handler(
                        iter,
                        <Tagged<Context>>::new(),
                        code.instruction_start(),
                        0,
                        code.constant_pool(),
                        NULL_ADDRESS,
                        frame.fp(),
                        visited_frames,
                    );
                }
                match frame.type_() {
                    StackFrame::ENTRY | StackFrame::CONSTRUCT_ENTRY => {
                        // For js_entry frames we always have a handler.
                        let handler = frame.top_handler();
                        // Restore the next handler.
                        self.thread_local_top_mut().m().handler = handler.next_address();
                        // Gather information from the handler.
                        let code = frame.lookup_code();
                        rt::local!(table = HandlerTable::construct(code));
                        return found_handler(
                            iter,
                            <Tagged<Context>>::new(),
                            code.instruction_start_with_isolate(self.p(), frame.pc()),
                            table.lookup_return(0) as isize,
                            code.constant_pool(),
                            handler.address().wrapping_add(StackHandlerConstants::SIZE as usize),
                            0,
                            visited_frames,
                        );
                    }
                    StackFrame::C_WASM_ENTRY => {
                        let handler = frame.top_handler();
                        self.thread_local_top_mut().m().handler = handler.next_address();
                        let code = frame.lookup_code();
                        rt::local!(table = HandlerTable::construct(code));
                        let instruction_start = code.instruction_start();
                        let return_offset = frame.pc().wrapping_sub(instruction_start) as i32;
                        let handler_offset = table.lookup_return(return_offset);
                        // Compute the stack pointer from the frame pointer. This ensures that
                        // argument slots on the stack are dropped as returning would.
                        let return_sp = frame
                            .fp()
                            .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
                            .wrapping_sub(code.stack_slots().wrapping_mul(SYSTEM_POINTER_SIZE as u32) as usize);
                        return found_handler(
                            iter,
                            <Tagged<Context>>::new(),
                            instruction_start,
                            handler_offset as isize,
                            code.constant_pool(),
                            return_sp,
                            frame.fp(),
                            visited_frames,
                        );
                    }
                    StackFrame::WASM => 'switch: {
                        if !self.is_catchable_by_wasm(exception) {
                            break 'switch;
                        }
                        let wasm_frame = frame.cast::<WasmFrame>();
                        let wasm_code = get_wasm_code_manager().lookup_code_isolate(self.p(), frame.pc());
                        let mut offset = wasm_frame.lookup_exception_handler_in_table();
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
                        let stack_slots = wasm_code.stack_slots().wrapping_sub(wasm_code.ool_spills());
                        let return_sp = frame
                            .fp()
                            .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
                            .wrapping_sub(stack_slots.wrapping_mul(SYSTEM_POINTER_SIZE) as usize);
                        return found_handler(
                            iter,
                            <Tagged<Context>>::new(),
                            wasm_code.instruction_start(),
                            offset as isize,
                            wasm_code.constant_pool(),
                            return_sp,
                            frame.fp(),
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
                        let opt_frame = frame.cast::<OptimizedJSFrame>();
                        let mut offset = opt_frame.lookup_exception_handler_in_table(Ptr::null(), Ptr::null());
                        if offset < 0 {
                            break 'switch;
                        }
                        // The code might be an optimized code or a turbofanned builtin.
                        let code = frame.lookup_code();
                        // Compute the stack pointer from the frame pointer. This ensures
                        // that argument slots on the stack are dropped as returning would.
                        let return_sp = frame
                            .fp()
                            .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
                            .wrapping_sub(code.stack_slots().wrapping_mul(SYSTEM_POINTER_SIZE as u32) as usize);
                        // TODO(bmeurer): Turbofanned BUILTIN frames appear as TURBOFAN_JS,
                        // but do not have a code kind of TURBOFAN_JS.
                        if code_kind_can_deoptimize(code.kind()) && code.marked_for_deoptimization() {
                            // If the target code is lazy deoptimized, we jump to the original
                            // return address, but we make a note that we are throwing, so
                            // that the deoptimizer can do the right thing.
                            offset = frame.pc().wrapping_sub(code.instruction_start()) as i32;
                            self.set_deoptimizer_lazy_throw(true);
                        }
                        return found_handler(
                            iter,
                            <Tagged<Context>>::new(),
                            code.instruction_start_with_isolate(self.p(), frame.pc()),
                            offset as isize,
                            code.constant_pool(),
                            return_sp,
                            frame.fp(),
                            visited_frames,
                        );
                    }
                    StackFrame::STUB => 'switch: {
                        // Some stubs are able to handle exceptions.
                        if !catchable_by_js {
                            break 'switch;
                        }
                        let stub_frame = frame.cast::<StubFrame>();
                        // The code might be a dynamically generated stub or a turbofanned
                        // embedded builtin.
                        let code = stub_frame.lookup_code();
                        if !code.is_turbofanned() || !code.has_handler_table() {
                            break 'switch;
                        }
                        let mut offset = stub_frame.lookup_exception_handler_in_table();
                        if offset < 0 {
                            break 'switch;
                        }
                        // Compute the stack pointer from the frame pointer. This ensures
                        // that argument slots on the stack are dropped as returning would.
                        let return_sp = frame
                            .fp()
                            .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
                            .wrapping_sub(code.stack_slots().wrapping_mul(SYSTEM_POINTER_SIZE as u32) as usize);
                        return found_handler(
                            iter,
                            <Tagged<Context>>::new(),
                            code.instruction_start_with_isolate(self.p(), frame.pc()),
                            offset as isize,
                            code.constant_pool(),
                            return_sp,
                            frame.fp(),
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
                            js_frame.get_bytecode_array().register_count(),
                        );
                        let mut context_reg: i32 = 0; // Will contain register index holding context.
                        let mut offset = js_frame.lookup_exception_handler_in_table(context_reg.p(), Ptr::null());
                        if offset < 0 {
                            break 'switch;
                        }
                        // Compute the stack pointer from the frame pointer. This ensures that
                        // argument slots on the stack are dropped as returning would.
                        // Note: This is only needed for interpreted frames that have been
                        //       materialized by the deoptimizer. If there is a handler frame
                        //       in between then {frame->sp()} would already be correct.
                        let return_sp = frame
                            .fp()
                            .wrapping_sub(UnoptimizedFrameConstants::FIXED_FRAME_SIZE_FROM_FP as usize)
                            .wrapping_sub(register_slots.wrapping_mul(SYSTEM_POINTER_SIZE) as usize);
                        // Patch the bytecode offset in the interpreted frame to reflect the
                        // position of the exception handler. The special builtin below will
                        // take care of continuing to dispatch at that position. Also restore
                        // the correct context for the handler from the interpreter register.
                        let context = cast::<Context, Object, _, Tagged<Context>>(
                            js_frame.read_interpreter_register(context_reg),
                        );
                        if frame.is_baseline() {
                            let sp_frame = BaselineFrame::cast_mut(js_frame.cast());
                            let code = sp_frame.lookup_code();
                            let pc_offset = sp_frame.get_pc_for_bytecode_offset(offset);
                            // Patch the context register directly on the frame, so that we don't
                            // need to have a context read + write in the baseline code.
                            sp_frame.patch_context(context);
                            return found_handler(
                                iter,
                                <Tagged<Context>>::new(),
                                code.instruction_start(),
                                pc_offset,
                                code.constant_pool(),
                                return_sp,
                                sp_frame.fp(),
                                visited_frames,
                            );
                        } else {
                            InterpretedFrame::cast_mut(js_frame.cast()).patch_bytecode_offset(offset);
                            let code = self.builtins().code_handle(builtin::InterpreterEnterAtBytecode).deref();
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
                                code.instruction_start(),
                                0,
                                code.constant_pool(),
                                return_sp,
                                frame.fp(),
                                visited_frames.wrapping_sub(1),
                            );
                        }
                    }
                    StackFrame::BUILTIN => {
                        // For builtin frames we are guaranteed not to find a handler.
                        if catchable_by_js {
                            check_eq!(
                                -1,
                                BuiltinFrame::cast(frame).lookup_exception_handler_in_table(Ptr::null(), Ptr::null()),
                                c"-1 == BuiltinFrame::cast(frame)->LookupExceptionHandlerInTable( nullptr, nullptr)"
                            );
                        }
                    }
                    StackFrame::INTERNAL => 'switch: {
                        if !catchable_by_js {
                            break 'switch;
                        }
                        let code = frame.gc_safe_lookup_code();
                        if code.builtin_id() == builtin::DeoptimizationEntry_LazyAfterFastCall {
                            // Deoptimization Entry builtin does the exception handling for the
                            // fast API if the fast API caller was marked for deoptimization.
                            // Therefore, even though `frame->fp()` says that we are coming from
                            // the Deoptimization Entry builtin, we have to do the stack unwinding
                            // as if we come from the fast call. The return address of the fast
                            // call is still stored in the isolate, so we can just load it from
                            // there.
                            let fast_call_pc = self.isolate_data_mut().fast_c_call_caller_pc();
                            let result = self.inner_pointer_to_code_cache().get_cache_entry(fast_call_pc).code;
                            check!(!result.arrow_mut().base.is_null(), c"!result->is_null()");
                            let caller_code = *result.value_mut();
                            let caller_offset = caller_code.get_offset_from_instruction_start(self.p(), fast_call_pc);
                            // Check if there is actually an exception handler registered at the
                            // return address of the fast call. If so, then we tell the
                            // deoptimizer of the exception and just return the Deoptimization
                            // Entry. Otherwise we iterate the stack further to find a handler.
                            rt::local!(
                                table = HandlerTable::construct(trusted_cast::<Code, GcSafeCode, _, _>(caller_code))
                            );
                            let handler_offset = table.lookup_return(caller_offset);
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
                            let mut offset = frame.pc().wrapping_sub(code.instruction_start()) as i32;
                            self.set_deoptimizer_lazy_throw(true);
                            return found_handler(
                                iter,
                                <Tagged<Context>>::new(),
                                code.instruction_start_with_isolate(self.p(), frame.pc()),
                                offset as isize,
                                code.constant_pool(),
                                frame.sp(),
                                frame.fp(),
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
                        js_frame.set_exception(exception);
                        // Reconstruct the stack pointer from the frame pointer.
                        let return_sp = js_frame.fp().wrapping_sub(js_frame.get_sp_to_fp_delta() as usize);
                        let code = js_frame.lookup_code();
                        return found_handler(
                            iter,
                            <Tagged<Context>>::new(),
                            code.instruction_start(),
                            0,
                            code.constant_pool(),
                            return_sp,
                            frame.fp(),
                            visited_frames,
                        );
                    }
                    _ => {
                        // All other types can not handle exception.
                    }
                }
                if frame.is_optimized_js() {
                    // Remove per-frame stored materialized objects.
                    self.materialized_object_store.remove(frame.fp());
                    // If there were any materialized objects, the code should be
                    // marked for deopt.
                }
            }
            iter.advance();
        }
    }
}

impl Isolate {
    pub unsafe fn print_current_stack_trace(
        &self,
        out: Ptr<ostream>,
        should_include_frame_callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64) -> bool>,
    ) {
        let mut frames = capture_simple_stack_trace(
            self.p(),
            FixedArray::MAX_LENGTH as i32,
            FrameSkipMode::SKIP_NONE,
            Handle::from_handle(self.factory().undefined_value()),
        );
        frames = CallSiteInfo::expand_deferred_frames(self.p(), frames);
        let frame_count = *Ptr::to(&mut frames.ulength()).value_move() / CallSiteInfoFields::Count as u32;
        for i in 0..frame_count {
            let frame = CallSiteInfo::construct_from_raw_data(self.p(), DirectHandle::from_handle(frames), i as i32);
            let mut include_frame = true;
            if should_include_frame_callback.is_some() {
                let raw_script_name = frame.get_script_name_or_source_url();
                let v8_isolate = self.p().cast::<v8_isolate::Isolate>();
                let script_name_local: Local<v8_primitive::String> = if is_string(raw_script_name) {
                    let script_name = <DirectHandle<String>>::from_handle(Handle_2::with_object(
                        cast::<String, Object, _, Tagged<String>>(raw_script_name),
                        self.p(),
                    ));
                    Utils::to_local_string(script_name)
                } else {
                    v8_primitive::String::empty(v8_isolate)
                };
                include_frame =
                    rt::known(should_include_frame_callback)(v8_isolate.raw(), rt::same_bytes(script_name_local));
            }
            if include_frame {
                let mut serialized_frame = <DirectHandle<String>>::new();
                if serialize_call_site_info_should_throw(self.p(), frame, ShouldThrow::DontThrow)
                    .to_handle(serialized_frame.p())
                {
                    serialized_frame.print_on_ostream(out);
                } else {
                    print_str(out, c"<error>".p());
                }
            } else {
                print_str(out, c"<redacted>".p());
            }
            if i != frame_count - 1 {
                print_i8(out, b'\n' as i8);
            }
        }
    }

    pub unsafe fn get_code_pages(&self) -> Ptr<vector<MemoryRange, allocator<MemoryRange>>> {
        AtomicBaseMemoryRange::load(&self.code_pages, MEMORY_ORDER_ACQUIRE)
    }

    pub unsafe fn set_code_pages(&self, new_code_pages: Ptr<vector<MemoryRange, allocator<MemoryRange>>>) {
        AtomicBaseMemoryRange::store(&self.code_pages, new_code_pages, MEMORY_ORDER_RELEASE);
    }
}

pub unsafe fn walk_promise_tree_internal(
    isolate: Ptr<Isolate>,
    promise: DirectHandle<JSPromise>,
    callback: Ptr<function<*const __policy_storage, *mut PromiseHandler>>,
) -> bool {
    if !matches!(promise.status(), PromiseState::Pending) {
        // If a rejection reaches an exception that isn't pending, it will be
        // treated as caught.
        return true;
    }
    let mut any_caught = false;
    let mut any_uncaught = false;
    let mut current = DirectHandle::<Object, Handle<Object>>::with_object_object(promise.reactions(), isolate);
    while !is_smi_object(current.deref_object()) {
        let reaction = cast::<PromiseReaction, Object, _, DirectHandle<PromiseReaction>>(current);
        let mut promise_or_capability =
            <DirectHandle<HeapObject>>::with_object_heap_object(reaction.promise_or_capability().base, isolate);
        if !is_undefined(promise_or_capability.deref_heap_object()) {
            if !is_js_promise_heap_object(promise_or_capability.deref_heap_object()) {
                promise_or_capability =
                    <DirectHandle<HeapObject>>::from_direct_handle_js_receiver_union(direct_handle_tagged(
                        cast::<PromiseCapability, HeapObject, _, DirectHandle<PromiseCapability>>(
                            promise_or_capability,
                        )
                        .promise(),
                        isolate,
                    ));
            }
            if is_js_promise_heap_object(promise_or_capability.deref_heap_object()) {
                let next_promise = cast::<JSPromise, HeapObject, _, DirectHandle<JSPromise>>(promise_or_capability);
                let mut caught = false;
                let mut reject_handler = <DirectHandle<JSReceiver>>::new();
                if !is_undefined(reaction.reject_handler().base) {
                    reject_handler = direct_handle_tagged::<JSReceiver, _, Handle_2<JSReceiver>>(
                        cast::<JSReceiver, UnionJSProxyJSGeneratorObject, _, Tagged<JSReceiver>>(
                            reaction.reject_handler(),
                        ),
                        isolate,
                    );
                    if !receiver_is_forwarding_handler(isolate, reject_handler)
                        && !is_builtin_forwarding_reject_handler(isolate, reject_handler.deref().base)
                    {
                        caught = true;
                    }
                }
                // Pass each handler to the callback
                let mut async_function = <DirectHandle<JSGeneratorObject>>::new();
                if try_get_async_generator(isolate, reaction).to_handle_direct_handle(async_function.p()) {
                    caught = caught
                        || matches!(predict_exception_from_generator(async_function, isolate), CatchPrediction::CAUGHT);
                    // Look at the async function, not the individual handlers
                    callback.call_2(PromiseHandler { function_info: async_function.function().shared(), async_: true });
                } else {
                    // Not an async function, look at individual handlers
                    if !is_undefined(reaction.fulfill_handler().base) {
                        let mut fulfill_handler = <DirectHandle<JSReceiver>>::with_object(
                            cast::<JSReceiver, UnionJSProxyJSGeneratorObject, _, Tagged<JSReceiver>>(
                                reaction.fulfill_handler(),
                            ),
                            isolate,
                        );
                        if !receiver_is_forwarding_handler(isolate, fulfill_handler) {
                            if is_builtin_function(isolate, fulfill_handler.deref().base, builtin::PromiseThenFinally) {
                                // If this is the finally handler, get the wrapped callback
                                // from the context to use instead
                                let context = <DirectHandle<Context>>::with_object(
                                    cast::<JSFunction, UnionJSProxyJSGeneratorObject, _, Tagged<JSFunction>>(
                                        reaction.fulfill_handler(),
                                    )
                                    .context(),
                                    isolate,
                                );
                                let index = PromiseBuiltins::ON_FINALLY_SLOT as i32;
                                fulfill_handler = direct_handle_tagged::<JSReceiver, _, Handle_2<JSReceiver>>(
                                    cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(context.get_no_cell(index)),
                                    isolate,
                                );
                            }
                            if is_js_function_heap_object(fulfill_handler.deref().base) {
                                callback.call_2(PromiseHandler {
                                    function_info: cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(
                                        fulfill_handler,
                                    )
                                    .shared(),
                                    async_: true,
                                });
                            }
                        }
                    }
                    if caught {
                        // We've already checked that this isn't undefined or
                        // a forwarding handler
                        if is_js_function_heap_object(reject_handler.deref().base) {
                            callback.call_2(PromiseHandler {
                                function_info: cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(
                                    reject_handler,
                                )
                                .shared(),
                                async_: true,
                            });
                        }
                    }
                }
                caught = caught || walk_promise_tree_internal(isolate, next_promise, callback);
                any_caught = any_caught || caught;
                any_uncaught = any_uncaught || !caught;
            }
        } else {
            let mut suspender = <DirectHandle<WasmSuspenderObject>>::new();
            if try_get_wasm_suspender(isolate, reaction.fulfill_handler().base).to_handle(suspender.p()) {
                // If in the future we support Wasm exceptions or ignore listing in
                // Wasm, we will need to iterate through these frames. For now, we
                // only care about the resulting promise.
                let next_promise = <DirectHandle<JSPromise>>::with_object(
                    cast::<JSPromise, Union<JSPromise, Undefined>, _, Tagged<JSPromise>>(suspender.promise()),
                    isolate,
                );
                let mut caught = walk_promise_tree_internal(isolate, next_promise, callback);
                any_caught = any_caught || caught;
                any_uncaught = any_uncaught || !caught;
            }
        }
        current = DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi_union_4(direct_handle_tagged(
            reaction.next(),
            isolate,
        ));
    }
    let mut caught = any_caught && !any_uncaught;
    if !caught {
        // If there is an outer promise, follow that to see if it is caught.
        let key = <DirectHandle<Symbol>>::from_handle(isolate.factory().promise_handled_by_symbol());
        let outer_promise_obj =
            DirectHandle::<Object, Handle<Object>>::from_handle(JSReceiver::get_data_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_promise(promise),
                DirectHandle::from_direct_handle_symbol(key),
                AllowAllocation::new(true),
            ));
        if is_js_promise(outer_promise_obj.deref_object()) {
            return walk_promise_tree_internal(isolate, cast::<JSPromise, Object, _, _>(outer_promise_obj), callback);
        }
    }
    caught
}

/// Requires the iterator to be on a get_named_property instruction
pub unsafe fn get_promise_method(isolate: Ptr<Isolate>, iterator: Ptr<BytecodeArrayIterator>) -> PromiseMethod {
    let object = DirectHandle::<Object, Handle<Object>>::from_handle(iterator.get_constant_for_operand(1, isolate));
    if !is_string(object.deref_object()) {
        return PromiseMethod::Invalid;
    }
    let str_ = cast::<String, Object, _, DirectHandle<String>>(object);
    if str_
        .arrow()
        .arrow()
        .arrow()
        .equals(Tagged::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).then_string()))
    {
        PromiseMethod::Then
    } else if str_.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"catch")) {
        PromiseMethod::Catch
    } else if str_.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"finally")) {
        PromiseMethod::Finally
    } else {
        PromiseMethod::Invalid
    }
}

impl Isolate {
    pub unsafe fn set_abort_on_uncaught_exception_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> bool>,
    ) {
        self.m().abort_on_uncaught_exception_callback = callback;
    }

    pub unsafe fn install_conditional_features(&self, context: DirectHandle<NativeContext>) {
        let global =
            direct_handle_tagged::<JSGlobalObject, _, Handle_2<JSGlobalObject>>(context.global_object(), self.p());
        // If some fuzzer decided to make the global object non-extensible, then
        // we can't install any features (and would CHECK-fail if we tried).
        if !global.map().is_extensible() {
            return;
        }
        let sab_name =
            <DirectHandle<String>>::from_handle_internalized_string(self.factory().shared_array_buffer_string());
        if self.is_shared_array_buffer_constructor_enabled(context) {
            if !JSObject::has_real_named_property(
                self.p(),
                DirectHandle::from_direct_handle_js_global_object(global),
                DirectHandle::from_direct_handle(sab_name),
            )
            .from_maybe(Ptr::to(&mut true))
            {
                JSObject::add_property(
                    self.p(),
                    DirectHandle::from_direct_handle_js_global_object(global),
                    DirectHandle::from_handle_internalized_string(self.factory().shared_array_buffer_string()),
                    DirectHandle::from_handle_js_function(self.shared_array_buffer_fun()),
                    DONT_ENUM,
                );
            }
        }
    }

    pub unsafe fn get_incumbent_context_slow(&self) -> DirectHandle<NativeContext> {
        rt::local!(it = JavaScriptStackFrameIterator::construct(self.p()));
        // 1st candidate: most-recently-entered author function's context
        // if it's newer than the last Context::BackupIncumbentScope entry.
        //
        // NOTE: This code assumes that the stack grows downward. Compare against
        // fp() rather than sp(), because sp() is NULL_ADDRESS on reconstructed
        // Fast C API caller frames whereas fp() is valid and BackupIncumbentScope
        // always resides outside JS frames.
        let top_backup_incumbent: usize = if !self.top_backup_incumbent_scope().is_null() {
            self.top_backup_incumbent_scope().js_stack_comparable_address_private()
        } else {
            0
        };
        if !it.done() && (top_backup_incumbent == 0 || it.frame().fp() < top_backup_incumbent) {
            let context = cast::<Context, Object, _, Tagged<Context>>(it.frame().context());
            // If the topmost_script_having_context is set then it must be correct.
            return <DirectHandle<NativeContext>>::with_object(context.native_context(), self.p());
        }
        // 2nd candidate: the last Context::Scope's incumbent context if any.
        if !self.top_backup_incumbent_scope().is_null() {
            let incumbent_context = self.top_backup_incumbent_scope().backup_incumbent_context;
            return Utils::open_direct_handle_context(incumbent_context.deref());
        }
        // Last candidate: the entered context or microtask context.
        // Given that there is no other author function is running, there must be
        // no cross-context function running, then the incumbent realm must match
        // the entry realm.
        let entered_context = self.p().cast::<v8_isolate::Isolate>().get_entered_or_microtask_context();
        Utils::open_direct_handle_context(entered_context.deref())
    }
}

impl Isolate {
    pub unsafe fn construct(&self, isolate_group: Ptr<IsolateGroup>) {
        self.isolate_data.construct(self.p(), isolate_group);
        self.m().is_shared_space_isolate = false;
        self.m().isolate_group = isolate_group;
        self.heap.construct();
        self.m().read_only_heap = Ptr::null();
        self.m().string_table = unique_ptr::<StringTable, default_delete<StringTable>>::new();
        self.m().string_forwarding_table =
            unique_ptr::<StringForwardingTable, default_delete<StringForwardingTable>>::new();
        self.m().id = ISOLATE_COUNTER.p().fetch_add(1, MEMORY_ORDER_RELAXED);
        self.m().entry_stack =
            AtomicPtr::<Ptr<EntryStackItem>, __cxx_atomic_base_impl<Ptr<EntryStackItem>>>::from_value(Ptr::null());
        self.m().stack_trace_nesting_level = 0;
        self.m().was_locker_ever_used = AtomicBool::from_value(false);
        self.m().incomplete_message = Ptr::null();
        self.m().bootstrapper = Ptr::null();
        self.m().tiering_manager = Ptr::null();
        self.m().compilation_cache = Ptr::null();
        self.m().async_counters = <shared_ptr<Counters>>::new();
        self.break_access.construct();
        self.feedback_vector_access.construct();
        self.internalized_string_access.construct();
        self.full_transition_array_access.construct();
        self.shared_function_info_access.construct();
        self.map_updater_access.construct();
        self.boilerplate_migration_access.construct();
        self.m().v8_file_logger = Ptr::null();
        self.m().load_stub_cache = Ptr::null();
        self.m().store_stub_cache = Ptr::null();
        self.m().define_own_stub_cache = Ptr::null();
        self.m().has_stub_cache = Ptr::null();
        self.m().current_deoptimizer = Ptr::null();
        self.m().deoptimizer_lazy_throw = false;
        self.m().materialized_object_store = Ptr::null();
        self.m().capture_stack_trace_for_uncaught_exceptions = false;
        self.m().stack_trace_for_uncaught_exceptions_frame_limit = 0;
        self.m().stack_trace_for_uncaught_exceptions_options = StackTrace::OVERVIEW;
        self.m().descriptor_lookup_cache = Ptr::null();
        self.m().unicode_cache = Ptr::null();
        let p = rt::operator_new(size_of::<TracingAccountingAllocator>()).cast::<TracingAccountingAllocator>();
        p.construct(self.p());
        self.m().allocator = p.cast();
        self.m().inner_pointer_to_code_cache = Ptr::null();
        self.m().global_handles = Ptr::null();
        self.traced_handles.construct(self.p());
        self.m().eternal_handles = Ptr::null();
        self.m().thread_manager = Ptr::null();
        self.m().bigint_processor = Ptr::null();
        self.m().runtime_state = RuntimeState::new();
        self.m().builtins = Builtins::new(self.p());
        self.m().builtins_effects_analyzer = Ptr::null();
        self.m().setup_delegate = Ptr::null();
        self.m().num_active_deserializers = atomic::<i32, __atomic_base<i32>>::new();
        self.m().regexp_stack = Ptr::null();
        self.m().regexp_indices = vector::<i32, allocator<i32>>::new();
        self.m().active_dynamic_regexp_result_vectors = UnorderedSetI32Ptr::new();
        self.m().date_cache = Ptr::null();
        self.m().random_number_generator = Ptr::null();
        self.m().fuzzer_rng = Ptr::null();
        self.m().release_cpp_heap_callback = None;
        self.m().promise_hook = None;
        self.m().host_import_module_dynamically_callback = None;
        self.m().host_import_module_with_phase_dynamically_callback = None;
        self.m().code_coverage_mode = AtomicCoverageMode::from_value(CoverageMode::BestEffort);
        self.m().battery_saver_mode_enabled = AtomicBool::from_value(false);
        self.m().memory_saver_mode_enabled = AtomicBool::from_value(false);
        self.m().context_slot_not_assigned_is_unreliable = AtomicBool::from_value(false);
        self.m().host_initialize_import_meta_object_callback = None;
        self.m().host_create_shadow_realm_context_callback = None;
        self.m().default_locale = string::new();
        rt::construct_array(
            self.icu_object_cache.p().cast::<ICUObjectCacheEntry>(),
            rt::len(self.icu_object_cache.p()),
            |e_2| *e_2.m() = ICUObjectCacheEntry::new(),
        );
        self.m().serializer_enabled = false;
        self.m().has_fatal_error = false;
        self.m().initialized_from_snapshot = false;
        self.m().is_short_builtin_calls_enabled = false;
        self.m().priority = AtomicIsolatePriority::from_value(IsolatePriority::UserBlocking);
        self.m().owns_shareable_data = true;
        self.m().log_object_relocation = false;
        self.m().code_cage_base = 0;
        self.m().time_millis_at_init = 0.0;
        self.m().debug = Ptr::null();
        let p_2 = rt::operator_new(size_of::<Logger>()).cast::<Logger>();
        *p_2.m() = rt::zeroed!(Logger);
        p_2.construct();
        self.m().logger = p_2;
        self.m().ast_string_constants = Ptr::null();
        self.m().interpreter = Ptr::null();
        self.m().compiler_cache = Ptr::null();
        self.m().compiler_zone = Ptr::null();
        self.m().lazy_compile_dispatcher =
            unique_ptr::<LazyCompileDispatcher, default_delete<LazyCompileDispatcher>>::new();
        self.m().baseline_batch_compiler = Ptr::null();
        self.m().maglev_concurrent_dispatcher = Ptr::null();
        self.m().api_interrupts_queue = QueueFn::new();
        self.m().api_interrupt_depth = 0;
        self.m().string_stream_current_security_token = TaggedObject::new();
        self.m().default_microtask_queue =
            BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::new(SourceLocation::current(source_location {
                __ptr: SOURCE_LOCATION_IMPL_103_VALUE.p(),
            }));
        self.m().microtask_queues = VectorMicrotaskQueue::new();
        self.m().detailed_source_positions_for_profiling = V8_FLAGS.detailed_line_info.to_value();
        self.m().preprocessing_exception = false;
        self.m().optimizing_compile_dispatcher = Ptr::null();
        let p_3 = rt::operator_new(size_of::<PersistentHandlesList>()).cast::<PersistentHandlesList>();
        p_3.construct();
        self.m().persistent_handles_list =
            unique_ptr::<PersistentHandlesList, default_delete<PersistentHandlesList>>::with_ptr(p_3);
        self.m().force_slow_path = false;
        self.m().enable_ro_allocation_for_snapshot = false;
        self.m().initialized = false;
        self.m().jitless = V8_FLAGS.jitless.to_value();
        self.m().next_optimization_id = atomic::<i32, __atomic_base<i32>>::from_value(0);
        self.m().next_unique_sfi_id = atomic::<u32, __atomic_base<u32>>::from_value(0);
        self.m().next_module_async_evaluation_ordinal = SourceTextModule::FIRST_ASYNC_EVALUATION_ORDINAL;
        self.m().before_call_entered_callbacks = VectorFn_4::new();
        self.m().call_completed_callbacks = VectorFn_4::new();
        self.m().use_counter_callback = None;
        self.m().turbo_statistics = <shared_ptr<CompilationStatistics>>::new();
        self.m().maglev_statistics = <shared_ptr<CompilationStatistics>>::new();
        self.m().metrics_recorder = <shared_ptr<Recorder>>::new();
        self.m().last_recorder_context_id = 0;
        self.m().recorder_context_id_map = UnorderedMapContext::new();
        self.m().last_long_task_stats_counter = 0;
        self.m().long_task_stats = LongTaskStats::new();
        self.m().startup_object_cache = vector::<TaggedObject, allocator<TaggedObject>>::new();
        self.m().shared_heap_object_cache = vector::<TaggedObject, allocator<TaggedObject>>::new();
        self.m().builtins_constants_table_builder = Ptr::null();
        self.m().embedded_blob_code = Ptr::null();
        self.m().embedded_blob_code_size = 0;
        self.m().embedded_blob_data = Ptr::null();
        self.m().embedded_blob_data_size = 0;
        self.m().array_buffer_allocator = Ptr::null();
        self.m().array_buffer_allocator_shared = <shared_ptr<ArrayBufferAllocator>>::new();
        self.m().array_buffer_max_size = 0;
        self.m().task_runner = <shared_ptr<TaskRunner>>::new();
        self.futex_wait_list_node.construct();
        let p_4 = rt::operator_new(size_of::<CancelableTaskManager>()).cast::<CancelableTaskManager>();
        p_4.construct();
        self.m().cancelable_task_manager = p_4;
        self.m().console_delegate =
            BasicPersistent::<ConsoleDelegate, StrongPersistentPolicy>::new(SourceLocation::current(source_location {
                __ptr: SOURCE_LOCATION_IMPL_103_VALUE.p(),
            }));
        self.m().async_event_delegate = Ptr::null();
        self.m().promise_hook_flags = 0;
        self.m().current_async_task_id = 0;
        self.m().main_thread_local_isolate = unique_ptr::<LocalIsolate, default_delete<LocalIsolate>>::new();
        self.m().abort_on_uncaught_exception_callback = None;
        self.m().allow_atomics_wait = true;
        self.managed_ptr_destructors_mutex.construct();
        self.m().managed_ptr_destructors_head = Ptr::null();
        self.m().shared_managed_ptr_destructors_head = Ptr::null();
        self.m().elements_deletion_counter = 0;
        self.m().tracing_cpu_profiler =
            unique_ptr::<TracingCpuProfilerImpl, default_delete<TracingCpuProfilerImpl>>::new();
        self.m().embedded_file_writer = Ptr::null();
        self.m().prepare_stack_trace_callback = None;
        self.thread_data_table_mutex.construct();
        self.m().thread_data_table = ThreadDataTable::new();
        self.m().shared_space_isolate = optional_2::<Ptr<Self>>::new();
        self.m().shared_external_pointer_space = Ptr::null();
        self.m().shared_trusted_pointer_space = Ptr::null();
        self.m().global_safepoint_prev_client_isolate = Ptr::null();
        self.m().global_safepoint_next_client_isolate = Ptr::null();
        self.m().code_pages = AtomicPtrMemoryRange::from_value(Ptr::null());
        self.m().code_pages_buffer1 = vector::<MemoryRange, allocator<MemoryRange>>::new();
        self.m().code_pages_buffer2 = vector::<MemoryRange, allocator<MemoryRange>>::new();
        self.code_pages_mutex.construct();
        self.m().stack_size = V8_FLAGS.stack_size.to_value().wrapping_mul(KB) as usize;
        self.wasm_shared_canonical_types_mutex.construct();
        self.m().wasm_code_look_up_cache = Ptr::null();
        self.m().wasm_stacks = VectorStackMemory::new();
        self.m().wasm_orphaned_handle = Ptr::null();
        self.m().stack_pool = StackPool::new();
        self.m().allocate_crash_key_string_callback = function_15_2::new();
        self.m().set_crash_key_string_callback = function_14_2::new();
        self.m().wasm_revec_verifier_for_test = Ptr::null();
        self.m().is_frozen = false;
        self.check_isolate_layout();
        // ThreadManager is initialized early to support locking an isolate
        // before it is entered.
        let p_5 = rt::operator_new(size_of::<ThreadManager>()).cast::<ThreadManager>();
        p_5.construct(self.p());
        self.m().thread_manager = p_5;
        self.handle_scope_data().initialize();
        self.m().exception_behavior = None;
        self.m().oom_behavior = None;
        self.m().oom_callback_data = Ptr::null();
        self.m().event_logger = None;
        self.m().modify_code_gen_callback = None;
        self.m().dynamic_script_callback = None;
        self.m().allow_wasm_code_gen_callback = None;
        self.m().wasm_module_callback = None;
        self.m().deprecated_wasm_module_callback = None;
        self.m().wasm_instance_callback = None;
        self.m().deprecated_wasm_instance_callback = None;
        self.m().sharedarraybuffer_constructor_enabled_callback = None;
        self.m().wasm_streaming_callback = None;
        self.m().wasm_async_resolve_promise_callback = Some(default_wasm_async_resolve_promise_callback_c);
        self.m().wasm_load_source_map_callback = None;
        self.m().wasm_custom_descriptors_enabled_callback = None;
        self.m().is_js_api_wrapper_native_error_callback = None;
        self.m().array_buffer_detach_callback = None;
        self.m().relocatable_top = Ptr::null();
        self.m().string_stream_debug_object_cache = Ptr::null();
        self.m().string_stream_current_security_token = TaggedObject::new();
        self.m().api_external_references = Ptr::null();
        self.m().external_reference_map = Ptr::null();
        self.m().root_index_map = Ptr::null();
        self.m().code_tracer = Ptr::null();
        self.m().promise_reject_callback = None;
        self.m().exception_propagation_callback = None;
        self.m().snapshot_blob = Ptr::null();
        self.m().code_and_metadata_size = 0;
        self.m().bytecode_and_metadata_size = 0;
        self.m().external_script_source_size = 0;
        self.m().num_cpu_profilers = 0;
        self.m().formatting_stack_trace = false;
        self.m().disable_bytecode_flushing = false;
        self.m().last_console_context_id = 0;
        self.m().inspector = Ptr::null();
        self.m().node_observer = Ptr::null();
        self.m().javascript_execution_assert = true;
        self.m().javascript_execution_throws = true;
        self.m().javascript_execution_dump = true;
        self.m().javascript_execution_counter = 0;
        self.m().deoptimization_assert = true;
        self.m().compilation_assert = true;
        self.m().no_exception_assert = true;
        self.m().js_object_modification_assert = true;
        self.m().allow_side_effects_in_interrupt_handler = true;
        self.m().wasm_switch_to_the_central_stack_counter = 0;
        rt::memset_inline(
            self.jsregexp_static_offsets_vector.p().cast::<rt::c_void>(),
            0i32,
            size_of::<i32>() * Self::JS_REGEXP_STATIC_OFFSETS_VECTOR_SIZE as usize,
        );
        rt::memset_inline(
            self.bad_char_shift_table.p().cast::<rt::c_void>(),
            0i32,
            size_of::<i32>() * Self::UC16_ALPHABET_SIZE as usize,
        );
        rt::memset_inline(
            self.good_suffix_shift_table.p().cast::<rt::c_void>(),
            0i32,
            size_of::<i32>() * (Self::BM_MAX_SHIFT + 1) as usize,
        );
        rt::memset_inline(
            self.suffix_table.p().cast::<rt::c_void>(),
            0i32,
            size_of::<i32>() * (Self::BM_MAX_SHIFT + 1) as usize,
        );
        self.initialize_logging_and_counters();
        let p_6 = rt::operator_new(size_of::<Debug>()).cast::<Debug>();
        p_6.construct(self.p());
        self.m().debug = p_6;
        self.initialize_default_embedded_blob();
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
        if Self::current_embedded_blob_code_size() != 0 && !FlagValues::WASM_JITLESS.to_value() {
            let landing_pad = Builtins::EmbeddedEntryOf(builtin::WasmTrapHandlerLandingPad);
            set_landing_pad(landing_pad);
        }
    }
}

impl Isolate {
    pub unsafe fn report_exception_function_callback(
        &self,
        receiver: DirectHandle<JSReceiver>,
        function: DirectHandle<FunctionTemplateInfo>,
        mut exception_context: ExceptionContext,
    ) {
        // Ignore exceptions that we can't extend.
        if !is_js_receiver(self.exception()) {
            return;
        }
        let exception = <DirectHandle<JSReceiver>>::with_object(
            cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(self.exception()),
            self.p(),
        );
        let maybe_message =
            DirectHandle::<Object, Handle<Object>>::with_object_object(self.pending_message(), self.p());
        let property_name = <DirectHandle<String>>::from_handle(if is_undefined(function.class_name().base) {
            Handle_2::<String>::from_handle(self.factory().empty_string())
        } else {
            Handle_2::with_object(
                cast::<String, Union<String, Undefined>, _, Tagged<String>>(function.class_name()),
                self.p(),
            )
        });
        let interface_name = <DirectHandle<String>>::from_handle(if is_undefined(function.interface_name().base) {
            Handle_2::<String>::from_handle(self.factory().empty_string())
        } else {
            Handle_2::with_object(
                cast::<String, Union<String, Undefined>, _, Tagged<String>>(function.interface_name()),
                self.p(),
            )
        });
        if !matches!(exception_context, ExceptionContext::Constructor) {
            exception_context = ExceptionContext::from_raw(function.exception_context());
        }
        {
            let v8_isolate = self.p().cast::<v8_isolate::Isolate>();
            // Ignore any exceptions thrown inside the callback and rethrow the
            // original exception/message.
            rt::object!(try_catch = TryCatch::construct(v8_isolate));
            rt::known(self.exception_propagation_callback)(rt::same_bytes(ExceptionPropagationMessage::new(
                v8_isolate,
                Utils::to_local_js_receiver(exception),
                Utils::to_local_string(interface_name),
                Utils::to_local_string(property_name),
                exception_context,
            )));
            try_catch.reset();
        }
        self.re_throw_with_message(
            TaggedObject::from_tagged_impl(exception.deref().base.base),
            maybe_message.deref_object(),
        );
    }

    pub unsafe fn report_exception_property_callback(
        &self,
        holder: DirectHandle<JSReceiver>,
        name: DirectHandle<Name>,
        exception_context: ExceptionContext,
    ) {
        if !is_js_receiver(self.exception()) {
            return;
        }
        let exception = <DirectHandle<JSReceiver>>::with_object(
            cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(self.exception()),
            self.p(),
        );
        let maybe_message =
            DirectHandle::<Object, Handle<Object>>::with_object_object(self.pending_message(), self.p());
        let mut property_name = <DirectHandle<String>>::new();
        IGNORE_STATIC.p().assign(Ptr::to(&mut Name::to_function_name(self.p(), name).to_handle(property_name.p())));
        let interface_name = JSReceiver::get_constructor_name(self.p(), holder);
        {
            let v8_isolate = self.p().cast::<v8_isolate::Isolate>();
            // Ignore any exceptions thrown inside the callback and rethrow the
            // original exception/message.
            rt::object!(try_catch = TryCatch::construct(v8_isolate));
            rt::known(self.exception_propagation_callback)(rt::same_bytes(ExceptionPropagationMessage::new(
                v8_isolate,
                Utils::to_local_js_receiver(exception),
                Utils::to_local_string(interface_name),
                Utils::to_local_string(property_name),
                exception_context,
            )));
            try_catch.reset();
        }
        self.re_throw_with_message(
            TaggedObject::from_tagged_impl(exception.deref().base.base),
            maybe_message.deref_object(),
        );
    }

    pub unsafe fn set_exception_propagation_callback(
        &self,
        callback: Option<unsafe extern "C" fn(rt::InMemory<[u64; 5]>)>,
    ) {
        self.m().exception_propagation_callback = callback;
    }
}

impl BigIntPlatform {
    #[inline]
    pub unsafe fn allocate(&self, count: usize) -> Ptr<usize> {
        Ptr::new(((*self.allocator.cast::<Ptr<AllocatorVtable>>()).allocate_uninitialized_or_crash)(
            self.allocator.raw(),
            count.wrapping_mul(size_of::<usize>()),
        ) as *mut usize)
    }

    #[inline]
    pub unsafe fn free(&self, ptr: Ptr<usize>) {
        ((*self.allocator.cast::<Ptr<AllocatorVtable>>()).free)(self.allocator.raw(), ptr.raw() as *mut rt::c_void);
    }
}

impl Isolate {
    pub unsafe fn symbol_for(
        &self,
        dictionary_index: RootIndex,
        name: Handle_2<String>,
        private_symbol: bool,
    ) -> DirectHandle<Symbol> {
        let key = <DirectHandle<String>>::from_handle(self.factory().internalize_string_string(name));
        let mut dictionary = cast::<RegisteredSymbolTable, Object, _, Handle_2<RegisteredSymbolTable>>(
            self.root_handle(dictionary_index),
        );
        let entry = dictionary.find_entry::<Self, DirectHandle<String>, { HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::ENTRY_SIZE }, { HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::ELEMENTS_START_INDEX }, { RegisteredSymbolTableShape::MATCH_NEEDS_HOLE_CHECK }, RegisteredSymbolTableShape, RegisteredSymbolTableShape>(self.p(), key);
        let symbol: DirectHandle<Symbol>;
        if entry.is_not_found() {
            symbol = <DirectHandle<Symbol>>::from_handle(if private_symbol {
                self.factory().new_private_symbol(AllocationType::Old)
            } else {
                self.factory().new_symbol(AllocationType::Old)
            });
            symbol.set_description(TaggedUnion::from_tagged(key.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            dictionary = RegisteredSymbolTable::add(self.p(), dictionary, key, symbol);
            match dictionary_index {
                RootIndex::PublicSymbolTable => {
                    symbol.set_is_in_public_symbol_table(true);
                    self.heap_mut().set_public_symbol_table(dictionary.deref());
                }
                RootIndex::ApiSymbolTable => {
                    self.heap_mut().set_api_symbol_table(dictionary.deref());
                }
                RootIndex::ApiPrivateSymbolTable => {
                    self.heap_mut().set_api_private_symbol_table(dictionary.deref());
                }
                _ => {
                    unreachable!();
                }
            }
        } else {
            symbol = <DirectHandle<Symbol>>::with_object(
                cast::<Symbol, Object, _, Tagged<Symbol>>(dictionary.value_at(entry)),
                self.p(),
            );
        }
        symbol
    }

    pub unsafe fn add_before_call_entered_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) {
        let pos = find_fn(
            self.before_call_entered_callbacks.begin_mut(),
            self.before_call_entered_callbacks.end_mut(),
            callback.p(),
        );
        if !eq_wrap_iter_fn(pos, self.before_call_entered_callbacks.end_mut()) {
            return;
        }
        self.before_call_entered_callbacks.push_back_copy(callback);
    }

    pub unsafe fn remove_before_call_entered_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) {
        let pos = find_fn(
            self.before_call_entered_callbacks.begin_mut(),
            self.before_call_entered_callbacks.end_mut(),
            callback.p(),
        );
        if eq_wrap_iter_fn(pos, self.before_call_entered_callbacks.end_mut()) {
            return;
        }
        self.before_call_entered_callbacks.erase_ptr(WrapIterFnPtr::from_ptr(pos));
    }

    pub unsafe fn add_call_completed_callback(&self, callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>) {
        let pos =
            find_fn(self.call_completed_callbacks.begin_mut(), self.call_completed_callbacks.end_mut(), callback.p());
        if !eq_wrap_iter_fn(pos, self.call_completed_callbacks.end_mut()) {
            return;
        }
        self.call_completed_callbacks.push_back_copy(callback);
    }

    pub unsafe fn remove_call_completed_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) {
        let pos =
            find_fn(self.call_completed_callbacks.begin_mut(), self.call_completed_callbacks.end_mut(), callback.p());
        if eq_wrap_iter_fn(pos, self.call_completed_callbacks.end_mut()) {
            return;
        }
        self.call_completed_callbacks.erase_ptr(WrapIterFnPtr::from_ptr(pos));
    }

    pub unsafe fn fire_call_completed_callback_internal(&self, microtask_queue: Ptr<MicrotaskQueue>) {
        let perform_checkpoint = !microtask_queue.is_null()
            && matches!(microtask_queue.microtasks_policy(), MicrotasksPolicy::Auto)
            && !self.is_execution_terminating();
        let isolate = self.p().cast::<v8_isolate::Isolate>();
        if perform_checkpoint {
            microtask_queue.perform_checkpoint(isolate);
        }
        if self.call_completed_callbacks.empty() {
            return;
        }
        // Fire callbacks.  Increase call depth to prevent recursive callbacks.
        rt::object!(suppress = SuppressMicrotaskExecutionScope::construct(isolate, Ptr::null()));
        rt::scoped!(VectorFn_4, callbacks = VectorFn_4::new_copy(self.call_completed_callbacks.p()));
        for callback in rt::each(callbacks.begin_mut().__i, callbacks.end_mut().__i) {
            rt::known(*callback)(self.p().raw() as *mut v8_isolate::Isolate);
        }
    }
}

pub unsafe fn new_rejected_promise(
    isolate: Ptr<Isolate>,
    api_context: Local<v8_context::Context>,
    exception: DirectHandle<Object, Handle<Object>>,
) -> MaybeDirectHandle<JSPromise> {
    let mut resolver = Local::<PromiseResolver>::new();
    if !PromiseResolver::make(api_context).to_local(resolver.p()) {
        return MaybeDirectHandle::<JSPromise>::new();
    }
    if resolver.reject(api_context, Utils::to_local_object(exception)).is_empty() {
        return MaybeDirectHandle::<JSPromise>::new();
    }
    let promise = resolver.get_promise();
    MaybeDirectHandle::from_direct_handle(Utils::open_direct_handle_promise(promise.deref()))
}

impl Isolate {
    pub unsafe fn run_host_import_module_dynamically_callback(
        &self,
        maybe_referrer: MaybeDirectHandle<Script>,
        specifier: Handle<Object>,
        phase: ModuleImportPhase,
        maybe_import_options_argument: MaybeDirectHandle<Object>,
    ) -> MaybeDirectHandle<JSPromise> {
        let api_context = Utils::to_local::<NativeContext, _, v8_context::Context>(self.native_context());
        match phase {
            ModuleImportPhase::Defer | ModuleImportPhase::Evaluation => {
                if self.host_import_module_dynamically_callback.is_none()
                    && self.host_import_module_with_phase_dynamically_callback.is_none()
                {
                    let exception = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(
                        self.factory().new_error_js_function_js_function(
                            DirectHandle::from_handle(self.error_function()),
                            MessageTemplate::Unsupported,
                        ),
                    );
                    return new_rejected_promise(self.p(), api_context, exception);
                }
            }
            ModuleImportPhase::Source => {
                if self.host_import_module_with_phase_dynamically_callback.is_none() {
                    let exception = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(
                        self.factory().new_error_js_function_js_function(
                            DirectHandle::from_handle(self.error_function()),
                            MessageTemplate::Unsupported,
                        ),
                    );
                    return new_rejected_promise(self.p(), api_context, exception);
                }
            }
        }
        let mut specifier_str = <DirectHandle<String>>::new();
        let maybe_specifier =
            MaybeDirectHandle::from_maybe_handle(Object::to_string_object_handle(self.p(), specifier));
        if !maybe_specifier.to_handle(specifier_str.p()) {
            if self.is_execution_terminating() {
                return MaybeDirectHandle::new();
            }
            let exception = DirectHandle::<Object, Handle<Object>>::with_object_object(self.exception(), self.p());
            self.clear_exception();
            return new_rejected_promise(self.p(), api_context, exception);
        }
        let mut promise = Local::<Promise>::new();
        let mut import_attributes_array = <DirectHandle<FixedArray>>::new();
        if !self
            .get_import_attributes_from_argument(maybe_import_options_argument)
            .to_handle(import_attributes_array.p())
        {
            if self.is_execution_terminating() {
                return MaybeDirectHandle::new();
            }
            let exception = DirectHandle::<Object, Handle<Object>>::with_object_object(self.exception(), self.p());
            self.clear_exception();
            return new_rejected_promise(self.p(), api_context, exception);
        }
        let host_defined_options: DirectHandle<FixedArray>;
        let resource_name: DirectHandle<Object, Handle<Object>>;
        if maybe_referrer.is_null() {
            host_defined_options = <DirectHandle<FixedArray>>::from_handle(self.factory().empty_fixed_array());
            resource_name = DirectHandle::<Object, Handle<Object>>::from_handle_null(self.factory().null_value());
        } else {
            let referrer = maybe_referrer.to_handle_checked();
            host_defined_options =
                direct_handle_tagged::<FixedArray, _, Handle_2<FixedArray>>(referrer.host_defined_options(), self.p());
            resource_name = direct_handle_tagged::<Object, _, Handle<Object>>(referrer.name(), self.p());
        }
        match phase {
            ModuleImportPhase::Evaluation => {
                // TODO(42204365): Deprecate host_import_module_dynamically_callback once
                // host_import_module_with_phase_dynamically_callback is stable.
                if self.host_import_module_with_phase_dynamically_callback.is_some() {
                    if !rt::same_bytes::<_, MaybeLocal<Promise>>(rt::known(
                        self.host_import_module_with_phase_dynamically_callback,
                    )(
                        rt::same_bytes(api_context),
                        rt::same_bytes(Local::<Data>::from_local_value(Utils::to_local_object(
                            DirectHandle::from_direct_handle_fixed_array(host_defined_options),
                        ))),
                        rt::same_bytes(Utils::to_local_object(resource_name)),
                        rt::same_bytes(Utils::to_local_string(specifier_str)),
                        phase as i32,
                        rt::same_bytes(to_api_handle::<v8_data::FixedArray>(
                            DirectHandle::from_direct_handle_fixed_array(import_attributes_array),
                        )),
                    ))
                    .to_local(promise.p())
                    {
                        return MaybeDirectHandle::<JSPromise>::new();
                    }
                } else if !rt::same_bytes::<_, MaybeLocal<Promise>>(rt::known(
                    self.host_import_module_dynamically_callback,
                )(
                    rt::same_bytes(api_context),
                    rt::same_bytes(Local::<Data>::from_local_value(Utils::to_local_object(
                        DirectHandle::from_direct_handle_fixed_array(host_defined_options),
                    ))),
                    rt::same_bytes(Utils::to_local_object(resource_name)),
                    rt::same_bytes(Utils::to_local_string(specifier_str)),
                    rt::same_bytes(to_api_handle::<v8_data::FixedArray>(DirectHandle::from_direct_handle_fixed_array(
                        import_attributes_array,
                    ))),
                ))
                .to_local(promise.p())
                {
                    return MaybeDirectHandle::<JSPromise>::new();
                }
            }
            ModuleImportPhase::Defer | ModuleImportPhase::Source => {
                check!(
                    V8_FLAGS.js_source_phase_imports.to_value() || V8_FLAGS.js_defer_import_eval.to_value(),
                    c"v8_flags.js_source_phase_imports || v8_flags.js_defer_import_eval"
                );
                rt::check!(
                    self.host_import_module_with_phase_dynamically_callback.is_some(),
                    v8_fatal,
                    c"(host_import_module_with_phase_dynamically_callback_) != nullptr"
                );
                if !rt::same_bytes::<_, MaybeLocal<Promise>>(rt::known(
                    self.host_import_module_with_phase_dynamically_callback,
                )(
                    rt::same_bytes(api_context),
                    rt::same_bytes(Local::<Data>::from_local_value(Utils::to_local_object(
                        DirectHandle::from_direct_handle_fixed_array(host_defined_options),
                    ))),
                    rt::same_bytes(Utils::to_local_object(resource_name)),
                    rt::same_bytes(Utils::to_local_string(specifier_str)),
                    phase as i32,
                    rt::same_bytes(to_api_handle::<v8_data::FixedArray>(DirectHandle::from_direct_handle_fixed_array(
                        import_attributes_array,
                    ))),
                ))
                .to_local(promise.p())
                {
                    return MaybeDirectHandle::<JSPromise>::new();
                }
            }
        }
        MaybeDirectHandle::from_direct_handle(Utils::open_direct_handle_promise(promise.deref()))
    }

    /// Helper function for run_host_import_module_dynamically_callback.
    /// Unpacks import attributes, if present, from the second argument to dynamic
    /// import() and returns them in a FixedArray, sorted by code point order of
    /// the keys, in the form [key1, value1, key2, value2, ...]. Returns an empty
    /// MaybeHandle if an error was thrown.  In this case, the host callback should
    /// not be called and instead the caller should use the exception to
    /// reject the import() call's Promise.
    pub unsafe fn get_import_attributes_from_argument(
        &self,
        maybe_import_options_argument: MaybeDirectHandle<Object>,
    ) -> MaybeDirectHandle<FixedArray> {
        let mut import_attributes_array = <DirectHandle<FixedArray>>::from_handle(self.factory().empty_fixed_array());
        let mut import_options_argument = DirectHandle::<Object, Handle<Object>>::new();
        if !maybe_import_options_argument.to_handle_direct_handle_ptr(import_options_argument.p())
            || is_undefined_object(import_options_argument.deref_object())
        {
            return MaybeDirectHandle::from_direct_handle(import_attributes_array);
        }
        // The parser shouldn't have allowed the second argument to import() if
        // the flag wasn't enabled.
        if !is_js_receiver(import_options_argument.deref_object()) {
            self.throw(
                TaggedObject::from_tagged_impl(
                    self.factory().new_type_error(MessageTemplate::NonObjectImportArgument).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            return MaybeDirectHandle::new();
        }
        let import_options_argument_receiver =
            cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(import_options_argument);
        let mut import_attributes_object = DirectHandle::<Object, Handle<Object>>::new();
        if V8_FLAGS.harmony_import_attributes.to_value() {
            let with_key = <DirectHandle<Name>>::from_handle_internalized_string(self.factory().with_string());
            if !JSReceiver::get_property(self.p(), import_options_argument_receiver, with_key)
                .to_handle_direct_handle_direct_handle_ptr(import_attributes_object.p())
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
            self.throw(
                TaggedObject::from_tagged_impl(
                    self.factory().new_type_error(MessageTemplate::NonObjectAttributesOption).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            return MaybeDirectHandle::new();
        }
        let import_attributes_object_receiver =
            cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(import_attributes_object);
        let mut attribute_keys = <DirectHandle<FixedArray>>::new();
        if !KeyAccumulator::get_keys_isolate(
            self.p(),
            import_attributes_object_receiver,
            KeyCollectionMode::OwnOnly,
            ENUMERABLE_STRINGS,
            GetKeysConversion::ConvertToString,
            false,
            false,
        )
        .to_handle_direct_handle(attribute_keys.p())
        {
            // This happens if the attributes object is a Proxy whose ownKeys() or
            // getOwnPropertyDescriptor() trap throws.
            return MaybeDirectHandle::new();
        }
        let mut has_non_string_attribute = false;
        // The attributes will be passed to the host in the form: [key1,
        // value1, key2, value2, ...].
        let attribute_entry_size_for_dynamic_import: u32 = 2;
        let attributes_keys_len = *Ptr::to(&mut attribute_keys.ulength()).value_move();
        import_attributes_array = <DirectHandle<FixedArray>>::from_handle(self.factory().new_fixed_array(
            attributes_keys_len.wrapping_mul(attribute_entry_size_for_dynamic_import),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        for i in 0..attributes_keys_len {
            let attribute_key = <DirectHandle<String>>::with_object(
                cast::<String, Object, _, Tagged<String>>(attribute_keys.get(i)),
                self.p(),
            );
            let mut attribute_value = DirectHandle::<Object, Handle<Object>>::new();
            if !Object::get_property_or_element(
                self.p(),
                DirectHandle::from_direct_handle_js_receiver(import_attributes_object_receiver),
                DirectHandle::from_direct_handle(attribute_key),
            )
            .to_handle_direct_handle_direct_handle_ptr(attribute_value.p())
            {
                // This can happen if the property has a getter function that throws
                // an error.
                return MaybeDirectHandle::new();
            }
            if !is_string(attribute_value.deref_object()) {
                has_non_string_attribute = true;
            }
            import_attributes_array.set_value(
                i.wrapping_mul(attribute_entry_size_for_dynamic_import),
                TaggedObject::from_tagged_impl(attribute_key.deref().base.base),
                DEFAULT_MODE,
            );
            import_attributes_array.set_value(
                i.wrapping_mul(attribute_entry_size_for_dynamic_import).wrapping_add(1),
                attribute_value.deref_object(),
                DEFAULT_MODE,
            );
        }
        if has_non_string_attribute {
            self.throw(
                TaggedObject::from_tagged_impl(
                    self.factory().new_type_error(MessageTemplate::NonStringImportAttributeValue).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(import_attributes_array)
    }

    pub unsafe fn set_host_import_module_dynamically_callback(
        &self,
        callback: Option<unsafe extern "C" fn(u64, u64, u64, u64, u64) -> u64>,
    ) {
        self.m().host_import_module_dynamically_callback = callback;
    }

    pub unsafe fn set_host_import_module_with_phase_dynamically_callback(
        &self,
        callback: Option<unsafe extern "C" fn(u64, u64, u64, u64, i32, u64) -> u64>,
    ) {
        self.m().host_import_module_with_phase_dynamically_callback = callback;
    }

    pub unsafe fn run_host_initialize_import_meta_object_callback(
        &self,
        module: DirectHandle<SourceTextModule>,
    ) -> MaybeHandle<JSObject> {
        check!(
            is_the_hole_tagged(module.import_meta(ACQUIRE_LOAD).base),
            c"IsTheHole(module->import_meta(kAcquireLoad))"
        );
        let import_meta = self.factory().new_js_object_with_null_proto();
        if self.host_initialize_import_meta_object_callback.is_some() {
            let api_context = Utils::to_local::<NativeContext, _, v8_context::Context>(self.native_context());
            rt::known(self.host_initialize_import_meta_object_callback)(
                rt::same_bytes(api_context),
                rt::same_bytes(Utils::to_local_module(cast::<Module, SourceTextModule, _, _>(module))),
                rt::same_bytes(Local::cast_2(Utils::to_local::<JSObject, _, v8_object::Object>(import_meta))),
            );
            if self.has_exception() {
                return MaybeHandle::new();
            }
        }
        MaybeHandle::from_handle(import_meta)
    }

    pub unsafe fn set_host_initialize_import_meta_object_callback(
        &self,
        callback: Option<unsafe extern "C" fn(u64, u64, u64)>,
    ) {
        self.m().host_initialize_import_meta_object_callback = callback;
    }

    pub unsafe fn set_host_create_shadow_realm_context_callback(
        &self,
        callback: Option<unsafe extern "C" fn(u64) -> u64>,
    ) {
        self.m().host_create_shadow_realm_context_callback = callback;
    }

    pub unsafe fn run_host_create_shadow_realm_context_callback(&self) -> MaybeDirectHandle<NativeContext> {
        if self.host_create_shadow_realm_context_callback.is_none() {
            let exception = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(
                self.factory().new_error_js_function_js_function(
                    DirectHandle::from_handle(self.error_function()),
                    MessageTemplate::Unsupported,
                ),
            );
            self.throw(exception.deref_object(), Ptr::null(), false);
            return MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
        }
        let api_context = Utils::to_local::<NativeContext, _, v8_context::Context>(self.native_context());
        let mut shadow_realm_context = Local::<v8_context::Context>::new();
        if !rt::same_bytes::<_, MaybeLocal<v8_context::Context>>(rt::known(
            self.host_create_shadow_realm_context_callback,
        )(rt::same_bytes(api_context)))
        .to_local(shadow_realm_context.p())
        {
            return MaybeDirectHandle::<NativeContext>::new();
        }
        let shadow_realm_context_handle = <DirectHandle<Context>>::from_direct_handle_native_context(
            Utils::open_direct_handle_context(shadow_realm_context.deref()),
        );
        shadow_realm_context_handle.set_scope_info(
            Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(self.p()).shadow_realm_scope_info()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle::from_direct_handle(cast::<NativeContext, Context, _, DirectHandle<NativeContext>>(
            shadow_realm_context_handle,
        ))
    }

    pub unsafe fn run_prepare_stack_trace_callback(
        &self,
        context: DirectHandle<NativeContext>,
        error: DirectHandle<JSObject>,
        sites: DirectHandle<JSArray>,
    ) -> MaybeDirectHandle<Object> {
        let api_context = Utils::to_local_native_context(context);
        let mut stack = Local::<Value>::new();
        if !rt::same_bytes::<_, MaybeLocal<Value>>(rt::known(self.prepare_stack_trace_callback)(
            rt::same_bytes(api_context),
            rt::same_bytes(Local::<Value>::from_local_object(Utils::to_local_js_object(error))),
            rt::same_bytes(Utils::to_local_js_array(sites)),
        ))
        .to_local(stack.p())
        {
            return MaybeDirectHandle::<Object>::new();
        }
        MaybeDirectHandle::from_direct_handle_2(Utils::open_direct_handle_data(stack.deref().cast()))
    }

    pub unsafe fn set_prepare_stack_trace_callback(
        &self,
        callback: Option<unsafe extern "C" fn(u64, u64, u64) -> u64>,
    ) {
        self.m().prepare_stack_trace_callback = callback;
    }

    /// Deprecated - to be deleted once embedders migrate to
    /// v8::V8::set_crash_key_callbacks.
    pub unsafe fn set_crash_key_string_callbacks(
        &self,
        allocate_callback: Ptr<function_15_2>,
        set_callback: Ptr<function_14_2>,
    ) {
        self.allocate_crash_key_string_callback.assign(allocate_callback);
        self.set_crash_key_string_callback.assign(set_callback);
    }

    pub unsafe fn set_release_cpp_heap_callback(&self, callback: Option<unsafe extern "C" fn(u64)>) {
        self.m().release_cpp_heap_callback = callback;
    }

    pub unsafe fn set_promise_hook(&self, hook: Option<unsafe extern "C" fn(i32, u64, u64)>) {
        self.m().promise_hook = hook;
        self.promise_hook_state_updated();
    }

    pub unsafe fn set_promise_reject_callback(&self, callback: Option<unsafe extern "C" fn(rt::InMemory<[u64; 3]>)>) {
        self.m().promise_reject_callback = callback;
    }

    pub unsafe fn report_promise_reject(
        &self,
        promise: DirectHandle<JSPromise>,
        value: DirectHandle<Object, Handle<Object>>,
        event: PromiseRejectEvent,
    ) {
        if self.promise_reject_callback.is_none() {
            return;
        }
        rt::known(self.promise_reject_callback)(rt::same_bytes(PromiseRejectMessage::new(
            Utils::to_local_js_promise(promise),
            event,
            Utils::to_local_object(value),
        )));
    }

    pub unsafe fn set_use_counter_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u32)>,
    ) {
        self.m().use_counter_callback = callback;
    }

    /// Heap::detached_contexts tracks detached contexts as pairs
    /// (the context, number of GC since the context was detached).
    pub unsafe fn add_detached_context(&self, context: DirectHandle<Context>) {
        let _scope = rt::scoped(HandleScope::new(self.p()));
        let mut detached_contexts = self.factory().detached_contexts();
        detached_contexts = WeakArrayList::add_to_end_with_value2(
            self.p(),
            detached_contexts,
            MaybeObjectDirectHandle::weak(DirectHandle::<Object, Handle<Object>>::from_direct_handle_context(context)),
            Smi::zero(),
        );
        self.heap_mut().set_detached_contexts(detached_contexts.deref());
    }
}

impl Isolate {
    pub unsafe fn print_with_timestamp(&self, format: Ptr<i8>, va_: rt::Varargs) {
        let _guard = rt::scoped(MutexGuard::new(PRINT_WITH_TIMESTAMP_MUTEX.p().pointer::<8>()));
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(arguments.p().cast::<rt::VaList>(), va_);
        vsnprintf(
            OUTPUT_BUFFER.p().raw() as *mut i8,
            BUFFER_SIZE,
            format.raw(),
            arguments.p().raw() as *mut __va_list_tag,
        );
        OS::print(
            c"[%d:%p:%d] %8.0f ms: %s".p(),
            rt::va!(
                OS::get_current_process_id(),
                self.p().cast::<rt::c_void>(),
                self.id(),
                self.time_millis_since_init(),
                OUTPUT_BUFFER.p().cast::<i8>()
            ),
        );
    }
}

pub unsafe fn get_string_from_locales(
    ret: Ptr<string>,
    isolate: Ptr<Isolate>,
    locales: DirectHandle<Object, Handle<Object>>,
) {
    if is_undefined_object(locales.deref_object()) {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    *ret.m() = {
        string::with_value(
            rt::scoped(cast::<String, Object, _, Tagged<String>>(locales.deref_object()).to_c_string(Ptr::null()))
                .0
                .get(),
            rt::zeroed!(allocator<i8>),
        )
    };
}

pub unsafe fn string_equals_locales(
    isolate: Ptr<Isolate>,
    str_: Ptr<string>,
    locales: DirectHandle<Object, Handle<Object>>,
) -> bool {
    if is_undefined_object(locales.deref_object()) {
        return str_.empty();
    }
    cast::<String, Object, _, DirectHandle<String>>(locales)
        .is_equal_to::<{ EqualityType::WholeString as i32 }, _>(vector_of_with_size(str_.c_str(), str_.length()))
}

impl SaveContext {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().context = Handle_2::<Context>::new();
        self.m().topmost_script_having_context = Handle_2::<Context>::new();
        if !isolate.context().base.is_null() {
            self.m().context = Handle_2::with_object(isolate.context(), isolate);
        }
        if !isolate.topmost_script_having_context().base.is_null() {
            self.m().topmost_script_having_context =
                Handle_2::with_object(isolate.topmost_script_having_context(), isolate);
        }
    }

    pub unsafe fn destroy(&self) {
        self.isolate.set_context(if self.context.base.is_null() {
            <Tagged<Context>>::new()
        } else {
            self.context.deref()
        });
        self.isolate.set_topmost_script_having_context(if self.topmost_script_having_context.base.is_null() {
            <Tagged<Context>>::new()
        } else {
            self.topmost_script_having_context.deref()
        });
    }
}

impl SaveAndSwitchContext {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, new_context: Tagged<Context>) {
        SaveContext::construct(self, isolate);
        isolate.set_context(new_context);
    }
}

impl Isolate {
    pub unsafe fn get_or_register_recorder_context_id(
        &self,
        context: DirectHandle<NativeContext>,
    ) -> RecorderContextId {
        if self.serializer_enabled {
            return RecorderContextId::empty();
        }
        let id = context.recorder_context_id();
        if is_null_or_undefined(id) {
            let _cmp = cmp_lt_impl(self.last_recorder_context_id, Smi::MAX_VALUE);
            rt::check!(_cmp, v8_fatal, c"last_recorder_context_id_ < i::Smi::kMaxValue");
            context.set_recorder_context_id(TaggedObject::from_tagged_impl(
                Smi::from_intptr({
                    self.m().last_recorder_context_id = self.last_recorder_context_id.wrapping_add(1);
                    self.last_recorder_context_id
                } as isize)
                .base,
            ));
            let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(self.p().cast()));
            let result = self.recorder_context_id_map.emplace_piecewise_construct_t(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(self.last_recorder_context_id.p())),
                Ptr::to(&mut forward_as_tuple_with_2_args_2::<Ptr<v8_isolate::Isolate>, _>(
                    Ptr::to(&mut self.p().cast()),
                    Ptr::to(&mut to_api_handle::<v8_context::Context>(
                        DirectHandle::from_direct_handle_native_context(context),
                    )),
                )),
            );
            result.first.second.set_weak_with_parameter_void(
                Ptr::new(self.last_recorder_context_id as *mut rt::c_void),
                Some(Self::remove_context_id_callback_c),
                WeakCallbackType::Parameter,
            );
            RecorderContextId::with_id(self.last_recorder_context_id)
        } else {
            RecorderContextId::with_id(Smi::to_int(id) as usize)
        }
    }

    pub unsafe fn get_context_from_recorder_context_id(
        &self,
        id: RecorderContextId,
    ) -> MaybeLocal<v8_context::Context> {
        let result = self.recorder_context_id_map.find_mut_3(id.id.p());
        if unordered_map::eq(result, self.recorder_context_id_map.end_mut()) || result.second.is_empty() {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(result.second.get(self.p().cast()))
    }

    pub unsafe fn remove_context_id_callback(data: Ptr<WeakCallbackInfoVoid>) {
        let isolate = data.get_isolate().cast::<Self>();
        let context_id = data.get_parameter().raw() as usize;
        isolate.recorder_context_id_map.erase_value_2(context_id.p());
    }
}

pub unsafe fn default_wasm_async_resolve_promise_callback(
    isolate: Ptr<v8_isolate::Isolate>,
    context: Local<v8_context::Context>,
    resolver: Local<PromiseResolver>,
    result: Local<Value>,
    success: WasmAsyncSuccess,
) {
    rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
    let ret_: Maybe<bool> = if matches!(success, WasmAsyncSuccess::Success) {
        resolver.resolve(context, result)
    } else {
        resolver.reject(context, result)
    };
    // It's guaranteed that no exceptions will be thrown by these
    // operations, but execution might be terminating.
    check!(
        (if ret_.is_just() { ret_.from_just() } else { isolate.is_execution_terminating() }),
        c"ret.IsJust() ? ret.FromJust() : isolate->IsExecutionTerminating()"
    );
}
