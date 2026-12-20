// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/module-compiler.cc, src/wasm/module-compiler.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::fast::scope;
use crate::include::{v8_context, v8_inspector, v8_isolate};
use crate::include::v8_callbacks::CrashKeySize;
use crate::include::v8_context::BackupIncumbentScope;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_metrics::{RecorderContextId, WasmModuleCompiled, WasmModuleDecoded};
use crate::include::v8_platform::{
    JobDelegate, JobDelegateVtable, JobHandle, JobHandleVtable, JobTask, Platform, Task, TaskPriority, TaskRunner,
    TaskVtable,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::find_ptr___wrap_iter_6;
use crate::lib::array::array;
use crate::lib::atomic::{
    AtomicBaseBool, AtomicBaseI32, AtomicBasePerThreadSynchState, AtomicBaseTrue, AtomicBaseUsize,
    AtomicBaseValidateFunctionsStreamingJobDataUnit, AtomicBaseWasmDetectedFeatures, AtomicI32, AtomicPtr, AtomicUsize,
    MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, MEMORY_ORDER_SEQ_CST, atomic,
};
use crate::lib::compare::{CmpUnspecifiedParam, ge};
use crate::lib::initializer_list::{InitializerListCompilationEvent, initializer_list};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::{MapCompilationPriority, __map_const_iterator, ne_tree_const_iterator};
use crate::lib::memory::{
    UniquePtrAsyncCompileJob, UniquePtrAsyncStreamingProcessor, UniquePtrBackgroundCompileJob,
    UniquePtrBoolAtomicArray, UniquePtrCompilationEventCallback, UniquePtrCompilationState,
    UniquePtrCompilationStateCallback, UniquePtrCompilationUnitBuilder, UniquePtrCompileStep, UniquePtrCompileTask_3,
    UniquePtrJobHandle, UniquePtrJobTask, UniquePtrProfileInformation, UniquePtrQueueImpl, UniquePtrStreamingDecoder,
    UniquePtrStreamingProcessor, UniquePtrTask, UniquePtrTriggerCodeCachingAfterTimeoutTask,
    UniquePtrValidateFunctionsStreamingJob, allocator, default_delete, eq_shared_ptr, eq_x, make_unique,
    make_unique_with_args_2, shared_ptr, weak_ptr,
};
use crate::lib::optional::{
    OptionalMoveBaseCompilationEnv, OptionalMoveBaseCompileLazyTimingScope, OptionalMoveBaseWasmModuleDecoded,
    OptionalMutexGuard, OptionalStorageBaseWasmModuleDecoded, optional, optional_2,
};
use crate::lib::queue::{PriorityQueueBigUnit, PriorityQueueNonblockingPriorityUnit};
use crate::lib::set::SetI32Allocator;
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_156_VALUE, SOURCE_LOCATION_IMPL_268_VALUE, SOURCE_LOCATION_IMPL_293_VALUE,
    SOURCE_LOCATION_IMPL_326_VALUE, SOURCE_LOCATION_IMPL_397_VALUE, SOURCE_LOCATION_IMPL_438_VALUE,
    SOURCE_LOCATION_IMPL_775_VALUE, SOURCE_LOCATION_IMPL_838_VALUE, source_location,
};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, add_str, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{
    TreeConstIteratorI32, TreeConstIteratorU32ValueTypeCompilationPriority, TreeNodeCompilationPriority, __tree_node_2,
};
use crate::lib::tuple::{TupleBoolNativeModule, TupleBoolRef, tie};
use crate::lib::unordered_map::{UnorderedMapFunctionTypeFeedback, eq};
use crate::lib::utility::{PairCompilationPhase, make_pair, make_pair_move_i8, pair};
use crate::lib::vector::{
    VectorCompilationEventCallback, VectorQueueImpl, VectorUnpublishedWasmCode, VectorWasmCodePtrAllocator,
    VectorWasmCompilationResult, VectorWasmCompilationUnit, VectorWasmFunction, VectorWasmGlobal, VectorWasmImport,
    VectorWellKnownImport,
};
use crate::opaque::{HeapObjectSizeTag, ValidationFlagTag};
use crate::src::api::api;
use crate::src::api::api::Utils;
use crate::src::base::address_region::New;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_4, BitFieldExecutionTier0, BitFieldExecutionTier2,
    BitFieldExecutionTier4,
};
use crate::src::base::bits::{is_power_of_two_i32, is_power_of_two_usize};
use crate::src::base::container_utils::Call;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::hashing::Hasher;
use crate::src::base::lazy_instance::LazyInstanceImplMutex;
use crate::src::base::logging::{
    UNIMPLEMENTED_CODE_MESSAGE, check, cmp_eq_impl_usize, fatal_no_security_impact, unreachable, v8_fatal,
};
use crate::src::base::macros::{Use, use_, use_2};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{ConstVector, Vector, static_one_byte_vector, vector_of, vector_of_with_size};
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{AllocationType, MAX_INT, WasmCodePointer};
use crate::src::copies::base::logging::{cmp_le_impl_u32_2, cmp_lt_impl_lhs_u32_2};
use crate::src::copies::lib::algorithm::remove_if_compilation_event_callback;
use crate::src::copies::lib::memory::{
    make_unique_async_streaming_processor, make_unique_background_compile_job, make_unique_compile_task,
    make_unique_queue_impl, make_unique_usize_bool,
};
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::{Isolate, SaveAndSwitchContext};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::V8;
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, Histogram, StatsCounter, TimedHistogram};
use crate::src::logging::metrics::Recorder;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{is_fixed_array, is_wasm_func_ref};
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::script::Script;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::tasks::cancelable_task::{CancelableTask, CancelableTaskManager};
use crate::src::tasks::operations_barrier::{OperationsBarrier, OperationsBarrierToken};
use crate::src::utils::utils::print_f;
use crate::src::wasm::module_decoder;
use crate::src::wasm::canonical_types::TypeCanonicalizer;
use crate::src::wasm::compilation_environment::{
    CompilationEnv, CompilationEvent, CompilationEventCallback, CompilationEventCallbackVtable, CompilationState,
    ReleaseAfterFinalEvent, WireBytesStorage,
};
use crate::src::wasm::function_body_decoder::{FunctionBody, validate_function_body};
use crate::src::wasm::function_compiler::{ALREADY_VALIDATED, MUST_VALIDATE, WasmCompilationResult, WasmCompilationUnit};
use crate::src::wasm::module_decoder::{
    DecodingMethod, ModuleDecoder, decode_wasm_module, decode_wasm_module_delayed_counter_updates,
};
use crate::src::wasm::module_instantiate::{ImportCallKind, Suspend};
use crate::src::wasm::pgo::{ProfileInformation, load_profile_from_file};
use crate::src::wasm::std_object_sizes::content_size;
use crate::src::wasm::streaming_decoder::{StreamingDecoder, StreamingProcessor};
use crate::src::wasm::value_type::{CanonicalSig, generic_kind};
use crate::src::wasm::wasm_code_manager::{
    NativeModule, RemoveFilter, UnpublishedWasmCode, WasmCode, WasmCodeManager, WasmCodeRefScope,
};
use crate::src::wasm::wasm_code_pointer_table::{WasmCodePointerTable, get_process_wide_wasm_code_pointer_table};
use crate::src::wasm::wasm_constants::{
    EXTERNAL_EXACT_FUNCTION, EXTERNAL_FUNCTION, EXTERNAL_GLOBAL, MAX_POLYMORPHISM,
    OPTIMIZATION_PRIORITY_EXECUTED_ONCE_SENTINEL, OPTIMIZATION_PRIORITY_NOT_SPECIFIED_SENTINEL, SectionCode,
    UNKNOWN_SECTION_CODE,
};
use crate::src::wasm::wasm_engine::{
    CompilationResultResolver, CompilationResultResolverVtable, WasmEngine, get_wasm_engine,
    get_wasm_import_wrapper_cache,
};
use crate::src::wasm::wasm_features::{
    CompileTimeImport, CompileTimeImports, WasmDetectedFeature, WasmDetectedFeatures, WasmEnabledFeatures,
};
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
use crate::src::wasm::wasm_module::{
    CallSiteFeedback, CompilationPriority, FunctionTypeFeedback, ModuleWireBytes, PolymorphicCase, TruncatedUserString,
    WasmDebugSymbols, WasmDebugSymbolsType, WasmModule, WireBytesRef, declared_function_index,
};
use crate::src::wasm::wasm_objects::{
    FeedbackConstants, WasmFuncRef, WasmInternalFunction, WasmModuleObject, WasmTrustedInstanceData,
};
use crate::src::wasm::wasm_result::{ErrorThrower, Result, WasmError};
use crate::src::wasm::wasm_serialization::deserialize_native_module;
use crate::src::wasm::wasm_tier::{DebugState, ExecutionTier, ForDebugging};
use crate::src::wasm::wasm_wrapper_cache::{WasmWrapperCache, WasmWrapperHandle};
use crate::src::wasm::well_known_imports::{WellKnownImport, WellKnownImportsList};
use crate::src::zone::zone::Zone;
use rt::offset_of;

/// Encapsulates all the state and steps of an asynchronous compilation.
/// An asynchronous compile job consists of a number of tasks that are executed
/// as foreground and background tasks. Any phase that touches the V8 heap or
/// allocates on the V8 heap (e.g. creating the module object) must be a
/// foreground task. All other tasks (e.g. decoding and validating, the majority
/// of the work of compilation) can be background tasks.
///
/// An AsyncCompileJob can be used in two ways:
/// 1. Non-streaming: The entire wire bytes are available upfront.
///    {start_async_decoding} is called to start the process.
/// 2. Streaming: Bytes arrive in chunks. {CreateStreamingDecoder} is called to
///    get a {StreamingDecoder} which is then used by the embedder to push bytes.
///    In this case, the {AsyncCompileJob} is driven by the {StreamingDecoder},
///    and the job's lifetime is tied to the completion or abortion of the
///    stream.
///
/// TODO(wasm): factor out common parts of this with the synchronous pipeline.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJob {
    /// `isolate_specific_info` is initialized lazily, potentially after
    /// registering the `AsyncCompileJob` with the `WasmEngine`. In order to avoid
    /// data races, any thread which has not read or written the field before
    /// should read the `has_isolate_specific_info` field first (with acquire
    /// semantics).
    pub has_isolate_specific_info: atomic<bool, AtomicBaseBool>,
    pub isolate_specific_info: IsolateSpecificInfo,
    pub api_method_name: *const i8,
    pub enabled_features: WasmEnabledFeatures,
    pub detected_features: WasmDetectedFeatures,
    pub compile_imports: CompileTimeImports,
    pub start_time: TimeTicks,
    pub compilation_finished_time: TimeTicks,
    /// Copy of the module wire bytes, moved into the {new_native_module} on its
    /// creation.
    pub bytes_copy: UniqueArray<u8, *const u8>,
    /// Reference to the wire bytes (held in {bytes_copy} or as part of
    /// {new_native_module}).
    pub wire_bytes: ModuleWireBytes,
    pub resolver: shared_ptr<CompilationResultResolver>,
    /// The {NativeModule} which was created for this async compilation.
    /// This is only set once, and stays alive as long as this job stays alive.
    /// Note that the finally used module can be different, if we find a module in
    /// the cache.
    pub new_native_module: shared_ptr<NativeModule>,
    /// Outstanding counter updates / metrics events, to be published when
    /// finishing (in a foreground task).
    pub delayed_counters: DelayedCounterUpdates,
    pub decoding_metrics_event: optional_2<WasmModuleDecoded, OptionalMoveBaseWasmModuleDecoded>,
    pub step: UniquePtrCompileStep,
    pub background_task_manager: CancelableTaskManager,
    /// For async compilation the AsyncCompileJob is the only finisher. For
    /// streaming compilation also the AsyncStreamingProcessor has to finish before
    /// compilation can be finished.
    pub outstanding_finishers: AtomicI32,
    /// A reference to a pending foreground task, or {nullptr} if none is pending.
    pub pending_foreground_task: *mut AsyncCompileJobCompileTask,
    /// The AsyncCompileJob owns the StreamingDecoder because the StreamingDecoder
    /// contains data which is needed by the AsyncCompileJob for streaming
    /// compilation. The AsyncCompileJob does not actively use the
    /// StreamingDecoder.
    pub stream: shared_ptr<StreamingDecoder>,
    /// The compilation id to identify trace events linked to this compilation.
    pub compilation_id: i32,
    pub prepared_for_removal: bool,
}

/// Some information is only provided late (after assigning an isolate). Store
/// that in a separate late-initialized field to avoid accidentally using a
/// field too early.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateSpecificInfo {
    pub isolate: *mut Isolate,
    pub native_context: Handle<NativeContext>,
    /// TODO(clemensb): Move this out into the resolver.
    pub incumbent_context: Handle<NativeContext>,
    pub context_id: RecorderContextId,
    pub foreground_task_runner: shared_ptr<TaskRunner>,
}

impl rt::Destroy for IsolateSpecificInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateSpecificInfo) { IsolateSpecificInfo::destroy(this) }
}

impl AsyncCompileJob {
    /// Return the isolate that this AsyncCompileJob belongs to, or `nullptr` if
    /// this is not associated to any isolate (yet).
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate {
        if !AtomicBaseBool::load(&raw const (*this).has_isolate_specific_info.base, MEMORY_ORDER_ACQUIRE) {
            return std::ptr::null_mut::<Isolate>();
        }
        (*this).isolate_specific_info.isolate
    }

    /// Return the context that this AsyncCompileJob belongs to, or an empty handle
    /// if this is not associated to any isolate and context (yet).
    #[inline]
    pub unsafe fn context(this: *const Self) -> MaybeDirectHandle<NativeContext> {
        if !AtomicBaseBool::load(&raw const (*this).has_isolate_specific_info.base, MEMORY_ORDER_ACQUIRE) {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_handle::<NativeContext>((*this).isolate_specific_info.native_context)
    }

    /// Decrements the number of outstanding finishers. The last caller of this
    /// function should finish the asynchronous compilation, see the comment on
    /// {outstanding_finishers}.
    #[inline]
    pub unsafe fn decrement_and_check_finisher_count(this: *mut Self) -> bool {
        AtomicBaseTrue::<i32>::fetch_sub(&raw mut (*this).outstanding_finishers.base, 1, MEMORY_ORDER_SEQ_CST) == 1
    }
}

impl IsolateSpecificInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            isolate: std::ptr::null_mut::<Isolate>(),
            native_context: Handle::<NativeContext>::new(),
            incumbent_context: Handle::<NativeContext>::new(),
            context_id: RecorderContextId::new(),
            foreground_task_runner: <shared_ptr<TaskRunner>>::new(),
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).isolate = (*p1).isolate;
        (*this).native_context = (*p1).native_context;
        (*this).incumbent_context = (*p1).incumbent_context;
        (*this).context_id = (*p1).context_id;
        <shared_ptr<TaskRunner>>::assign_move(
            &raw mut (*this).foreground_task_runner,
            &raw mut (*p1).foreground_task_runner,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<TaskRunner>>::destroy(&raw mut (*this).foreground_task_runner);
    }
}

/// The main purpose of this class is to copy the feedback vectors that live in
/// `FixedArray`s on the JavaScript heap to a C++ datastructure on the `module`
/// that is accessible to the background compilation threads.
/// While we are at it, we also do some light processing here, e.g., mapping the
/// feedback to functions, identified by their function index, and filtering out
/// feedback for calls to imported functions (which we currently don't inline).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitiveTypeFeedbackProcessor {
    pub no_gc_scope: PerThreadAssertScopeEmpty<false>,
    pub isolate: *mut Isolate,
    pub instance_data: Tagged<WasmTrustedInstanceData>,
    pub module: *const WasmModule,
    /// TODO(jkummerow): Check if it makes a difference to apply any updates
    /// as a single batch at the end.
    pub mutex_guard: LockGuard<Mutex>,
    pub feedback_for_function: *mut UnorderedMapFunctionTypeFeedback,
    pub queue: SetI32Allocator,
}

impl TransitiveTypeFeedbackProcessor {
    #[inline]
    pub unsafe fn process(
        isolate: *mut Isolate,
        trusted_instance_data: Tagged<WasmTrustedInstanceData>,
        func_index: i32,
    ) {
        rt::object!(ttfp = Self::construct(isolate, trusted_instance_data));
        SetI32Allocator::insert_4(&raw mut (*ttfp).queue, &raw const func_index);
        Self::process_queue(ttfp);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SetI32Allocator::destroy_2(&raw mut (*this).queue);
        LockGuard::<Mutex>::destroy(&raw mut (*this).mutex_guard);
    }

    #[inline]
    pub unsafe fn process_queue(this: *mut Self) {
        while !SetI32Allocator::empty(&raw const (*this).queue) {
            let next = SetI32Allocator::cbegin::<__tree_node_2<i32>>(&raw const (*this).queue);
            Self::process_function(this, *TreeConstIteratorI32::deref::<i32>(&raw const next));
            SetI32Allocator::erase::<__tree_node_2<i32>, allocator<__tree_node_2<i32>>>(&raw mut (*this).queue, next);
        }
    }

    #[inline]
    pub unsafe fn enqueue_callees(this: *mut Self, feedback: Vector<CallSiteFeedback>) {
        for csf in rt::each(feedback.begin(), feedback.end()) {
            let mut j: i32 = 0;
            while j < CallSiteFeedback::num_cases(csf) {
                'next: {
                    let func = CallSiteFeedback::function_index(csf, j);
                    // Don't spend time on calls that have never been executed.
                    if CallSiteFeedback::call_count(csf, j) == 0 {
                        break 'next;
                    }
                    // Don't recompute feedback that has already been processed.
                    let existing =
                        UnorderedMapFunctionTypeFeedback::find_u32((*this).feedback_for_function, &(func as u32));
                    if !eq::<u32, FunctionTypeFeedback>(
                        existing,
                        UnorderedMapFunctionTypeFeedback::end((*this).feedback_for_function),
                    ) && !<UniqueArray<CallSiteFeedback>>::empty(
                        &raw const (*existing.arrow()).second.feedback_vector,
                    ) {
                        if !(*existing.arrow()).second.needs_reprocessing_after_deopt() {
                            break 'next;
                        }
                        (*existing.arrow()).second.set_needs_reprocessing_after_deopt(false);
                    }
                    SetI32Allocator::insert_4(&raw mut (*this).queue, &raw const func);
                }
                j += 1;
            }
        }
    }
}

impl rt::Destroy for TransitiveTypeFeedbackProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut TransitiveTypeFeedbackProcessor) { TransitiveTypeFeedbackProcessor::destroy(this) }
}

macro_rules! trace_compile {
    ($a:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_WASM_COMPILER.to_bool() {
            crate::src::utils::utils::print_f($a, rt::va!());
        }
    };
}
pub(crate) use trace_compile;

macro_rules! trace_streaming {
    ($a:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_WASM_STREAMING.to_bool() {
            crate::src::utils::utils::print_f($a, rt::va!());
        }
    };
}
pub(crate) use trace_streaming;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileScope {
    /// Keep the native module alive while in this scope.
    pub native_module: shared_ptr<NativeModule>,
}

impl BackgroundCompileScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <shared_ptr<NativeModule>>::destroy(&raw mut (*this).native_module); }

    #[inline]
    pub unsafe fn new(mut native_module: weak_ptr<NativeModule>) -> Self {
        let _native_module = rt::guard(&raw mut native_module);
        Self { native_module: weak_ptr::<NativeModule>::lock(&raw const native_module) }
    }

    #[inline]
    pub unsafe fn native_module(self) -> *mut NativeModule { self.native_module.get() }
}

impl rt::Destroy for BackgroundCompileScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BackgroundCompileScope) { BackgroundCompileScope::destroy(this) }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompilationPhase {
    BlockingLiftoff = 0,
    Nonblocking = 1,
    NumPhases,
}

/// A set of work-stealing queues (vectors of units). Each background compile
/// task owns one of the queues and steals from all others once its own queue
/// runs empty.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationUnitQueues {
    /// {queues_mutex} protectes {queues};
    pub queues_mutex: Mutex,
    pub queues: VectorQueueImpl,
    pub num_imported_functions: i32,
    pub num_declared_functions: i32,
    pub big_units_queue: BigUnitsQueue,
    pub num_units: [AtomicUsize; CompilationPhase::NumPhases as usize],
    pub num_priority_units: AtomicUsize,
    pub top_tier_compiled: UniquePtrBoolAtomicArray,
    pub next_queue_to_add: AtomicI32,
}

impl CompilationUnitQueues {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrBoolAtomicArray::destroy(&raw mut (*this).top_tier_compiled);
        BigUnitsQueue::destroy(&raw mut (*this).big_units_queue);
        VectorQueueImpl::destroy_12(&raw mut (*this).queues);
        Mutex::destroy(&raw mut (*this).queues_mutex);
    }
}

/// Public API for QueueImpl.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationUnitQueuesQueue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigUnit {
    pub func_size: usize,
    pub unit: WasmCompilationUnit,
}

impl BigUnit {
    #[inline]
    pub unsafe fn new(func_size: usize, unit: WasmCompilationUnit) -> Self { Self { func_size, unit } }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.func_size < other.func_size }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonblockingPriorityUnit {
    pub priority: usize,
    pub unit: WasmCompilationUnit,
}

impl NonblockingPriorityUnit {
    #[inline]
    pub unsafe fn new(priority: i32, unit: WasmCompilationUnit) -> Self { Self { priority: priority as usize, unit } }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.priority < other.priority }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigUnitsQueue {
    pub mutex: Mutex,
    /// Can be read concurrently to check whether any elements are in the queue.
    pub has_units: [atomic<bool, AtomicBaseBool>; CompilationPhase::NumPhases as usize],
    /// Protected by {mutex}:
    pub units: [PriorityQueueBigUnit; CompilationPhase::NumPhases as usize],
}

impl BigUnitsQueue {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutex::construct(&raw mut (*this).mutex);
        rt::construct_array(
            &raw mut (*this).has_units as *mut atomic<bool, AtomicBaseBool>,
            rt::len(&raw const (*this).has_units),
            |e_1| *e_1 = atomic::<bool, AtomicBaseBool>::new_bool(),
        );
        rt::construct_array(
            &raw mut (*this).units as *mut PriorityQueueBigUnit,
            rt::len(&raw const (*this).units),
            |e_2| *e_2 = PriorityQueueBigUnit::new(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QueueImpl {
    /// Number of units after which the task processing this queue should publish
    /// compilation results. Updated (reduced, using relaxed ordering) when new
    /// queues are allocated. If there is only one thread running, we can delay
    /// publishing arbitrarily.
    pub publish_limit: AtomicI32,
    pub mutex: Mutex,
    /// All fields below are protected by {mutex}.
    pub units: [VectorWasmCompilationUnit; CompilationPhase::NumPhases as usize],
    pub nonblocking_priority_units: PriorityQueueNonblockingPriorityUnit,
    pub next_steal_task_id: i32,
}

impl QueueImpl {
    #[inline]
    pub unsafe fn construct(this: *mut Self, next_steal_task_id: i32) {
        (*this).publish_limit = AtomicI32::from_d(MAX_INT);
        Mutex::construct(&raw mut (*this).mutex);
        rt::construct_array(
            &raw mut (*this).units as *mut VectorWasmCompilationUnit,
            rt::len(&raw const (*this).units),
            |e_1| *e_1 = VectorWasmCompilationUnit::new(),
        );
        (*this).nonblocking_priority_units = PriorityQueueNonblockingPriorityUnit::new();
        (*this).next_steal_task_id = next_steal_task_id;
    }
}

impl CompilationUnitQueues {
    #[inline]
    pub unsafe fn construct(this: *mut Self, num_imported_functions: i32, num_declared_functions: i32) {
        Mutex::construct(&raw mut (*this).queues_mutex);
        (*this).queues = VectorQueueImpl::new();
        (*this).num_imported_functions = num_imported_functions;
        (*this).num_declared_functions = num_declared_functions;
        BigUnitsQueue::construct(&raw mut (*this).big_units_queue);
        rt::construct_array(
            &raw mut (*this).num_units as *mut AtomicUsize,
            rt::len(&raw const (*this).num_units),
            |e_1| *e_1 = AtomicUsize::new(),
        );
        (*this).num_priority_units = AtomicUsize::from_d(0);
        (*this).top_tier_compiled = UniquePtrBoolAtomicArray::new();
        (*this).next_queue_to_add = AtomicI32::from_d(0);
        // Add one first queue, to add units to.
        VectorQueueImpl::emplace_back_13::<*mut UniquePtrQueueImpl>(
            &raw mut (*this).queues,
            &mut rt::scoped(make_unique_queue_impl(0)).0,
        );
        UniquePtrBoolAtomicArray::assign_move(
            &raw mut (*this).top_tier_compiled,
            &mut rt::scoped(make_unique_usize_bool(num_declared_functions as usize)).0,
        );
    }

    #[inline]
    pub unsafe fn get_queue_for_task(this: *mut Self, task_id: i32) -> *mut CompilationUnitQueuesQueue {
        let required_queues = task_id.wrapping_add(1);
        {
            let _queues_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).queues_mutex));
            if VectorQueueImpl::size(&raw const (*this).queues) as i32 >= required_queues {
                return (*VectorQueueImpl::index(&raw mut (*this).queues, task_id as usize)).get()
                    as *mut CompilationUnitQueuesQueue;
            }
        }
        // Otherwise increase the number of queues.
        let _queues_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).queues_mutex));
        let mut num_queues = VectorQueueImpl::size(&raw const (*this).queues) as i32;
        while num_queues < required_queues {
            let steal_from = num_queues + 1;
            VectorQueueImpl::emplace_back_13::<*mut UniquePtrQueueImpl>(
                &raw mut (*this).queues,
                &mut rt::scoped(make_unique_queue_impl(steal_from)).0,
            );
            num_queues += 1;
        }
        // Update the {publish_limit}s of all queues.

        // We want background threads to publish regularly (to avoid contention when
        // they are all publishing at the end). On the other side, each publishing
        // has some overhead (part of it for synchronizing between threads), so it
        // should not happen *too* often. Thus aim for 4-8 publishes per thread, but
        // distribute it such that publishing is likely to happen at different
        // times.
        let units_per_thread: i32 = rt::div((*this).num_declared_functions, num_queues);
        let min = (units_per_thread / 8).max(10);
        let mut queue_id: i32 = 0;
        for queue in rt::each(
            VectorQueueImpl::begin(&raw mut (*this).queues).__i,
            VectorQueueImpl::end(&raw mut (*this).queues).__i,
        ) {
            // Set a limit between {min} and {2*min}, but not smaller than {10}.
            let limit = min.wrapping_add(rt::div(min.wrapping_mul(queue_id), num_queues));
            AtomicBaseI32::store(&raw mut (*(*queue).arrow()).publish_limit.base.base, limit, MEMORY_ORDER_RELAXED);
            queue_id = queue_id.wrapping_add(1);
        }
        (*VectorQueueImpl::index(&raw mut (*this).queues, task_id as usize)).get() as *mut CompilationUnitQueuesQueue
    }

    #[inline]
    pub unsafe fn get_next_unit(
        this: *mut Self,
        queue: *mut CompilationUnitQueuesQueue,
        phase: CompilationPhase,
    ) -> optional<WasmCompilationUnit> {
        let unit = Self::get_next_unit_of_phase(this, queue, phase as i32);
        if unit.to_bool() {
            AtomicBaseTrue::<usize>::fetch_sub(
                (&raw mut (*this).num_units as *mut AtomicUsize).offset(phase as isize) as *mut AtomicBaseTrue<usize>,
                1,
                MEMORY_ORDER_RELAXED,
            );
            return unit;
        }
        optional::new()
    }

    #[inline]
    pub unsafe fn add_units(
        this: *mut Self,
        blocking_liftoff_units: Vector<WasmCompilationUnit>,
        nonblocking_units: Vector<WasmCompilationUnit>,
        module: *const WasmModule,
    ) {
        // Add to the individual queues in a round-robin fashion. No special care is
        // taken to balance them; they will be balanced by work stealing.
        let queue: *mut QueueImpl = {
            let mut queue_to_add =
                AtomicBaseI32::load(&raw const (*this).next_queue_to_add.base.base, MEMORY_ORDER_RELAXED);
            let _queues_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).queues_mutex));
            while !AtomicBaseI32::compare_exchange_weak(
                &raw mut (*this).next_queue_to_add.base.base,
                &raw mut queue_to_add,
                Self::next_task_id(this, queue_to_add, VectorQueueImpl::size(&raw const (*this).queues)),
                MEMORY_ORDER_RELAXED,
            ) {
                // Retry with updated {queue_to_add}.
            }
            (*VectorQueueImpl::index(&raw mut (*this).queues, queue_to_add as usize)).get()
        };
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*queue).mutex));
        rt::scoped!(OptionalMutexGuard, big_units_guard = OptionalMutexGuard::new());
        {
            let mut t = rt::room!([PairCompilationPhase; 2]);
            *(&raw mut t as *mut PairCompilationPhase) = make_pair::<CompilationPhase, Vector<WasmCompilationUnit>>(
                CompilationPhase::BlockingLiftoff,
                blocking_liftoff_units,
            );
            *(&raw mut t as *mut PairCompilationPhase).add(1) =
                make_pair::<CompilationPhase, Vector<WasmCompilationUnit>>(
                    CompilationPhase::Nonblocking,
                    nonblocking_units,
                );
            let range = initializer_list::<PairCompilationPhase> {
                __begin: &raw mut t as *const PairCompilationPhase,
                __size: 2,
            };
            for pair in rt::values(range.begin(), range.end()) {
                let phase = pair.first as i32;
                let units = pair.second;
                if units.empty() {
                    continue;
                }
                AtomicBaseTrue::<usize>::fetch_add(
                    (&raw mut (*this).num_units as *mut AtomicUsize).offset(phase as isize)
                        as *mut AtomicBaseTrue<usize>,
                    units.size(),
                    MEMORY_ORDER_RELAXED,
                );
                for unit in rt::values(units.begin(), units.end()) {
                    let func_size =
                        (*VectorWasmFunction::index_const(&raw const (*module).functions, unit.func_index() as usize))
                            .code
                            .length() as usize;
                    if func_size <= Self::BIG_UNITS_LIMIT {
                        VectorWasmCompilationUnit::push_back(
                            (&raw mut (*queue).units as *mut VectorWasmCompilationUnit).offset(phase as isize),
                            unit,
                        );
                    } else {
                        if !OptionalMutexGuard::to_bool(&raw const big_units_guard) {
                            OptionalMutexGuard::emplace::<Mutex>(
                                &raw mut big_units_guard,
                                &mut &raw mut (*this).big_units_queue.mutex,
                            );
                        }
                        AtomicBaseBool::store(
                            (&raw mut (*this).big_units_queue.has_units as *mut atomic<bool, AtomicBaseBool>)
                                .offset(phase as isize) as *mut AtomicBaseBool,
                            true,
                            MEMORY_ORDER_RELAXED,
                        );
                        PriorityQueueBigUnit::emplace(
                            (&raw mut (*this).big_units_queue.units as *mut PriorityQueueBigUnit)
                                .offset(phase as isize),
                            func_size,
                            unit,
                        );
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn add_nonblocking_priority_unit(this: *mut Self, unit: WasmCompilationUnit, priority: usize) {
        let _queues_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).queues_mutex));
        // Add to the individual queues in a round-robin fashion. No special care is
        // taken to balance them; they will be balanced by work stealing.
        // Priorities should only be seen as a hint here; without balancing, we
        // might pop a unit with lower priority from one queue while other queues
        // still hold higher-priority units.
        // Since updating priorities in a std::priority_queue is difficult, we just
        // add new units with higher priorities, and use the
        // {CompilationUnitQueues::top_tier_compiled} array to discard units for
        // functions which are already being compiled.
        let mut queue_to_add =
            AtomicBaseI32::load(&raw const (*this).next_queue_to_add.base.base, MEMORY_ORDER_RELAXED);
        while !AtomicBaseI32::compare_exchange_weak(
            &raw mut (*this).next_queue_to_add.base.base,
            &raw mut queue_to_add,
            Self::next_task_id(this, queue_to_add, VectorQueueImpl::size(&raw const (*this).queues)),
            MEMORY_ORDER_RELAXED,
        ) {
            // Retry with updated {queue_to_add}.
        }
        {
            let queue = (*VectorQueueImpl::index(&raw mut (*this).queues, queue_to_add as usize)).get();
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*queue).mutex));
            PriorityQueueNonblockingPriorityUnit::emplace(&raw mut (*queue).nonblocking_priority_units, priority, unit);
            AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).num_priority_units.base, 1, MEMORY_ORDER_RELAXED);
            AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).num_units[1].base, 1, MEMORY_ORDER_RELAXED);
        }
    }

    /// Get the current number of units in the queue for |phase|. This is only a
    /// momentary snapshot, it's not guaranteed that {get_next_unit} returns a unit
    /// if this method returns non-zero.
    #[inline]
    pub unsafe fn get_size_for_phase(this: *const Self, phase: CompilationPhase) -> usize {
        AtomicBaseUsize::load(
            &raw const (*(&raw const (*this).num_units as *const AtomicUsize).offset(phase as isize)).base.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn allow_another_top_tier_job(this: *mut Self, func_index: u32) {
        AtomicBaseBool::store(
            (*this).top_tier_compiled.index(Self::declared_function_index(this, func_index as i32) as usize)
                as *mut AtomicBaseBool,
            false,
            MEMORY_ORDER_RELAXED,
        );
    }

    /// Functions bigger than {BIG_UNITS_LIMIT} will be compiled first, in ascending
    /// order of their function body size.
    pub const BIG_UNITS_LIMIT: usize = 4096;
}

impl BigUnitsQueue {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        rt::destroy_array(&raw mut (*this).units as *mut PriorityQueueBigUnit, rt::len(&raw const (*this).units));
        Mutex::destroy(&raw mut (*this).mutex);
    }
}

impl QueueImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        PriorityQueueNonblockingPriorityUnit::destroy(&raw mut (*this).nonblocking_priority_units);
        rt::destroy_array(&raw mut (*this).units as *mut VectorWasmCompilationUnit, rt::len(&raw const (*this).units));
        Mutex::destroy(&raw mut (*this).mutex);
    }
}

impl CompilationUnitQueues {
    #[inline]
    pub unsafe fn next_task_id(this: *const Self, task_id: i32, num_queues: usize) -> i32 {
        let next = task_id.wrapping_add(1);
        if next == num_queues as i32 { 0 } else { next }
    }

    #[inline]
    pub unsafe fn get_next_unit_of_phase(
        this: *mut Self,
        public_queue: *mut CompilationUnitQueuesQueue,
        phase: i32,
    ) -> optional<WasmCompilationUnit> {
        let queue = public_queue as *mut QueueImpl;
        // First check whether there is a priority unit. Execute that first.
        if phase == CompilationPhase::Nonblocking as i32 {
            let unit = Self::get_nonblocking_priority_unit(this, queue);
            if unit.to_bool() {
                return unit;
            }
        }
        // Then check whether there is a big unit of that phase.
        let unit = Self::get_big_unit_of_phase(this, phase);
        if unit.to_bool() {
            return unit;
        }
        // Finally check whether our own queue has a unit of the wanted phase. If
        // so, return it, otherwise get the task id to steal from.
        let mut steal_task_id: i32 = {
            let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*queue).mutex));
            if !VectorWasmCompilationUnit::empty(
                (&raw mut (*queue).units as *mut VectorWasmCompilationUnit).offset(phase as isize),
            ) {
                let unit = *VectorWasmCompilationUnit::back(
                    (&raw mut (*queue).units as *mut VectorWasmCompilationUnit).offset(phase as isize),
                );
                VectorWasmCompilationUnit::pop_back(
                    (&raw mut (*queue).units as *mut VectorWasmCompilationUnit).offset(phase as isize),
                );
                return optional::from_v(unit);
            }
            (*queue).next_steal_task_id
        };
        // Try to steal from all other queues. If this succeeds, return one of the
        // stolen units.
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).queues_mutex));
            let mut steal_trials: usize = 0;
            while steal_trials < VectorQueueImpl::size(&raw const (*this).queues) {
                if steal_task_id >= VectorQueueImpl::size(&raw const (*this).queues) as i32 {
                    steal_task_id = 0;
                }
                let unit = Self::steal_units_and_get_first(this, queue, steal_task_id, phase);
                if unit.to_bool() {
                    return unit;
                }
                steal_trials += 1;
                steal_task_id = steal_task_id.wrapping_add(1);
            }
        }
        // If we reach here, we didn't find any unit of the requested phase.
        optional::new()
    }

    #[inline]
    pub unsafe fn get_big_unit_of_phase(this: *mut Self, phase: i32) -> optional<WasmCompilationUnit> {
        // Fast path without locking.
        if !AtomicBaseBool::load(
            (&raw mut (*this).big_units_queue.has_units as *mut atomic<bool, AtomicBaseBool>).offset(phase as isize)
                as *const AtomicBaseBool,
            MEMORY_ORDER_RELAXED,
        ) {
            return optional::new();
        }
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).big_units_queue.mutex));
        if PriorityQueueBigUnit::empty(
            (&raw mut (*this).big_units_queue.units as *mut PriorityQueueBigUnit).offset(phase as isize),
        ) {
            return optional::new();
        }
        let unit = (*PriorityQueueBigUnit::top(
            (&raw mut (*this).big_units_queue.units as *mut PriorityQueueBigUnit).offset(phase as isize),
        ))
        .unit;
        PriorityQueueBigUnit::pop::<__wrap_iter<*mut BigUnit>>(
            (&raw mut (*this).big_units_queue.units as *mut PriorityQueueBigUnit).offset(phase as isize),
        );
        if PriorityQueueBigUnit::empty(
            (&raw mut (*this).big_units_queue.units as *mut PriorityQueueBigUnit).offset(phase as isize),
        ) {
            AtomicBaseBool::store(
                (&raw mut (*this).big_units_queue.has_units as *mut atomic<bool, AtomicBaseBool>).offset(phase as isize)
                    as *mut AtomicBaseBool,
                false,
                MEMORY_ORDER_RELAXED,
            );
        }
        optional::from_v(unit)
    }

    #[inline]
    pub unsafe fn get_nonblocking_priority_unit(
        this: *mut Self,
        queue: *mut QueueImpl,
    ) -> optional<WasmCompilationUnit> {
        // Fast path without locking.
        if AtomicBaseUsize::load(&raw const (*this).num_priority_units.base.base, MEMORY_ORDER_RELAXED) == 0 {
            return optional::new();
        }
        let mut steal_task_id: i32 = {
            let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*queue).mutex));
            while !PriorityQueueNonblockingPriorityUnit::empty(&raw const (*queue).nonblocking_priority_units) {
                let unit =
                    (*PriorityQueueNonblockingPriorityUnit::top(&raw const (*queue).nonblocking_priority_units)).unit;
                PriorityQueueNonblockingPriorityUnit::pop::<__wrap_iter<*mut NonblockingPriorityUnit>>(
                    &raw mut (*queue).nonblocking_priority_units,
                );
                AtomicBaseTrue::<usize>::fetch_sub(&raw mut (*this).num_priority_units.base, 1, MEMORY_ORDER_RELAXED);
                if !AtomicBaseBool::exchange(
                    (*this).top_tier_compiled.index(Self::declared_function_index(this, unit.func_index()) as usize)
                        as *mut AtomicBaseBool,
                    true,
                    MEMORY_ORDER_RELAXED,
                ) {
                    return optional::from_v(unit);
                }
                AtomicBaseTrue::<usize>::fetch_sub(&raw mut (*this).num_units[1].base, 1, MEMORY_ORDER_RELAXED);
            }
            (*queue).next_steal_task_id
        };
        // Try to steal from all other queues. If this succeeds, return one of the
        // stolen units.
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).queues_mutex));
            let mut steal_trials: usize = 0;
            while steal_trials < VectorQueueImpl::size(&raw const (*this).queues) {
                if steal_task_id >= VectorQueueImpl::size(&raw const (*this).queues) as i32 {
                    steal_task_id = 0;
                }
                let unit = Self::steal_nonblocking_priority_unit(this, queue, steal_task_id);
                if unit.to_bool() {
                    return unit;
                }
                steal_trials += 1;
                steal_task_id = steal_task_id.wrapping_add(1);
            }
        }
        optional::new()
    }

    /// Steal units of {wanted_phase} from {steal_from_task_id} to {queue}. Return
    /// first stolen unit (rest put in queue of {task_id}), or {nullopt} if
    /// {steal_from_task_id} had no units of {wanted_phase}.
    /// Hold a shared lock on {queues_mutex} when calling this method.
    #[inline]
    pub unsafe fn steal_units_and_get_first(
        this: *mut Self,
        queue: *mut QueueImpl,
        steal_from_task_id: i32,
        wanted_phase: i32,
    ) -> optional<WasmCompilationUnit> {
        let steal_queue = (*VectorQueueImpl::index(&raw mut (*this).queues, steal_from_task_id as usize)).get();
        // Cannot steal from own queue.
        if steal_queue == queue {
            return optional::new();
        }
        rt::scoped!(VectorWasmCompilationUnit, stolen = VectorWasmCompilationUnit::new());
        let mut returned_unit = optional::<WasmCompilationUnit>::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*steal_queue).mutex));
            let steal_from_vector =
                (&raw mut (*steal_queue).units as *mut VectorWasmCompilationUnit).offset(wanted_phase as isize);
            if VectorWasmCompilationUnit::empty(steal_from_vector) {
                return optional::new();
            }
            let remaining = VectorWasmCompilationUnit::size(steal_from_vector) / 2;
            let steal_begin = VectorWasmCompilationUnit::begin(steal_from_vector).add(remaining as isize);
            optional::<WasmCompilationUnit>::assign_v_wasm_compilation_unit(
                &raw mut returned_unit,
                steal_begin.deref(),
            );
            VectorWasmCompilationUnit::assign_first_wasm_compilation_unit(
                &raw mut stolen,
                steal_begin.add(1),
                VectorWasmCompilationUnit::end(steal_from_vector),
            );
            VectorWasmCompilationUnit::erase_wrap_iter_ptr___wrap_iter_2::<7>(
                steal_from_vector,
                __wrap_iter::<*const WasmCompilationUnit>::from_ptr(steal_begin),
                __wrap_iter::<*const WasmCompilationUnit>::from_ptr(VectorWasmCompilationUnit::end(steal_from_vector)),
            );
        }
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*queue).mutex));
        let target_queue = (&raw mut (*queue).units as *mut VectorWasmCompilationUnit).offset(wanted_phase as isize);
        VectorWasmCompilationUnit::insert_with_last_wasm_compilation_unit(
            target_queue,
            __wrap_iter::<*const WasmCompilationUnit>::from_ptr(VectorWasmCompilationUnit::end(target_queue)),
            VectorWasmCompilationUnit::begin(&raw mut stolen),
            VectorWasmCompilationUnit::end(&raw mut stolen),
        );
        (*queue).next_steal_task_id = steal_from_task_id.wrapping_add(1);
        returned_unit
    }

    /// Steal one priority unit from {steal_from_task_id} to {task_id}. Return
    /// stolen unit, or {nullopt} if {steal_from_task_id} had no priority units.
    /// Hold a shared lock on {queues_mutex} when calling this method.
    #[inline]
    pub unsafe fn steal_nonblocking_priority_unit(
        this: *mut Self,
        queue: *mut QueueImpl,
        steal_from_task_id: i32,
    ) -> optional<WasmCompilationUnit> {
        let steal_queue = (*VectorQueueImpl::index(&raw mut (*this).queues, steal_from_task_id as usize)).get();
        // Cannot steal from own queue.
        if steal_queue == queue {
            return optional::new();
        }
        let mut returned_unit = optional::<WasmCompilationUnit>::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*steal_queue).mutex));
            loop {
                if PriorityQueueNonblockingPriorityUnit::empty(&raw const (*steal_queue).nonblocking_priority_units) {
                    return optional::new();
                }
                let mut unit =
                    (*PriorityQueueNonblockingPriorityUnit::top(&raw const (*steal_queue).nonblocking_priority_units))
                        .unit;
                PriorityQueueNonblockingPriorityUnit::pop::<__wrap_iter<*mut NonblockingPriorityUnit>>(
                    &raw mut (*steal_queue).nonblocking_priority_units,
                );
                AtomicBaseTrue::<usize>::fetch_sub(&raw mut (*this).num_priority_units.base, 1, MEMORY_ORDER_RELAXED);
                if !AtomicBaseBool::exchange(
                    (*this).top_tier_compiled.index(Self::declared_function_index(this, unit.func_index()) as usize)
                        as *mut AtomicBaseBool,
                    true,
                    MEMORY_ORDER_RELAXED,
                ) {
                    optional::<WasmCompilationUnit>::assign_v_wasm_compilation_unit(
                        &raw mut returned_unit,
                        &raw mut unit,
                    );
                    break;
                }
                AtomicBaseTrue::<usize>::fetch_sub(&raw mut (*this).num_units[1].base, 1, MEMORY_ORDER_RELAXED);
            }
        }
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*queue).mutex));
        (*queue).next_steal_task_id = steal_from_task_id.wrapping_add(1);
        returned_unit
    }

    #[inline]
    pub unsafe fn declared_function_index(this: *const Self, func_index: i32) -> i32 {
        func_index.wrapping_sub((*this).num_imported_functions)
    }
}

impl New<usize, WasmCompilationUnit> for BigUnit {
    #[inline(always)]
    unsafe fn new(func_size: usize, unit: WasmCompilationUnit) -> Self { BigUnit::new(func_size, unit) }
}

impl Destroy<(), (), (), 0, 0, 0> for QueueImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { QueueImpl::destroy(this) }
}

impl CompilationUnitQueues {
    pub unsafe fn estimate_current_memory_consumption(this: *const Self) -> usize {
        // Not including sizeof(CompilationUnitQueues) because that's included in
        // sizeof(CompilationStateImpl).
        let mut result: usize = 0;
        {
            let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).queues_mutex));
            result =
                result.wrapping_add(content_size::<UniquePtrQueueImpl>(&raw const (*this).queues).wrapping_add(
                    VectorQueueImpl::size(&raw const (*this).queues).wrapping_mul(size_of::<QueueImpl>()),
                ));
            for q in rt::each(
                VectorQueueImpl::begin_const(&raw const (*this).queues).__i,
                VectorQueueImpl::end_const(&raw const (*this).queues).__i,
            ) {
                let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(*q).arrow()).mutex));
                result = result.wrapping_add(content_size::<WasmCompilationUnit>(
                    &raw mut (*(*q).arrow()).units as *const VectorWasmCompilationUnit,
                ));
                result = result.wrapping_add(
                    PriorityQueueNonblockingPriorityUnit::size(&raw const (*(*q).arrow()).nonblocking_priority_units)
                        .wrapping_mul(size_of::<NonblockingPriorityUnit>()),
                );
            }
        }
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(
                &raw mut (*(&raw const (*this).big_units_queue as *mut BigUnitsQueue)).mutex,
            ));
            result = result.wrapping_add(
                PriorityQueueBigUnit::size(&raw const (*this).big_units_queue.units[0])
                    .wrapping_mul(size_of::<BigUnit>()),
            );
            result = result.wrapping_add(
                PriorityQueueBigUnit::size(&raw const (*this).big_units_queue.units[1])
                    .wrapping_mul(size_of::<BigUnit>()),
            );
        }
        // For {top_tier_compiled}.
        result =
            result.wrapping_add(size_of::<atomic<bool, AtomicBaseBool>>() * (*this).num_declared_functions as usize);
        result
    }
}

impl CompilationUnitQueuesQueue {
    pub unsafe fn should_publish(this: *const Self, num_processed_units: i32) -> bool {
        let queue = this as *const QueueImpl;
        num_processed_units >= AtomicBaseI32::load(&raw const (*queue).publish_limit.base.base, MEMORY_ORDER_RELAXED)
    }
}

/// The {CompilationStateImpl} keeps track of the compilation state of the
/// owning NativeModule, i.e. which functions are left to be compiled.
/// It contains a task manager to allow parallel and asynchronous background
/// compilation of functions.
/// Its public interface {CompilationState} lives in compilation-environment.h.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationStateImpl {
    pub native_module: *mut NativeModule,
    pub native_module_weak: weak_ptr<NativeModule>,
    /// Compilation error, atomically updated. This flag can be updated and read
    /// using relaxed semantics.
    pub compile_failed: atomic<bool, AtomicBaseBool>,
    /// True if compilation was cancelled and worker threads should return. This
    /// flag can be updated and read using relaxed semantics.
    pub compile_cancelled: atomic<bool, AtomicBaseBool>,
    pub compilation_unit_queues: CompilationUnitQueues,
    /// This mutex protects all information of this {CompilationStateImpl} which is
    /// being accessed concurrently.
    pub mutex: Mutex,
    /// The compile job handles, initialized right after construction of
    /// {CompilationStateImpl}.
    pub blocking_liftoff_compile_job: UniquePtrJobHandle,
    pub nonblocking_compile_job: UniquePtrJobHandle,
    pub compilation_id: i32,
    /// Features detected to be used in this module. Features can be detected
    /// as a module is being compiled.
    pub detected_features: atomic<WasmDetectedFeatures, AtomicBaseWasmDetectedFeatures>,
    //
    // Protected by {mutex}:
    /// Abstraction over the storage of the wire bytes. Held in a shared_ptr so
    /// that background compilation jobs can keep the storage alive while
    /// compiling.
    pub wire_bytes_storage: shared_ptr<WireBytesStorage>,
    // End of fields protected by {mutex}.
    //
    /// This mutex protects the callbacks vector, and the counters used to
    /// determine which callbacks to call. The counters plus the callbacks
    /// themselves need to be synchronized to ensure correct order of events.
    pub callbacks_mutex: Mutex,
    //
    // Protected by {callbacks_mutex}:
    /// Callbacks to be called on compilation events.
    pub callbacks: VectorCompilationEventCallback,
    /// Events that already happened.
    pub finished_events: EnumSet<CompilationEvent>,
    pub outstanding_blocking_units: i32,
    /// The amount of generated top tier code since the last
    /// {FinishedCompilationChunk} event.
    pub bytes_since_last_chunk: usize,
    /// One byte per declared function, see bitfields defined below.
    /// This vector is initialized once to the right size, updates are *usually*
    /// protected by the {callbacks_mutes}, with exceptions during
    /// initialization (see comment in
    /// {CompilationStateImpl::initialize_compilation_unit_for_single_function}).
    pub compilation_progress: UniqueArray<u8>,
    /// The timestamp of the last nonblocking compilation.
    /// This field is updated on every publishing of nonblocking code, and is reset
    /// once caching is triggered. Hence it also informs whether a caching task is
    /// currently being scheduled (whenever this is set).
    pub last_nonblocking_compilation_timestamp: TimeTicks,
    pub publish_state: [PublishState; CompilationPhase::NumPhases as usize],
}

/// {CancelUnconditionally}: Cancel all compilation.
/// {CancelInitialCompilation}: Cancel all compilation if initial (blocking)
/// compilation is not finished yet.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CancellationPolicy {
    CancelUnconditionally,
    CancelInitialCompilation,
}

// End of fields protected by {callbacks_mutex}.
//

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PublishState {
    /// {mutex} protects {publish_queue} and {publisher_running}.
    pub mutex: Mutex,
    pub publish_queue: VectorUnpublishedWasmCode,
    pub publisher_running: bool,
}

impl rt::Destroy for PublishState {
    #[inline(always)]
    unsafe fn destroy(this: *mut PublishState) { PublishState::destroy(this) }
}

impl CompilationStateImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        let object = (*this).blocking_liftoff_compile_job.arrow();
        if ((**(object as *const *const JobHandleVtable)).is_valid)(object) {
            let object_2 = (*this).blocking_liftoff_compile_job.arrow();
            ((**(object_2 as *const *const JobHandleVtable)).cancel_and_detach)(object_2);
        }
        let object_2 = (*this).nonblocking_compile_job.arrow();
        if ((**(object_2 as *const *const JobHandleVtable)).is_valid)(object_2) {
            let object_3 = (*this).nonblocking_compile_job.arrow();
            ((**(object_3 as *const *const JobHandleVtable)).cancel_and_detach)(object_3);
        }
        rt::destroy_array(
            &raw mut (*this).publish_state as *mut PublishState,
            rt::len(&raw const (*this).publish_state),
        );
        <UniqueArray<u8>>::destroy(&raw mut (*this).compilation_progress);
        VectorCompilationEventCallback::destroy_2(&raw mut (*this).callbacks);
        Mutex::destroy(&raw mut (*this).callbacks_mutex);
        <shared_ptr<WireBytesStorage>>::destroy(&raw mut (*this).wire_bytes_storage);
        UniquePtrJobHandle::destroy::<(), (), ()>(&raw mut (*this).nonblocking_compile_job);
        UniquePtrJobHandle::destroy::<(), (), ()>(&raw mut (*this).blocking_liftoff_compile_job);
        Mutex::destroy(&raw mut (*this).mutex);
        CompilationUnitQueues::destroy(&raw mut (*this).compilation_unit_queues);
        weak_ptr::<NativeModule>::destroy(&raw mut (*this).native_module_weak);
    }

    #[inline]
    pub unsafe fn detected_features(this: *const Self) -> WasmDetectedFeatures {
        AtomicBaseWasmDetectedFeatures::load(&raw const (*this).detected_features.base, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn allow_another_top_tier_job(this: *mut Self, func_index: u32) {
        CompilationUnitQueues::allow_another_top_tier_job(&raw mut (*this).compilation_unit_queues, func_index);
        // Reset the stored priority; otherwise triggers might be ignored if the
        // priority is not bumped to the next power of two.
        let feedback = &raw mut (*(NativeModule::module((*this).native_module) as *mut WasmModule)).type_feedback;
        let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*feedback).mutex));
        (*UnorderedMapFunctionTypeFeedback::index(&raw mut (*feedback).feedback_for_function, &raw const func_index))
            .tierup_priority = 0;
    }

    #[inline]
    pub unsafe fn allow_another_top_tier_job_for_all_functions(this: *mut Self) {
        let module = NativeModule::module((*this).native_module);
        let fn_start = (*module).num_imported_functions;
        let fn_end = fn_start.wrapping_add((*module).num_declared_functions);
        let _mutex_guard =
            rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(module as *mut WasmModule)).type_feedback.mutex));
        let feedback_map = &raw mut (*(module as *mut WasmModule)).type_feedback.feedback_for_function;
        let mut i = fn_start;
        while i < fn_end {
            CompilationUnitQueues::allow_another_top_tier_job(&raw mut (*this).compilation_unit_queues, i);
            // Reset the stored priority; otherwise triggers might be ignored if the
            // priority is not bumped to the next power of two.
            let it = UnorderedMapFunctionTypeFeedback::find_u32(feedback_map, &raw const i);
            if !eq::<u32, FunctionTypeFeedback>(it, UnorderedMapFunctionTypeFeedback::end(feedback_map)) {
                (*it.arrow()).second.tierup_priority = 0;
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn failed(this: *const Self) -> bool {
        AtomicBaseBool::load(&raw const (*this).compile_failed.base, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set_wire_bytes_storage(this: *mut Self, mut wire_bytes_storage: shared_ptr<WireBytesStorage>) {
        let _wire_bytes_storage = rt::guard(&raw mut wire_bytes_storage);
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        <shared_ptr<WireBytesStorage>>::assign_move(&raw mut (*this).wire_bytes_storage, &raw mut wire_bytes_storage);
    }

    #[inline]
    pub unsafe fn get_wire_bytes_storage(this: *const Self) -> shared_ptr<WireBytesStorage> {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex));
        <shared_ptr<WireBytesStorage>>::new_copy((*this).wire_bytes_storage)
    }

    #[inline]
    pub unsafe fn set_compilation_id(this: *mut Self, compilation_id: i32) { (*this).compilation_id = compilation_id; }

    /// The compilation id to identify trace events linked to this compilation.
    pub const INVALID_COMPILATION_ID: i32 = -1;
}

impl PublishState {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutex::construct(&raw mut (*this).mutex);
        (*this).publish_queue = VectorUnpublishedWasmCode::new();
        (*this).publisher_running = false;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorUnpublishedWasmCode::destroy_2(&raw mut (*this).publish_queue);
        Mutex::destroy(&raw mut (*this).mutex);
    }
}

pub unsafe fn impl_(compilation_state: *mut CompilationState) -> *mut CompilationStateImpl {
    compilation_state as *mut CompilationStateImpl
}

pub unsafe fn impl__2(compilation_state: *const CompilationState) -> *const CompilationStateImpl {
    compilation_state as *const CompilationStateImpl
}

impl BackgroundCompileScope {
    #[inline]
    pub unsafe fn compilation_state(self) -> *mut CompilationStateImpl {
        impl_(NativeModule::compilation_state(self.native_module.arrow()))
    }
}

impl CompilationStateImpl {
    pub unsafe fn estimate_current_memory_consumption(this: *const Self) -> usize {
        let mut result: usize = size_of::<Self>();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex));
            result = result.wrapping_add(CompilationUnitQueues::estimate_current_memory_consumption(
                &raw const (*this).compilation_unit_queues,
            ));
        }
        // To read the size of {callbacks} and {compilation_progress}, we'd
        // need to acquire the {callbacks_mutex}, which can cause deadlocks
        // when that mutex is already held elsewhere and another thread calls
        // into this function. So we rely on heuristics and informed guesses
        // instead: {compilation_progress} contains an entry for every declared
        // function in the module...
        result = result.wrapping_add(
            size_of::<u8>() * (*NativeModule::module((*this).native_module)).num_declared_functions as usize,
        );
        // ...and there are typically no more than a handful of {callbacks}.
        // Concrete subclasses of CompilationEventCallback will be bigger, but we
        // can't know that here.
        result = result.wrapping_add(
            4 * size_of::<UniquePtrCompilationEventCallback>() + 4 * size_of::<CompilationEventCallback>(),
        );
        if (*V8_FLAGS.p()).trace_wasm_offheap_memory.to_bool() {
            print_f(c"CompilationStateImpl: %zu\n".as_ptr(), rt::va!(result));
        }
        result
    }
}

impl BackgroundCompileScope {
    pub unsafe fn cancelled(this: *const Self) -> bool {
        eq_x::<NativeModule>((*this).native_module, std::ptr::null_mut::<rt::c_void>())
            || CompilationStateImpl::cancelled(impl_(NativeModule::compilation_state((*this).native_module.arrow())))
    }
}

impl CompilationState {
    //
    // PIMPL implementation of {CompilationState}.

    pub unsafe fn destroy(this: *mut Self) { CompilationStateImpl::destroy(impl_(this)); }
}

impl api::Destroy for CompilationState {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CompilationState::destroy(this) }
}

impl CompilationState {
    pub unsafe fn init_compile_job(this: *mut Self) { CompilationStateImpl::init_compile_job(impl_(this)); }

    pub unsafe fn cancel_compilation(this: *mut Self) {
        CompilationStateImpl::cancel_compilation(impl_(this), CancellationPolicy::CancelUnconditionally);
    }

    pub unsafe fn cancel_initial_compilation(this: *mut Self) {
        CompilationStateImpl::cancel_compilation(impl_(this), CancellationPolicy::CancelInitialCompilation);
    }

    pub unsafe fn set_error(this: *mut Self) { CompilationStateImpl::set_error(impl_(this)); }

    pub unsafe fn set_wire_bytes_storage(this: *mut Self, mut wire_bytes_storage: shared_ptr<WireBytesStorage>) {
        let _wire_bytes_storage = rt::guard(&raw mut wire_bytes_storage);
        CompilationStateImpl::set_wire_bytes_storage(
            impl_(this),
            <shared_ptr<WireBytesStorage>>::new_move(&raw mut wire_bytes_storage),
        );
    }

    pub unsafe fn get_wire_bytes_storage(this: *const Self) -> shared_ptr<WireBytesStorage> {
        CompilationStateImpl::get_wire_bytes_storage(impl__2(this))
    }

    pub unsafe fn add_callback(this: *mut Self, mut callback: UniquePtrCompilationEventCallback) {
        let _callback = rt::guard(&raw mut callback);
        CompilationStateImpl::add_callback(impl_(this), UniquePtrCompilationEventCallback::new_move(&raw mut callback));
    }

    pub unsafe fn tier_up_all_functions(this: *mut Self) { CompilationStateImpl::tier_up_all_functions(impl_(this)); }

    /// By default, only one top-tier compilation task will be executed for each
    /// function. These functions allow resetting that counter, to be used when
    /// optimized code is intentionally thrown away and should be re-created.
    pub unsafe fn allow_another_top_tier_job(this: *mut Self, func_index: u32) {
        CompilationStateImpl::allow_another_top_tier_job(impl_(this), func_index);
    }

    pub unsafe fn allow_another_top_tier_job_for_all_functions(this: *mut Self) {
        CompilationStateImpl::allow_another_top_tier_job_for_all_functions(impl_(this));
    }

    pub unsafe fn initialize_after_deserialization(
        this: *mut Self,
        lazy_functions: ConstVector<i32>,
        eager_functions: ConstVector<i32>,
    ) {
        CompilationStateImpl::initialize_compilation_progress_after_deserialization(
            impl_(this),
            lazy_functions,
            eager_functions,
        );
    }

    pub unsafe fn failed(this: *const Self) -> bool { CompilationStateImpl::failed(impl__2(this)) }

    pub unsafe fn set_compilation_id(this: *mut Self, compilation_id: i32) {
        CompilationStateImpl::set_compilation_id(impl_(this), compilation_id);
    }

    pub unsafe fn estimate_current_memory_consumption(this: *const Self) -> usize {
        CompilationStateImpl::estimate_current_memory_consumption(impl__2(this))
    }

    pub unsafe fn publish_code(
        ret: *mut VectorWasmCodePtrAllocator,
        this: *mut Self,
        unpublished_code: Vector<UnpublishedWasmCode>,
    ) {
        CompilationStateImpl::publish_code(ret, impl_(this), unpublished_code);
    }

    /// The CompilationState keeps a {std::weak_ptr} back to the {NativeModule}
    /// such that it can keep it alive (by regaining a {std::shared_ptr}) in
    /// certain scopes.
    pub unsafe fn make(
        native_module: *const shared_ptr<NativeModule>,
        detected_features: WasmDetectedFeatures,
    ) -> UniquePtrCompilationState {
        let p = rt::operator_new(size_of::<CompilationStateImpl>()) as *mut CompilationStateImpl;
        CompilationStateImpl::construct(p, native_module, detected_features);
        UniquePtrCompilationState::with_p(p as *mut Self)
    }

    pub unsafe fn detected_features(this: *const Self) -> WasmDetectedFeatures {
        CompilationStateImpl::detected_features(impl__2(this))
    }

    /// Update the set of detected features. Returns any features that were not
    /// detected previously.
    pub unsafe fn update_detected_features(
        this: *mut Self,
        detected_features: WasmDetectedFeatures,
    ) -> WasmDetectedFeatures {
        CompilationStateImpl::update_detected_features(impl_(this), detected_features)
    }
}

// End of PIMPL implementation of {CompilationState}.
//

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionTierPair {
    pub blocking_tier: ExecutionTier,
    pub nonblocking_tier: ExecutionTier,
}

/// Pass the debug state as a separate parameter to avoid data races: the debug
/// state may change between its use here and its use at the call site. To have
/// a consistent view on the debug state, the caller reads the debug state once
/// and then passes it to this function.
pub unsafe fn get_default_tiers_per_module(
    native_module: *mut NativeModule,
    is_in_debug_state: DebugState,
    lazy_module: bool,
) -> ExecutionTierPair {
    if lazy_module {
        return ExecutionTierPair { blocking_tier: ExecutionTier::None, nonblocking_tier: ExecutionTier::None };
    }
    if !matches!(is_in_debug_state, DebugState::NotDebugging) {
        return ExecutionTierPair { blocking_tier: ExecutionTier::Liftoff, nonblocking_tier: ExecutionTier::Liftoff };
    }
    let blocking_tier: ExecutionTier =
        if (*V8_FLAGS.p()).liftoff.to_bool() { ExecutionTier::Liftoff } else { ExecutionTier::Turbofan };
    let eager_tier_up = !(*V8_FLAGS.p()).wasm_dynamic_tiering.to_bool() && (*V8_FLAGS.p()).wasm_tier_up.to_bool();
    let nonblocking_tier: ExecutionTier = if eager_tier_up { ExecutionTier::Turbofan } else { blocking_tier };
    ExecutionTierPair { blocking_tier, nonblocking_tier }
}

pub unsafe fn get_lazy_compilation_tiers(
    native_module: *mut NativeModule,
    func_index: u32,
    is_in_debug_state: DebugState,
) -> ExecutionTierPair {
    // For lazy compilation, get the tiers we would use if lazy compilation is
    // disabled.
    let not_lazy = false;
    let mut tiers = get_default_tiers_per_module(native_module, is_in_debug_state, not_lazy);
    // If we are in debug mode, we ignore the tier-up filter.
    if !matches!(is_in_debug_state, DebugState::NotDebugging) {
        return tiers;
    }
    if NativeModule::enabled_features(native_module).has_compilation_hints() {
        let mut priority = WasmModule::get_compilation_priority(NativeModule::module(native_module), func_index);
        if priority.to_bool() {
            if (*optional::<CompilationPriority>::arrow_mut_2(&raw mut priority)).optimization_priority
                == OPTIMIZATION_PRIORITY_EXECUTED_ONCE_SENTINEL
            {
                // In this case, the function is only executed once. We do not want to
                // tier it up to Turbofan.
                tiers.nonblocking_tier = ExecutionTier::None;
            }
        }
    }
    if (*V8_FLAGS.p()).wasm_tier_up_filter.to_i32() >= 0
        && func_index != (*V8_FLAGS.p()).wasm_tier_up_filter.to_i32() as u32
        && !matches!(tiers.nonblocking_tier, ExecutionTier::None)
    {
        tiers.nonblocking_tier = tiers.blocking_tier;
    }
    // Correct nonblocking tier if necessary.
    const { assert!((ExecutionTier::Liftoff as i8) < ExecutionTier::Turbofan as i8, "Assume an order on execution tiers") };
    if tiers.blocking_tier as i8 > tiers.nonblocking_tier as i8 {
        tiers.nonblocking_tier = tiers.blocking_tier;
    }
    tiers
}

/// The {CompilationUnitBuilder} builds compilation units and stores them in an
/// internal buffer. The buffer is moved into the working queue of the
/// {CompilationStateImpl} when {Commit} is called.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationUnitBuilder {
    pub native_module: *mut NativeModule,
    pub blocking_liftoff_units: VectorWasmCompilationUnit,
    pub nonblocking_units: VectorWasmCompilationUnit,
}

impl CompilationUnitBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorWasmCompilationUnit::destroy(&raw mut (*this).nonblocking_units);
        VectorWasmCompilationUnit::destroy(&raw mut (*this).blocking_liftoff_units);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for CompilationUnitBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CompilationUnitBuilder::destroy(this) }
}

impl CompilationUnitBuilder {
    #[inline]
    pub unsafe fn new(native_module: *mut NativeModule) -> Self {
        Self {
            native_module,
            blocking_liftoff_units: VectorWasmCompilationUnit::new(),
            nonblocking_units: VectorWasmCompilationUnit::new(),
        }
    }

    #[inline]
    pub unsafe fn add_blocking_liftoff_unit(
        this: *mut Self,
        func_index: i32,
        tier: ExecutionTier,
        validation: StrongAlias<ValidationFlagTag, bool>,
    ) {
        VectorWasmCompilationUnit::emplace_back_ref_ref::<
            i32,
            ExecutionTier,
            ForDebugging,
            StrongAlias<ValidationFlagTag, bool>,
        >(&raw mut (*this).blocking_liftoff_units, func_index, tier, ForDebugging::NotForDebugging, validation);
    }

    #[inline]
    pub unsafe fn add_nonblocking_unit(
        this: *mut Self,
        func_index: i32,
        tier: ExecutionTier,
        validation: StrongAlias<ValidationFlagTag, bool>,
    ) {
        VectorWasmCompilationUnit::emplace_back_ref_ref::<
            i32,
            ExecutionTier,
            ForDebugging,
            StrongAlias<ValidationFlagTag, bool>,
        >(&raw mut (*this).nonblocking_units, func_index, tier, ForDebugging::NotForDebugging, validation);
    }

    #[inline]
    pub unsafe fn commit(this: *mut Self) {
        if VectorWasmCompilationUnit::empty(&raw const (*this).blocking_liftoff_units)
            && VectorWasmCompilationUnit::empty(&raw const (*this).nonblocking_units)
        {
            return;
        }
        CompilationStateImpl::commit_compilation_units(
            Self::compilation_state(this),
            vector_of::<VectorWasmCompilationUnit, WasmCompilationUnit>(&raw mut (*this).blocking_liftoff_units),
            vector_of::<VectorWasmCompilationUnit, WasmCompilationUnit>(&raw mut (*this).nonblocking_units),
        );
        Self::clear(this);
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        VectorWasmCompilationUnit::clear(&raw mut (*this).blocking_liftoff_units);
        VectorWasmCompilationUnit::clear(&raw mut (*this).nonblocking_units);
    }

    #[inline]
    pub unsafe fn compilation_state(this: *const Self) -> *mut CompilationStateImpl {
        impl_(NativeModule::compilation_state((*this).native_module))
    }
}

impl rt::Destroy for CompilationUnitBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompilationUnitBuilder) { CompilationUnitBuilder::destroy(this) }
}

pub unsafe fn validate_single_function(
    ret: *mut Result<*mut rt::c_void>,
    zone: *mut Zone,
    module: *const WasmModule,
    func_index: i32,
    code: ConstVector<u8>,
    enabled_features: WasmEnabledFeatures,
    detected_features: *mut WasmDetectedFeatures,
) {
    let func = VectorWasmFunction::index_const(&raw const (*module).functions, func_index as usize);
    let body = FunctionBody::new((*func).sig, (*func).code.offset(), code.begin(), code.end());
    validate_function_body(ret, zone, enabled_features, module, detected_features, &raw const body);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileLazyTimingScope {
    pub counters: *mut Counters,
    pub timer: ElapsedTimer,
}

impl CompileLazyTimingScope {
    #[inline]
    pub unsafe fn new(counters: *mut Counters) -> Self {
        let mut this = Self { counters, timer: ElapsedTimer::new() };
        ElapsedTimer::start(&raw mut this.timer);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        let elapsed = ElapsedTimer::elapsed(&raw const (*this).timer);
        TimedHistogram::add_timed_sample(Counters::wasm_lazy_compile_time((*this).counters), elapsed);
    }
}

impl modules_fuzztest::New<*mut Counters, false, (), (), (), false> for CompileLazyTimingScope {
    #[inline(always)]
    unsafe fn new(counters: *mut Counters) -> Self { CompileLazyTimingScope::new(counters) }
}

impl Destroy<(), (), (), 0, 0, 0> for CompileLazyTimingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CompileLazyTimingScope::destroy(this) }
}

/// Triggered by the WasmCompileLazy builtin.
pub unsafe fn compile_lazy(isolate: *mut Isolate, native_module: *mut NativeModule, func_index: i32) {
    let mut counters = Isolate::counters(isolate);
    // Put the timer scope around everything, including the {CodeSpaceWriteScope}
    // and its destruction, to measure complete overhead (apart from the runtime
    // function itself, which has constant overhead).
    rt::scoped!(optional_2<CompileLazyTimingScope, OptionalMoveBaseCompileLazyTimingScope>, lazy_compile_time_scope = optional_2::<CompileLazyTimingScope, OptionalMoveBaseCompileLazyTimingScope>::new());
    if TimeTicks::is_high_resolution() {
        optional_2::<CompileLazyTimingScope, OptionalMoveBaseCompileLazyTimingScope>::emplace::<Counters>(
            &raw mut lazy_compile_time_scope,
            &raw mut counters,
        );
    }
    if FlagValues::TRACE_WASM_LAZY_COMPILATION.to_bool() {
        print_f(c"Compiling wasm-function#%d.\n".as_ptr(), rt::va!(func_index));
    }
    let compilation_state = impl_(NativeModule::compilation_state(native_module));
    let is_in_debug_state = NativeModule::is_in_debug_state(native_module);
    let tiers = get_lazy_compilation_tiers(native_module, func_index as u32, is_in_debug_state);
    let mut blocking_unit = WasmCompilationUnit::new(
        func_index,
        tiers.blocking_tier,
        if !matches!(is_in_debug_state, DebugState::NotDebugging) {
            ForDebugging::ForDebugging
        } else {
            ForDebugging::NotForDebugging
        },
        ALREADY_VALIDATED,
    );
    rt::scoped!(CompilationEnv, env = CompilationEnv::for_module(native_module));
    let mut detected_features = WasmDetectedFeatures::new();
    rt::object!(
        WasmCompilationResult,
        result = WasmCompilationUnit::execute_compilation(
            &raw mut blocking_unit,
            &raw mut env,
            rt::scoped(CompilationStateImpl::get_wire_bytes_storage(compilation_state)).0.get(),
            NativeModule::counter_updates(native_module),
            &raw mut detected_features
        )
    );
    CompilationStateImpl::on_detected_features(compilation_state, detected_features);
    // The module was fully validated before starting its execution, so lazy
    // compilation cannot fail.
    check!(WasmCompilationResult::succeeded(result), c"result.succeeded()");
    rt::object!(code_ref_scope = WasmCodeRefScope::construct());
    let mut code = NativeModule::publish_code(native_module, NativeModule::add_compiled_code(native_module, result));
    if code.is_null() {
        // Publishing only fails when well-known import assumptions in TurboFan code
        // were invalidated concurrently. Simply return; jumping to the jump table
        // slot will retry lazy compilation (unless another thread compiled the
        // function in the meantime).
        return;
    }
    if NativeModule::log_code(native_module) {
        WasmEngine::log_code(
            get_wasm_engine(),
            vector_of_with_size::<*mut *mut WasmCode, Vector<*mut WasmCode>>(&raw mut code, 1),
        );
        // Log the code immediately in the current isolate.
        WasmEngine::log_outstanding_codes_for_isolate(get_wasm_engine(), isolate);
    }
    StatsCounter::increment(Counters::wasm_lazily_compiled_functions(counters), 1);
    if (*V8_FLAGS.p()).wasm_lazy_compilation.to_bool() && (tiers.blocking_tier as i8) < tiers.nonblocking_tier as i8 {
        let nonblocking_unit = WasmCompilationUnit::new(
            func_index,
            tiers.nonblocking_tier,
            ForDebugging::NotForDebugging,
            ALREADY_VALIDATED,
        );
        CompilationStateImpl::commit_nonblocking_compilation_unit(compilation_state, nonblocking_unit);
    }
}

pub unsafe fn is_cross_instance_call(obj: TaggedObject, isolate: *mut Isolate) -> bool {
    obj.base.eq(ReadOnlyRoots::from_isolate(isolate).wasm_cross_instance_call_symbol().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackMaker {
    pub isolate: *mut Isolate,
    pub instance_data: Tagged<WasmTrustedInstanceData>,
    pub result: UniqueArray<CallSiteFeedback>,
    pub seen_calls: i32,
    pub num_imported_functions: i32,
    pub func_index: i32,
    pub cache_usage: i32,
    pub targets_cache: array<i32, 4>,
    pub counts_cache: array<i32, 4>,
    pub has_non_inlineable_targets: bool,
    /// If we add more call targets than MAX_POLYMORPHISM while processing the
    /// feedback, treat it as megamorphic.
    pub is_megamorphic: bool,
}

impl FeedbackMaker {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <UniqueArray<CallSiteFeedback>>::destroy_2(&raw mut (*this).result); }

    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        trusted_instance_data: Tagged<WasmTrustedInstanceData>,
        func_index: i32,
        num_calls: i32,
    ) -> Self {
        let mut this = Self {
            isolate,
            instance_data: trusted_instance_data,
            result: rt::room!(UniqueArray<CallSiteFeedback>),
            seen_calls: 0,
            num_imported_functions: 0,
            func_index: 0,
            cache_usage: 0,
            targets_cache: rt::room!(array<i32, 4>),
            counts_cache: rt::room!(array<i32, 4>),
            has_non_inlineable_targets: false,
            is_megamorphic: false,
        };
        <UniqueArray<CallSiteFeedback>>::new_for_overwrite_call_site_feedback(&raw mut this.result, num_calls as usize);
        this.seen_calls = 0;
        this.num_imported_functions =
            (*WasmTrustedInstanceData::module(trusted_instance_data.arrow())).num_imported_functions as i32;
        this.func_index = func_index;
        this.cache_usage = 0;
        this.has_non_inlineable_targets = false;
        this.is_megamorphic = false;
        this
    }

    #[inline]
    pub unsafe fn add_call_ref_candidate(this: *mut Self, funcref: Tagged<WasmFuncRef>, count: i32) {
        let internal_function =
            WasmFuncRef::internal(funcref.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate));
        // Discard cross-instance calls, as we can only inline same-instance code.
        if WasmInternalFunction::implicit_arg(internal_function.arrow()).base.base.ne((*this).instance_data.base.base) {
            (*this).has_non_inlineable_targets = true;
            return;
        }
        // Discard imports for now.
        if WasmInternalFunction::function_index(internal_function.arrow()) < (*this).num_imported_functions {
            (*this).has_non_inlineable_targets = true;
            return;
        }
        Self::add_call(this, WasmInternalFunction::function_index(internal_function.arrow()), count);
    }

    #[inline]
    pub unsafe fn add_call_indirect_candidate(this: *mut Self, target_truncated_obj: TaggedObject, count: i32) {
        // Discard cross-instance calls, as we can only inline same-instance code.
        if is_cross_instance_call(target_truncated_obj, (*this).isolate) {
            (*this).has_non_inlineable_targets = true;
            return;
        }
        let target_truncated_smi = cast::<TaggedObject, TaggedSmi, Smi, Object>(target_truncated_obj);
        // We need to map a truncated call target back to a function index.
        // Generally there may be multiple jump tables if code spaces are far apart
        // (to ensure that direct calls can always use a near call to the closest
        // jump table).
        // However, here we are always handling call targets that are originally
        // from the `WasmDispatchTable`, whose entries are always targets pointing
        // into the main jump table, so we only need to check against that.

        // Feedback data is untrusted. An invalid handle could lead to an OOB read
        // from the `WasmCodePointerTable`, which either crashes or returns some
        // garbage. Only look up the target address in the current NativeModule: a
        // target from a foreign module is not an inline candidate, and looking it
        // up across all modules via `WasmCodeManager::lookup_code` could race with
        // concurrent teardown of that foreign module.
        // The CHECK here is mostly just there to silence a false positive report
        // by the sandbox crash filter about an OOB read.
        let untrusted_code_pointer = target_truncated_smi.value() as u32;
        let _cmp = cmp_lt_impl_lhs_u32_2(untrusted_code_pointer, WasmCodePointer::INDEX_SPACE_SIZE);
        rt::check!(_cmp, v8_fatal, c"untrusted_code_pointer < WasmCodePointer::kIndexSpaceSize");
        let handle = WasmCodePointer::with_value(untrusted_code_pointer);
        let entry = WasmCodePointerTable::get_entrypoint_without_signature_check(
            get_process_wide_wasm_code_pointer_table(),
            handle,
        );
        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        let code = NativeModule::lookup(WasmTrustedInstanceData::native_module((*this).instance_data.arrow()), entry);
        if code.is_null() || WasmCode::is_anonymous(code) {
            // Was not in the main table (e.g., because it's an imported function).
            (*this).has_non_inlineable_targets = true;
            return;
        }
        let func_idx = WasmCode::index(code) as u32;
        Self::add_call(this, func_idx as i32, count);
    }

    #[inline]
    pub unsafe fn add_call(this: *mut Self, target: i32, count: i32) {
        // If we add too many calls, treat it as megamorphic.
        if (*this).cache_usage as usize == (*this).targets_cache.size() || (*this).is_megamorphic {
            (*this).is_megamorphic = true;
            return;
        }
        // Keep the cache sorted (using insertion-sort), highest count first.
        let mut insertion_index: i32 = 0;
        while insertion_index < (*this).cache_usage
            && *array::<i32, 4>::index(&raw mut (*this).counts_cache, insertion_index as usize) >= count
        {
            insertion_index += 1;
        }
        let mut shifted_index = (*this).cache_usage.wrapping_sub(1);
        while shifted_index >= insertion_index {
            *array::<i32, 4>::index(&raw mut (*this).targets_cache, shifted_index.wrapping_add(1) as usize) =
                *array::<i32, 4>::index(&raw mut (*this).targets_cache, shifted_index as usize);
            *array::<i32, 4>::index(&raw mut (*this).counts_cache, shifted_index.wrapping_add(1) as usize) =
                *array::<i32, 4>::index(&raw mut (*this).counts_cache, shifted_index as usize);
            shifted_index = shifted_index.wrapping_sub(1);
        }
        *array::<i32, 4>::index(&raw mut (*this).targets_cache, insertion_index as usize) = target;
        *array::<i32, 4>::index(&raw mut (*this).counts_cache, insertion_index as usize) = count;
        (*this).cache_usage = (*this).cache_usage.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn has_target_cached(this: *mut Self, target: i32) -> bool {
        let end = array::<i32, 4>::begin(&raw mut (*this).targets_cache).add((*this).cache_usage as isize);
        !eq_wrap_iter::<i32>(
            find_ptr___wrap_iter_6::<i32>(array::<i32, 4>::begin(&raw mut (*this).targets_cache), end, target),
            end,
        )
    }

    #[inline]
    pub unsafe fn add_result(this: *mut Self, feedback: *mut CallSiteFeedback) {
        CallSiteFeedback::assign(
            <UniqueArray<CallSiteFeedback>>::index_3(&raw const (*this).result, (*this).seen_calls as usize),
            feedback,
        );
        (*this).seen_calls = (*this).seen_calls.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn finalize_call(this: *mut Self) {
        if (*this).is_megamorphic {
            if (*V8_FLAGS.p()).trace_wasm_inlining.to_bool() {
                print_f(
                    c"[function %d: call #%d: megamorphic]\n".as_ptr(),
                    rt::va!((*this).func_index, (*this).seen_calls),
                );
            }
            {
                rt::temp!(t, CallSiteFeedback);
                CallSiteFeedback::create_megamorphic(t.p());
                Self::add_result(this, t.live());
            }
        } else if (*this).cache_usage == 0 {
            Self::add_result(this, &mut rt::scoped(CallSiteFeedback::new()).0);
        } else if (*this).cache_usage == 1 {
            if (*V8_FLAGS.p()).trace_wasm_inlining.to_bool() {
                print_f(
                    c"[function %d: call #%d inlineable (monomorphic)]\n".as_ptr(),
                    rt::va!((*this).func_index, (*this).seen_calls),
                );
            }
            Self::add_result(
                this,
                &mut rt::scoped(CallSiteFeedback::with_function_index(
                    *array::<i32, 4>::index(&raw mut (*this).targets_cache, 0),
                    *array::<i32, 4>::index(&raw mut (*this).counts_cache, 0),
                ))
                .0,
            );
        } else {
            if (*V8_FLAGS.p()).trace_wasm_inlining.to_bool() {
                print_f(
                    c"[function %d: call #%d inlineable (polymorphic %d)]\n".as_ptr(),
                    rt::va!((*this).func_index, (*this).seen_calls, (*this).cache_usage),
                );
            }
            let polymorphic = rt::operator_new(rt::array_size::<PolymorphicCase>((*this).cache_usage as usize, 0))
                as *mut PolymorphicCase;
            let mut i: i32 = 0;
            while i < (*this).cache_usage {
                (*polymorphic.offset(i as isize)).function_index =
                    *array::<i32, 4>::index(&raw mut (*this).targets_cache, i as usize);
                (*polymorphic.offset(i as isize)).absolute_call_frequency =
                    *array::<i32, 4>::index(&raw mut (*this).counts_cache, i as usize);
                i += 1;
            }
            Self::add_result(
                this,
                &mut rt::scoped(CallSiteFeedback::with_polymorphic_cases(polymorphic, (*this).cache_usage)).0,
            );
        }
        CallSiteFeedback::set_has_non_inlineable_targets(
            <UniqueArray<CallSiteFeedback>>::index_3(
                &raw const (*this).result,
                (*this).seen_calls.wrapping_sub(1) as usize,
            ),
            (*this).has_non_inlineable_targets,
        );
        // TODO(mliedtke): Have a better representation that merges these properties
        // into one object.
        (*this).has_non_inlineable_targets = false;
        (*this).is_megamorphic = false;
        (*this).cache_usage = 0;
    }

    #[inline]
    pub unsafe fn set_has_non_inlineable_targets(this: *mut Self) { (*this).has_non_inlineable_targets = true; }

    #[inline]
    pub unsafe fn set_megamorphic(this: *mut Self) { (*this).is_megamorphic = true; }

    /// {get_result} can only be called on a r-value reference to make it more
    /// obvious at call sites that {this} should not be used after this operation.
    #[inline]
    pub unsafe fn get_result(ret: *mut UniqueArray<CallSiteFeedback>, this: *mut Self) {
        <UniqueArray<CallSiteFeedback>>::construct_from_call_site_feedback(ret, &raw mut (*this).result);
    }
}

impl rt::Destroy for FeedbackMaker {
    #[inline(always)]
    unsafe fn destroy(this: *mut FeedbackMaker) { FeedbackMaker::destroy(this) }
}

impl TransitiveTypeFeedbackProcessor {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        trusted_instance_data: Tagged<WasmTrustedInstanceData>,
    ) {
        _ = PerThreadAssertScopeEmpty::<false>::new();
        (*this).isolate = isolate;
        (*this).instance_data = trusted_instance_data;
        (*this).module = WasmTrustedInstanceData::module(trusted_instance_data.arrow());
        (*this).mutex_guard =
            LockGuard::<Mutex>::new(&raw mut (*((*this).module as *mut WasmModule)).type_feedback.mutex);
        (*this).feedback_for_function =
            &raw mut (*((*this).module as *mut WasmModule)).type_feedback.feedback_for_function;
        SetI32Allocator::construct(&raw mut (*this).queue);
    }

    pub unsafe fn process_all(isolate: *mut Isolate, trusted_instance_data: Tagged<WasmTrustedInstanceData>) {
        rt::object!(ttfp = Self::construct(isolate, trusted_instance_data));
        let module = NativeModule::module(WasmTrustedInstanceData::native_module(trusted_instance_data.arrow()));
        let mut func_index = (*module).num_imported_functions as i32;
        while func_index < VectorWasmFunction::size(&raw const (*module).functions) as i32 {
            SetI32Allocator::insert_4(&raw mut (*ttfp).queue, &raw const func_index);
            func_index = func_index.wrapping_add(1);
        }
        Self::process_queue(ttfp);
    }

    pub unsafe fn process_function(this: *mut Self, func_index: i32) {
        let which_vector = declared_function_index((*this).module, func_index);
        let maybe_feedback = <TaggedArrayBase<FixedArray, Object>>::get(
            WasmTrustedInstanceData::feedback_vectors((*this).instance_data.arrow()).arrow()
                as *const TaggedArrayBase<FixedArray, Object>,
            which_vector as u32,
        );
        if !is_fixed_array(maybe_feedback) {
            return;
        }
        let feedback = cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(maybe_feedback);
        let call_targets = Vector::<u32>::from_span(<UniqueArray<u32>>::as_span(
            &raw const (*UnorderedMapFunctionTypeFeedback::index_move(
                &raw mut (*((*this).module as *mut WasmModule)).type_feedback.feedback_for_function,
                &mut (func_index as u32),
            ))
            .call_targets,
        ));
        // For each entry in {call_targets}, there are two {Object} slots in the
        // {feedback} vector:
        // +--------------------------+-----------------------------+----------------+
        // |        Call Type         |      Feedback: Entry 1      |    Entry 2     |
        // +-------------------------+------------------------------+----------------+
        // | direct                   | Smi(count)                  | Smi(0), unused |
        // +--------------------------+-----------------------------+----------------+
        // | ref, uninitialized       | Smi(0)                      | Smi(0)         |
        // | ref, monomorphic         | WasmFuncRef(target)         | Smi(count>0)   |
        // | ref, polymorphic         | FixedArray                  | Undefined      |
        // | ref, megamorphic         | MegamorphicSymbol           | Undefined      |
        // +--------------------------+-----------------------------+----------------+
        // | indirect, uninitialized  | Smi(0)                      | Smi(0)         |
        // | indirect, monomorphic    | Smi(truncated_target)       | Smi(count>0)   |
        // | indirect, wrong instance | WasmCrossInstanceCallSymbol | Smi(count>0)   |
        // | indirect, polymorphic    | FixedArray                  | Undefined      |
        // | indirect, megamorphic    | MegamorphicSymbol           | Undefined      |
        // +--------------------------+-----------------------------+----------------+
        // The FixedArray entries for the polymorphic cases look like the monomorphic
        // entries in the feedback vector itself, i.e., they can a (truncated) target,
        // or the wrong instance sentinel (for cross-instance call_indirect).
        // See {UpdateCallRefOrIndirectIC} in {wasm.tq} for how this is written.
        // Since this is combining untrusted data ({feedback} vector on the JS heap)
        // with trusted data ({call_targets}), make sure to avoid an OOB access.
        let checked_feedback_length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            feedback.arrow() as *const FixedArrayBase,
        ));
        // The first slot is reserved for total invocation count.
        let _cmp = cmp_eq_impl_usize(
            checked_feedback_length,
            call_targets
                .size()
                .wrapping_mul(FeedbackConstants::SLOTS_PER_INSTRUCTION as usize)
                .wrapping_add(FeedbackConstants::HEADER_SLOTS as usize),
        );
        rt::check!(_cmp, v8_fatal, c"checked_feedback_length == call_targets.size() * FeedbackConstants::kSlotsPerInstruction + FeedbackConstants::kHeaderSlots");
        rt::scoped!(
            FeedbackMaker,
            fm = FeedbackMaker::new(
                (*this).isolate,
                (*this).instance_data,
                func_index,
                (checked_feedback_length.wrapping_sub(FeedbackConstants::HEADER_SLOTS as u32)
                    / FeedbackConstants::SLOTS_PER_INSTRUCTION as u32) as i32
            )
        );
        let mut i = FeedbackConstants::HEADER_SLOTS as u32;
        while i < checked_feedback_length {
            let sentinel_or_target = *call_targets.index(
                (i.wrapping_sub(FeedbackConstants::HEADER_SLOTS as u32)
                    / FeedbackConstants::SLOTS_PER_INSTRUCTION as u32) as usize,
            );
            let first_slot = <TaggedArrayBase<FixedArray, Object>>::get(
                feedback.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            );
            let second_slot = <TaggedArrayBase<FixedArray, Object>>::get(
                feedback.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i + 1,
            );
            if sentinel_or_target != FunctionTypeFeedback::CALL_REF
                && sentinel_or_target != FunctionTypeFeedback::CALL_INDIRECT
            {
                // Direct call counts.
                let count = Smi::to_int(first_slot);
                // TODO(dlehmann): Currently, TurboFan assumes that we add feedback even
                // if the call count is zero. Once TurboFan is gone, revisit if we can
                // avoid this (similar to how we do for call_ref/call_indirect today).
                FeedbackMaker::add_call(&raw mut fm, sentinel_or_target as i32, count);
            } else if is_smi_object(second_slot) && Smi::to_int(second_slot) == 0 {
                // Uninitialized call_ref or call_indirect.
                if (*V8_FLAGS.p()).trace_wasm_inlining.to_bool() {
                    print_f(
                        c"[function %d: call #%d: uninitialized]\n".as_ptr(),
                        rt::va!(
                            func_index,
                            i.wrapping_sub(FeedbackConstants::HEADER_SLOTS as u32)
                                / FeedbackConstants::SLOTS_PER_INSTRUCTION as u32
                        ),
                    );
                }
            } else if is_wasm_func_ref(first_slot) {
                // Monomorphic call_ref.
                let count = Smi::to_int(second_slot);
                FeedbackMaker::add_call_ref_candidate(
                    &raw mut fm,
                    cast::<TaggedObject, Tagged<WasmFuncRef>, WasmFuncRef, Object>(first_slot),
                    count,
                );
            } else if is_smi_object(first_slot) || is_cross_instance_call(first_slot, (*this).isolate) {
                // Monomorphic call_indirect.
                let count = Smi::to_int(second_slot);
                FeedbackMaker::add_call_indirect_candidate(&raw mut fm, first_slot, count);
            } else if is_fixed_array(first_slot) {
                // Polymorphic call_ref or call_indirect.
                let polymorphic = cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(first_slot);
                let checked_polymorphic_length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(
                    &mut FixedArrayBase::ulength(polymorphic.arrow() as *const FixedArrayBase),
                );
                let _cmp = cmp_le_impl_u32_2(
                    checked_polymorphic_length,
                    FeedbackConstants::SLOTS_PER_INSTRUCTION * MAX_POLYMORPHISM,
                );
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"checked_polymorphic_length <= FeedbackConstants::kSlotsPerInstruction * kMaxPolymorphism"
                );
                if sentinel_or_target == FunctionTypeFeedback::CALL_REF {
                    let mut j: u32 = 0;
                    while j < checked_polymorphic_length {
                        let target = cast::<TaggedObject, Tagged<WasmFuncRef>, WasmFuncRef, Object>(<TaggedArrayBase<
                            FixedArray,
                            Object,
                        >>::get(
                            polymorphic.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                            j,
                        ));
                        let count = Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
                            polymorphic.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                            j + 1,
                        ));
                        FeedbackMaker::add_call_ref_candidate(&raw mut fm, target, count);
                        j = j.wrapping_add(FeedbackConstants::SLOTS_PER_INSTRUCTION as u32);
                    }
                } else {
                    let mut j: u32 = 0;
                    while j < checked_polymorphic_length {
                        let target = <TaggedArrayBase<FixedArray, Object>>::get(
                            polymorphic.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                            j,
                        );
                        let count = Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
                            polymorphic.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                            j + 1,
                        ));
                        FeedbackMaker::add_call_indirect_candidate(&raw mut fm, target, count);
                        j = j.wrapping_add(FeedbackConstants::SLOTS_PER_INSTRUCTION as u32);
                    }
                }
            } else if first_slot.base.eq(ReadOnlyRoots::from_isolate((*this).isolate)
                .megamorphic_symbol()
                .base
                .base
                .base)
            {
                FeedbackMaker::set_megamorphic(&raw mut fm);
            } else {
                unreachable!();
            }
            if (*V8_FLAGS.p()).wasm_deopt.to_bool()
                && first_slot.base.ne(ReadOnlyRoots::from_isolate((*this).isolate).megamorphic_symbol().base.base.base)
            {
                // If we already had feedback for this call, also add the already existing
                // feedback to prevent deopt loops where two different instantiations
                // (which have their own on-heap feedback vector) to "flip-flop" between
                // their inlining decisions potentially causing deopt loops.
                let existing = &raw const (*UnorderedMapFunctionTypeFeedback::index_move(
                    (*this).feedback_for_function,
                    &mut (func_index as u32),
                ))
                .feedback_vector;
                let feedback_index = (i.wrapping_sub(FeedbackConstants::HEADER_SLOTS as u32)
                    / FeedbackConstants::SLOTS_PER_INSTRUCTION as u32) as usize;
                if feedback_index < <UniqueArray<CallSiteFeedback>>::size(existing) {
                    let old_feedback =
                        <UniqueArray<CallSiteFeedback>>::index_3(existing, feedback_index) as *const CallSiteFeedback;
                    if CallSiteFeedback::has_non_inlineable_targets(old_feedback) {
                        FeedbackMaker::set_has_non_inlineable_targets(&raw mut fm);
                    }
                    if CallSiteFeedback::is_megamorphic(old_feedback) {
                        FeedbackMaker::set_megamorphic(&raw mut fm);
                    }
                    let mut j: i32 = 0;
                    while j < CallSiteFeedback::num_cases(old_feedback) {
                        let old_target_function_index = CallSiteFeedback::function_index(old_feedback, j);
                        // If the new feedback already contains the target, we do not touch
                        // the call count.
                        if !FeedbackMaker::has_target_cached(&raw mut fm, old_target_function_index) {
                            FeedbackMaker::add_call(
                                &raw mut fm,
                                old_target_function_index,
                                CallSiteFeedback::call_count(old_feedback, j),
                            );
                            // There shouldn't be any imported functions in there as they can't
                            // be inlined. If this DCHECK is invalidated,
                            // has_non_inlineable_targets would need to be updated here to
                            // reflect that.
                        }
                        j += 1;
                    }
                }
            }
            FeedbackMaker::finalize_call(&raw mut fm);
            i = i.wrapping_add(FeedbackConstants::SLOTS_PER_INSTRUCTION as u32);
        }
        let mut result = rt::room!(UniqueArray<CallSiteFeedback>);
        FeedbackMaker::get_result(&raw mut result, &raw mut fm);
        let _result = rt::guard(&raw mut result);
        Self::enqueue_callees(
            this,
            Vector::<CallSiteFeedback>::from_span(<UniqueArray<CallSiteFeedback>>::as_span(&raw const result)),
        );
        <UniqueArray<CallSiteFeedback>>::assign_3(
            &raw mut (*UnorderedMapFunctionTypeFeedback::index_move(
                (*this).feedback_for_function,
                &mut (func_index as u32),
            ))
            .feedback_vector,
            &raw mut result,
        );
        (*UnorderedMapFunctionTypeFeedback::index_move((*this).feedback_for_function, &mut (func_index as u32)))
            .num_invocations =
            cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                feedback.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                0,
            ))
            .value();
    }
}

pub unsafe fn trigger_tier_up(
    isolate: *mut Isolate,
    trusted_instance_data: Tagged<WasmTrustedInstanceData>,
    func_index: i32,
) {
    let native_module = WasmTrustedInstanceData::native_module(trusted_instance_data.arrow());
    let compilation_state = impl_(NativeModule::compilation_state(native_module));
    let tiering_unit =
        WasmCompilationUnit::new(func_index, ExecutionTier::Turbofan, ForDebugging::NotForDebugging, ALREADY_VALIDATED);
    let module = NativeModule::module(native_module);
    let priority: i32 = {
        let _mutex_guard =
            rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(module as *mut WasmModule)).type_feedback.mutex));
        let array_index = declared_function_index(module, func_index);
        AtomicBasePerThreadSynchState::store(
            &raw mut (*WasmTrustedInstanceData::tiering_budget_array(trusted_instance_data.arrow())
                .offset(array_index as isize))
            .base
            .base,
            (*V8_FLAGS.p()).wasm_tiering_budget.to_i32() as u32,
            MEMORY_ORDER_RELAXED,
        );
        let stored_priority = &raw mut (*UnorderedMapFunctionTypeFeedback::index_move(
            &raw mut (*(module as *mut WasmModule)).type_feedback.feedback_for_function,
            &mut (func_index as u32),
        ))
        .tierup_priority;
        if *stored_priority < MAX_INT {
            *stored_priority = (*stored_priority).wrapping_add(1);
        }
        *stored_priority
    };
    // Only create a compilation unit if this is the first time we detect this
    // function as hot (priority == 1), or if the priority increased
    // significantly. The latter is assumed to be the case if the priority
    // increased at least to four, and is a power of two.
    if priority == 2 || !is_power_of_two_i32(priority) {
        return;
    }
    // Before adding the tier-up unit or increasing priority, process type
    // feedback for best code generation.
    if (*V8_FLAGS.p()).wasm_inlining.to_bool() {
        // TODO(jkummerow): we could have collisions here if different instances
        // of the same module have collected different feedback. If that ever
        // becomes a problem, figure out a solution.
        TransitiveTypeFeedbackProcessor::process(isolate, trusted_instance_data, func_index);
    }
    CompilationStateImpl::add_nonblocking_priority_compilation_unit(compilation_state, tiering_unit, priority as usize);
}

pub unsafe fn tier_up_now_for_testing(
    isolate: *mut Isolate,
    trusted_instance_data: Tagged<WasmTrustedInstanceData>,
    func_index: i32,
) {
    let native_module = WasmTrustedInstanceData::native_module(trusted_instance_data.arrow());
    if (*V8_FLAGS.p()).wasm_inlining.to_bool() {
        TransitiveTypeFeedbackProcessor::process(isolate, trusted_instance_data, func_index);
    }
    WasmEngine::compile_function(get_wasm_engine(), native_module, func_index as u32, ExecutionTier::Turbofan);
    check!(
        !CompilationState::failed(NativeModule::compilation_state(native_module)),
        c"!native_module->compilation_state()->failed()"
    );
}

pub unsafe fn tier_up_all_for_testing(isolate: *mut Isolate, trusted_instance_data: Tagged<WasmTrustedInstanceData>) {
    let native_module = WasmTrustedInstanceData::native_module(trusted_instance_data.arrow());
    let mod_ = NativeModule::module(native_module);
    rt::object!(code_ref_scope = WasmCodeRefScope::construct());
    let start = (*mod_).num_imported_functions;
    let end = start.wrapping_add((*mod_).num_declared_functions);
    for func_index in start..end {
        if !NativeModule::has_code_with_tier(native_module, func_index, ExecutionTier::Turbofan) {
            tier_up_now_for_testing(isolate, trusted_instance_data, func_index as i32);
        }
    }
}

pub unsafe fn initialize_compilation_for_testing(native_module: *mut NativeModule) {
    CompilationStateImpl::initialize_compilation_progress(
        impl_(NativeModule::compilation_state(native_module)),
        std::ptr::null_mut::<ProfileInformation>(),
    );
}

/// Publish a set of detected features in a given isolate. If this is the initial
/// compilation, also the "kWasmModuleCompilation" use counter is incremented to
/// serve as a baseline for the other detected features.
pub unsafe fn publish_detected_features(
    detected_features: WasmDetectedFeatures,
    isolate: *mut Isolate,
    is_initial_compilation: bool,
) {
    // Check that every staging or shipping feature has a use counter as that is
    // the main point of tracking used features.
    rt::object!(SmallVector<UseCounterFeature, 26>, use_counter_features = <SmallVector<UseCounterFeature, 26>>::construct_26());
    if is_initial_compilation {
        // Always set the WasmModuleCompilation feature as a baseline for the other
        // features. Note that we also track instantiation, but the number of
        // compilations and instantiations are pretty unrelated.
        <SmallVector<UseCounterFeature, 26>>::push_back(use_counter_features, UseCounterFeature::WasmModuleCompilation);
    }
    for at_1 in rt::each_in(USE_COUNTERS.p()) {
        let pair { first: wasm_feature, second: feature } = *at_1;
        if !detected_features.base.contains(wasm_feature) {
            continue;
        }
        <SmallVector<UseCounterFeature, 26>>::push_back(use_counter_features, feature);
    }
    if <SmallVector<UseCounterFeature, 26>>::empty(use_counter_features) {
        return;
    }
    Isolate::count_usage_vector(
        isolate,
        vector_of::<SmallVector<UseCounterFeature, 26>, UseCounterFeature>(use_counter_features)
            .to_use_counter_feature_vector(),
    );
    // Help differential fuzzers avoid detecting known/intentional platform-
    // specific differences.
    if (*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool() {
        if detected_features.has_relaxed_simd() {
            print_f(c"Warning: This run cannot be compared across architectures.\n".as_ptr(), rt::va!());
        }
    }
}

pub static USE_COUNTERS: rt::Const<[pair<WasmDetectedFeature, UseCounterFeature>; 25]> = rt::Const::new([
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::shared_memory,
        second: UseCounterFeature::WasmSharedMemory,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::reftypes,
        second: UseCounterFeature::WasmRefTypes,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::simd,
        second: UseCounterFeature::WasmSimdOpcodes,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::threads,
        second: UseCounterFeature::WasmThreadOpcodes,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::legacy_eh,
        second: UseCounterFeature::WasmExceptionHandling,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::memory64,
        second: UseCounterFeature::WasmMemory64,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::multi_memory,
        second: UseCounterFeature::WasmMultiMemory,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::gc,
        second: UseCounterFeature::WasmGC,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::gc_allocation,
        second: UseCounterFeature::WasmGCAllocation,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::imported_strings,
        second: UseCounterFeature::WasmImportedStrings,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::imported_strings_utf8,
        second: UseCounterFeature::WasmImportedStringsUtf8,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::return_call,
        second: UseCounterFeature::WasmReturnCall,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::extended_const,
        second: UseCounterFeature::WasmExtendedConst,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::relaxed_simd,
        second: UseCounterFeature::WasmRelaxedSimd,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::exnref,
        second: UseCounterFeature::WasmExnRef,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::typed_funcref,
        second: UseCounterFeature::WasmTypedFuncRef,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::jspi,
        second: UseCounterFeature::WasmJavaScriptPromiseIntegration,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::branch_hinting,
        second: UseCounterFeature::WasmBranchHinting,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::multi_value,
        second: UseCounterFeature::WasmMultiValue,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::bulk_memory,
        second: UseCounterFeature::WasmBulkMemory,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::mutable_globals,
        second: UseCounterFeature::WasmMutableGlobals,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::non_trapping_float_to_int,
        second: UseCounterFeature::WasmNonTrappingFloatToInt,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::sign_extension_ops,
        second: UseCounterFeature::WasmSignExtensionOps,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::custom_descriptors,
        second: UseCounterFeature::WasmCustomDescriptors,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::wide_arithmetic,
        second: UseCounterFeature::WasmWideArithmetic,
    },
]);

/// Returns the start offset of a given import, for use in error messages.
/// The module_name payload is preceded by an i32v giving its length. That i32v
/// is preceded by another i32v, which is either a type index (specifying the
/// type of the previous import) or the imports count (in case of the first
/// import). So we scan backwards as long as we find non-last LEB bytes there.
pub unsafe fn import_start_offset(wire_bytes: ConstVector<u8>, module_name_start: u32) -> u32 {
    let mut offset = module_name_start.wrapping_sub(1); // Last byte of the string length.
    while offset > 0 && (*wire_bytes.index((offset - 1) as usize) & 0x80) != 0 {
        offset -= 1;
    }
    offset
}

/// Validates the signatures of recognized compile-time imports, and stores
/// them on the {module}'s {well_known_imports} list.
pub unsafe fn validate_and_set_builtin_imports(
    ret: *mut WasmError,
    module: *const WasmModule,
    wire_bytes: ConstVector<u8>,
    imports: *const CompileTimeImports,
    detected: *mut WasmDetectedFeatures,
) {
    if CompileTimeImports::empty(imports) {
        WasmError::construct(ret);
        return;
    }
    rt::scoped!(VectorWellKnownImport, statuses = VectorWellKnownImport::new());
    VectorWellKnownImport::reserve_3(&raw mut statuses, (*module).num_imported_functions as usize);
    let mut i: usize = 0;
    while i < VectorWasmImport::size(&raw const (*module).import_table) {
        'next: {
            let import = VectorWasmImport::index_const(&raw const (*module).import_table, i);
            // When magic string imports are requested, check that imports with the
            // string constant module name are globals of the right type.
            if CompileTimeImports::has_string_constants(
                imports,
                span::<u8, *const u8>::from_r_2(
                    wire_bytes.sub_vector(
                        (*import).module_name.offset() as usize,
                        (*import).module_name.end_offset() as usize,
                    ),
                ),
            ) {
                if (*import).kind != EXTERNAL_GLOBAL
                    || !(*VectorWasmGlobal::index_const(&raw const (*module).globals, (*import).index as usize))
                        .type_
                        .base
                        .is_reference_to(generic_kind::EXTERN)
                    || (*VectorWasmGlobal::index_const(&raw const (*module).globals, (*import).index as usize))
                        .mutability
                        != false
                {
                    rt::local!(
                        name = TruncatedUserString::construct_with_start(
                            wire_bytes.data().offset((*import).field_name.offset() as isize),
                            (*import).field_name.length() as usize
                        )
                    );
                    WasmError::construct_with_offset_and_format(
                        ret,
                        import_start_offset(wire_bytes, (*import).module_name.offset()),
                        c"String constant import #%zu \"%.*s\" must be an immutable global subtyping externref"
                            .as_ptr(),
                        rt::va!(i, TruncatedUserString::length(name), TruncatedUserString::start(name)),
                    );
                    return;
                }
            }
            // Check compile-time imported functions.
            if (*import).kind != EXTERNAL_FUNCTION && (*import).kind != EXTERNAL_EXACT_FUNCTION {
                break 'next;
            }
            let module_name = wire_bytes
                .sub_vector((*import).module_name.offset() as usize, (*import).module_name.end_offset() as usize);
            let min_interesting_length: usize = 10;
            if module_name.size() < min_interesting_length
                || !module_name.sub_vector(0, 5).eq_vector(static_one_byte_vector::<6>(rt::literal(b"wasm:\0")))
            {
                VectorWellKnownImport::push_back_move_move_4(&raw mut statuses, WellKnownImport::Uninstantiated);
                break 'next;
            }
            let collection = module_name.sub_vector_from(5);
            let mut status = WellKnownImport::Uninstantiated;
            let func = VectorWasmFunction::index_const(&raw const (*module).functions, (*import).index as usize);
            let sig = WasmModule::canonical_sig_id(module, (*func).sig_index);
            let field_name = (*import).field_name;
            let name = wire_bytes.sub_vector(field_name.offset() as usize, field_name.end_offset() as usize);
            // Not a loop; we just want to use `break` instead of very long else-if
            // cascades.
            'once: {
                if collection.eq_vector(static_one_byte_vector::<10>(rt::literal(b"js-string\0")))
                    && CompileTimeImports::contains(imports, CompileTimeImport::JsString)
                {
                    if name.eq_vector(static_one_byte_vector::<5>(rt::literal(b"cast\0"))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_E_R) {
                            status = WellKnownImport::StringCast;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*V8_FLAGS.p()).wasm_shared.to_bool()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_T_S)
                        {
                            status = WellKnownImport::StringCastShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t, basic_string<i8>);
                                rt::temp!(t_2, basic_string<i8>);
                                WasmError::construct_with_offset_and_format(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        }),
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t_2.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<5>(rt::literal(b"test\0"))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_R) {
                            status = WellKnownImport::StringTest;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*V8_FLAGS.p()).wasm_shared.to_bool()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_S)
                        {
                            status = WellKnownImport::StringTestShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t, basic_string<i8>);
                                rt::temp!(t_2, basic_string<i8>);
                                WasmError::construct_with_offset_and_format(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        }),
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t_2.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<13>(rt::literal(b"fromCharCode\0"))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_E_I) {
                            status = WellKnownImport::StringFromCharCode;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*V8_FLAGS.p()).wasm_shared.to_bool()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_T_I)
                        {
                            status = WellKnownImport::StringFromCharCodeShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t, basic_string<i8>);
                                rt::temp!(t_2, basic_string<i8>);
                                WasmError::construct_with_offset_and_format(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        }),
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t_2.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<14>(rt::literal(b"fromCodePoint\0"))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_E_I) {
                            status = WellKnownImport::StringFromCodePoint;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*V8_FLAGS.p()).wasm_shared.to_bool()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_T_I)
                        {
                            status = WellKnownImport::StringFromCodePointShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t, basic_string<i8>);
                                rt::temp!(t_2, basic_string<i8>);
                                WasmError::construct_with_offset_and_format(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        }),
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t_2.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<11>(rt::literal(b"charCodeAt\0"))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_RI) {
                            status = WellKnownImport::StringCharCodeAt;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*V8_FLAGS.p()).wasm_shared.to_bool()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_SI)
                        {
                            status = WellKnownImport::StringCharCodeAtShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t, basic_string<i8>);
                                rt::temp!(t_2, basic_string<i8>);
                                WasmError::construct_with_offset_and_format(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        }),
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t_2.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<12>(rt::literal(b"codePointAt\0"))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_RI) {
                            status = WellKnownImport::StringCodePointAt;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*V8_FLAGS.p()).wasm_shared.to_bool()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_SI)
                        {
                            status = WellKnownImport::StringCodePointAtShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t, basic_string<i8>);
                                rt::temp!(t_2, basic_string<i8>);
                                WasmError::construct_with_offset_and_format(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        }),
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t_2.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<7>(rt::literal(b"length\0"))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_R) {
                            status = WellKnownImport::StringLength;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*V8_FLAGS.p()).wasm_shared.to_bool()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_S)
                        {
                            status = WellKnownImport::StringLengthShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t, basic_string<i8>);
                                rt::temp!(t_2, basic_string<i8>);
                                WasmError::construct_with_offset_and_format(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        }),
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t_2.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<7>(rt::literal(b"concat\0"))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_E_RR) {
                            status = WellKnownImport::StringConcat;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*V8_FLAGS.p()).wasm_shared.to_bool()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_T_SS)
                        {
                            status = WellKnownImport::StringConcatShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t, basic_string<i8>);
                                rt::temp!(t_2, basic_string<i8>);
                                WasmError::construct_with_offset_and_format(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        }),
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t_2.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<10>(rt::literal(b"substring\0"))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_E_RII) {
                            status = WellKnownImport::StringSubstring;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*V8_FLAGS.p()).wasm_shared.to_bool()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_T_SII)
                        {
                            status = WellKnownImport::StringSubstringShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t, basic_string<i8>);
                                rt::temp!(t_2, basic_string<i8>);
                                WasmError::construct_with_offset_and_format(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        }),
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t_2.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<7>(rt::literal(b"equals\0"))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_RR) {
                            status = WellKnownImport::StringEquals;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*V8_FLAGS.p()).wasm_shared.to_bool()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_SS)
                        {
                            status = WellKnownImport::StringEqualsShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t, basic_string<i8>);
                                rt::temp!(t_2, basic_string<i8>);
                                WasmError::construct_with_offset_and_format(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        }),
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t_2.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<8>(rt::literal(b"compare\0"))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_RR) {
                            status = WellKnownImport::StringCompare;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*V8_FLAGS.p()).wasm_shared.to_bool()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_SS)
                        {
                            status = WellKnownImport::StringCompareShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t, basic_string<i8>);
                                rt::temp!(t_2, basic_string<i8>);
                                WasmError::construct_with_offset_and_format(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        }),
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t_2.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<18>(rt::literal(b"fromCharCodeArray\0"))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_E_A16II) {
                            status = WellKnownImport::StringFromWtf16Array;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*V8_FLAGS.p()).wasm_shared.to_bool()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_T_AS16II)
                        {
                            status = WellKnownImport::StringFromWtf16ArrayShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t, basic_string<i8>);
                                rt::temp!(t_2, basic_string<i8>);
                                WasmError::construct_with_offset_and_format(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        }),
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t_2.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<18>(rt::literal(b"intoCharCodeArray\0"))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_RA16I) {
                            status = WellKnownImport::StringToWtf16Array;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*V8_FLAGS.p()).wasm_shared.to_bool()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_SAS16I)
                        {
                            status = WellKnownImport::StringToWtf16ArrayShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t, basic_string<i8>);
                                rt::temp!(t_2, basic_string<i8>);
                                WasmError::construct_with_offset_and_format(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        }),
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t_2.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                } else if collection.eq_vector(static_one_byte_vector::<13>(rt::literal(b"text-encoder\0")))
                    && CompileTimeImports::contains(imports, CompileTimeImport::TextEncoder)
                {
                    if name.eq_vector(static_one_byte_vector::<20>(rt::literal(b"measureStringAsUTF8\0"))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_R) {
                            status = WellKnownImport::StringMeasureUtf8;
                            WasmDetectedFeatures::add_imported_strings_utf8(detected);
                            break 'once;
                        } else if (*V8_FLAGS.p()).wasm_shared.to_bool()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_S)
                        {
                            status = WellKnownImport::StringMeasureUtf8Shared;
                            WasmDetectedFeatures::add_imported_strings_utf8(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t, basic_string<i8>);
                                rt::temp!(t_2, basic_string<i8>);
                                WasmError::construct_with_offset_and_format(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        }),
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t_2.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<26>(rt::literal(b"encodeStringIntoUTF8Array\0"))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_RA8I) {
                            status = WellKnownImport::StringIntoUtf8Array;
                            WasmDetectedFeatures::add_imported_strings_utf8(detected);
                            break 'once;
                        } else if (*V8_FLAGS.p()).wasm_shared.to_bool()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_SAS8I)
                        {
                            status = WellKnownImport::StringIntoUtf8ArrayShared;
                            WasmDetectedFeatures::add_imported_strings_utf8(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t, basic_string<i8>);
                                rt::temp!(t_2, basic_string<i8>);
                                WasmError::construct_with_offset_and_format(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        }),
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t_2.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<24>(rt::literal(b"encodeStringToUTF8Array\0"))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_N8_R) {
                            status = WellKnownImport::StringToUtf8Array;
                            WasmDetectedFeatures::add_imported_strings_utf8(detected);
                            break 'once;
                        } else if (*V8_FLAGS.p()).wasm_shared.to_bool()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_NS8_S)
                        {
                            status = WellKnownImport::StringToUtf8ArrayShared;
                            WasmDetectedFeatures::add_imported_strings_utf8(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t, basic_string<i8>);
                                rt::temp!(t_2, basic_string<i8>);
                                WasmError::construct_with_offset_and_format(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        }),
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t_2.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                } else if collection.eq_vector(static_one_byte_vector::<13>(rt::literal(b"text-decoder\0")))
                    && CompileTimeImports::contains(imports, CompileTimeImport::TextDecoder)
                {
                    if name.eq_vector(static_one_byte_vector::<26>(rt::literal(b"decodeStringFromUTF8Array\0"))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_E_A8II) {
                            status = WellKnownImport::StringFromUtf8Array;
                            WasmDetectedFeatures::add_imported_strings_utf8(detected);
                            break 'once;
                        } else if (*V8_FLAGS.p()).wasm_shared.to_bool()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_T_AS8II)
                        {
                            status = WellKnownImport::StringFromUtf8ArrayShared;
                            WasmDetectedFeatures::add_imported_strings_utf8(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t, basic_string<i8>);
                                rt::temp!(t_2, basic_string<i8>);
                                WasmError::construct_with_offset_and_format(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        }),
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t_2.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                } else if collection.eq_vector(static_one_byte_vector::<14>(rt::literal(b"js-prototypes\0")))
                    && CompileTimeImports::contains(imports, CompileTimeImport::JsPrototypes)
                {
                    if name.eq_vector(static_one_byte_vector::<13>(rt::literal(b"configureAll\0"))) {
                        if !sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_CONFIGURE_ALL) {
                            let error_offset = import_start_offset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t, basic_string<i8>);
                                rt::temp!(t_2, basic_string<i8>);
                                WasmError::construct_with_offset_and_format(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        }),
                                        <basic_string<i8>>::c_str({
                                            <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                                                t_2.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                        status = WellKnownImport::ConfigureAllPrototypes;
                        WasmDetectedFeatures::add_custom_descriptors(detected);
                        break 'once;
                    }
                }
            }
            VectorWellKnownImport::push_back_3(&raw mut statuses, status);
        }
        i += 1;
    }
    // We're operating on a fresh WasmModule instance here, so we don't need to
    // check for incompatibilities with previously seen imports.
    // The "Initialize" call is currently only safe when the decoder has allocated
    // storage, which it allocates when there is an imports section.
    if (*module).num_imported_functions != 0 {
        WellKnownImportsList::initialize_well_known_import(
            &raw mut (*(module as *mut WasmModule)).type_feedback.well_known_imports,
            vector_of::<VectorWellKnownImport, WellKnownImport>(&raw mut statuses).to_well_known_import_vector(),
        );
    }
    WasmError::construct(ret);
}

#[repr(i8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompilationExecutionResult {
    NoMoreUnits,
    Yield,
}

pub unsafe fn get_compilation_event_name(unit: WasmCompilationUnit, env: *const CompilationEnv) -> *const i8 {
    let tier = unit.tier();
    if matches!(tier, ExecutionTier::Liftoff) {
        return c"wasm.BaselineCompilation".as_ptr();
    }
    if matches!(tier, ExecutionTier::Turbofan) {
        return c"wasm.TopTierCompilation".as_ptr();
    }
    if unit.func_index() < (*(*env).module).num_imported_functions as i32 {
        return c"wasm.WasmToJSWrapperCompilation".as_ptr();
    }
    c"wasm.OtherCompilation".as_ptr()
}

pub const MAIN_TASK_ID: u8 = 0;

/// Run by the {BackgroundCompileJob} (on any thread).
pub unsafe fn execute_compilation_units(
    mut native_module: weak_ptr<NativeModule>,
    delegate: *mut JobDelegate,
    phase: CompilationPhase,
) -> CompilationExecutionResult {
    let _native_module = rt::guard(&raw mut native_module);
    // Compilation must be disabled in jitless mode.
    check!(!FlagValues::WASM_JITLESS.to_bool(), c"!v8_flags.wasm_jitless");
    // These fields are initialized in a {BackgroundCompileScope} before
    // starting compilation.
    rt::scoped!(optional_2<CompilationEnv, OptionalMoveBaseCompilationEnv>, env = optional_2::<CompilationEnv, OptionalMoveBaseCompilationEnv>::new());
    rt::scoped!(shared_ptr<WireBytesStorage>, wire_bytes = <shared_ptr<WireBytesStorage>>::new());
    rt::scoped!(shared_ptr<WasmModule, *const WasmModule>, module = shared_ptr::<WasmModule, *const WasmModule>::new_2());
    // Task 0 is any main thread (there might be multiple from multiple isolates),
    // worker threads start at 1 (thus the "+ 1").
    const { assert!(MAIN_TASK_ID as i32 == 0) };
    let task_id: i32 = if !delegate.is_null() {
        (((**(delegate as *const *const JobDelegateVtable)).get_task_id)(delegate) as i32).wrapping_add(1)
    } else {
        MAIN_TASK_ID as i32
    };
    // Collect histogram samples per compilation thread and merge into the
    // NativeModule on publication of the generated code. We can't directly use
    // the field of the NativeModule as that could die while we compile.
    rt::object!(counter_updates = DelayedCounterUpdates::construct());
    let mut global_detected_features = WasmDetectedFeatures::new();
    // Preparation (synchronized): Initialize the fields above and get the first
    // compilation unit.
    let queue: *mut CompilationUnitQueuesQueue;
    let mut unit: optional<WasmCompilationUnit>;
    {
        rt::scoped!(
            BackgroundCompileScope,
            compile_scope = BackgroundCompileScope::new(weak_ptr::<NativeModule>::new_copy(native_module))
        );
        if BackgroundCompileScope::cancelled(&raw const compile_scope) {
            return CompilationExecutionResult::Yield;
        }
        optional_2::<CompilationEnv, OptionalMoveBaseCompilationEnv>::emplace_move(
            &raw mut env,
            &mut rt::scoped(CompilationEnv::for_module(compile_scope.native_module())).0,
        );
        <shared_ptr<WireBytesStorage>>::assign_move(
            &raw mut wire_bytes,
            &mut rt::scoped(CompilationStateImpl::get_wire_bytes_storage(compile_scope.compilation_state())).0,
        );
        shared_ptr::<WasmModule, *const WasmModule>::assign_move(
            &raw mut module,
            &mut rt::scoped(NativeModule::shared_module(compile_scope.native_module())).0,
        );
        queue = CompilationStateImpl::get_queue_for_compile_task(compile_scope.compilation_state(), task_id);
        unit = CompilationStateImpl::get_next_compilation_unit(compile_scope.compilation_state(), queue, phase);
        if !unit.to_bool() {
            return CompilationExecutionResult::NoMoreUnits;
        }
    }
    if FlagValues::TRACE_WASM_COMPILER.to_bool() {
        print_f(c"ExecuteCompilationUnits (task id %d)\n".as_ptr(), rt::va!(task_id));
    }
    rt::scoped!(VectorWasmCompilationResult, results_to_publish = VectorWasmCompilationResult::new());
    loop {
        let current_tier = (*optional::<WasmCompilationUnit>::arrow_mut_2(&raw mut unit)).tier();
        get_compilation_event_name(
            *optional::<WasmCompilationUnit>::value_mut(&raw mut unit),
            optional_2::<CompilationEnv, OptionalMoveBaseCompilationEnv>::value_mut(&raw mut env),
        );
        while (*optional::<WasmCompilationUnit>::arrow_mut_2(&raw mut unit)).tier() == current_tier {
            // Track detected features on a per-function basis before collecting them
            // into {global_detected_features}.
            let mut per_function_detected_features = WasmDetectedFeatures::new();
            // (asynchronous): Execute the compilation.
            rt::object!(
                WasmCompilationResult,
                result = WasmCompilationUnit::execute_compilation(
                    optional::<WasmCompilationUnit>::arrow_mut_2(&raw mut unit),
                    optional_2::<CompilationEnv, OptionalMoveBaseCompilationEnv>::value_mut(&raw mut env),
                    wire_bytes.get(),
                    counter_updates,
                    &raw mut per_function_detected_features
                )
            );
            EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature_2(
                &raw mut global_detected_features.base,
                per_function_detected_features.base,
            );
            let compilation_succeeded = WasmCompilationResult::succeeded(result);
            let result_tier = (*result).result_tier;
            // We don't eagerly compile import wrappers any more.
            VectorWasmCompilationResult::emplace_back_5::<*mut WasmCompilationResult>(
                &raw mut results_to_publish,
                result,
            );
            let yield_ =
                !delegate.is_null() && ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate);
            // (synchronized): Publish the compilation result and get the next unit.
            rt::scoped!(
                BackgroundCompileScope,
                compile_scope = BackgroundCompileScope::new(weak_ptr::<NativeModule>::new_copy(native_module))
            );
            if BackgroundCompileScope::cancelled(&raw const compile_scope) {
                return CompilationExecutionResult::Yield;
            }
            if !compilation_succeeded {
                CompilationStateImpl::set_error(compile_scope.compilation_state());
                return CompilationExecutionResult::NoMoreUnits;
            }
            if matches!(
                (*optional::<WasmCompilationUnit>::arrow_mut_2(&raw mut unit)).for_debugging(),
                ForDebugging::NotForDebugging
            ) && result_tier != current_tier
            {
                NativeModule::add_liftoff_bailout(compile_scope.native_module());
            }
            // Yield or get next unit.
            if yield_
                || !(*{
                    unit = CompilationStateImpl::get_next_compilation_unit(
                        compile_scope.compilation_state(),
                        queue,
                        phase,
                    );
                    &raw mut unit
                })
                .to_bool()
            {
                rt::object!(
                    VectorUnpublishedWasmCode,
                    unpublished_code = NativeModule::add_compiled_code_vector(
                        compile_scope.native_module(),
                        vector_of::<VectorWasmCompilationResult, WasmCompilationResult>(&raw mut results_to_publish)
                    )
                );
                DelayedCounterUpdates::add_all(
                    NativeModule::counter_updates(compile_scope.native_module()),
                    counter_updates,
                );
                VectorWasmCompilationResult::clear_2(&raw mut results_to_publish);
                // Flush detected features before publishing code, which may trigger
                // {FinishedBlockingCompilation} and publish detected features.
                CompilationStateImpl::on_detected_features(compile_scope.compilation_state(), global_detected_features);
                CompilationStateImpl::schedule_publish_compilation_results(
                    compile_scope.compilation_state(),
                    &mut rt::scoped(VectorUnpublishedWasmCode::new_move(unpublished_code)).0,
                    phase,
                );
                return if yield_ {
                    CompilationExecutionResult::Yield
                } else {
                    CompilationExecutionResult::NoMoreUnits
                };
            }
            // Publish after finishing a certain amount of units, to avoid
            // contention when all threads publish at the end.
            let batch_full = CompilationUnitQueuesQueue::should_publish(
                queue,
                VectorWasmCompilationResult::size(&raw const results_to_publish) as i32,
            );
            // Also publish each time the compilation tier changes from Liftoff to
            // TurboFan, such that we immediately publish the baseline compilation
            // results to start execution, and do not wait for a batch to fill up.
            let liftoff_finished = (*optional::<WasmCompilationUnit>::arrow_mut_2(&raw mut unit)).tier()
                != current_tier
                && matches!(
                    (*optional::<WasmCompilationUnit>::arrow_mut_2(&raw mut unit)).tier(),
                    ExecutionTier::Turbofan
                );
            if batch_full || liftoff_finished {
                rt::object!(
                    VectorUnpublishedWasmCode,
                    unpublished_code = NativeModule::add_compiled_code_vector(
                        compile_scope.native_module(),
                        vector_of::<VectorWasmCompilationResult, WasmCompilationResult>(&raw mut results_to_publish)
                    )
                );
                VectorWasmCompilationResult::clear_2(&raw mut results_to_publish);
                // Flush detected features before publishing code, which may trigger
                // {FinishedBlockingCompilation} and publish detected features.
                CompilationStateImpl::on_detected_features(compile_scope.compilation_state(), global_detected_features);
                global_detected_features = WasmDetectedFeatures::new();
                CompilationStateImpl::schedule_publish_compilation_results(
                    compile_scope.compilation_state(),
                    &mut rt::scoped(VectorUnpublishedWasmCode::new_move(unpublished_code)).0,
                    phase,
                );
            }
        }
    }
}

pub unsafe fn initialize_compilation(
    native_module: *mut NativeModule,
    pgo_info: *mut ProfileInformation,
) -> UniquePtrCompilationUnitBuilder {
    let compilation_state = impl_(NativeModule::compilation_state(native_module));
    let mut builder = make_unique::<CompilationUnitBuilder>(CompilationUnitBuilder::new(native_module));
    let _builder = rt::guard(&raw mut builder);
    CompilationStateImpl::initialize_compilation_progress(compilation_state, pgo_info);
    core::mem::forget(_builder);
    builder
}

pub unsafe fn validate_functions(ret: *mut WasmError, native_module: *const NativeModule) {
    let mut detected_features = WasmDetectedFeatures::new();
    module_decoder::validate_functions(
        ret,
        NativeModule::module(native_module),
        NativeModule::enabled_features(native_module),
        NativeModule::wire_bytes(native_module),
        &raw mut detected_features,
    );
    let _result = rt::guard(ret);
    if !WasmError::has_error(ret) {
        // This function is called before the NativeModule is finished; all detected
        // features will be published afterwards anyway, so ignore the return value
        // here.
        use_2!(Use::new::<WasmDetectedFeatures>(&mut CompilationState::update_detected_features(
            NativeModule::compilation_state(native_module),
            detected_features
        )));
    }
    core::mem::forget(_result);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileJob {
    pub base: JobTask,
    pub native_module: weak_ptr<NativeModule>,
    pub engine_barrier: shared_ptr<OperationsBarrier>,
    pub phase: CompilationPhase,
}

impl BackgroundCompileJob {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<OperationsBarrier>>::destroy(&raw mut (*this).engine_barrier);
        weak_ptr::<NativeModule>::destroy(&raw mut (*this).native_module);
        JobTask::destroy(this as *mut JobTask);
    }

    #[inline]
    pub unsafe fn new(
        mut native_module: weak_ptr<NativeModule>,
        phase: CompilationPhase,
        isolate_group: *mut IsolateGroup,
    ) -> Self {
        let _native_module = rt::guard(&raw mut native_module);
        let mut this = Self {
            base: JobTask::new(),
            native_module: weak_ptr::<NativeModule>::new_move(&raw mut native_module),
            engine_barrier: WasmEngine::get_barrier_for_background_compile(get_wasm_engine()),
            phase,
        };
        this.base.vptr = &raw const BACKGROUND_COMPILE_JOB_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        rt::object!(OperationsBarrierToken, engine_scope = OperationsBarrier::try_lock((*this).engine_barrier.arrow()));
        if !OperationsBarrierToken::to_bool(engine_scope) {
            return;
        }
        execute_compilation_units(weak_ptr::<NativeModule>::new_copy((*this).native_module), delegate, (*this).phase);
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        rt::scoped!(
            BackgroundCompileScope,
            compile_scope = BackgroundCompileScope::new(weak_ptr::<NativeModule>::new_copy((*this).native_module))
        );
        if BackgroundCompileScope::cancelled(&raw const compile_scope) {
            return 0;
        }
        let flag_limit = (*V8_FLAGS.p()).wasm_num_compilation_tasks.value().max(1) as usize;
        // num_outstanding_compilations() does not reflect the units that running
        // workers are processing, thus add the current worker count to that number.
        flag_limit.min(worker_count.wrapping_add(CompilationStateImpl::num_outstanding_compilations(
            compile_scope.compilation_state(),
            (*this).phase,
        )))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileJobVtable {
    pub destroy: unsafe fn(*mut BackgroundCompileJob),
    pub delete: unsafe fn(*mut BackgroundCompileJob),
    pub run: unsafe fn(*mut BackgroundCompileJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const BackgroundCompileJob, usize) -> usize,
}

pub static BACKGROUND_COMPILE_JOB_VTABLE: rt::Const<(rt::VTable<BackgroundCompileJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BackgroundCompileJobVtable {
            destroy: BackgroundCompileJob::destroy,
            delete: |p0| unsafe {
                BackgroundCompileJob::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: BackgroundCompileJob::run,
            get_max_concurrency: BackgroundCompileJob::get_max_concurrency,
        },
    },));

pub unsafe fn get_or_compile_new_native_module(
    isolate: *mut Isolate,
    enabled_features: WasmEnabledFeatures,
    detected_features: WasmDetectedFeatures,
    compile_imports: *mut CompileTimeImports,
    thrower: *mut ErrorThrower,
    mut module: shared_ptr<WasmModule, *const WasmModule>,
    wire_bytes: *mut UniqueArray<u8, *const u8>,
    compilation_id: i32,
    context_id: RecorderContextId,
    pgo_info: *mut ProfileInformation,
) -> shared_ptr<NativeModule> {
    let _module = rt::guard(&raw mut module);
    let mut start_time = TimeTicks::new();
    if TimeTicks::is_high_resolution() {
        start_time = TimeTicks::now();
    }
    let mut native_module = WasmEngine::maybe_get_native_module(
        get_wasm_engine(),
        ConstVector::<u8>::from_span(UniqueArray::<u8, *const u8>::as_span(wire_bytes)),
        enabled_features,
        compile_imports,
    );
    let _native_module = rt::guard(&raw mut native_module);
    if native_module.to_bool() {
        WasmEngine::use_native_module_in_isolate(get_wasm_engine(), native_module.get(), isolate);
        let mut compile_event = WasmModuleCompiled {
            async_: false,
            streamed: false,
            cached: true,
            deserialized: false,
            lazy: (*V8_FLAGS.p()).wasm_lazy_compilation.to_bool(),
            success: true,
            code_size_in_bytes: NativeModule::generated_code_size(native_module.arrow()),
            liftoff_bailout_count: NativeModule::liftoff_bailout_count(native_module.arrow()),
            wall_clock_duration_in_us: -1,
        };
        if !start_time.base.is_null() {
            let duration = TimeTicks::now().base.sub(start_time);
            compile_event.wall_clock_duration_in_us = TimeDelta::in_microseconds(&raw const duration);
        }
        Recorder::delay_main_thread_event::<WasmModuleCompiled>(
            (*Isolate::metrics_recorder(isolate)).arrow(),
            &raw const compile_event,
            context_id,
        );
        core::mem::forget(_native_module);
        return native_module;
    }
    // Otherwise compile a new NativeModule.
    let code_size_estimate = WasmCodeManager::estimate_native_module_code_size(module.get());
    {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_2, shared_ptr<NativeModule>);
        *t_2.p() = WasmEngine::new_native_module(
            get_wasm_engine(),
            isolate,
            enabled_features,
            detected_features,
            {
                CompileTimeImports::construct_move(t.p(), compile_imports);
                t.live()
            },
            shared_ptr::<WasmModule, *const WasmModule>::new_copy(module),
            code_size_estimate,
        );
        <shared_ptr<NativeModule>>::assign_move(&raw mut native_module, t_2.live());
    }
    {
        rt::temp!(t, UniqueArray<u8, *const u8>);
        NativeModule::set_wire_bytes(native_module.arrow(), {
            UniqueArray::<u8, *const u8>::construct(t.p(), wire_bytes);
            t.live()
        });
    }
    CompilationState::set_compilation_id(NativeModule::compilation_state(native_module.arrow()), compilation_id);
    if !FlagValues::WASM_JITLESS.to_bool() {
        let compilation_state = impl_(NativeModule::compilation_state(native_module.arrow()));
        rt::scoped!(UniquePtrCompilationUnitBuilder, builder = initialize_compilation(native_module.get(), pgo_info));
        CompilationStateImpl::initialize_compilation_units(
            compilation_state,
            UniquePtrCompilationUnitBuilder::new_move(&raw mut builder),
        );
        CompilationStateImpl::wait_for_blocking_compile_job(compilation_state);
    }
    let failed = ErrorThrower::error(thrower);
    // Finally, put the new module in the cache; this can return the passed
    // NativeModule pointer, or another one (for a previously cached module).
    <shared_ptr<NativeModule>>::assign_move(
        &raw mut native_module,
        &mut rt::scoped(WasmEngine::update_native_module_cache(
            get_wasm_engine(),
            failed,
            <shared_ptr<NativeModule>>::new_move(&raw mut native_module),
            isolate,
        ))
        .0,
    );
    let mut compile_event = WasmModuleCompiled {
        async_: false,
        streamed: false,
        cached: false,
        deserialized: false,
        lazy: (*V8_FLAGS.p()).wasm_lazy_compilation.to_bool(),
        success: !failed,
        code_size_in_bytes: NativeModule::generated_code_size(native_module.arrow()),
        liftoff_bailout_count: NativeModule::liftoff_bailout_count(native_module.arrow()),
        wall_clock_duration_in_us: -1,
    };
    if !start_time.base.is_null() {
        let duration = TimeTicks::now().base.sub(start_time);
        TimedHistogram::add_timed_sample(Counters::wasm_compile_wasm_module_time(Isolate::counters(isolate)), duration);
        compile_event.wall_clock_duration_in_us = TimeDelta::in_microseconds(&raw const duration);
    }
    Recorder::delay_main_thread_event::<WasmModuleCompiled>(
        (*Isolate::metrics_recorder(isolate)).arrow(),
        &raw const compile_event,
        context_id,
    );
    if failed {
        <shared_ptr<NativeModule>>::assign_move(
            &raw mut native_module,
            &mut rt::scoped(<shared_ptr<NativeModule>>::new()).0,
        );
    }
    core::mem::forget(_native_module);
    native_module
}

pub unsafe fn compile_to_native_module(
    isolate: *mut Isolate,
    enabled_features: WasmEnabledFeatures,
    detected_features: WasmDetectedFeatures,
    compile_imports: *mut CompileTimeImports,
    thrower: *mut ErrorThrower,
    mut module: shared_ptr<WasmModule, *const WasmModule>,
    wire_bytes: *mut UniqueArray<u8, *const u8>,
    compilation_id: i32,
    context_id: RecorderContextId,
    pgo_info: *mut ProfileInformation,
) -> shared_ptr<NativeModule> {
    let _module = rt::guard(&raw mut module);
    rt::scoped!(
        shared_ptr<NativeModule>,
        native_module = {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8, *const u8>);
            CompileTimeImports::construct_move(t.p(), compile_imports);
            get_or_compile_new_native_module(
                isolate,
                enabled_features,
                detected_features,
                t.live(),
                thrower,
                shared_ptr::<WasmModule, *const WasmModule>::new_copy(module),
                {
                    UniqueArray::<u8, *const u8>::construct(t_2.p(), wire_bytes);
                    t_2.live()
                },
                compilation_id,
                context_id,
                pgo_info,
            )
        }
    );
    if !native_module.to_bool() {
        return <shared_ptr<NativeModule>>::new();
    }
    // Ensure that the code objects are logged before returning.
    WasmEngine::log_outstanding_codes_for_isolate(get_wasm_engine(), isolate);
    // Now publish all detected features of this module in the current isolate.
    publish_detected_features(
        CompilationState::detected_features(NativeModule::compilation_state(native_module.arrow())),
        isolate,
        true,
    );
    <shared_ptr<NativeModule>>::new_move(&raw mut native_module)
}

/// A closure to run a compilation step (either as foreground or background
/// task) and schedule the next step(s), if any.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileStep {
    pub vptr: *const rt::Table,
}

impl CompileStep {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const COMPILE_STEP_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn run(this: *mut Self, job: *mut AsyncCompileJob, on_foreground: bool) {
        if on_foreground {
            let _scope = rt::scoped(HandleScope::new((*job).isolate_specific_info.isolate));
            rt::object!(
                saved_context = SaveAndSwitchContext::construct(
                    (*job).isolate_specific_info.isolate,
                    <Tagged<Context>>::from_tagged::<NativeContext>(
                        (*job).isolate_specific_info.native_context.deref()
                    )
                )
            );
            ((**(this as *const *const CompileStepVtable)).run_in_foreground)(this, job);
        } else {
            ((**(this as *const *const CompileStepVtable)).run_in_background)(this, job);
        }
    }

    #[inline]
    pub unsafe fn run_in_foreground(this: *mut Self, p1: *mut AsyncCompileJob) { unreachable!() }

    #[inline]
    pub unsafe fn run_in_background(this: *mut Self, p1: *mut AsyncCompileJob) { unreachable!() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileStepVtable {
    pub destroy: unsafe fn(*mut CompileStep),
    pub delete: unsafe fn(*mut CompileStep),
    pub run_in_foreground: unsafe fn(*mut CompileStep, *mut AsyncCompileJob),
    pub run_in_background: unsafe fn(*mut CompileStep, *mut AsyncCompileJob),
}

pub static COMPILE_STEP_VTABLE: rt::Const<(rt::VTable<CompileStepVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompileStepVtable {
        destroy: CompileStep::destroy,
        delete: |p0| unsafe {
            CompileStep::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_in_foreground: CompileStep::run_in_foreground,
        run_in_background: CompileStep::run_in_background,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJobCompileTask {
    pub base: CancelableTask,
    /// {job} will be cleared to cancel a pending task.
    pub job: *mut AsyncCompileJob,
    pub on_foreground: bool,
}

impl AsyncCompileJobCompileTask {
    #[inline]
    pub unsafe fn construct(this: *mut Self, job: *mut AsyncCompileJob, on_foreground: bool) {
        CancelableTask::construct_from_cancelable_task_manager(
            this as *mut CancelableTask,
            if on_foreground {
                Isolate::cancelable_task_manager((*job).isolate_specific_info.isolate)
            } else {
                &raw mut (*job).background_task_manager
            },
        );
        (*this).base.base_cancelable.vptr =
            &raw const ASYNC_COMPILE_JOB_COMPILE_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_task.vptr = &raw const ASYNC_COMPILE_JOB_COMPILE_TASK_VTABLE.0.1.slots as *const rt::Table;
        (*this).job = job;
        (*this).on_foreground = on_foreground;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base_cancelable.vptr =
            &raw const ASYNC_COMPILE_JOB_COMPILE_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_task.vptr = &raw const ASYNC_COMPILE_JOB_COMPILE_TASK_VTABLE.0.1.slots as *const rt::Table;
        if !(*this).job.is_null() && (*this).on_foreground {
            Self::reset_pending_foreground_task(this);
        }
        CancelableTask::destroy(this as *mut CancelableTask);
    }

    #[inline]
    pub unsafe fn run_internal(this: *mut Self) {
        if (*this).job.is_null() {
            return;
        }
        if (*this).on_foreground {
            Self::reset_pending_foreground_task(this);
        }
        CompileStep::run((*(*this).job).step.arrow(), (*this).job, (*this).on_foreground);
        // After execution, reset {job} such that we don't try to reset the pending
        // foreground task when the task is deleted.
        (*this).job = std::ptr::null_mut::<AsyncCompileJob>();
    }

    #[inline]
    pub unsafe fn cancel(this: *mut Self) { (*this).job = std::ptr::null_mut::<AsyncCompileJob>(); }

    #[inline]
    pub unsafe fn reset_pending_foreground_task(this: *const Self) {
        (*(*this).job).pending_foreground_task = std::ptr::null_mut::<Self>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJobCompileTaskVtable {
    pub destroy: unsafe fn(*mut AsyncCompileJobCompileTask),
    pub delete: unsafe fn(*mut AsyncCompileJobCompileTask),
    pub run: unsafe fn(*mut AsyncCompileJobCompileTask),
    pub run_internal: unsafe fn(*mut AsyncCompileJobCompileTask),
}

pub static ASYNC_COMPILE_JOB_COMPILE_TASK_VTABLE: rt::Const<(
    rt::VTable<AsyncCompileJobCompileTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AsyncCompileJobCompileTaskVtable {
            destroy: AsyncCompileJobCompileTask::destroy,
            delete: |p0| unsafe {
                AsyncCompileJobCompileTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: AsyncCompileJobCompileTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(AsyncCompileJobCompileTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                AsyncCompileJobCompileTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(AsyncCompileJobCompileTask, base.base_task))
                        as *mut AsyncCompileJobCompileTask,
                )
            },
            delete: |p0| unsafe {
                AsyncCompileJobCompileTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(AsyncCompileJobCompileTask, base.base_task))
                        as *mut AsyncCompileJobCompileTask,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(AsyncCompileJobCompileTask, base.base_task)) as *mut rt::c_void
                );
            },
            run: |p0| unsafe {
                CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
            },
        },
    },
));

impl AsyncCompileJob {
    pub unsafe fn construct(
        this: *mut Self,
        enabled_features: WasmEnabledFeatures,
        compile_imports: *mut CompileTimeImports,
        bytes: *mut UniqueArray<u8, *const u8>,
        api_method_name: *const i8,
        mut resolver: shared_ptr<CompilationResultResolver>,
        compilation_id: i32,
    ) {
        let _resolver = rt::guard(&raw mut resolver);
        (*this).has_isolate_specific_info = atomic::<bool, AtomicBaseBool>::from_d(false);
        (*this).isolate_specific_info = IsolateSpecificInfo::new();
        (*this).api_method_name = api_method_name;
        (*this).enabled_features = enabled_features;
        (*this).detected_features = WasmDetectedFeatures::new();
        CompileTimeImports::construct_move(&raw mut (*this).compile_imports, compile_imports);
        (*this).start_time = if TimeTicks::is_high_resolution() { TimeTicks::now() } else { TimeTicks::new() };
        (*this).compilation_finished_time = TimeTicks::new();
        UniqueArray::<u8, *const u8>::construct(&raw mut (*this).bytes_copy, bytes);
        (*this).wire_bytes = ModuleWireBytes::new(ConstVector::<u8>::from_span(UniqueArray::<u8, *const u8>::as_span(
            &raw const (*this).bytes_copy,
        )));
        (*this).resolver = <shared_ptr<CompilationResultResolver>>::new_move(&raw mut resolver);
        (*this).new_native_module = <shared_ptr<NativeModule>>::new();
        DelayedCounterUpdates::construct(&raw mut (*this).delayed_counters);
        (*this).decoding_metrics_event = optional_2::<WasmModuleDecoded, OptionalMoveBaseWasmModuleDecoded>::new();
        (*this).step = UniquePtrCompileStep::new();
        CancelableTaskManager::construct(&raw mut (*this).background_task_manager);
        (*this).outstanding_finishers = AtomicI32::from_d(1);
        (*this).pending_foreground_task = std::ptr::null_mut::<AsyncCompileJobCompileTask>();
        (*this).stream = <shared_ptr<StreamingDecoder>>::new();
        (*this).compilation_id = compilation_id;
        (*this).prepared_for_removal = false;
        check!(
            !(*V8_FLAGS.p()).jitless.to_bool() || FlagValues::WASM_JITLESS.to_bool(),
            c"!v8_flags.jitless || v8_flags.wasm_jitless"
        );
    }

    pub unsafe fn initialize_isolate_specific_info(this: *mut Self, isolate: *mut Isolate) {
        let v8_isolate = isolate as *mut v8_isolate::Isolate;
        let platform = V8::get_current_platform();
        let native_context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
        IsolateSpecificInfo::assign_move(
            &raw mut (*this).isolate_specific_info,
            &mut rt::scoped(IsolateSpecificInfo {
                isolate,
                native_context: GlobalHandles::create::<NativeContext>(
                    Isolate::global_handles(isolate),
                    native_context.deref(),
                ),
                incumbent_context: GlobalHandles::create::<NativeContext>(
                    Isolate::global_handles(isolate),
                    Isolate::get_incumbent_context(isolate).deref(),
                ),
                context_id: Isolate::get_or_register_recorder_context_id(isolate, native_context),
                foreground_task_runner: Platform::get_foreground_task_runner(platform, v8_isolate),
            })
            .0,
        );
        check!(
            !AtomicBaseBool::exchange(&raw mut (*this).has_isolate_specific_info.base, true, MEMORY_ORDER_RELEASE),
            c"!has_isolate_specific_info_.exchange(true, std::memory_order_release)"
        );
    }

    /// Start asynchronous decoding; this triggers the full asynchronous
    /// (non-streaming) compilation.
    pub unsafe fn start_async_decoding(this: *mut Self) { Self::do_async_decode_module(this); }

    pub unsafe fn abort(this: *mut Self) {
        // This will cancel all compilation.
        Self::prepare_for_removal(this);
        &mut rt::scoped(WasmEngine::remove_compile_job(get_wasm_engine(), this)).0 as *mut UniquePtrAsyncCompileJob;
    }

    pub unsafe fn prepare_for_removal(this: *mut Self) {
        if (*this).prepared_for_removal {
            return;
        }
        (*this).prepared_for_removal = true;
        CancelableTaskManager::cancel_and_wait(&raw mut (*this).background_task_manager);
        // If initial compilation did not finish yet we can abort it.
        if (*this).new_native_module.to_bool() {
            CompilationStateImpl::cancel_compilation(
                impl_(NativeModule::compilation_state((*this).new_native_module.arrow())),
                CancellationPolicy::CancelInitialCompilation,
            );
        }
        // Tell the streaming decoder that the AsyncCompileJob is not available
        // anymore.
        if (*this).stream.to_bool() {
            StreamingDecoder::notify_compilation_stopped((*this).stream.arrow());
        }
        Self::cancel_pending_foreground_task(this);
    }
}

/// {ValidateFunctionsStreamingJobData} holds information that is shared between
/// the {AsyncStreamingProcessor} and the {ValidateFunctionsStreamingJob}. It
/// lives in the {AsyncStreamingProcessor} and is updated from both classes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidateFunctionsStreamingJobData {
    pub units: UniqueArray<ValidateFunctionsStreamingJobDataUnit>,
    pub next_available_unit: AtomicPtr<*mut ValidateFunctionsStreamingJobDataUnit>,
    pub end_of_available_units: AtomicPtr<*mut ValidateFunctionsStreamingJobDataUnit>,
    pub found_error: atomic<bool, AtomicBaseBool>,
    pub detected_features: atomic<WasmDetectedFeatures, AtomicBaseWasmDetectedFeatures>,
}

impl ValidateFunctionsStreamingJobData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            units: <UniqueArray<ValidateFunctionsStreamingJobDataUnit>>::new(),
            next_available_unit: AtomicPtr::<*mut ValidateFunctionsStreamingJobDataUnit>::new(),
            end_of_available_units: AtomicPtr::<*mut ValidateFunctionsStreamingJobDataUnit>::new(),
            found_error: atomic::<bool, AtomicBaseBool>::from_d(false),
            detected_features: atomic::<WasmDetectedFeatures, AtomicBaseWasmDetectedFeatures>::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <UniqueArray<ValidateFunctionsStreamingJobDataUnit>>::destroy(&raw mut (*this).units);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidateFunctionsStreamingJobDataUnit {
    /// {func_index == -1} represents an "invalid" unit.
    pub func_index: i32,
    pub code: ConstVector<u8>,
}

impl ValidateFunctionsStreamingJobDataUnit {
    /// Check whether the unit is valid.
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { (*this).func_index >= 0 }

    #[inline]
    pub unsafe fn new() -> Self { Self { func_index: -1, code: ConstVector::<u8>::new() } }
}

impl ValidateFunctionsStreamingJobData {
    #[inline]
    pub unsafe fn initialize(this: *mut Self, num_declared_functions: i32) {
        {
            rt::temp!(t, UniqueArray<ValidateFunctionsStreamingJobDataUnit>);
            <UniqueArray<ValidateFunctionsStreamingJobDataUnit>>::new_for_overwrite_usize(
                t.p(),
                num_declared_functions as usize,
            );
            <UniqueArray<ValidateFunctionsStreamingJobDataUnit>>::assign(&raw mut (*this).units, t.live());
        }
        // Initially {next == end}.
        AtomicBaseValidateFunctionsStreamingJobDataUnit::store(
            &raw mut (*this).next_available_unit.base,
            <UniqueArray<ValidateFunctionsStreamingJobDataUnit>>::begin(&raw const (*this).units),
            MEMORY_ORDER_RELAXED,
        );
        AtomicBaseValidateFunctionsStreamingJobDataUnit::store(
            &raw mut (*this).end_of_available_units.base,
            <UniqueArray<ValidateFunctionsStreamingJobDataUnit>>::begin(&raw const (*this).units),
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn add_unit(
        this: *mut Self,
        declared_func_index: i32,
        code: ConstVector<u8>,
        job_handle: *mut JobHandle,
    ) {
        // Write new unit to {*end}, then increment {end}. There is only one thread
        // adding new units, so no further synchronization needed.
        let mut ptr = AtomicBaseValidateFunctionsStreamingJobDataUnit::load(
            &raw const (*this).end_of_available_units.base,
            MEMORY_ORDER_RELAXED,
        );
        // Check invariant: {next <= end}.
        *ptr = ValidateFunctionsStreamingJobDataUnit { func_index: declared_func_index, code };
        ptr = ptr.add(1);
        // Use release semantics, so whoever loads this pointer (using acquire
        // semantics) sees all our previous stores.
        AtomicBaseValidateFunctionsStreamingJobDataUnit::store(
            &raw mut (*this).end_of_available_units.base,
            ptr,
            MEMORY_ORDER_RELEASE,
        );
        let total_units_added =
            rt::ptr_diff(ptr, <UniqueArray<ValidateFunctionsStreamingJobDataUnit>>::begin(&raw const (*this).units))
                as usize;
        // Periodically notify concurrency increase. This has overhead, so avoid
        // calling it too often. As long as threads are still running they will
        // continue processing new units anyway, and if background threads validate
        // faster than we can add units, then only notifying after increasingly long
        // delays is the right thing to do to avoid too many small validation tasks.
        // We notify on each power of two after 16 units, and every 16k units (just
        // to have *some* upper limit and avoiding to pile up too many units).
        // Additionally, notify after receiving the last unit of the module.
        if (total_units_added >= 16 && is_power_of_two_usize(total_units_added))
            || total_units_added % (16i32 * 1024) as usize == 0
            || ptr == <UniqueArray<ValidateFunctionsStreamingJobDataUnit>>::end(&raw const (*this).units)
        {
            ((**(job_handle as *const *const JobHandleVtable)).notify_concurrency_increase)(job_handle);
        }
    }

    #[inline]
    pub unsafe fn num_outstanding_units(this: *const Self) -> usize {
        let next = AtomicBaseValidateFunctionsStreamingJobDataUnit::load(
            &raw const (*this).next_available_unit.base,
            MEMORY_ORDER_RELAXED,
        );
        let end = AtomicBaseValidateFunctionsStreamingJobDataUnit::load(
            &raw const (*this).end_of_available_units.base,
            MEMORY_ORDER_RELAXED,
        );
        rt::ptr_diff(end, next) as usize
    }

    /// Retrieve one unit to validate; returns an "invalid" unit if nothing is in
    /// the queue.
    #[inline]
    pub unsafe fn get_unit(this: *mut Self) -> ValidateFunctionsStreamingJobDataUnit {
        // Use an acquire load to synchronize with the store in {add_unit}. All units
        // before this {end} are fully initialized and ready to execute.
        let end = AtomicBaseValidateFunctionsStreamingJobDataUnit::load(
            &raw const (*this).end_of_available_units.base,
            MEMORY_ORDER_ACQUIRE,
        );
        let mut next = AtomicBaseValidateFunctionsStreamingJobDataUnit::load(
            &raw const (*this).next_available_unit.base,
            MEMORY_ORDER_RELAXED,
        );
        while next < end {
            if AtomicBaseValidateFunctionsStreamingJobDataUnit::compare_exchange_weak(
                &raw mut (*this).next_available_unit.base,
                &raw mut next,
                next.add(1),
                MEMORY_ORDER_RELAXED,
            ) {
                return *next;
            }
            // Otherwise retry with updated {next} pointer.
        }
        ValidateFunctionsStreamingJobDataUnit { func_index: -1, code: ConstVector::<u8>::new() }
    }

    #[inline]
    pub unsafe fn update_detected_features(this: *mut Self, new_detected_features: WasmDetectedFeatures) {
        let mut old_features =
            AtomicBaseWasmDetectedFeatures::load(&raw const (*this).detected_features.base, MEMORY_ORDER_RELAXED);
        while !AtomicBaseWasmDetectedFeatures::compare_exchange_weak(
            &raw mut (*this).detected_features.base,
            &raw mut old_features,
            WasmDetectedFeatures::from_wasm_detected_feature(
                old_features.base.bitor_enum_set(new_detected_features.base),
            ),
            MEMORY_ORDER_RELAXED,
        ) {
            // Retry with updated {old_features}.
        }
    }
}

impl scope::New for ValidateFunctionsStreamingJobDataUnit {
    #[inline(always)]
    unsafe fn new() -> Self { ValidateFunctionsStreamingJobDataUnit::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidateFunctionsStreamingJob {
    pub base: JobTask,
    pub module: *const WasmModule,
    pub enabled_features: WasmEnabledFeatures,
    pub data: *mut ValidateFunctionsStreamingJobData,
}

impl ValidateFunctionsStreamingJob {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JobTask::destroy(this as *mut JobTask); }

    #[inline]
    pub unsafe fn new(
        module: *const WasmModule,
        enabled_features: WasmEnabledFeatures,
        data: *mut ValidateFunctionsStreamingJobData,
    ) -> Self {
        let mut this = Self { base: JobTask::new(), module, enabled_features, data };
        this.base.vptr = &raw const VALIDATE_FUNCTIONS_STREAMING_JOB_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        rt::object!(
            validation_zone = Zone::construct(
                WasmEngine::allocator(get_wasm_engine()),
                c"Wasm ValidateFunctionsStreamingJob".as_ptr()
            )
        );
        let mut detected_features = WasmDetectedFeatures::new();
        loop {
            let unit = ValidateFunctionsStreamingJobData::get_unit((*this).data);
            if !ValidateFunctionsStreamingJobDataUnit::to_bool(&raw const unit) {
                break;
            }
            Zone::reset(validation_zone);
            rt::object!(
                Result<*mut rt::c_void>,
                result = validate_single_function(
                    validation_zone,
                    (*this).module,
                    unit.func_index,
                    unit.code,
                    (*this).enabled_features,
                    &raw mut detected_features
                )
            );
            if Result::<*mut rt::c_void>::failed(result) {
                AtomicBaseBool::store(&raw mut (*(*this).data).found_error.base, true, MEMORY_ORDER_RELAXED);
                break;
            }
            // After validating one function, check if we should yield.
            if ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
                break;
            }
        }
        ValidateFunctionsStreamingJobData::update_detected_features((*this).data, detected_features);
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        worker_count.wrapping_add(ValidateFunctionsStreamingJobData::num_outstanding_units((*this).data))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidateFunctionsStreamingJobVtable {
    pub destroy: unsafe fn(*mut ValidateFunctionsStreamingJob),
    pub delete: unsafe fn(*mut ValidateFunctionsStreamingJob),
    pub run: unsafe fn(*mut ValidateFunctionsStreamingJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const ValidateFunctionsStreamingJob, usize) -> usize,
}

pub static VALIDATE_FUNCTIONS_STREAMING_JOB_VTABLE: rt::Const<(rt::VTable<ValidateFunctionsStreamingJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValidateFunctionsStreamingJobVtable {
            destroy: ValidateFunctionsStreamingJob::destroy,
            delete: |p0| unsafe {
                ValidateFunctionsStreamingJob::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: ValidateFunctionsStreamingJob::run,
            get_max_concurrency: ValidateFunctionsStreamingJob::get_max_concurrency,
        },
    },));

/// This class bridges the {StreamingDecoder} and the {AsyncCompileJob}.
/// It receives byte chunks from the decoder and drives the compilation steps
/// of the job.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncStreamingProcessor {
    pub base: StreamingProcessor,
    pub decoder: ModuleDecoder,
    pub job: *mut AsyncCompileJob,
    pub compilation_unit_builder: UniquePtrCompilationUnitBuilder,
    pub num_functions: i32,
    pub prefix_cache_hit: bool,
    pub before_code_section: bool,
    pub validate_functions_job_data: ValidateFunctionsStreamingJobData,
    pub validate_functions_job_handle: UniquePtrJobHandle,
    /// {prefix_hasher} computes a running hash of the wire bytes up to code
    /// section size, but excludes the code section itself. Used by the
    /// {NativeModuleCache} to detect potential duplicate modules.
    pub prefix_hasher: Hasher,
    pub owns_cache_entry: bool,
}

impl AsyncStreamingProcessor {
    #[inline]
    pub unsafe fn initialize_isolate_specific_info(this: *mut Self, isolate: *mut Isolate) {
        AsyncCompileJob::initialize_isolate_specific_info((*this).job, isolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncStreamingProcessorVtable {
    pub destroy: unsafe fn(*mut AsyncStreamingProcessor),
    pub delete: unsafe fn(*mut AsyncStreamingProcessor),
    pub initialize_isolate_specific_info: unsafe fn(*mut AsyncStreamingProcessor, *mut Isolate),
    pub process_module_header: unsafe fn(*mut AsyncStreamingProcessor, ConstVector<u8>) -> bool,
    pub process_section: unsafe fn(*mut AsyncStreamingProcessor, SectionCode, ConstVector<u8>, u32) -> bool,
    pub process_code_section_header:
        unsafe fn(*mut AsyncStreamingProcessor, i32, u32, shared_ptr<WireBytesStorage>, usize, usize) -> bool,
    pub process_function_body: unsafe fn(*mut AsyncStreamingProcessor, ConstVector<u8>, u32) -> bool,
    pub on_finished_chunk: unsafe fn(*mut AsyncStreamingProcessor),
    pub on_finished_stream: unsafe fn(*mut AsyncStreamingProcessor, *mut UniqueArray<u8, *const u8>, bool),
    pub on_abort: unsafe fn(*mut AsyncStreamingProcessor),
    pub deserialize:
        unsafe fn(*mut AsyncStreamingProcessor, ConstVector<u8>, *mut UniqueArray<u8, *const u8>, bool) -> bool,
}

pub static ASYNC_STREAMING_PROCESSOR_VTABLE: rt::Const<(rt::VTable<AsyncStreamingProcessorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AsyncStreamingProcessorVtable {
            destroy: AsyncStreamingProcessor::destroy,
            delete: |p0| unsafe {
                AsyncStreamingProcessor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            initialize_isolate_specific_info: AsyncStreamingProcessor::initialize_isolate_specific_info,
            process_module_header: AsyncStreamingProcessor::process_module_header,
            process_section: AsyncStreamingProcessor::process_section,
            process_code_section_header: AsyncStreamingProcessor::process_code_section_header,
            process_function_body: AsyncStreamingProcessor::process_function_body,
            on_finished_chunk: AsyncStreamingProcessor::on_finished_chunk,
            on_finished_stream: AsyncStreamingProcessor::on_finished_stream,
            on_abort: AsyncStreamingProcessor::on_abort,
            deserialize: AsyncStreamingProcessor::deserialize,
        },
    },));

impl AsyncCompileJob {
    pub unsafe fn create_streaming_decoder(this: *mut Self) -> shared_ptr<StreamingDecoder> {
        <shared_ptr<StreamingDecoder>>::assign_unique_ptr::<UniquePtrStreamingDecoder, default_delete<StreamingDecoder>>(
            &raw mut (*this).stream,
            &mut rt::scoped(StreamingDecoder::create(UniquePtrStreamingProcessor::from_unique_ptr::<
                UniquePtrAsyncStreamingProcessor,
                AsyncStreamingProcessor,
            >(
                &mut rt::scoped(make_unique_async_streaming_processor(this)).0
            )))
            .0,
        );
        <shared_ptr<StreamingDecoder>>::new_copy((*this).stream)
    }

    pub unsafe fn destroy(this: *mut Self) {
        // Note: This destructor always runs on the foreground thread of the isolate.
        check!((*this).prepared_for_removal, c"prepared_for_removal_");
        if !(*this).isolate_specific_info.isolate.is_null() {
            GlobalHandles::destroy_with_location((*this).isolate_specific_info.native_context.base.location());
            GlobalHandles::destroy_with_location((*this).isolate_specific_info.incumbent_context.base.location());
        }
        <shared_ptr<StreamingDecoder>>::destroy(&raw mut (*this).stream);
        CancelableTaskManager::destroy(&raw mut (*this).background_task_manager);
        UniquePtrCompileStep::destroy::<(), (), ()>(&raw mut (*this).step);
        DelayedCounterUpdates::destroy(&raw mut (*this).delayed_counters);
        <shared_ptr<NativeModule>>::destroy(&raw mut (*this).new_native_module);
        <shared_ptr<CompilationResultResolver>>::destroy(&raw mut (*this).resolver);
        UniqueArray::<u8, *const u8>::destroy(&raw mut (*this).bytes_copy);
        CompileTimeImports::destroy(&raw mut (*this).compile_imports);
        IsolateSpecificInfo::destroy(&raw mut (*this).isolate_specific_info);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for AsyncCompileJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { AsyncCompileJob::destroy(this) }
}

impl AsyncCompileJob {
    pub unsafe fn create_native_module(
        this: *mut Self,
        mut module: shared_ptr<WasmModule, *const WasmModule>,
        code_size_estimate: usize,
    ) {
        let _module = rt::guard(&raw mut module);
        {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, shared_ptr<NativeModule>);
            *t_2.p() = WasmEngine::new_unowned_native_module(
                get_wasm_engine(),
                (*this).enabled_features,
                (*this).detected_features,
                {
                    CompileTimeImports::construct_copy(t.p(), &raw const (*this).compile_imports);
                    t.live()
                },
                shared_ptr::<WasmModule, *const WasmModule>::new_move_move(&raw mut module),
                code_size_estimate,
            );
            <shared_ptr<NativeModule>>::assign_move(&raw mut (*this).new_native_module, t_2.live());
        }
        {
            rt::temp!(t, UniqueArray<u8, *const u8>);
            NativeModule::set_wire_bytes((*this).new_native_module.arrow(), {
                UniqueArray::<u8, *const u8>::construct(t.p(), &raw mut (*this).bytes_copy);
                t.live()
            });
        }
        CompilationState::set_compilation_id(
            NativeModule::compilation_state((*this).new_native_module.arrow()),
            (*this).compilation_id,
        );
    }

    /// Return the module (cached or freshly allocated) and true for cache hit,
    /// false for cache miss.
    pub unsafe fn get_or_create_native_module(
        this: *mut Self,
        mut module: shared_ptr<WasmModule, *const WasmModule>,
        code_size_estimate: usize,
    ) -> TupleBoolNativeModule {
        let _module = rt::guard(&raw mut module);
        rt::scoped!(
            shared_ptr<NativeModule>,
            cached_native_module = WasmEngine::maybe_get_native_module(
                get_wasm_engine(),
                (*this).wire_bytes.module_bytes(),
                (*this).enabled_features,
                &raw const (*this).compile_imports
            )
        );
        if cached_native_module.to_bool() {
            return TupleBoolNativeModule::with_u_move::<shared_ptr<NativeModule>>(cached_native_module, &mut true);
        }
        Self::create_native_module(
            this,
            shared_ptr::<WasmModule, *const WasmModule>::new_move_move(&raw mut module),
            code_size_estimate,
        );
        TupleBoolNativeModule::with_u_move::<shared_ptr<NativeModule>>((*this).new_native_module, &mut false)
    }

    /// {finish_compile} and {Failed} invalidate the {AsyncCompileJob}, so we only
    /// allow to call them on r-value references to make this clear at call sites.
    /// This function assumes that it is executed in a HandleScope, and that a
    /// context is set on the isolate.
    pub unsafe fn finish_compile(
        this: *mut Self,
        mut native_module: shared_ptr<NativeModule>,
        deserialized_module_object: DirectHandle<WasmModuleObject>,
        cache_hit: bool,
    ) {
        let _native_module = rt::guard(&raw mut native_module);
        Self::prepare_for_removal(this);
        let _job = rt::scoped(WasmEngine::remove_compile_job(get_wasm_engine(), this));
        let isolate = (*this).isolate_specific_info.isolate;
        WasmEngine::use_native_module_in_isolate(get_wasm_engine(), native_module.get(), isolate);
        if (*this).stream.to_bool() {
            StreamingDecoder::notify_native_module_created((*this).stream.arrow(), &raw const native_module);
        }
        let module = NativeModule::module(native_module.arrow());
        let compilation_state = impl_(NativeModule::compilation_state(native_module.arrow()));
        // Update the compilation state with feature detected during module decoding
        // and (potentially) validation. We will publish all features below, in the
        // current isolate, so ignore the return value here.
        use_!(Use::new::<WasmDetectedFeatures>(&mut CompilationStateImpl::update_detected_features(
            compilation_state,
            (*this).detected_features
        )));
        // If experimental PGO via files is enabled, load profile information now that
        // we have all wire bytes and know that the module is valid.
        if (*V8_FLAGS.p()).wasm_pgo_from_file.to_bool() {
            rt::scoped!(
                UniquePtrProfileInformation,
                pgo_info = load_profile_from_file(module, NativeModule::wire_bytes(native_module.arrow()))
            );
            if pgo_info.to_bool() {
                CompilationStateImpl::apply_pgo_info_late(compilation_state, pgo_info.get());
            }
        }
        let mut module_object = deserialized_module_object;
        let is_after_deserialization = !deserialized_module_object.is_null();
        if !is_after_deserialization {
            // Prepare runtime objects.
            let source_url: basic_string_view<i8, CharTraitsI8> = if (*this).stream.to_bool() {
                <basic_string<i8>>::to_string_view(StreamingDecoder::url((*this).stream.arrow()))
            } else {
                basic_string_view::<i8, CharTraitsI8>::new()
            };
            let script =
                WasmEngine::get_or_create_script(get_wasm_engine(), isolate, &raw const native_module, source_url);
            module_object = WasmModuleObject::make(isolate, script, MaybeDirectHandle::<Map>::new());
        }
        // We should only get here if compilation succeeded.
        let mut compile_event = WasmModuleCompiled {
            async_: true,
            streamed: !eq_x::<StreamingDecoder>((*this).stream, std::ptr::null_mut::<rt::c_void>()),
            cached: cache_hit,
            deserialized: is_after_deserialization,
            lazy: (*V8_FLAGS.p()).wasm_lazy_compilation.to_bool(),
            success: true,
            code_size_in_bytes: NativeModule::generated_code_size(native_module.arrow()),
            liftoff_bailout_count: NativeModule::liftoff_bailout_count(native_module.arrow()),
            wall_clock_duration_in_us: -1,
        };
        if !(*this).start_time.base.is_null() {
            let counters = Isolate::counters(isolate);
            // We will only have a compilation time if we did not get the module from
            // cache and if there was a code section.
            if !(*this).compilation_finished_time.base.is_null() {
                let compile_time = (*this).compilation_finished_time.base.sub((*this).start_time);
                let histogram: *mut TimedHistogram = if (*this).stream.to_bool() {
                    Counters::wasm_streaming_compile_wasm_module_time(counters)
                } else {
                    Counters::wasm_async_compile_wasm_module_time(counters)
                };
                TimedHistogram::add_timed_sample(histogram, compile_time);
            }
            let finish_time = TimeTicks::now().base.sub((*this).start_time);
            // For streaming compilation, we distinguish between "compile time" and
            // "finish time" which in particular includes waiting for the download to
            // finish (but also e.g. lookup in the native module cache).
            if (*this).stream.to_bool() {
                TimedHistogram::add_timed_sample(
                    Counters::wasm_streaming_finish_wasm_module_time(counters),
                    finish_time,
                );
            }
            // The UKM event reports the full time until the module is ready.
            compile_event.wall_clock_duration_in_us = TimeDelta::in_microseconds(&raw const finish_time);
        }
        DelayedCounterUpdates::publish(&raw mut (*this).delayed_counters, isolate);
        let context_id = Isolate::get_or_register_recorder_context_id(
            isolate,
            DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
        );
        Recorder::add_main_thread_event_wasm_module_compiled(
            (*Isolate::metrics_recorder(isolate)).arrow(),
            &raw const compile_event,
            context_id,
        );
        // If we have a decoding metrics event (from non-streaming compilation),
        // publish it now.
        if OptionalStorageBaseWasmModuleDecoded::has_value_3(
            &raw const (*this).decoding_metrics_event.base.base.base.base.base,
        ) {
            Recorder::add_main_thread_event_wasm_module_decoded(
                (*Isolate::metrics_recorder(isolate)).arrow(),
                optional_2::<WasmModuleDecoded, OptionalMoveBaseWasmModuleDecoded>::value_mut_4(
                    &raw mut (*this).decoding_metrics_event,
                ),
                context_id,
            );
        }
        // Finish the wasm script now and make it public to the debugger.
        let script = DirectHandle::<Script>::with_object(
            WasmModuleObject::script(module_object.arrow().arrow().arrow()),
            isolate,
        );
        let sourcemap_symbol = *array::<WasmDebugSymbols, 3>::index_const(
            &raw const (*module).debug_symbols,
            WasmDebugSymbolsType::SourceMap as usize,
        );
        if !matches!(sourcemap_symbol.type_, WasmDebugSymbolsType::None_) && !sourcemap_symbol.external_url.is_empty() {
            let wire_bytes = ModuleWireBytes::new(NativeModule::wire_bytes(native_module.arrow()));
            let external_url = ModuleWireBytes::get_name_or_null(&raw const wire_bytes, sourcemap_symbol.external_url);
            let src_map_str = MaybeDirectHandle::<String>::from_maybe_handle(Factory::new_string_from_utf8(
                Isolate::factory(isolate),
                basic_string_view::<i8, CharTraitsI8>::with_s(external_url.data(), external_url.size()),
                AllocationType::Old,
            ));
            Script::set_source_mapping_url(
                script.arrow().arrow().arrow(),
                TaggedObject::from_tagged_impl(src_map_str.to_handle_checked().deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        Debug::on_after_compile(Isolate::debug(isolate), script);
        // Publish the detected features in this isolate, once initial compilation
        // is done. Validate should have detected all features.
        publish_detected_features(CompilationStateImpl::detected_features(compilation_state), isolate, true);
        // Also publish any delayed counter updates in the isolate.
        DelayedCounterUpdates::publish(NativeModule::counter_updates(native_module.arrow()), isolate);
        // We might need debug code for the module, if the debugger was enabled while
        // streaming compilation was running. Since handling this while compiling via
        // streaming is tricky, we just remove all code which may have been generated,
        // and compile debug code lazily.
        if !matches!(NativeModule::is_in_debug_state(native_module.arrow()), DebugState::NotDebugging) {
            rt::object!(ref_scope = WasmCodeRefScope::construct());
            NativeModule::remove_compiled_code(native_module.arrow(), RemoveFilter::RemoveNonDebugCode);
        }
        // Finally, log all generated code (it does not matter if this happens
        // repeatedly in case the script is shared).
        NativeModule::log_wasm_codes(native_module.arrow(), isolate, script);
        {
            // We have to make sure that an "incumbent context" is available in case the
            // module's start function calls out to Blink.
            let backup_incumbent_context =
                Utils::to_local::<NativeContext, v8_context::Context>((*this).isolate_specific_info.incumbent_context);
            rt::object!(incumbent = BackupIncumbentScope::construct(backup_incumbent_context));
            let object = (*this).resolver.arrow();
            ((**(object as *const *const CompilationResultResolverVtable)).on_compilation_succeeded)(
                object,
                rt::same_bytes(module_object),
            );
        }
    }

    pub unsafe fn failed(this: *mut Self, failure_reason: basic_string_view<i8, CharTraitsI8>) {
        Self::prepare_for_removal(this);
        // {job} keeps the {this} pointer alive.
        rt::scoped!(UniquePtrAsyncCompileJob, job = WasmEngine::remove_compile_job(get_wasm_engine(), this));
        let isolate = (*this).isolate_specific_info.isolate;
        if (*this).new_native_module.to_bool() {
            // Publish any delayed counter updates for the "unfinished" native module in
            // the isolate.
            DelayedCounterUpdates::publish(NativeModule::counter_updates((*this).new_native_module.arrow()), isolate);
        }
        if Isolate::has_crash_key_string_callbacks(isolate) {
            // Crash keys allocated via the embedder callback are process-wide and never
            // freed, while mutating a single CrashKey across threads requires external
            // synchronization (e.g. Crashpad's StringAnnotation::Set).
            let _guard = rt::scoped(LockGuard::<Mutex>::new(LazyInstanceImplMutex::pointer::<8>(CRASH_KEY_MUTEX.p())));
            if CRASH_KEY_GUARD.begin() {
                *CRASH_KEY.p() = Isolate::allocate_crash_key_string(
                    isolate,
                    c"v8-wasm-streaming-error".as_ptr(),
                    CrashKeySize::Size1024,
                );
                CRASH_KEY_GUARD.end();
            }
            Isolate::set_crash_key_string(isolate, *CRASH_KEY.p(), failure_reason);
        }
        // Revalidate the whole module to produce a deterministic error message.
        let validate = true;
        let mut unused_detected_features = WasmDetectedFeatures::new();
        rt::object!(
            Result<shared_ptr<WasmModule>>,
            result = decode_wasm_module(
                (*this).enabled_features,
                (*this).wire_bytes.module_bytes(),
                validate,
                &raw mut unused_detected_features
            )
        );
        rt::object!(thrower = ErrorThrower::construct(isolate, (*this).api_method_name));
        if Result::<shared_ptr<WasmModule>>::failed(result) {
            ErrorThrower::compile_failed(thrower, Result::<shared_ptr<WasmModule>>::error_mut(result));
        } else {
            // The only possible reason why {result} might be okay is if the failure
            // was due to compile-time imports checking.
            check!(
                !CompileTimeImports::empty(&raw const (*job.arrow()).compile_imports),
                c"!job->compile_imports_.empty()"
            );
            rt::object!(
                WasmError,
                error = validate_and_set_builtin_imports(
                    (*Result::<shared_ptr<WasmModule>>::value(result)).get(),
                    (*this).wire_bytes.module_bytes(),
                    &raw const (*job.arrow()).compile_imports,
                    &raw mut unused_detected_features
                )
            );
            check!(WasmError::has_error(error), c"error.has_error()");
            ErrorThrower::compile_error(
                thrower,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(WasmError::message(error))),
            );
        }
        let mut compile_event = WasmModuleCompiled {
            async_: true,
            streamed: !eq_x::<StreamingDecoder>((*this).stream, std::ptr::null_mut::<rt::c_void>()),
            cached: false,
            deserialized: false,
            lazy: (*V8_FLAGS.p()).wasm_lazy_compilation.to_bool(),
            success: false,
            code_size_in_bytes: 0,
            liftoff_bailout_count: 0,
            wall_clock_duration_in_us: -1,
        };
        if !(*this).start_time.base.is_null() {
            let duration = TimeTicks::now().base.sub((*this).start_time);
            compile_event.wall_clock_duration_in_us = TimeDelta::in_microseconds(&raw const duration);
        }
        let context_id = Isolate::get_or_register_recorder_context_id(
            isolate,
            DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
        );
        Recorder::add_main_thread_event_wasm_module_compiled(
            (*Isolate::metrics_recorder(isolate)).arrow(),
            &raw const compile_event,
            context_id,
        );
        // If we have a decoding metrics event (from non-streaming compilation),
        // publish it now.
        if OptionalStorageBaseWasmModuleDecoded::has_value_3(
            &raw const (*this).decoding_metrics_event.base.base.base.base.base,
        ) {
            Recorder::add_main_thread_event_wasm_module_decoded(
                (*Isolate::metrics_recorder(isolate)).arrow(),
                optional_2::<WasmModuleDecoded, OptionalMoveBaseWasmModuleDecoded>::value_mut_4(
                    &raw mut (*this).decoding_metrics_event,
                ),
                context_id,
            );
        }
        DelayedCounterUpdates::publish(&raw mut (*job.arrow()).delayed_counters, isolate);
        let object = (*this).resolver.arrow();
        ((**(object as *const *const CompilationResultResolverVtable)).on_compilation_failed)(
            object,
            rt::same_bytes(DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(ErrorThrower::reify(
                thrower,
            ))),
        );
    }
}

/// Crash keys allocated via the embedder callback are process-wide and never
/// freed, while mutating a single CrashKey across threads requires external
/// synchronization (e.g. Crashpad's StringAnnotation::Set).
pub static CRASH_KEY_MUTEX: rt::Global<LazyInstanceImplMutex> = rt::Global::zeroed();

pub static CRASH_KEY: rt::Global<*mut rt::c_void> = rt::Global::zeroed();

pub static CRASH_KEY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationStateCallback {
    pub base: CompilationEventCallback,
    pub job: *mut AsyncCompileJob,
}

impl CompilationStateCallback {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompilationEventCallback::destroy(this as *mut CompilationEventCallback); }

    #[inline]
    pub unsafe fn new(job: *mut AsyncCompileJob) -> Self {
        let mut this = Self { base: CompilationEventCallback::new(), job };
        this.base.vptr = &raw const COMPILATION_STATE_CALLBACK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, event: CompilationEvent) {
        match event {
            CompilationEvent::FinishedBlockingCompilation => {
                if TimeTicks::is_high_resolution() {
                    (*(*this).job).compilation_finished_time = TimeTicks::now();
                }
                if AsyncCompileJob::decrement_and_check_finisher_count((*this).job) {
                    // Install the native module in the cache, or reuse a conflicting one.
                    rt::scoped!(
                        shared_ptr<NativeModule>,
                        final_native_module = WasmEngine::update_native_module_cache(
                            get_wasm_engine(),
                            false,
                            <shared_ptr<NativeModule>>::new_copy((*(*this).job).new_native_module),
                            (*(*this).job).isolate_specific_info.isolate
                        )
                    );
                    AsyncCompileJob::do_sync::<
                        *mut shared_ptr<NativeModule>,
                        FinishCompilation,
                        shared_ptr<NativeModule>,
                    >((*this).job, &raw mut final_native_module);
                }
            }
            CompilationEvent::FinishedCompilationChunk => {}
            CompilationEvent::FailedCompilation => {
                if AsyncCompileJob::decrement_and_check_finisher_count((*this).job) {
                    &mut rt::scoped(WasmEngine::update_native_module_cache(
                        get_wasm_engine(),
                        true,
                        <shared_ptr<NativeModule>>::new_copy((*(*this).job).new_native_module),
                        (*(*this).job).isolate_specific_info.isolate,
                    ))
                    .0 as *mut shared_ptr<NativeModule>;
                    AsyncCompileJob::do_sync::<*const [i8; 32], AsyncCompileJobFail, *const [i8; 32]>(
                        (*this).job,
                        rt::literal(b"CompilationStateCallback failed\0"),
                    );
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationStateCallbackVtable {
    pub destroy: unsafe fn(*mut CompilationStateCallback),
    pub delete: unsafe fn(*mut CompilationStateCallback),
    pub call: unsafe fn(*mut CompilationStateCallback, u8),
    pub release_after_final_event: unsafe fn(*mut CompilationStateCallback) -> u8,
}

pub static COMPILATION_STATE_CALLBACK_VTABLE: rt::Const<(rt::VTable<CompilationStateCallbackVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompilationStateCallbackVtable {
            destroy: CompilationStateCallback::destroy,
            delete: |p0| unsafe {
                CompilationStateCallback::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            call: |p0, p1| unsafe { CompilationStateCallback::call(p0, CompilationEvent::compilation_event(p1)) },
            release_after_final_event: |p0| unsafe {
                CompilationEventCallback::release_after_final_event(p0 as *mut CompilationEventCallback) as u8
            },
        },
    },));

impl AsyncCompileJob {
    pub unsafe fn start_foreground_task(this: *mut Self) {
        rt::scoped!(UniquePtrCompileTask_3, new_task = make_unique_compile_task(this, true));
        (*this).pending_foreground_task = new_task.get();
        // Foreground compilation can invoke JavaScript callbacks and must not run
        // nested inside an API interrupt.
        TaskRunner::post_non_nestable_task(
            (*this).isolate_specific_info.foreground_task_runner.arrow(),
            UniquePtrTask::from_unique_ptr_compile_task(&raw mut new_task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_438_VALUE.p() }),
        );
    }

    pub unsafe fn cancel_pending_foreground_task(this: *mut Self) {
        if (*this).pending_foreground_task.is_null() {
            return;
        }
        AsyncCompileJobCompileTask::cancel((*this).pending_foreground_task);
        (*this).pending_foreground_task = std::ptr::null_mut::<AsyncCompileJobCompileTask>();
    }

    pub unsafe fn start_background_task(this: *mut Self) {
        rt::scoped!(UniquePtrCompileTask_3, task = make_unique_compile_task(this, false));
        // If --wasm-num-compilation-tasks=0 is passed, do only spawn foreground
        // tasks. This is used to make timing deterministic.
        if (*V8_FLAGS.p()).wasm_num_compilation_tasks.to_i32() > 0 {
            Platform::post_task_on_worker_thread(
                V8::get_current_platform(),
                TaskPriority::UserBlocking,
                UniquePtrTask::from_unique_ptr_compile_task(&raw mut task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_268_VALUE.p() }),
            );
        } else {
            TaskRunner::post_task(
                (*this).isolate_specific_info.foreground_task_runner.arrow(),
                UniquePtrTask::from_unique_ptr_compile_task(&raw mut task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_293_VALUE.p() }),
            );
        }
    }

    /// Switches to the compilation step {Step} and starts a foreground task to
    /// execute it.
    pub unsafe fn do_sync<T: Copy, Step: Copy, Args0: Copy>(this: *mut Self, args: T)
    where
        Self: NextStep<T, Step, Args0>,
    {
        <Self as NextStep<T, Step, Args0>>::next_step(this, args);
        Self::start_foreground_task(this);
    }

    /// Switches to the compilation step {Step} but does not start a task to
    /// execute it.
    pub unsafe fn next_step<const N: usize>(this: *mut Self, args: *const [i8; N]) {
        {
            rt::temp!(t, basic_string<i8>);
            let p = rt::operator_new(size_of::<AsyncCompileJobFail>()) as *mut AsyncCompileJobFail;
            <basic_string<i8>>::construct_with_s(t.p(), args as *const i8, rt::zeroed!(allocator<i8>));
            AsyncCompileJobFail::construct(p, t.live());
            UniquePtrCompileStep::reset_compile_step(&raw mut (*this).step, p as *mut CompileStep);
        }
    }

    pub unsafe fn do_sync_finish_compilation(
        this: *mut Self,
        args: *mut shared_ptr<NativeModule>,
        args_2: *mut Handle<WasmModuleObject>,
    ) {
        Self::next_step_wasm_module_object(this, args, args_2);
        Self::start_foreground_task(this);
    }

    /// Switches to the compilation step {Step} and starts a background task to
    /// execute it.
    pub unsafe fn do_async_decode_module(this: *mut Self) {
        Self::next_step_2(this);
        Self::start_background_task(this);
    }

    pub unsafe fn do_async_prepare_native_module(
        this: *mut Self,
        args: *mut shared_ptr<WasmModule>,
        args_2: *mut bool,
        args_3: *mut bool,
        args_4: *mut usize,
    ) {
        Self::next_step_bool(this, args, args_2, args_3, args_4);
        Self::start_background_task(this);
    }

    pub unsafe fn next_step_2(this: *mut Self) {
        UniquePtrCompileStep::reset_compile_step(
            &raw mut (*this).step,
            rt::new_at(rt::operator_new(size_of::<DecodeModule>()) as *mut DecodeModule, DecodeModule::new())
                as *mut CompileStep,
        );
    }
}

pub trait NextStep<T, Step, Args0>: Sized {
    unsafe fn next_step(this: *mut AsyncCompileJob, args: T);
}

impl AsyncCompileJob {
    pub unsafe fn next_step_string(this: *mut Self, args: *mut basic_string<i8>) {
        {
            rt::temp!(t, basic_string<i8>);
            let p = rt::operator_new(size_of::<AsyncCompileJobFail>()) as *mut AsyncCompileJobFail;
            <basic_string<i8>>::construct_move(t.p(), args);
            AsyncCompileJobFail::construct(p, t.live());
            UniquePtrCompileStep::reset_compile_step(&raw mut (*this).step, p as *mut CompileStep);
        }
    }

    pub unsafe fn next_step_wasm_module_object(
        this: *mut Self,
        args: *mut shared_ptr<NativeModule>,
        args_2: *mut Handle<WasmModuleObject>,
    ) {
        UniquePtrCompileStep::reset_compile_step(
            &raw mut (*this).step,
            rt::new_at(
                rt::operator_new(size_of::<FinishCompilation>()) as *mut FinishCompilation,
                FinishCompilation::new(<shared_ptr<NativeModule>>::new_move(args), *args_2),
            ) as *mut CompileStep,
        );
    }

    pub unsafe fn next_step_native_module(this: *mut Self, args: *mut shared_ptr<NativeModule>) {
        UniquePtrCompileStep::reset_compile_step(
            &raw mut (*this).step,
            rt::new_at(
                rt::operator_new(size_of::<FinishCompilation>()) as *mut FinishCompilation,
                FinishCompilation::new(<shared_ptr<NativeModule>>::new_move(args), Handle::<WasmModuleObject>::new()),
            ) as *mut CompileStep,
        );
    }

    pub unsafe fn next_step_bool(
        this: *mut Self,
        args: *mut shared_ptr<WasmModule>,
        args_2: *mut bool,
        args_3: *mut bool,
        args_4: *mut usize,
    ) {
        UniquePtrCompileStep::reset_compile_step(
            &raw mut (*this).step,
            rt::new_at(
                rt::operator_new(size_of::<PrepareNativeModule>()) as *mut PrepareNativeModule,
                PrepareNativeModule::new(
                    shared_ptr::<WasmModule, *const WasmModule>::from_shared_ptr_move(args),
                    *args_2,
                    *args_3,
                    *args_4,
                ),
            ) as *mut CompileStep,
        );
    }
}

impl<const N: usize> NextStep<*const [i8; N], AsyncCompileJobFail, *const [i8; N]> for AsyncCompileJob {
    #[inline(always)]
    unsafe fn next_step(this: *mut Self, args: *const [i8; N]) { AsyncCompileJob::next_step::<N>(this, args) }
}

impl NextStep<*mut basic_string<i8>, AsyncCompileJobFail, basic_string<i8>> for AsyncCompileJob {
    #[inline(always)]
    unsafe fn next_step(this: *mut Self, args: *mut basic_string<i8>) { AsyncCompileJob::next_step_string(this, args) }
}

impl NextStep<*mut shared_ptr<NativeModule>, FinishCompilation, shared_ptr<NativeModule>> for AsyncCompileJob {
    #[inline(always)]
    unsafe fn next_step(this: *mut Self, args: *mut shared_ptr<NativeModule>) {
        AsyncCompileJob::next_step_native_module(this, args)
    }
}

/// ==========================================================================
/// Step 1: (async) Decode the module.
/// ==========================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeModule {
    pub base: CompileStep,
}

impl DecodeModule {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CompileStep::new() };
        this.base.vptr = &raw const DECODE_MODULE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompileStep::destroy(this as *mut CompileStep); }

    #[inline]
    pub unsafe fn run_in_background(this: *mut Self, job: *mut AsyncCompileJob) {
        // Decode the module bytes.
        trace_compile!(c"(1) Decoding module...\n".as_ptr());
        let enabled_features = (*job).enabled_features;
        // This is where async (non-streaming) compilations validate function
        // bodies. See {decode_wasm_module} for an overview.
        rt::object!(
            Result<shared_ptr<WasmModule>>,
            result = decode_wasm_module_delayed_counter_updates(
                enabled_features,
                (*job).wire_bytes.module_bytes(),
                true,
                &raw mut (*job).delayed_counters,
                &raw mut (*job).decoding_metrics_event,
                DecodingMethod::Async,
                &raw mut (*job).detected_features
            )
        );
        if Result::<shared_ptr<WasmModule>>::ok(result) {
            let mut module = (*Result::<shared_ptr<WasmModule>>::value(result)).get() as *const WasmModule;
            {
                rt::object!(
                    WasmError,
                    error = validate_and_set_builtin_imports(
                        module,
                        (*job).wire_bytes.module_bytes(),
                        &raw const (*job).compile_imports,
                        &raw mut (*job).detected_features
                    )
                );
                if WasmError::to_bool(error) {
                    {
                        rt::temp!(t, WasmError);
                        rt::temp!(t_2, Result<shared_ptr<WasmModule>>);
                        Result::<shared_ptr<WasmModule>>::construct_from_wasm_error(t_2.p(), {
                            WasmError::construct_move(t.p(), error);
                            t.live()
                        });
                        Result::<shared_ptr<WasmModule>>::assign_move(result, t_2.live());
                    }
                }
            }
        }
        if Result::<shared_ptr<WasmModule>>::failed(result) {
            // Decoding failure; reject the promise and clean up.
            {
                rt::temp!(t, basic_string<i8>);
                add_str(
                    t.p(),
                    c"DecodeModule: ".as_ptr(),
                    WasmError::message(Result::<shared_ptr<WasmModule>>::error(result)),
                );
                AsyncCompileJob::do_sync::<*mut basic_string<i8>, AsyncCompileJobFail, basic_string<i8>>(job, t.live());
            }
        } else {
            // Decode passed.
            rt::scoped!(
                shared_ptr<WasmModule>,
                module = <shared_ptr<WasmModule>>::new_move(Result::<shared_ptr<WasmModule>>::value_mut(result))
            );
            let mut code_size_estimate = WasmCodeManager::estimate_native_module_code_size(module.get());
            // start_compilation
            // functions_are_validated
            AsyncCompileJob::do_async_prepare_native_module(
                job,
                &raw mut module,
                &mut true,
                &mut true,
                &raw mut code_size_estimate,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeModuleVtable {
    pub destroy: unsafe fn(*mut DecodeModule),
    pub delete: unsafe fn(*mut DecodeModule),
    pub run_in_foreground: unsafe fn(*mut DecodeModule, *mut AsyncCompileJob),
    pub run_in_background: unsafe fn(*mut DecodeModule, *mut AsyncCompileJob),
}

pub static DECODE_MODULE_VTABLE: rt::Const<(rt::VTable<DecodeModuleVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DecodeModuleVtable {
        destroy: DecodeModule::destroy,
        delete: |p0| unsafe {
            DecodeModule::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_in_foreground: |p0, p1| unsafe { CompileStep::run_in_foreground(p0 as *mut CompileStep, p1) },
        run_in_background: DecodeModule::run_in_background,
    },
},));

/// ==========================================================================
/// Step 2 (async): Allocates NativeModule and potentially starts background
/// compilation.
/// ==========================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareNativeModule {
    pub base: CompileStep,
    pub module: shared_ptr<WasmModule, *const WasmModule>,
    pub start_compilation: bool,
    pub functions_are_validated: bool,
    pub code_size_estimate: usize,
}

impl PrepareNativeModule {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PREPARE_NATIVE_MODULE_VTABLE.0.0.slots as *const rt::Table;
        shared_ptr::<WasmModule, *const WasmModule>::destroy(&raw mut (*this).module);
        CompileStep::destroy(this as *mut CompileStep);
    }

    #[inline]
    pub unsafe fn new(
        mut module: shared_ptr<WasmModule, *const WasmModule>,
        start_compilation: bool,
        functions_are_validated: bool,
        code_size_estimate: usize,
    ) -> Self {
        let _module = rt::guard(&raw mut module);
        let mut this = Self {
            base: CompileStep::new(),
            module: shared_ptr::<WasmModule, *const WasmModule>::new_move_move(&raw mut module),
            start_compilation,
            functions_are_validated,
            code_size_estimate,
        };
        this.base.vptr = &raw const PREPARE_NATIVE_MODULE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn run_in_background(this: *mut Self, job: *mut AsyncCompileJob) {
        trace_compile!(c"(2) Prepare and start compile...\n".as_ptr());
        let streaming = (*job).wire_bytes.length() == 0;
        rt::scoped!(shared_ptr<NativeModule>, final_native_module = <shared_ptr<NativeModule>>::new());
        let mut cache_hit = false;
        if streaming {
            // Streaming compilation already checked for cache hits.
            AsyncCompileJob::create_native_module(
                job,
                shared_ptr::<WasmModule, *const WasmModule>::new_copy((*this).module),
                (*this).code_size_estimate,
            );
            <shared_ptr<NativeModule>>::assign(&raw mut final_native_module, (*job).new_native_module);
        } else {
            {
                rt::temp!(t, TupleBoolNativeModule);
                *t.p() = AsyncCompileJob::get_or_create_native_module(
                    job,
                    shared_ptr::<WasmModule, *const WasmModule>::new_copy((*this).module),
                    (*this).code_size_estimate,
                );
                let a = t.live();
                TupleBoolRef::assign_tuple::<bool>(
                    &mut tie::<*mut shared_ptr<NativeModule>, *mut bool>(
                        &raw mut final_native_module,
                        &raw mut cache_hit,
                    ),
                    a,
                );
            }
        }
        if cache_hit {
            // Finish compilation synchronously.
            // Pass the native module here so we know that this was a cache hit and
            // report this properly in UKM events.
            AsyncCompileJob::do_sync::<*mut shared_ptr<NativeModule>, FinishCompilation, shared_ptr<NativeModule>>(
                job,
                &raw mut final_native_module,
            );
            return;
        }
        if !streaming && !(*this).functions_are_validated {
            // If we are not streaming and did not get a cache hit, we might have hit
            // the path where the streaming decoder got a prefix cache hit, but the
            // module then turned out to be invalid, and we are running it through
            // non-streaming decoding again. In this case, function bodies have not
            // been validated yet (would have happened in the {DecodeModule} phase
            // if we would not come via the non-streaming path). Thus do this now.
            {
                rt::object!(WasmError, error = validate_functions(final_native_module.deref()));
                if WasmError::to_bool(error) {
                    // Fail compilation synchronously.
                    {
                        rt::temp!(t, basic_string<i8>);
                        add_str(t.p(), c"PrepareNativeModule ValidateFunctions: ".as_ptr(), WasmError::message(error));
                        AsyncCompileJob::do_sync::<*mut basic_string<i8>, AsyncCompileJobFail, basic_string<i8>>(
                            job,
                            t.live(),
                        );
                    }
                    return;
                }
            }
        }
        let compilation_state = impl_(NativeModule::compilation_state((*job).new_native_module.arrow()));
        CompilationStateImpl::add_callback(
            compilation_state,
            UniquePtrCompilationEventCallback::from_unique_ptr::<
                UniquePtrCompilationStateCallback,
                CompilationStateCallback,
            >(
                &mut rt::scoped(make_unique::<CompilationStateCallback>(CompilationStateCallback::new(job))).0
            ),
        );
        if (*this).start_compilation {
            // TODO(13209): Use PGO for async compilation, if available.
            let no_profile_information: *mut ProfileInformation = std::ptr::null_mut::<ProfileInformation>();
            rt::scoped!(
                UniquePtrCompilationUnitBuilder,
                builder = initialize_compilation(final_native_module.get(), no_profile_information)
            );
            CompilationStateImpl::initialize_compilation_units(
                compilation_state,
                UniquePtrCompilationUnitBuilder::new_move(&raw mut builder),
            );
            // In single-threaded mode there are no worker tasks that will do the
            // compilation. We call {WaitForCompilationEvent} here so that the current
            // thread participates and finishes the compilation.
            if (*V8_FLAGS.p()).wasm_num_compilation_tasks.to_i32() == 0 || FlagValues::WASM_JITLESS.to_bool() {
                CompilationStateImpl::wait_for_blocking_compile_job(compilation_state);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareNativeModuleVtable {
    pub destroy: unsafe fn(*mut PrepareNativeModule),
    pub delete: unsafe fn(*mut PrepareNativeModule),
    pub run_in_foreground: unsafe fn(*mut PrepareNativeModule, *mut AsyncCompileJob),
    pub run_in_background: unsafe fn(*mut PrepareNativeModule, *mut AsyncCompileJob),
}

impl rt::Destroy for PrepareNativeModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrepareNativeModule) { PrepareNativeModule::destroy(this) }
}

pub static PREPARE_NATIVE_MODULE_VTABLE: rt::Const<(rt::VTable<PrepareNativeModuleVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PrepareNativeModuleVtable {
            destroy: PrepareNativeModule::destroy,
            delete: |p0| unsafe {
                PrepareNativeModule::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_in_foreground: |p0, p1| unsafe { CompileStep::run_in_foreground(p0 as *mut CompileStep, p1) },
            run_in_background: PrepareNativeModule::run_in_background,
        },
    },));

/// ==========================================================================
/// Step 3 (sync): Compilation finished.
/// ==========================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinishCompilation {
    pub base: CompileStep,
    pub final_native_module: shared_ptr<NativeModule>,
    pub deserialized_module_object: Handle<WasmModuleObject>,
}

impl FinishCompilation {
    #[inline]
    pub unsafe fn new(
        mut final_native_module: shared_ptr<NativeModule>,
        deserialized_module_object: Handle<WasmModuleObject>,
    ) -> Self {
        let _final_native_module = rt::guard(&raw mut final_native_module);
        let mut this = Self {
            base: CompileStep::new(),
            final_native_module: <shared_ptr<NativeModule>>::new_move(&raw mut final_native_module),
            deserialized_module_object,
        };
        this.base.vptr = &raw const FINISH_COMPILATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const FINISH_COMPILATION_VTABLE.0.0.slots as *const rt::Table;
        GlobalHandles::destroy_with_location((*this).deserialized_module_object.base.location());
        <shared_ptr<NativeModule>>::destroy(&raw mut (*this).final_native_module);
        CompileStep::destroy(this as *mut CompileStep);
    }

    #[inline]
    pub unsafe fn run_in_foreground(this: *mut Self, job: *mut AsyncCompileJob) {
        trace_compile!(c"(3) Compilation finished\n".as_ptr());
        let isolate = (*job).isolate_specific_info.isolate;
        let mut deserialized_module_object = DirectHandle::<WasmModuleObject>::new();
        if !(*this).deserialized_module_object.base.is_null() {
            deserialized_module_object = direct_handle_tagged::<Tagged<WasmModuleObject>, WasmModuleObject>(
                (*this).deserialized_module_object.deref(),
                isolate,
            );
            GlobalHandles::destroy_with_location((*this).deserialized_module_object.base.location());
            (*this).deserialized_module_object = Handle::<WasmModuleObject>::new();
        }
        // Then finalize and publish the generated module.
        // This invalidates the {AsyncCompileJob}.
        let cache_hit = deserialized_module_object.is_null()
            && !eq_shared_ptr::<NativeModule>((*this).final_native_module, (*job).new_native_module);
        AsyncCompileJob::finish_compile(
            job,
            <shared_ptr<NativeModule>>::new_move(&raw mut (*this).final_native_module),
            deserialized_module_object,
            cache_hit,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinishCompilationVtable {
    pub destroy: unsafe fn(*mut FinishCompilation),
    pub delete: unsafe fn(*mut FinishCompilation),
    pub run_in_foreground: unsafe fn(*mut FinishCompilation, *mut AsyncCompileJob),
    pub run_in_background: unsafe fn(*mut FinishCompilation, *mut AsyncCompileJob),
}

pub static FINISH_COMPILATION_VTABLE: rt::Const<(rt::VTable<FinishCompilationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FinishCompilationVtable {
            destroy: FinishCompilation::destroy,
            delete: |p0| unsafe {
                FinishCompilation::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_in_foreground: FinishCompilation::run_in_foreground,
            run_in_background: |p0, p1| unsafe { CompileStep::run_in_background(p0 as *mut CompileStep, p1) },
        },
    },));

/// ==========================================================================
/// Step 4 (sync): Decoding or compilation failed.
/// ==========================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJobFail {
    pub base: CompileStep,
    pub failure_reason: basic_string<i8>,
}

impl AsyncCompileJobFail {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const ASYNC_COMPILE_JOB_FAIL_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).failure_reason);
        CompileStep::destroy(this as *mut CompileStep);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, failure_reason: *mut basic_string<i8>) {
        *(this as *mut CompileStep) = CompileStep::new();
        (*this).base.vptr = &raw const ASYNC_COMPILE_JOB_FAIL_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).failure_reason, failure_reason);
    }

    #[inline]
    pub unsafe fn run_in_foreground(this: *mut Self, job: *mut AsyncCompileJob) {
        trace_compile!(c"(4) Async compilation failed.\n".as_ptr());
        // Fail compilation, invalidating the {AsyncCompileJob}.
        AsyncCompileJob::failed(job, <basic_string<i8>>::to_string_view(&raw const (*this).failure_reason));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJobFailVtable {
    pub destroy: unsafe fn(*mut AsyncCompileJobFail),
    pub delete: unsafe fn(*mut AsyncCompileJobFail),
    pub run_in_foreground: unsafe fn(*mut AsyncCompileJobFail, *mut AsyncCompileJob),
    pub run_in_background: unsafe fn(*mut AsyncCompileJobFail, *mut AsyncCompileJob),
}

pub static ASYNC_COMPILE_JOB_FAIL_VTABLE: rt::Const<(rt::VTable<AsyncCompileJobFailVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AsyncCompileJobFailVtable {
            destroy: AsyncCompileJobFail::destroy,
            delete: |p0| unsafe {
                AsyncCompileJobFail::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_in_foreground: AsyncCompileJobFail::run_in_foreground,
            run_in_background: |p0, p1| unsafe { CompileStep::run_in_background(p0 as *mut CompileStep, p1) },
        },
    },));

impl AsyncStreamingProcessor {
    pub unsafe fn construct(this: *mut Self, job: *mut AsyncCompileJob) {
        *(this as *mut StreamingProcessor) = StreamingProcessor::new();
        (*this).base.vptr = &raw const ASYNC_STREAMING_PROCESSOR_VTABLE.0.0.slots as *const rt::Table;
        ModuleDecoder::construct(&raw mut (*this).decoder, (*job).enabled_features, &raw mut (*job).detected_features);
        (*this).job = job;
        (*this).compilation_unit_builder =
            UniquePtrCompilationUnitBuilder::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        (*this).num_functions = 0;
        (*this).prefix_cache_hit = false;
        (*this).before_code_section = true;
        (*this).validate_functions_job_data = ValidateFunctionsStreamingJobData::new();
        (*this).validate_functions_job_handle = UniquePtrJobHandle::new();
        (*this).prefix_hasher = Hasher::new();
        (*this).owns_cache_entry = false;
    }

    pub unsafe fn destroy(this: *mut Self) {
        // When we receive a context_disposed_notification before the stream ends,
        // we might still have a running validation job. Terminate that before
        // freeing {validate_functions_job_data}.
        if (*this).validate_functions_job_handle.to_bool() {
            let object = (*this).validate_functions_job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).cancel)(object);
        }
        if (*this).owns_cache_entry {
            WasmEngine::streaming_compilation_failed(
                get_wasm_engine(),
                (*this).prefix_hasher.hash(),
                (*(*this).job).enabled_features,
                &raw const (*(*this).job).compile_imports,
            );
        }
        UniquePtrJobHandle::destroy::<(), (), ()>(&raw mut (*this).validate_functions_job_handle);
        ValidateFunctionsStreamingJobData::destroy(&raw mut (*this).validate_functions_job_data);
        UniquePtrCompilationUnitBuilder::destroy_2::<()>(&raw mut (*this).compilation_unit_builder);
        ModuleDecoder::destroy(&raw mut (*this).decoder);
        StreamingProcessor::destroy(this as *mut StreamingProcessor);
    }

    /// Process the module header.
    pub unsafe fn process_module_header(this: *mut Self, bytes: ConstVector<u8>) -> bool {
        trace_streaming!(c"Process module header...\n".as_ptr());
        ModuleDecoder::decode_module_header(&raw mut (*this).decoder, bytes);
        if !ModuleDecoder::ok(&raw const (*this).decoder) {
            return false;
        }
        // Note: We do not include the magic bytes in the hash; they are constant
        // anyways.
        true
    }

    /// Process all sections except for the code section.
    pub unsafe fn process_section(
        this: *mut Self,
        mut section_code: SectionCode,
        mut bytes: ConstVector<u8>,
        mut offset: u32,
    ) -> bool {
        if FlagValues::TRACE_WASM_STREAMING.to_bool() {
            print_f(c"Process section %d ...\n".as_ptr(), rt::va!(section_code as i32));
        }
        if (*this).compilation_unit_builder.to_bool() {
            // We reached a section after the code section, we do not need the
            // compilation_unit_builder anymore.
            Self::commit_compilation_units(this);
            UniquePtrCompilationUnitBuilder::reset::<()>(
                &raw mut (*this).compilation_unit_builder,
                std::ptr::null_mut::<CompilationUnitBuilder>(),
            );
        }
        if (*this).before_code_section {
            // Combine section hashes until code section.
            Hasher::add_range_u8_vector(&raw mut (*this).prefix_hasher, bytes);
        }
        if section_code == UNKNOWN_SECTION_CODE {
            let bytes_consumed =
                ModuleDecoder::identify_unknown_section(&raw mut (*this).decoder, bytes, offset, &raw mut section_code);
            if !ModuleDecoder::ok(&raw const (*this).decoder) {
                return false;
            }
            if section_code == UNKNOWN_SECTION_CODE {
                // Skip unknown sections that we do not know how to handle.
                return true;
            }
            // Remove the unknown section tag from the payload bytes.
            offset = offset.wrapping_add(bytes_consumed as u32);
            bytes = bytes.sub_vector(bytes_consumed, bytes.size());
        }
        ModuleDecoder::decode_section(&raw mut (*this).decoder, section_code, bytes, offset);
        ModuleDecoder::ok(&raw const (*this).decoder)
    }

    /// Start the code section.
    pub unsafe fn process_code_section_header(
        this: *mut Self,
        num_functions: i32,
        functions_mismatch_error_offset: u32,
        mut wire_bytes_storage: shared_ptr<WireBytesStorage>,
        code_section_start: usize,
        code_section_length: usize,
    ) -> bool {
        let _wire_bytes_storage = rt::guard(&raw mut wire_bytes_storage);
        (*this).before_code_section = false;
        if FlagValues::TRACE_WASM_STREAMING.to_bool() {
            print_f(c"Start the code section with %d functions...\n".as_ptr(), rt::va!(num_functions));
        }
        Hasher::add::<u32>(&raw mut (*this).prefix_hasher, code_section_length as u32);
        if !ModuleDecoder::check_functions_count(
            &raw mut (*this).decoder,
            num_functions as u32,
            functions_mismatch_error_offset,
        ) {
            return false;
        }
        ModuleDecoder::start_code_section(
            &raw mut (*this).decoder,
            WireBytesRef::with_offset(code_section_start as u32, code_section_length as u32),
        );
        if !WasmEngine::get_streaming_compilation_ownership(
            get_wasm_engine(),
            (*this).prefix_hasher.hash(),
            (*(*this).job).enabled_features,
            &raw const (*(*this).job).compile_imports,
        ) {
            // Known prefix, wait until the end of the stream and check the cache.
            (*this).prefix_cache_hit = true;
            return true;
        }
        (*this).owns_cache_entry = true;
        // Execute the PrepareAndStartCompile step immediately and not in a separate
        // task.
        let code_size_estimate =
            WasmCodeManager::estimate_native_module_code_size_i32(num_functions, code_section_length);
        // start_compilation: false; triggered when we receive the bodies.
        // functions_are_validated: false (bodies not received yet).
        PrepareNativeModule::run_in_background(
            &mut rt::scoped(PrepareNativeModule::new(
                shared_ptr::<WasmModule, *const WasmModule>::from_shared_ptr_2(*ModuleDecoder::shared_module(
                    &raw const (*this).decoder,
                )),
                false,
                false,
                code_size_estimate,
            ))
            .0,
            (*this).job,
        );
        let compilation_state = impl_(NativeModule::compilation_state((*(*this).job).new_native_module.arrow()));
        CompilationStateImpl::set_wire_bytes_storage(
            compilation_state,
            <shared_ptr<WireBytesStorage>>::new_move(&raw mut wire_bytes_storage),
        );
        // Set outstanding_finishers to 2, because both the AsyncCompileJob and the
        // AsyncStreamingProcessor have to finish.
        AtomicBaseI32::store(&raw mut (*(*this).job).outstanding_finishers.base.base, 2, MEMORY_ORDER_SEQ_CST);
        // TODO(13209): Use PGO for streaming compilation, if available.
        let no_profile_information: *mut ProfileInformation = std::ptr::null_mut::<ProfileInformation>();
        UniquePtrCompilationUnitBuilder::assign_move_unique_ptr_move(
            &raw mut (*this).compilation_unit_builder,
            &mut rt::scoped(initialize_compilation((*(*this).job).new_native_module.get(), no_profile_information)).0,
        );
        true
    }

    /// Process a function body.
    pub unsafe fn process_function_body(this: *mut Self, bytes: ConstVector<u8>, offset: u32) -> bool {
        if FlagValues::TRACE_WASM_STREAMING.to_bool() {
            print_f(c"Process function body %d ...\n".as_ptr(), rt::va!((*this).num_functions));
        }
        let func_index = (*ModuleDecoder::module(&raw const (*this).decoder))
            .num_imported_functions
            .wrapping_add((*this).num_functions as u32);
        (*this).num_functions = (*this).num_functions.wrapping_add(1);
        // In case of {prefix_cache_hit} we still need the function body to be
        // decoded. Otherwise a later cache miss cannot be handled.
        // Note: since {decoder} is a {ModuleDecoder}, it doesn't actually decode
        // or validate the instructions in the function body; it only sets the right
        // {WireBytesRef} on the {WasmFunction}.
        ModuleDecoder::decode_function_body(&raw mut (*this).decoder, func_index, bytes.size() as u32, offset);
        if (*this).prefix_cache_hit {
            // Don't compile yet if we might have a cache hit.
            return true;
        }
        let module = ModuleDecoder::module(&raw const (*this).decoder) as *const WasmModule;
        let enabled_features = (*(*this).job).enabled_features;
        // For async streaming compilation, we instruct the compile task (if any)
        // to take care of validation. For lazily compiled functions, we create a
        // validation task. See {decode_wasm_module} for an overview of the function
        // body validation strategy.
        let compilation_state = impl_(NativeModule::compilation_state((*(*this).job).new_native_module.arrow()));
        let compiled = CompilationStateImpl::initialize_compilation_unit_for_single_function(
            compilation_state,
            (*this).compilation_unit_builder.get(),
            func_index as i32,
            MUST_VALIDATE,
        );
        if !compiled {
            if !(*this).validate_functions_job_handle.to_bool() {
                ValidateFunctionsStreamingJobData::initialize(
                    &raw mut (*this).validate_functions_job_data,
                    (*module).num_declared_functions as i32,
                );
                UniquePtrJobHandle::assign_move::<(), ()>(
                    &raw mut (*this).validate_functions_job_handle,
                    &mut rt::scoped(Platform::create_job(
                        V8::get_current_platform(),
                        TaskPriority::UserVisible,
                        UniquePtrJobTask::from_unique_ptr::<
                            UniquePtrValidateFunctionsStreamingJob,
                            ValidateFunctionsStreamingJob,
                        >(
                            &mut rt::scoped(make_unique::<ValidateFunctionsStreamingJob>(
                                ValidateFunctionsStreamingJob::new(
                                    module,
                                    enabled_features,
                                    &raw mut (*this).validate_functions_job_data,
                                ),
                            ))
                            .0,
                        ),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_397_VALUE.p() }),
                    ))
                    .0,
                );
            }
            // {bytes} is part of a section buffer owned by the streaming decoder. The
            // streaming decoder is held alive by the {AsyncCompileJob}, so we can just
            // use the {bytes} vector as long as the {AsyncCompileJob} is still running.
            ValidateFunctionsStreamingJobData::add_unit(
                &raw mut (*this).validate_functions_job_data,
                func_index as i32,
                bytes,
                (*this).validate_functions_job_handle.get(),
            );
        }
        true
    }

    pub unsafe fn commit_compilation_units(this: *mut Self) {
        CompilationUnitBuilder::commit((*this).compilation_unit_builder.arrow());
    }

    pub unsafe fn on_finished_chunk(this: *mut Self) {
        trace_streaming!(c"FinishChunk...\n".as_ptr());
        if (*this).compilation_unit_builder.to_bool() {
            Self::commit_compilation_units(this);
        }
    }

    /// Finish the processing of the stream.
    pub unsafe fn on_finished_stream(this: *mut Self, bytes: *mut UniqueArray<u8, *const u8>, after_error: bool) {
        trace_streaming!(c"Finish stream...\n".as_ptr());
        rt::object!(basic_string<i8>, failure_reason = <basic_string<i8>>::construct());
        rt::object!(
            Result<shared_ptr<WasmModule>>,
            module_result = ModuleDecoder::finish_decoding(&raw mut (*this).decoder)
        );
        if Result::<shared_ptr<WasmModule>>::failed(module_result) {
            {
                rt::temp!(t, basic_string<i8>);
                add_str(
                    t.p(),
                    c"ModuleDecoder: ".as_ptr(),
                    WasmError::message(Result::<shared_ptr<WasmModule>>::error(module_result)),
                );
                <basic_string<i8>>::assign_move(failure_reason, t.live());
            }
        } else if after_error {
            // `after_error` was passed in as true from StreamingDecoder, but
            // ModuleDecoder did not fail (e.g. unexpected EOF or varint error).
            <basic_string<i8>>::assign_str_2(failure_reason, c"StreamingDecoder failed".as_ptr());
        }
        if (*this).validate_functions_job_handle.to_bool() {
            // Wait for background validation to finish, then check if a validation
            // error was found.
            // TODO(13447): Do not block here; register validation as another finisher
            // instead.
            let object = (*this).validate_functions_job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).join)(object);
            UniquePtrJobHandle::reset_job_handle(
                &raw mut (*this).validate_functions_job_handle,
                std::ptr::null_mut::<JobHandle>(),
            );
            if AtomicBaseBool::to_bool(&raw const (*this).validate_functions_job_data.found_error.base)
                && <basic_string<i8>>::empty(failure_reason)
            {
                <basic_string<i8>>::assign_str_2(failure_reason, c"FunctionValidation failed".as_ptr());
            }
            let a = AtomicBaseWasmDetectedFeatures::load(
                &raw const (*this).validate_functions_job_data.detected_features.base,
                MEMORY_ORDER_RELAXED,
            )
            .base;
            EnumSet::<WasmDetectedFeature, usize>::bitor_assign(&raw mut (*(*this).job).detected_features.base, a);
        }
        (*(*this).job).wire_bytes =
            ModuleWireBytes::new(ConstVector::<u8>::from_span(UniqueArray::<u8, *const u8>::as_span(bytes)));
        UniqueArray::<u8, *const u8>::assign(&raw mut (*(*this).job).bytes_copy, bytes);
        if <basic_string<i8>>::empty(failure_reason) {
            let mut detected_imports_features = WasmDetectedFeatures::new();
            // TODO(jkummerow): We should probably do this before creating compilation
            // tasks while processing the code section.
            {
                rt::object!(
                    WasmError,
                    error = validate_and_set_builtin_imports(
                        (*Result::<shared_ptr<WasmModule>>::value(module_result)).get(),
                        (*(*this).job).wire_bytes.module_bytes(),
                        &raw const (*(*this).job).compile_imports,
                        &raw mut detected_imports_features
                    )
                );
                if WasmError::to_bool(error) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        add_str(t.p(), c"ValidateBuiltinImports: ".as_ptr(), WasmError::message(error));
                        <basic_string<i8>>::assign_move(failure_reason, t.live());
                    }
                } else {
                    EnumSet::<WasmDetectedFeature, usize>::bitor_assign(
                        &raw mut (*(*this).job).detected_features.base,
                        detected_imports_features.base,
                    );
                }
            }
        }
        // Record event metrics.
        let mut decode_event = WasmModuleDecoded {
            async_: true,
            streamed: true,
            success: <basic_string<i8>>::empty(failure_reason),
            module_size_in_bytes: (*(*this).job).wire_bytes.length(),
            function_count: (*this).num_functions as usize,
            wall_clock_duration_in_us: -1,
        };
        if !(*(*this).job).start_time.base.is_null() {
            let duration = TimeTicks::now().base.sub((*(*this).job).start_time);
            decode_event.wall_clock_duration_in_us = TimeDelta::in_microseconds(&raw const duration);
        }
        let isolate = (*(*this).job).isolate_specific_info.isolate;
        Recorder::add_main_thread_event_wasm_module_decoded(
            (*Isolate::metrics_recorder(isolate)).arrow(),
            &raw const decode_event,
            (*(*this).job).isolate_specific_info.context_id,
        );
        if !<basic_string<i8>>::empty(failure_reason) {
            if (*this).owns_cache_entry {
                // Clean up the temporary cache entry.
                WasmEngine::streaming_compilation_failed(
                    get_wasm_engine(),
                    (*this).prefix_hasher.hash(),
                    (*(*this).job).enabled_features,
                    &raw const (*(*this).job).compile_imports,
                );
                (*this).owns_cache_entry = false;
            }
            AsyncCompileJob::do_sync::<*mut basic_string<i8>, AsyncCompileJobFail, basic_string<i8>>(
                (*this).job,
                failure_reason,
            );
            return;
        }
        rt::scoped!(
            shared_ptr<WasmModule>,
            module = <shared_ptr<WasmModule>>::new_move(Result::<shared_ptr<WasmModule>>::value_mut(module_result))
        );
        if (*this).prefix_cache_hit {
            // Restart as an asynchronous, non-streaming compilation. Most likely
            // {PrepareNativeModule} will get the native module from the cache.
            let mut code_size_estimate = WasmCodeManager::estimate_native_module_code_size(module.get());
            // start_compilation
            // functions_are_validated
            AsyncCompileJob::do_async_prepare_native_module(
                (*this).job,
                &raw mut module,
                &mut true,
                &mut false,
                &raw mut code_size_estimate,
            );
            return;
        }
        // Record the size of the wire bytes and the number of functions. In
        // synchronous and asynchronous (non-streaming) compilation, this happens in
        // {decode_wasm_module}.
        let module_size_histogram = Counters::wasm_wasm_module_size_bytes(Isolate::counters(isolate));
        Histogram::add_sample(module_size_histogram, (*(*this).job).wire_bytes.module_bytes().length());
        let num_functions_histogram = Counters::wasm_functions_per_wasm_module(Isolate::counters(isolate));
        Histogram::add_sample(num_functions_histogram, (*this).num_functions);
        rt::scoped!(
            shared_ptr<NativeModule>,
            final_native_module = <shared_ptr<NativeModule>>::new_copy((*(*this).job).new_native_module)
        );
        let mut cache_hit = false;
        if !final_native_module.to_bool() {
            // We are processing a WebAssembly module without code section. Create the
            // native module now (would otherwise happen in {PrepareNativeModule} or
            // {process_code_section_header}).
            let code_size_estimate_2: usize = 0;
            {
                rt::temp!(t, TupleBoolNativeModule);
                *t.p() = AsyncCompileJob::get_or_create_native_module(
                    (*this).job,
                    shared_ptr::<WasmModule, *const WasmModule>::from_shared_ptr_move(&raw mut module),
                    code_size_estimate_2,
                );
                let a = t.live();
                TupleBoolRef::assign_tuple::<bool>(
                    &mut tie::<*mut shared_ptr<NativeModule>, *mut bool>(
                        &raw mut final_native_module,
                        &raw mut cache_hit,
                    ),
                    a,
                );
            }
            if !cache_hit {
                // Modules without code sections are not initialized via the normal path
                // (as {process_code_section_header} is never called). Thus initialize
                // compilation progress here.
                CompilationStateImpl::initialize_compilation_progress(
                    impl_(NativeModule::compilation_state(final_native_module.arrow())),
                    std::ptr::null_mut::<ProfileInformation>(),
                );
            }
        } else {
            {
                rt::temp!(t, UniqueArray<u8, *const u8>);
                NativeModule::set_wire_bytes(final_native_module.arrow(), {
                    UniqueArray::<u8, *const u8>::construct(t.p(), &raw mut (*(*this).job).bytes_copy);
                    t.live()
                });
            }
        }
        if (*V8_FLAGS.p()).wasm_num_compilation_tasks.to_i32() == 0 || FlagValues::WASM_JITLESS.to_bool() {
            // In single-threaded mode there are no worker tasks that will do the
            // compilation. We call {wait_for_blocking_compile_job} here so that the current
            // thread participates and finishes the compilation.
            CompilationStateImpl::wait_for_blocking_compile_job(impl_(NativeModule::compilation_state(
                final_native_module.arrow(),
            )));
        }
        // Only decrement the finisher count *after* setting the wire bytes. The
        // native module needs to be ready to use when the last finisher is done.
        let needs_finish = AsyncCompileJob::decrement_and_check_finisher_count((*this).job);
        if !cache_hit && needs_finish {
            let failed =
                CompilationState::failed(NativeModule::compilation_state((*(*this).job).new_native_module.arrow()));
            <shared_ptr<NativeModule>>::assign_move(
                &raw mut final_native_module,
                &mut rt::scoped(WasmEngine::update_native_module_cache(
                    get_wasm_engine(),
                    failed,
                    <shared_ptr<NativeModule>>::new_copy((*(*this).job).new_native_module),
                    isolate,
                ))
                .0,
            );
            (*this).owns_cache_entry = false;
            if failed {
                AsyncCompileJob::do_sync::<*const [i8; 24], AsyncCompileJobFail, *const [i8; 24]>(
                    (*this).job,
                    rt::literal(b"CompilationState failed\0"),
                );
                return;
            }
        }
        if needs_finish {
            // Always defer completion to a non-nestable foreground task. Embedders
            // such as Blink can call `WasmStreaming::finish` inside an API interrupt
            // (crbug.com/580857997) or while author script is forbidden via
            // `blink::ScriptForbiddenScope` (which does not set V8's
            // `DisallowJavascriptExecutionScope`, see crbug.com/590127500), where
            // resolving compilation promises or running instantiation JS synchronously
            // on the `finish` call stack is unsafe.
            AsyncCompileJob::do_sync::<*mut shared_ptr<NativeModule>, FinishCompilation, shared_ptr<NativeModule>>(
                (*this).job,
                &raw mut final_native_module,
            );
        }
    }

    pub unsafe fn on_abort(this: *mut Self) {
        trace_streaming!(c"Abort stream...\n".as_ptr());
        if (*this).validate_functions_job_handle.to_bool() {
            let object = (*this).validate_functions_job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).cancel)(object);
            UniquePtrJobHandle::reset_job_handle(
                &raw mut (*this).validate_functions_job_handle,
                std::ptr::null_mut::<JobHandle>(),
            );
        }
        if (*this).owns_cache_entry {
            // Clean up the temporary cache entry.
            WasmEngine::streaming_compilation_failed(
                get_wasm_engine(),
                (*this).prefix_hasher.hash(),
                (*(*this).job).enabled_features,
                &raw const (*(*this).job).compile_imports,
            );
            (*this).owns_cache_entry = false;
        }
        // {Abort} invalidates the {AsyncCompileJob}, which in turn deletes {this}.
        AsyncCompileJob::abort((*this).job);
    }

    pub unsafe fn deserialize(
        this: *mut Self,
        module_bytes: ConstVector<u8>,
        wire_bytes: *mut UniqueArray<u8, *const u8>,
        can_finish_synchronously: bool,
    ) -> bool {
        let isolate = (*(*this).job).isolate_specific_info.isolate;
        // deserialize_native_module assumes that it is executed in a HandleScope, and
        // that a context is set on the isolate.
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(
            saved_context = SaveAndSwitchContext::construct(
                isolate,
                <Tagged<Context>>::from_tagged::<NativeContext>(
                    (*(*this).job).isolate_specific_info.native_context.deref()
                )
            )
        );
        // TODO(clemensb): `deserialize_native_module` should actually return a
        // `shared_ptr<NativeModule>`.
        let mut module_object = DirectHandle::<WasmModuleObject>::new();
        if !deserialize_native_module(
            isolate,
            (*(*this).job).enabled_features,
            module_bytes,
            wire_bytes,
            &raw const (*(*this).job).compile_imports,
            <basic_string<i8>>::to_string_view(StreamingDecoder::url((*(*this).job).stream.arrow())),
        )
        .to_handle(&raw mut module_object)
        {
            return false;
        }
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            deserialized_native_module = WasmModuleObject::native_module(module_object.arrow().arrow().arrow())
        );
        (*(*this).job).wire_bytes = ModuleWireBytes::new(NativeModule::wire_bytes(
            CppGCManagedPtr::<NativeModule>::arrow(&raw mut deserialized_native_module),
        ));
        // Only `WasmModuleCompilation::finish` sets `can_finish_synchronously`
        // because Node.js (`DeserializeWasmModule`) relies on synchronous completion
        // when cached bytes are accepted, and `WasmModuleCompilation` invokes a C++
        // callback without resolving JS promises or instantiating the module.
        // `WasmStreaming::finish` (`can_finish_synchronously == false`) must always
        // defer to a non-nestable foreground task because embedders like Blink can
        // call `finish` inside `blink::ScriptForbiddenScope` without setting V8's
        // `DisallowJavascriptExecutionScope` (crbug.com/590127500), and even
        // `WasmModuleCompilation` must defer inside an API interrupt or
        // `DisallowJavascriptExecutionScope` (crbug.com/580857997).
        if can_finish_synchronously
            && !Isolate::is_executing_api_interrupt(isolate)
            && Isolate::is_javascript_execution_allowed(isolate)
        {
            AsyncCompileJob::finish_compile(
                (*this).job,
                CppGCManagedPtr::<NativeModule>::as_shared_ptr_2(&raw mut deserialized_native_module),
                module_object,
                /* cache_hit= */ false,
            );
        } else {
            let mut global_module_object =
                GlobalHandles::create::<WasmModuleObject>(Isolate::global_handles(isolate), module_object.deref());
            AsyncCompileJob::do_sync_finish_compilation(
                (*this).job,
                &mut rt::scoped(CppGCManagedPtr::<NativeModule>::as_shared_ptr_2(&raw mut deserialized_native_module))
                    .0,
                &raw mut global_module_object,
            );
        }
        true
    }
}

impl CompilationStateImpl {
    pub unsafe fn construct(
        this: *mut Self,
        native_module: *const shared_ptr<NativeModule>,
        detected_features: WasmDetectedFeatures,
    ) {
        (*this).native_module = (*native_module).get();
        (*this).native_module_weak = weak_ptr::<NativeModule>::from_shared_ptr(*native_module);
        (*this).compile_failed = atomic::<bool, AtomicBaseBool>::from_d(false);
        (*this).compile_cancelled = atomic::<bool, AtomicBaseBool>::from_d(false);
        CompilationUnitQueues::construct(
            &raw mut (*this).compilation_unit_queues,
            NativeModule::num_imported_functions((*native_module).arrow()) as i32,
            NativeModule::num_declared_functions((*native_module).arrow()) as i32,
        );
        Mutex::construct(&raw mut (*this).mutex);
        (*this).blocking_liftoff_compile_job = UniquePtrJobHandle::new();
        (*this).nonblocking_compile_job = UniquePtrJobHandle::new();
        (*this).compilation_id = Self::INVALID_COMPILATION_ID;
        (*this).detected_features =
            atomic::<WasmDetectedFeatures, AtomicBaseWasmDetectedFeatures>::from_d(detected_features);
        (*this).wire_bytes_storage = <shared_ptr<WireBytesStorage>>::new();
        Mutex::construct(&raw mut (*this).callbacks_mutex);
        (*this).callbacks = VectorCompilationEventCallback::new();
        (*this).finished_events = <EnumSet<CompilationEvent>>::new();
        (*this).outstanding_blocking_units = 0;
        (*this).bytes_since_last_chunk = 0;
        (*this).compilation_progress = <UniqueArray<u8>>::new();
        (*this).last_nonblocking_compilation_timestamp = TimeTicks::new();
        rt::construct_array(
            &raw mut (*this).publish_state as *mut PublishState,
            rt::len(&raw const (*this).publish_state),
            |e_1| PublishState::construct(e_1),
        );
    }

    /// Call right after the constructor, after the {compilation_state} field in
    /// the {NativeModule} has been initialized.
    pub unsafe fn init_compile_job(this: *mut Self) {
        // Create the job, but don't spawn workers yet. This will happen on
        // {notify_concurrency_increase}.
        UniquePtrJobHandle::assign_move::<(), ()>(
            &raw mut (*this).blocking_liftoff_compile_job,
            &mut rt::scoped(Platform::create_job(
                V8::get_current_platform(),
                TaskPriority::UserVisible,
                UniquePtrJobTask::from_unique_ptr::<UniquePtrBackgroundCompileJob, BackgroundCompileJob>(
                    &mut rt::scoped(make_unique_background_compile_job(
                        (*this).native_module_weak,
                        &mut CompilationPhase::BlockingLiftoff,
                        &mut IsolateGroup::current(),
                    ))
                    .0,
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_838_VALUE.p() }),
            ))
            .0,
        );
        UniquePtrJobHandle::assign_move::<(), ()>(
            &raw mut (*this).nonblocking_compile_job,
            &mut rt::scoped(Platform::create_job(
                V8::get_current_platform(),
                TaskPriority::UserVisible,
                UniquePtrJobTask::from_unique_ptr::<UniquePtrBackgroundCompileJob, BackgroundCompileJob>(
                    &mut rt::scoped(make_unique_background_compile_job(
                        (*this).native_module_weak,
                        &mut CompilationPhase::Nonblocking,
                        &mut IsolateGroup::current(),
                    ))
                    .0,
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_156_VALUE.p() }),
            ))
            .0,
        );
    }

    pub unsafe fn cancel_compilation(this: *mut Self, cancellation_policy: CancellationPolicy) {
        let _callbacks_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).callbacks_mutex));
        if matches!(cancellation_policy, CancellationPolicy::CancelInitialCompilation)
            && (*this).finished_events.contains_2(CompilationEvent::FinishedBlockingCompilation)
        {
            // Initial compilation already finished; cannot be cancelled.
            return;
        }
        // std::memory_order_relaxed is sufficient because no other state is
        // synchronized with |compile_cancelled|.
        AtomicBaseBool::store(&raw mut (*this).compile_cancelled.base, true, MEMORY_ORDER_RELAXED);
        // No more callbacks after abort.
        VectorCompilationEventCallback::clear_2(&raw mut (*this).callbacks);
    }

    pub unsafe fn cancelled(this: *const Self) -> bool {
        AtomicBaseBool::load(&raw const (*this).compile_cancelled.base, MEMORY_ORDER_RELAXED)
    }

    /// Apply eager tier-up to the initial compilation progress, updating all
    /// internal fields accordingly.
    pub unsafe fn apply_eager_tier_up_to_initial_progress(this: *mut Self, hint_idx: usize) {
        // Get old information.
        let progress = <UniqueArray<u8>>::index(&raw const (*this).compilation_progress, hint_idx);
        let old_blocking_tier = BitFieldExecutionTier0::decode_u8_3::<
            { BitFieldExecutionTier0::MASK_EXECUTION_TIER },
            { BIT_FIELD_SHIFT_0 },
        >(*progress);
        // Compute new information.
        let new_blocking_tier: ExecutionTier =
            if (*V8_FLAGS.p()).liftoff.to_bool() { ExecutionTier::Liftoff } else { ExecutionTier::Turbofan };
        let new_nonblocking_tier = ExecutionTier::Turbofan;
        *progress = BitFieldExecutionTier0::update_u8::<
            { BitFieldExecutionTier0::MASK_EXECUTION_TIER },
            { BIT_FIELD_SHIFT_0 },
            0,
        >(*progress, new_blocking_tier);
        *progress = BitFieldExecutionTier2::update_u8::<
            { BitFieldExecutionTier2::MASK_EXECUTION_TIER },
            { BIT_FIELD_SHIFT_2 },
            0,
        >(*progress, new_nonblocking_tier);
        // Update counter for outstanding blocking units.
        (*this).outstanding_blocking_units = (*this)
            .outstanding_blocking_units
            .wrapping_add(1 - !matches!(old_blocking_tier, ExecutionTier::None) as i32);
    }

    /// Apply a compilation priority hint to initial compilation progress,
    /// updating all internal fields accordingly.
    pub unsafe fn apply_compilation_priority_to_initial_progress(
        this: *mut Self,
        hint_idx: usize,
        priority: CompilationPriority,
    ) {
        // Get old information.
        let progress = <UniqueArray<u8>>::index(&raw const (*this).compilation_progress, hint_idx);
        let old_blocking_tier = BitFieldExecutionTier0::decode_u8_3::<
            { BitFieldExecutionTier0::MASK_EXECUTION_TIER },
            { BIT_FIELD_SHIFT_0 },
        >(*progress);
        // Compute new information.
        // Always compile eagerly (blockingly) with Liftoff if a compilation-priority
        // hint is present. Then, if optimization_priority is present and the function
        // is not only executed once, compile with Turbofan in the background.
        let optimization_priority_not_finite = priority.optimization_priority
            >= OPTIMIZATION_PRIORITY_EXECUTED_ONCE_SENTINEL
            || priority.optimization_priority == OPTIMIZATION_PRIORITY_NOT_SPECIFIED_SENTINEL;
        let new_blocking_tier: ExecutionTier =
            if (*V8_FLAGS.p()).liftoff.to_bool() { ExecutionTier::Liftoff } else { ExecutionTier::Turbofan };
        let new_nonblocking_tier: ExecutionTier = if optimization_priority_not_finite
            || !(*V8_FLAGS.p()).liftoff.to_bool()
            || (*V8_FLAGS.p()).liftoff_only.to_bool()
        {
            ExecutionTier::None
        } else {
            ExecutionTier::Turbofan
        };
        *progress = BitFieldExecutionTier0::update_u8::<
            { BitFieldExecutionTier0::MASK_EXECUTION_TIER },
            { BIT_FIELD_SHIFT_0 },
            0,
        >(*progress, new_blocking_tier);
        *progress = BitFieldExecutionTier2::update_u8::<
            { BitFieldExecutionTier2::MASK_EXECUTION_TIER },
            { BIT_FIELD_SHIFT_2 },
            0,
        >(*progress, new_nonblocking_tier);
        // Update counter for outstanding blocking units.
        (*this).outstanding_blocking_units = (*this)
            .outstanding_blocking_units
            .wrapping_add(1 - !matches!(old_blocking_tier, ExecutionTier::None) as i32);
    }

    /// Use PGO information to choose a better initial compilation progress
    /// (tiering decisions).
    pub unsafe fn apply_pgo_info_to_initial_progress(this: *mut Self, pgo_info: *mut ProfileInformation) {
        // Functions that were executed in the profiling run are eagerly compiled to
        // Liftoff.
        let module = NativeModule::module((*this).native_module);
        let range = ProfileInformation::executed_functions(pgo_info);
        for at_1 in rt::each(range.begin(), range.end()) {
            let func_index = *at_1 as i32;
            let progress = <UniqueArray<u8>>::index(
                &raw const (*this).compilation_progress,
                declared_function_index(module, func_index) as usize,
            );
            let old_blocking_tier = BitFieldExecutionTier0::decode_u8_3::<
                { BitFieldExecutionTier0::MASK_EXECUTION_TIER },
                { BIT_FIELD_SHIFT_0 },
            >(*progress);
            // If the function is already marked for eager compilation, we are good.
            if !matches!(old_blocking_tier, ExecutionTier::None) {
                continue;
            }
            // Set the blocking tier to Liftoff, so we eagerly compile to Liftoff.
            // TODO(13288): Compile Liftoff code in the background, if lazy compilation
            // is enabled.
            *progress = BitFieldExecutionTier0::update_u8::<
                { BitFieldExecutionTier0::MASK_EXECUTION_TIER },
                { BIT_FIELD_SHIFT_0 },
                0,
            >(*progress, ExecutionTier::Liftoff);
            (*this).outstanding_blocking_units = (*this).outstanding_blocking_units.wrapping_add(1);
        }
        // Functions that were tiered up during PGO generation are eagerly compiled to
        // TurboFan (in the background, not blocking instantiation).
        let range_2 = ProfileInformation::tiered_up_functions(pgo_info);
        for at_2 in rt::each(range_2.begin(), range_2.end()) {
            let func_index = *at_2 as i32;
            let progress = <UniqueArray<u8>>::index(
                &raw const (*this).compilation_progress,
                declared_function_index(module, func_index) as usize,
            );
            let old_blocking_tier = BitFieldExecutionTier0::decode_u8_3::<
                { BitFieldExecutionTier0::MASK_EXECUTION_TIER },
                { BIT_FIELD_SHIFT_0 },
            >(*progress);
            let old_nonblocking_tier = BitFieldExecutionTier2::decode_u8_3::<
                { BitFieldExecutionTier2::MASK_EXECUTION_TIER },
                { BIT_FIELD_SHIFT_2 },
            >(*progress);
            // If the function is already marked for eager or background compilation to
            // TurboFan, we are good.
            if matches!(old_blocking_tier, ExecutionTier::Turbofan) {
                continue;
            }
            if matches!(old_nonblocking_tier, ExecutionTier::Turbofan) {
                continue;
            }
            // Set nonblocking tier to TurboFan, so we eagerly trigger compilation in
            // the background.
            *progress = BitFieldExecutionTier2::update_u8::<
                { BitFieldExecutionTier2::MASK_EXECUTION_TIER },
                { BIT_FIELD_SHIFT_2 },
                0,
            >(*progress, ExecutionTier::Turbofan);
        }
    }

    /// Apply PGO information to a fully initialized compilation state. Also
    /// trigger compilation as needed.
    pub unsafe fn apply_pgo_info_late(this: *mut Self, pgo_info: *mut ProfileInformation) {
        let module = NativeModule::module((*this).native_module);
        rt::scoped!(CompilationUnitBuilder, builder = CompilationUnitBuilder::new((*this).native_module));
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).callbacks_mutex));
        // Functions that were executed in the profiling run are eagerly compiled to
        // Liftoff (in the background).
        let range = ProfileInformation::executed_functions(pgo_info);
        for at_1 in rt::each(range.begin(), range.end()) {
            let func_index = *at_1 as i32;
            let progress = <UniqueArray<u8>>::index(
                &raw const (*this).compilation_progress,
                declared_function_index(module, func_index) as usize,
            );
            let old_blocking_tier = BitFieldExecutionTier0::decode_u8_3::<
                { BitFieldExecutionTier0::MASK_EXECUTION_TIER },
                { BIT_FIELD_SHIFT_0 },
            >(*progress);
            // If the function is already marked for eager compilation, we are good.
            if !matches!(old_blocking_tier, ExecutionTier::None) {
                continue;
            }
            // If we already compiled Liftoff or TurboFan code, we are also good.
            let reached_tier = BitFieldExecutionTier4::decode_u8_3::<
                { BitFieldExecutionTier4::MASK_EXECUTION_TIER },
                { BIT_FIELD_SHIFT_4 },
            >(*progress);
            if reached_tier as i8 >= ExecutionTier::Liftoff as i8 {
                continue;
            }
            // Set the blocking tier to Liftoff and schedule a compilation unit.
            *progress = BitFieldExecutionTier0::update_u8::<
                { BitFieldExecutionTier0::MASK_EXECUTION_TIER },
                { BIT_FIELD_SHIFT_0 },
                0,
            >(*progress, ExecutionTier::Liftoff);
            // Add this as a "nonblocking unit" since it does not contribute to initial
            // compilation ("blocking compilation finished" might already be triggered).
            // TODO(clemensb): Avoid scheduling both a Liftoff and a TurboFan unit, or
            // prioritize Liftoff when executing the units.
            CompilationUnitBuilder::add_nonblocking_unit(
                &raw mut builder,
                func_index,
                ExecutionTier::Liftoff,
                ALREADY_VALIDATED,
            );
        }
        // Functions that were tiered up during PGO generation are eagerly compiled to
        // TurboFan in the background.
        let range_2 = ProfileInformation::tiered_up_functions(pgo_info);
        for at_2 in rt::each(range_2.begin(), range_2.end()) {
            let func_index = *at_2 as i32;
            let progress = <UniqueArray<u8>>::index(
                &raw const (*this).compilation_progress,
                declared_function_index(module, func_index) as usize,
            );
            let old_blocking_tier = BitFieldExecutionTier0::decode_u8_3::<
                { BitFieldExecutionTier0::MASK_EXECUTION_TIER },
                { BIT_FIELD_SHIFT_0 },
            >(*progress);
            let old_nonblocking_tier = BitFieldExecutionTier2::decode_u8_3::<
                { BitFieldExecutionTier2::MASK_EXECUTION_TIER },
                { BIT_FIELD_SHIFT_2 },
            >(*progress);
            // If the function is already marked for eager or background compilation to
            // TurboFan, we are good.
            if matches!(old_blocking_tier, ExecutionTier::Turbofan) {
                continue;
            }
            if matches!(old_nonblocking_tier, ExecutionTier::Turbofan) {
                continue;
            }
            // If we already compiled TurboFan code, we are also good.
            let reached_tier = BitFieldExecutionTier4::decode_u8_3::<
                { BitFieldExecutionTier4::MASK_EXECUTION_TIER },
                { BIT_FIELD_SHIFT_4 },
            >(*progress);
            if matches!(reached_tier, ExecutionTier::Turbofan) {
                continue;
            }
            // Set nonblocking tier to TurboFan and schedule a compilation unit.
            *progress = BitFieldExecutionTier2::update_u8::<
                { BitFieldExecutionTier2::MASK_EXECUTION_TIER },
                { BIT_FIELD_SHIFT_2 },
                0,
            >(*progress, ExecutionTier::Turbofan);
            CompilationUnitBuilder::add_nonblocking_unit(
                &raw mut builder,
                func_index,
                ExecutionTier::Turbofan,
                ALREADY_VALIDATED,
            );
        }
        CompilationUnitBuilder::commit(&raw mut builder);
    }

    /// Initialize compilation progress. Set compilation tiers to expect for
    /// blocking and nonblocking compilation. Must be set before
    /// {commit_compilation_units} is invoked which triggers background compilation.
    pub unsafe fn initialize_compilation_progress(this: *mut Self, pgo_info: *mut ProfileInformation) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).callbacks_mutex));
        if !FlagValues::WASM_JITLESS.to_bool() {
            let module = NativeModule::module((*this).native_module);
            // Compute the default compilation progress for all functions, and set it.
            let default_tiers = get_default_tiers_per_module(
                (*this).native_module,
                NativeModule::is_in_debug_state((*this).native_module),
                (*V8_FLAGS.p()).wasm_lazy_compilation.to_bool(),
            );
            let default_progress =
                BitFieldExecutionTier0::encode_execution_tier::<{ BIT_FIELD_SHIFT_0 }>(default_tiers.blocking_tier)
                    | BitFieldExecutionTier2::encode_execution_tier::<{ BIT_FIELD_SHIFT_2 }>(
                        default_tiers.nonblocking_tier,
                    )
                    | BitFieldExecutionTier4::encode_execution_tier::<{ BIT_FIELD_SHIFT_4 }>(ExecutionTier::None);
            {
                rt::temp!(t, UniqueArray<u8>);
                <UniqueArray<u8>>::make_with_init(t.p(), (*module).num_declared_functions as usize, default_progress);
                <UniqueArray<u8>>::assign(&raw mut (*this).compilation_progress, t.live());
            }
            if !matches!(default_tiers.blocking_tier, ExecutionTier::None) {
                (*this).outstanding_blocking_units =
                    (*this).outstanding_blocking_units.wrapping_add((*module).num_declared_functions as i32);
            }
            if NativeModule::enabled_features((*this).native_module).has_compilation_hints() {
                let mut begin = MapCompilationPriority::begin_const_3(&raw const (*module).compilation_priorities);
                let end = MapCompilationPriority::end_const_3(&raw const (*module).compilation_priorities);
                while ne_tree_const_iterator::<u32, CompilationPriority, TreeNodeCompilationPriority>(begin, end) {
                    'next: {
                        let pair { first: function_index, second: compilation_priority } =
                            *__map_const_iterator::<TreeConstIteratorU32ValueTypeCompilationPriority>::deref(
                                &raw const begin,
                            );
                        // If an imported function has a compilation hint, ignore it.
                        if function_index < (*module).num_imported_functions {
                            break 'next;
                        }
                        let declared_function_index = function_index.wrapping_sub((*module).num_imported_functions);
                        // If a function index is out of bounds, ignore it.
                        if declared_function_index >= (*module).num_declared_functions {
                            break 'next;
                        }
                        Self::apply_compilation_priority_to_initial_progress(
                            this,
                            declared_function_index as usize,
                            compilation_priority,
                        );
                    }
                    __map_const_iterator::<TreeConstIteratorU32ValueTypeCompilationPriority>::inc(&raw mut begin);
                }
            }
            // Apply --wasm-eager-tier-up-function, if given.
            if (*V8_FLAGS.p()).wasm_eager_tier_up_function.to_i32() >= 0
                && !(*V8_FLAGS.p()).liftoff_only.to_bool()
                && matches!(NativeModule::is_in_debug_state((*this).native_module), DebugState::NotDebugging)
                && (*V8_FLAGS.p()).wasm_eager_tier_up_function.to_i32() as u32 >= (*module).num_imported_functions
                && ((*V8_FLAGS.p()).wasm_eager_tier_up_function.to_i32() as u32 as usize)
                    < VectorWasmFunction::size(&raw const (*module).functions)
            {
                let func_idx = ((*V8_FLAGS.p()).wasm_eager_tier_up_function.to_i32() as u32)
                    .wrapping_sub((*module).num_imported_functions);
                Self::apply_eager_tier_up_to_initial_progress(this, func_idx as usize);
            }
        }
        // Apply PGO information, if available.
        if !pgo_info.is_null() {
            Self::apply_pgo_info_to_initial_progress(this, pgo_info);
        }
        // Trigger callbacks if module needs no blocking or nonblocking compilation.
        // This can be the case for an empty or fully lazy module.
        Self::trigger_outstanding_callbacks(this);
    }

    /// Adds compilation units for another function to the
    /// {CompilationUnitBuilder}. This function is the streaming compilation
    /// equivalent to {initialize_compilation_units}.
    /// Returns true if it created at least one compilation unit.
    pub unsafe fn initialize_compilation_unit_for_single_function(
        this: *mut Self,
        builder: *mut CompilationUnitBuilder,
        function_index: i32,
        validation: StrongAlias<ValidationFlagTag, bool>,
    ) -> bool {
        if FlagValues::WASM_JITLESS.to_bool() {
            return false;
        }
        // Only during streaming compilation, we reach here without holding
        // `callbacks_mutex`.
        // This avoids the observed overhead of taking the lock once per function.
        // This is correct (data-race free), because the only mutation of
        // `compilation_progress` before reading it here without holding the lock is
        // when initializing the compilation during parsing of the code section
        // header (see `initialize_compilation_progress` and
        // `AsyncStreamingProcessor::process_code_section_header`), which must happen
        // before processing functions.
        // Also, this read here happens exactly once per function, only for the
        // initial compilation, and all accesses to `compilation_progress` thereafter
        // are synchronized via `callbacks_mutex`.
        let function_progress = *<UniqueArray<u8>>::index(
            &raw const (*this).compilation_progress,
            declared_function_index(NativeModule::module((*this).native_module), function_index) as usize,
        );
        let required_blocking_tier = BitFieldExecutionTier0::decode_u8_3::<
            { BitFieldExecutionTier0::MASK_EXECUTION_TIER },
            { BIT_FIELD_SHIFT_0 },
        >(function_progress);
        let required_nonblocking_tier = BitFieldExecutionTier2::decode_u8_3::<
            { BitFieldExecutionTier2::MASK_EXECUTION_TIER },
            { BIT_FIELD_SHIFT_2 },
        >(function_progress);
        let reached_tier = BitFieldExecutionTier4::decode_u8_3::<
            { BitFieldExecutionTier4::MASK_EXECUTION_TIER },
            { BIT_FIELD_SHIFT_4 },
        >(function_progress);
        let mut created_units = false;
        if (reached_tier as i8) < required_blocking_tier as i8 {
            CompilationUnitBuilder::add_blocking_liftoff_unit(
                builder,
                function_index,
                required_blocking_tier,
                validation,
            );
            created_units = true;
        }
        if (reached_tier as i8) < required_nonblocking_tier as i8 && required_blocking_tier != required_nonblocking_tier
        {
            CompilationUnitBuilder::add_nonblocking_unit(
                builder,
                function_index,
                required_nonblocking_tier,
                validation,
            );
            created_units = true;
        }
        created_units
    }

    /// Initializes compilation units based on the information encoded in the
    /// {compilation_progress}.
    pub unsafe fn initialize_compilation_units(this: *mut Self, mut builder: UniquePtrCompilationUnitBuilder) {
        let _builder = rt::guard(&raw mut builder);
        if FlagValues::WASM_JITLESS.to_bool() {
            return;
        }
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).callbacks_mutex));
            let module = NativeModule::module((*this).native_module);
            let start = (*module).num_imported_functions as i32;
            let end = start.wrapping_add((*module).num_declared_functions as i32);
            for func_index in start..end {
                Self::initialize_compilation_unit_for_single_function(
                    this,
                    builder.get(),
                    func_index,
                    ALREADY_VALIDATED,
                );
            }
        }
        CompilationUnitBuilder::commit(builder.arrow());
    }

    pub unsafe fn initialize_compilation_progress_after_deserialization(
        this: *mut Self,
        lazy_functions: ConstVector<i32>,
        eager_functions: ConstVector<i32>,
    ) {
        let module = NativeModule::module((*this).native_module);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).callbacks_mutex));
            // Initialize the compilation progress as if everything was
            // TurboFan-compiled.
            let progress_after_turbofan_deserialization: u8 = 41;
            {
                rt::temp!(t, UniqueArray<u8>);
                <UniqueArray<u8>>::make_with_init(
                    t.p(),
                    (*module).num_declared_functions as usize,
                    progress_after_turbofan_deserialization,
                );
                <UniqueArray<u8>>::assign(&raw mut (*this).compilation_progress, t.live());
            }
            // Update compilation state for lazy functions.
            let progress_for_lazy_functions: u8 = 0;
            for func_index in rt::values(lazy_functions.begin(), lazy_functions.end()) {
                *<UniqueArray<u8>>::index(
                    &raw const (*this).compilation_progress,
                    declared_function_index(module, func_index) as usize,
                ) = progress_for_lazy_functions;
            }
            // Update compilation state for eagerly compiled functions.
            let not_lazy = false;
            let default_tiers = get_default_tiers_per_module(
                (*this).native_module,
                NativeModule::is_in_debug_state((*this).native_module),
                not_lazy,
            );
            let progress_for_eager_functions =
                BitFieldExecutionTier0::encode_execution_tier::<{ BIT_FIELD_SHIFT_0 }>(default_tiers.blocking_tier)
                    | BitFieldExecutionTier2::encode_execution_tier::<{ BIT_FIELD_SHIFT_2 }>(
                        default_tiers.nonblocking_tier,
                    )
                    | BitFieldExecutionTier4::encode_execution_tier::<{ BIT_FIELD_SHIFT_4 }>(ExecutionTier::None);
            for func_index in rt::values(eager_functions.begin(), eager_functions.end()) {
                // Check that {func_index} is not contained in {lazy_functions}.
                *<UniqueArray<u8>>::index(
                    &raw const (*this).compilation_progress,
                    declared_function_index(module, func_index) as usize,
                ) = progress_for_eager_functions;
            }
            (*this).outstanding_blocking_units =
                (*this).outstanding_blocking_units.wrapping_add(eager_functions.size() as i32);
            // Blocking compilation is done if we do not have any Liftoff functions to
            // compile.
            if eager_functions.empty() || (*V8_FLAGS.p()).wasm_lazy_compilation.to_bool() {
                <EnumSet<CompilationEvent>>::add(
                    &raw mut (*this).finished_events,
                    CompilationEvent::FinishedBlockingCompilation,
                );
            }
        }
        rt::scoped!(
            UniquePtrCompilationUnitBuilder,
            builder = make_unique::<CompilationUnitBuilder>(CompilationUnitBuilder::new((*this).native_module))
        );
        Self::initialize_compilation_units(this, UniquePtrCompilationUnitBuilder::new_move(&raw mut builder));
        if !(*V8_FLAGS.p()).wasm_lazy_compilation.to_bool() {
            Self::wait_for_blocking_compile_job(this);
        }
    }

    /// Add the callback to be called on compilation events. Needs to be
    /// set before {commit_compilation_units} is run to ensure that it receives all
    /// events. The callback object must support being deleted from any thread.
    pub unsafe fn add_callback(this: *mut Self, mut callback: UniquePtrCompilationEventCallback) {
        let _callback = rt::guard(&raw mut callback);
        let _callbacks_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).callbacks_mutex));
        // Immediately trigger events that already happened.
        {
            let mut t = rt::room!([CompilationEvent; 2]);
            *(&raw mut t as *mut CompilationEvent) = CompilationEvent::FinishedBlockingCompilation;
            *(&raw mut t as *mut CompilationEvent).add(1) = CompilationEvent::FailedCompilation;
            let range =
                initializer_list::<CompilationEvent> { __begin: &raw mut t as *const CompilationEvent, __size: 2 };
            for event in rt::values(range.begin(), range.end()) {
                if (*this).finished_events.contains_2(event) {
                    let object = callback.arrow();
                    ((**(object as *const *const CompilationEventCallbackVtable)).call)(object, event as u8);
                }
            }
        }
        let final_events = EnumSet::<CompilationEvent, i32> { bits: 4, _of: std::marker::PhantomData };
        if !(*this).finished_events.contains_any(final_events) {
            VectorCompilationEventCallback::emplace_back_13::<*mut UniquePtrCompilationEventCallback>(
                &raw mut (*this).callbacks,
                &raw mut callback,
            );
        }
    }

    /// Inserts new functions to compile and kicks off compilation.
    pub unsafe fn commit_compilation_units(
        this: *mut Self,
        blocking_liftoff_units: Vector<WasmCompilationUnit>,
        nonblocking_units: Vector<WasmCompilationUnit>,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        if !blocking_liftoff_units.empty() || !nonblocking_units.empty() {
            CompilationUnitQueues::add_units(
                &raw mut (*this).compilation_unit_queues,
                blocking_liftoff_units,
                nonblocking_units,
                NativeModule::module((*this).native_module),
            );
        }
        if !blocking_liftoff_units.empty() {
            let object = (*this).blocking_liftoff_compile_job.arrow();
            ((**(object as *const *const JobHandleVtable)).notify_concurrency_increase)(object);
        }
        if !nonblocking_units.empty() {
            let object = (*this).nonblocking_compile_job.arrow();
            ((**(object as *const *const JobHandleVtable)).notify_concurrency_increase)(object);
        }
    }

    pub unsafe fn commit_nonblocking_compilation_unit(this: *mut Self, mut unit: WasmCompilationUnit) {
        Self::commit_compilation_units(
            this,
            Vector::<WasmCompilationUnit>::new(),
            Vector::<WasmCompilationUnit>::with_data(&raw mut unit, 1),
        );
    }

    pub unsafe fn add_nonblocking_priority_compilation_unit(
        this: *mut Self,
        unit: WasmCompilationUnit,
        priority: usize,
    ) {
        CompilationUnitQueues::add_nonblocking_priority_unit(&raw mut (*this).compilation_unit_queues, unit, priority);
        // We should not have a {CodeSpaceWriteScope} open at this point, as
        // {notify_concurrency_increase} can spawn new threads which could inherit PKU
        // permissions (which would be a security issue).
        let object = (*this).nonblocking_compile_job.arrow();
        ((**(object as *const *const JobHandleVtable)).notify_concurrency_increase)(object);
    }

    pub unsafe fn get_queue_for_compile_task(this: *mut Self, task_id: i32) -> *mut CompilationUnitQueuesQueue {
        CompilationUnitQueues::get_queue_for_task(&raw mut (*this).compilation_unit_queues, task_id)
    }

    pub unsafe fn get_next_compilation_unit(
        this: *mut Self,
        queue: *mut CompilationUnitQueuesQueue,
        phase: CompilationPhase,
    ) -> optional<WasmCompilationUnit> {
        CompilationUnitQueues::get_next_unit(&raw mut (*this).compilation_unit_queues, queue, phase)
    }

    pub unsafe fn on_finished_units(this: *mut Self, code_vector: Vector<*mut WasmCode>) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).callbacks_mutex));
        // Assume an order of execution tiers that represents the quality of their
        // generated code.
        const {
            assert!(
                (ExecutionTier::None as i8) < ExecutionTier::Liftoff as i8
                    && (ExecutionTier::Liftoff as i8) < ExecutionTier::Turbofan as i8,
                "Assume an order on execution tiers"
            )
        };
        if !FlagValues::WASM_JITLESS.to_bool() {}
        let mut has_nonblocking_code = false;
        for i in 0..code_vector.size() {
            let code = *code_vector.index(i);
            has_nonblocking_code |= matches!(WasmCode::tier(code), ExecutionTier::Turbofan);
            if WasmCode::index(code) < NativeModule::num_imported_functions((*this).native_module) as i32 {
                // Import wrapper.
                (*this).outstanding_blocking_units = (*this).outstanding_blocking_units.wrapping_sub(1);
            } else {
                // Function.
                // Read function's compilation progress.
                // This view on the compilation progress may differ from the actually
                // compiled code. Any lazily compiled function does not contribute to the
                // compilation progress but may publish code to the code manager.
                let function_progress = <UniqueArray<u8>>::index(
                    &raw const (*this).compilation_progress,
                    declared_function_index(NativeModule::module((*this).native_module), WasmCode::index(code))
                        as usize,
                );
                let required_blocking_tier = BitFieldExecutionTier0::decode_u8_3::<
                    { BitFieldExecutionTier0::MASK_EXECUTION_TIER },
                    { BIT_FIELD_SHIFT_0 },
                >(*function_progress);
                let reached_tier = BitFieldExecutionTier4::decode_u8_3::<
                    { BitFieldExecutionTier4::MASK_EXECUTION_TIER },
                    { BIT_FIELD_SHIFT_4 },
                >(*function_progress);
                // Check whether required blocking tier is reached.
                if (reached_tier as i8) < required_blocking_tier as i8
                    && required_blocking_tier as i8 <= WasmCode::tier(code) as i8
                {
                    (*this).outstanding_blocking_units = (*this).outstanding_blocking_units.wrapping_sub(1);
                }
                if matches!(WasmCode::tier(code), ExecutionTier::Turbofan) {
                    (*this).bytes_since_last_chunk =
                        (*this).bytes_since_last_chunk.wrapping_add(WasmCode::instructions(code).size());
                }
                // Update function's compilation progress.
                if WasmCode::tier(code) as i8 > reached_tier as i8 {
                    *function_progress = BitFieldExecutionTier4::update_u8::<
                        { BitFieldExecutionTier4::MASK_EXECUTION_TIER },
                        { BIT_FIELD_SHIFT_4 },
                        0,
                    >(*function_progress, WasmCode::tier(code));
                }
                // Allow another top-tier compilation if deopts are enabled and the
                // currently installed code object is a Liftoff object. We check the code
                // installed on {native_module} rather than {code->tier()} because
                // blocking compilation can finish after nonblocking compilation (without
                // replacing the nonblocking code), and publishing code and updating
                // {compilation_progress} are not synchronized.
                // Note: get_code() acquires the NativeModule::allocation_mutex, so this
                // could cause deadlocks if any other place acquires
                // NativeModule::allocation_mutex first and then
                // CompilationStateImpl::callbacks_mutex!
                let published_code_is_liftoff = OnFinishedUnitsClosure { this_: this };
                if (*V8_FLAGS.p()).wasm_deopt.to_bool()
                    && OnFinishedUnitsClosure::call(&raw const published_code_is_liftoff, WasmCode::index(code))
                {
                    // Setting the reached tier below the blocking tier would create an
                    // inconsistent state and has actually led to crashes before (see
                    // https://crbug.com/379086474).
                    *function_progress = BitFieldExecutionTier4::update_u8::<
                        { BitFieldExecutionTier4::MASK_EXECUTION_TIER },
                        { BIT_FIELD_SHIFT_4 },
                        0,
                    >(*function_progress, ExecutionTier::Liftoff);
                    CompilationUnitQueues::allow_another_top_tier_job(
                        &raw mut (*this).compilation_unit_queues,
                        WasmCode::index(code) as u32,
                    );
                }
            }
        }
        // Update the {last_nonblocking_compilation_timestamp} if it is set (i.e. a
        // delayed task has already been spawned).
        if has_nonblocking_code && !(*this).last_nonblocking_compilation_timestamp.base.is_null() {
            (*this).last_nonblocking_compilation_timestamp = TimeTicks::now();
        }
        Self::trigger_outstanding_callbacks(this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnFinishedUnitsClosure {
    pub this_: *mut CompilationStateImpl,
}

impl OnFinishedUnitsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, index: i32) -> bool {
        let code = NativeModule::get_code((*(*this).this_).native_module, index as u32);
        if code.is_null() {
            return false;
        }
        WasmCode::is_liftoff(code)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TriggerCodeCachingAfterTimeoutTask {
    pub base: Task,
    pub native_module: weak_ptr<NativeModule>,
}

impl TriggerCodeCachingAfterTimeoutTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TRIGGER_CODE_CACHING_AFTER_TIMEOUT_TASK_VTABLE.0.0.slots as *const rt::Table;
        weak_ptr::<NativeModule>::destroy(&raw mut (*this).native_module);
        Task::destroy(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(mut native_module: weak_ptr<NativeModule>) -> Self {
        let _native_module = rt::guard(&raw mut native_module);
        let mut this =
            Self { base: Task::new(), native_module: weak_ptr::<NativeModule>::new_move(&raw mut native_module) };
        this.base.vptr = &raw const TRIGGER_CODE_CACHING_AFTER_TIMEOUT_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        {
            rt::scoped!(
                shared_ptr<NativeModule>,
                native_module = weak_ptr::<NativeModule>::lock(&raw const (*this).native_module)
            );
            if native_module.to_bool() {
                CompilationStateImpl::trigger_caching_after_timeout(impl_(NativeModule::compilation_state(
                    native_module.arrow(),
                )));
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TriggerCodeCachingAfterTimeoutTaskVtable {
    pub destroy: unsafe fn(*mut TriggerCodeCachingAfterTimeoutTask),
    pub delete: unsafe fn(*mut TriggerCodeCachingAfterTimeoutTask),
    pub run: unsafe fn(*mut TriggerCodeCachingAfterTimeoutTask),
}

pub static TRIGGER_CODE_CACHING_AFTER_TIMEOUT_TASK_VTABLE: rt::Const<(
    rt::VTable<TriggerCodeCachingAfterTimeoutTaskVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TriggerCodeCachingAfterTimeoutTaskVtable {
        destroy: TriggerCodeCachingAfterTimeoutTask::destroy,
        delete: |p0| unsafe {
            TriggerCodeCachingAfterTimeoutTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: TriggerCodeCachingAfterTimeoutTask::run,
    },
},));

impl v8_inspector::New<weak_ptr<NativeModule>> for TriggerCodeCachingAfterTimeoutTask {
    #[inline(always)]
    unsafe fn new(native_module: weak_ptr<NativeModule>) -> Self {
        TriggerCodeCachingAfterTimeoutTask::new(native_module)
    }
}

impl CompilationStateImpl {
    /// Trigger callbacks according to the internal counters below
    /// (outstanding...).
    /// Hold the {callbacks_mutex} when calling this method.
    pub unsafe fn trigger_outstanding_callbacks(this: *mut Self) {
        let mut triggered_events = <EnumSet<CompilationEvent>>::new();
        if (*this).outstanding_blocking_units == 0 {
            <EnumSet<CompilationEvent>>::add(&raw mut triggered_events, CompilationEvent::FinishedBlockingCompilation);
        }
        // For dynamic tiering, trigger "compilation chunk finished" after a new chunk
        // of size {v8_flags.wasm_caching_threshold}.
        // Only emit the FinishedCompilationChunk event after
        // FinishedBlockingCompilation, and only when a non-zero amount of code has
        // been generated (the threshold flag could be set to zero).
        if (*V8_FLAGS.p()).wasm_dynamic_tiering.to_bool()
            && (*this).outstanding_blocking_units == 0
            && (*this).bytes_since_last_chunk > 0
            && (*V8_FLAGS.p()).wasm_caching_threshold.to_i32() as usize <= (*this).bytes_since_last_chunk
        {
            // Trigger caching immediately if
            // - there is no timeout,
            // - the hard threshold was reached, or
            // - we are running single-threaded.
            if (*V8_FLAGS.p()).single_threaded.to_bool()
                || (*V8_FLAGS.p()).wasm_caching_timeout_ms.to_i32() <= 0
                || (*V8_FLAGS.p()).wasm_caching_hard_threshold.to_i32() as usize <= (*this).bytes_since_last_chunk
            {
                <EnumSet<CompilationEvent>>::add(&raw mut triggered_events, CompilationEvent::FinishedCompilationChunk);
                (*this).bytes_since_last_chunk = 0;
            } else if (*this).last_nonblocking_compilation_timestamp.base.is_null() {
                // Trigger a task after the given timeout; that task will only trigger
                // caching if no new code was added until then. Otherwise, it will
                // re-schedule itself.
                Platform::post_delayed_task_on_worker_thread(
                    V8::get_current_platform(),
                    TaskPriority::UserVisible,
                    UniquePtrTask::from_unique_ptr::<
                        UniquePtrTriggerCodeCachingAfterTimeoutTask,
                        TriggerCodeCachingAfterTimeoutTask,
                    >(
                        &mut rt::scoped(make_unique_with_args_2::<
                            weak_ptr<NativeModule>,
                            TriggerCodeCachingAfterTimeoutTask,
                            weak_ptr<NativeModule>,
                        >((*this).native_module_weak))
                        .0,
                    ),
                    1e-3 * (*V8_FLAGS.p()).wasm_caching_timeout_ms.to_i32() as f64,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_775_VALUE.p() }),
                );
                // Set the timestamp (will be updated by {on_finished_units} if more
                // nonblocking compilation finished before the delayed task is being run).
                (*this).last_nonblocking_compilation_timestamp = TimeTicks::now();
            }
        }
        if AtomicBaseBool::load(&raw const (*this).compile_failed.base, MEMORY_ORDER_RELAXED) {
            // *Only* trigger the "failed" event.
            triggered_events = EnumSet::<CompilationEvent, i32> { bits: 4, _of: std::marker::PhantomData };
        }
        Self::trigger_callbacks(this, triggered_events);
    }

    /// Trigger an exact set of callbacks. Hold the {callbacks_mutex} when calling
    /// this method.
    pub unsafe fn trigger_callbacks(this: *mut Self, mut events: EnumSet<CompilationEvent>) {
        if events.empty_2() {
            return;
        }
        // Don't trigger past events again.
        <EnumSet<CompilationEvent>>::sub_assign(&raw mut events, (*this).finished_events);
        // There can be multiple compilation chunks, thus do not store this.
        <EnumSet<CompilationEvent>>::bitor_assign_compilation_event(
            &raw mut (*this).finished_events,
            events.sub_2(CompilationEvent::FinishedCompilationChunk),
        );
        {
            let mut t = rt::room!([pair<CompilationEvent, *const i8>; 3]);
            *(&raw mut t as *mut pair<CompilationEvent, *const i8>) = make_pair_move_i8::<CompilationEvent, 23>(
                CompilationEvent::FailedCompilation,
                rt::literal(b"wasm.CompilationFailed\0"),
            );
            *(&raw mut t as *mut pair<CompilationEvent, *const i8>).add(1) = make_pair_move_i8::<CompilationEvent, 33>(
                CompilationEvent::FinishedBlockingCompilation,
                rt::literal(b"wasm.BlockingCompilationFinished\0"),
            );
            *(&raw mut t as *mut pair<CompilationEvent, *const i8>).add(2) = make_pair_move_i8::<CompilationEvent, 30>(
                CompilationEvent::FinishedCompilationChunk,
                rt::literal(b"wasm.CompilationChunkFinished\0"),
            );
            let range = InitializerListCompilationEvent {
                __begin: &raw mut t as *const pair<CompilationEvent, *const i8>,
                __size: 3,
            };
            for event in rt::values(range.begin(), range.end()) {
                if !events.contains_2(event.first) {
                    continue;
                }
                for callback in rt::each(
                    VectorCompilationEventCallback::begin(&raw mut (*this).callbacks).__i,
                    VectorCompilationEventCallback::end(&raw mut (*this).callbacks).__i,
                ) {
                    let object = (*callback).arrow();
                    ((**(object as *const *const CompilationEventCallbackVtable)).call)(object, event.first as u8);
                }
            }
        }
        if (*this).outstanding_blocking_units == 0 {
            let new_end = remove_if_compilation_event_callback(
                VectorCompilationEventCallback::begin(&raw mut (*this).callbacks),
                VectorCompilationEventCallback::end(&raw mut (*this).callbacks),
                TriggerCallbacksClosure { _empty: 0 },
            );
            VectorCompilationEventCallback::erase_wrap_iter_ptr___wrap_iter(
                &raw mut (*this).callbacks,
                __wrap_iter::<*const UniquePtrCompilationEventCallback>::from_ptr(new_end),
                __wrap_iter::<*const UniquePtrCompilationEventCallback>::from_ptr(VectorCompilationEventCallback::end(
                    &raw mut (*this).callbacks,
                )),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TriggerCallbacksClosure {
    pub _empty: u8,
}

impl TriggerCallbacksClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, callback: UniquePtrCompilationEventCallback) -> ReleaseAfterFinalEvent {
        let object = callback.arrow();
        ReleaseAfterFinalEvent::release_after_final_event(((**(object
            as *const *const CompilationEventCallbackVtable))
            .release_after_final_event)(object))
    }
}

impl Call<UniquePtrCompilationEventCallback, ReleaseAfterFinalEvent, UniquePtrCompilationEventCallback, 0, 0, 0>
    for TriggerCallbacksClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, callback: UniquePtrCompilationEventCallback) -> ReleaseAfterFinalEvent {
        TriggerCallbacksClosure::call(this, callback)
    }
}

impl CompilationStateImpl {
    /// Called from the delayed task to trigger caching if the timeout
    /// (--wasm-caching-timeout-ms) has passed since the last top-tier compilation.
    /// This either triggers caching or re-schedules the task if more code has
    /// been compiled to the top tier in the meantime.
    pub unsafe fn trigger_caching_after_timeout(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).callbacks_mutex));
        // It can happen that we reached the hard threshold while waiting for the
        // timeout to expire. In that case, {bytes_since_last_chunk} was reset to
        // zero and might still be below the caching threshold (or zero), so there is
        // nothing new to cache yet.
        if (*this).bytes_since_last_chunk == 0
            || (*this).bytes_since_last_chunk < (*V8_FLAGS.p()).wasm_caching_threshold.to_i32() as usize
        {
            (*this).last_nonblocking_compilation_timestamp = TimeTicks::new();
            return;
        }
        let caching_time = (*this)
            .last_nonblocking_compilation_timestamp
            .base
            .add(TimeDelta::from_milliseconds((*V8_FLAGS.p()).wasm_caching_timeout_ms.to_i32() as isize));
        let time_until_caching = caching_time.base.sub(TimeTicks::now());
        // If we are still half a millisecond or more away from the timeout,
        // reschedule the task. Otherwise, call the caching callback.
        if ge(time_until_caching.cmp(TimeDelta::from_microseconds(500)), CmpUnspecifiedParam { _empty: 0 }) {
            let seconds_remaining = TimeDelta::in_seconds_f(&raw const time_until_caching);
            Platform::post_delayed_task_on_worker_thread(
                V8::get_current_platform(),
                TaskPriority::UserVisible,
                UniquePtrTask::from_unique_ptr::<
                    UniquePtrTriggerCodeCachingAfterTimeoutTask,
                    TriggerCodeCachingAfterTimeoutTask,
                >(
                    &mut rt::scoped(make_unique_with_args_2::<
                        weak_ptr<NativeModule>,
                        TriggerCodeCachingAfterTimeoutTask,
                        weak_ptr<NativeModule>,
                    >((*this).native_module_weak))
                    .0,
                ),
                seconds_remaining,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_326_VALUE.p() }),
            );
            return;
        }
        Self::trigger_callbacks(this, EnumSet::<CompilationEvent, i32> { bits: 2, _of: std::marker::PhantomData });
        (*this).last_nonblocking_compilation_timestamp = TimeTicks::new();
        (*this).bytes_since_last_chunk = 0;
    }

    pub unsafe fn on_detected_features(this: *mut Self, detected_features: WasmDetectedFeatures) {
        let new_detected_features = Self::update_detected_features(this, detected_features);
        if new_detected_features.base.empty_wasm_detected_feature() {
            return;
        }
        // New detected features can only happen during eager compilation (in
        // particular, streaming compilation delegates validation of eagerly compiled
        // functions to the compile job). Both --wasm-eager-tier-up-function and
        // compilation-priority hints trigger eager compilation of selected functions
        // even when --wasm-lazy-compilation is enabled. Check
        // --wasm-eager-tier-up-function before `compilation_priorities` so we do not
        // read `compilation_priorities` if a custom priority section is decoded after
        // the code section during streaming.
    }

    /// Update the set of detected features; returns all features that were not
    /// detected before.
    pub unsafe fn update_detected_features(
        this: *mut Self,
        detected_features: WasmDetectedFeatures,
    ) -> WasmDetectedFeatures {
        let mut old_features =
            AtomicBaseWasmDetectedFeatures::load(&raw const (*this).detected_features.base, MEMORY_ORDER_RELAXED);
        while !AtomicBaseWasmDetectedFeatures::compare_exchange_weak(
            &raw mut (*this).detected_features.base,
            &raw mut old_features,
            WasmDetectedFeatures::from_wasm_detected_feature(old_features.base.bitor_enum_set(detected_features.base)),
            MEMORY_ORDER_RELAXED,
        ) {
            // Retry with updated {old_features}.
        }
        WasmDetectedFeatures::from_wasm_detected_feature(detected_features.base.sub(old_features.base))
    }

    pub unsafe fn publish_compilation_results(this: *mut Self, unpublished_code: *mut VectorUnpublishedWasmCode) {
        if VectorUnpublishedWasmCode::empty(unpublished_code) {
            return;
        }
        {
            rt::temp!(t, VectorWasmCodePtrAllocator);
            Self::publish_code(
                t.p(),
                this,
                vector_of::<VectorUnpublishedWasmCode, UnpublishedWasmCode>(unpublished_code),
            );
            t.live();
        }
    }

    pub unsafe fn publish_code(
        ret: *mut VectorWasmCodePtrAllocator,
        this: *mut Self,
        code: Vector<UnpublishedWasmCode>,
    ) {
        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        NativeModule::publish_code_vector(ret, (*this).native_module, code);
        let _published_code = rt::guard(ret);
        // Defer logging code in case wire bytes were not fully received yet.
        if NativeModule::log_code((*this).native_module) && NativeModule::has_wire_bytes((*this).native_module) {
            WasmEngine::log_code(get_wasm_engine(), vector_of::<VectorWasmCodePtrAllocator, *mut WasmCode>(ret));
        }
        Self::on_finished_units(this, vector_of::<VectorWasmCodePtrAllocator, *mut WasmCode>(ret));
        core::mem::forget(_published_code);
    }

    pub unsafe fn schedule_publish_compilation_results(
        this: *mut Self,
        unpublished_code: *mut VectorUnpublishedWasmCode,
        phase: CompilationPhase,
    ) {
        let state = (&raw mut (*this).publish_state as *mut PublishState).offset(phase as isize);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*state).mutex));
            if (*state).publisher_running {
                // Add new code to the queue and return.
                VectorUnpublishedWasmCode::reserve_5(
                    &raw mut (*state).publish_queue,
                    VectorUnpublishedWasmCode::size(&raw const (*state).publish_queue)
                        .wrapping_add(VectorUnpublishedWasmCode::size(unpublished_code)),
                );
                for c in rt::each(
                    VectorUnpublishedWasmCode::begin(unpublished_code).__i,
                    VectorUnpublishedWasmCode::end(unpublished_code).__i,
                ) {
                    VectorUnpublishedWasmCode::emplace_back_move_2(&raw mut (*state).publish_queue, c);
                }
                return;
            }
            (*state).publisher_running = true;
        }
        loop {
            Self::publish_compilation_results(
                this,
                &mut rt::scoped(VectorUnpublishedWasmCode::new_move(unpublished_code)).0,
            );
            VectorUnpublishedWasmCode::clear_2(unpublished_code);
            // Keep publishing new code that came in.
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*state).mutex));
            if VectorUnpublishedWasmCode::empty(&raw const (*state).publish_queue) {
                (*state).publisher_running = false;
                return;
            }
            VectorUnpublishedWasmCode::swap(unpublished_code, &raw mut (*state).publish_queue);
        }
    }

    pub unsafe fn num_outstanding_compilations(this: *const Self, phase: CompilationPhase) -> usize {
        CompilationUnitQueues::get_size_for_phase(&raw const (*this).compilation_unit_queues, phase)
    }

    pub unsafe fn set_error(this: *mut Self) {
        AtomicBaseBool::store(&raw mut (*this).compile_cancelled.base, true, MEMORY_ORDER_RELAXED);
        if AtomicBaseBool::exchange(&raw mut (*this).compile_failed.base, true, MEMORY_ORDER_RELAXED) {
            // Already failed before.
            return;
        }
        let _callbacks_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).callbacks_mutex));
        Self::trigger_outstanding_callbacks(this);
        VectorCompilationEventCallback::clear_2(&raw mut (*this).callbacks);
    }

    pub unsafe fn wait_for_blocking_compile_job(this: *mut Self) {
        let object = (*this).blocking_liftoff_compile_job.arrow();
        if ((**(object as *const *const JobHandleVtable)).is_valid)(object) {
            let object_2 = (*this).blocking_liftoff_compile_job.arrow();
            ((**(object_2 as *const *const JobHandleVtable)).join)(object_2);
        }
    }

    pub unsafe fn tier_up_all_functions(this: *mut Self) {
        let module = NativeModule::module((*this).native_module);
        let num_wasm_functions = (*module).num_declared_functions;
        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        rt::scoped!(CompilationUnitBuilder, builder = CompilationUnitBuilder::new((*this).native_module));
        for i in 0..num_wasm_functions {
            let func_index = (*module).num_imported_functions.wrapping_add(i) as i32;
            let code = NativeModule::get_code((*this).native_module, func_index as u32);
            if code.is_null() || !WasmCode::is_turbofan(code) {
                CompilationUnitBuilder::add_nonblocking_unit(
                    &raw mut builder,
                    func_index,
                    ExecutionTier::Turbofan,
                    ALREADY_VALIDATED,
                );
            }
        }
        CompilationUnitBuilder::commit(&raw mut builder);
        // Join the compilation, until no compilation units are left anymore.
        let mut delegate = TierUpAllFunctionsDummyDelegate::new();
        execute_compilation_units(
            weak_ptr::<NativeModule>::new_copy((*this).native_module_weak),
            &raw mut delegate as *mut JobDelegate,
            CompilationPhase::Nonblocking,
        );
        // We cannot wait for other compilation threads to finish, so we explicitly
        // compile all functions which are not yet available as TurboFan code.
        for i in 0..num_wasm_functions {
            let func_index = (*module).num_imported_functions.wrapping_add(i);
            let code = NativeModule::get_code((*this).native_module, func_index);
            if code.is_null() || !WasmCode::is_turbofan(code) {
                WasmEngine::compile_function(
                    get_wasm_engine(),
                    (*this).native_module,
                    func_index,
                    ExecutionTier::Turbofan,
                );
            }
        }
    }
}

/// Join the compilation, until no compilation units are left anymore.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TierUpAllFunctionsDummyDelegate {
    pub base: JobDelegate,
}

impl TierUpAllFunctionsDummyDelegate {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: JobDelegate::new() };
        this.base.vptr = &raw const TIER_UP_ALL_FUNCTIONS_DUMMY_DELEGATE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn should_yield(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn is_joining_thread(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn notify_concurrency_increase(this: *mut Self) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    #[inline]
    pub unsafe fn get_task_id(this: *mut Self) -> u8 { MAIN_TASK_ID }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TierUpAllFunctionsDummyDelegateVtable {
    pub should_yield: unsafe fn(*mut TierUpAllFunctionsDummyDelegate) -> bool,
    pub notify_concurrency_increase: unsafe fn(*mut TierUpAllFunctionsDummyDelegate),
    pub get_task_id: unsafe fn(*mut TierUpAllFunctionsDummyDelegate) -> u8,
    pub is_joining_thread: unsafe fn(*const TierUpAllFunctionsDummyDelegate) -> bool,
}

pub static TIER_UP_ALL_FUNCTIONS_DUMMY_DELEGATE_VTABLE: rt::Const<
    (rt::VTable<TierUpAllFunctionsDummyDelegateVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TierUpAllFunctionsDummyDelegateVtable {
        should_yield: TierUpAllFunctionsDummyDelegate::should_yield,
        notify_concurrency_increase: TierUpAllFunctionsDummyDelegate::notify_concurrency_increase,
        get_task_id: TierUpAllFunctionsDummyDelegate::get_task_id,
        is_joining_thread: TierUpAllFunctionsDummyDelegate::is_joining_thread,
    },
},));

pub unsafe fn compile_import_wrapper_for_test(
    isolate: *mut Isolate,
    kind: ImportCallKind,
    sig: *const CanonicalSig,
    expected_arity: i32,
    suspend: Suspend,
) -> shared_ptr<WasmWrapperHandle> {
    if FlagValues::WASM_JITLESS.to_bool() {
        return <shared_ptr<WasmWrapperHandle>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    <WasmWrapperCache<ImportWrapperCacheKey>>::get_compiled(
        get_wasm_import_wrapper_cache() as *mut WasmWrapperCache<ImportWrapperCacheKey>,
        isolate,
        ImportWrapperCacheKey::new(kind, sig, expected_arity, suspend),
    )
}
