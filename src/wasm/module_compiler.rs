// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/module-compiler.cc, src/wasm/module-compiler.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_isolate;
use crate::include::v8_callbacks::CrashKeySize;
use crate::include::v8_context::{BackupIncumbentScope, Context};
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::{New, NewWithZone};
use crate::include::v8_metrics::{RecorderContextId, WasmModuleCompiled, WasmModuleDecoded};
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, Task, TaskPriority, TaskRunner, TaskVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::find_ptr_wrap_iter_4;
use crate::lib::array::array;
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicBool, AtomicPtr, AtomicWasmDetectedFeatures, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED,
    MEMORY_ORDER_RELEASE, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::compare::{CmpUnspecifiedParam, ge};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::ne_tree_const_iterator;
use crate::lib::memory::{
    DefaultDeleteArray, NewWithNativeModule, UniquePtrArray, allocator, default_delete, eq_value, eq_value_ptrrtcvoid,
    make_unique, make_unique_with_args_2, make_unique_with_n_2, shared_ptr, unique_ptr, weak_ptr,
};
use crate::lib::optional::{
    OptionalCompilationEnv, OptionalCompileLazyTimingScope, OptionalDestructBaseTrue, OptionalMutexGuard,
    OptionalWasmModuleDecoded, __optional_storage_base, optional_3,
};
use crate::lib::queue::{PriorityQueueBigUnit, PriorityQueueNonblockingPriorityUnit};
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_181_VALUE, SOURCE_LOCATION_IMPL_321_VALUE, SOURCE_LOCATION_IMPL_419_VALUE,
    SOURCE_LOCATION_IMPL_452_VALUE, SOURCE_LOCATION_IMPL_466_VALUE, SOURCE_LOCATION_IMPL_720_VALUE,
    SOURCE_LOCATION_IMPL_759_VALUE, SOURCE_LOCATION_IMPL_795_VALUE, source_location,
};
use crate::lib::span::span;
use crate::lib::string::{add_str_copy, string};
use crate::lib::string_view::string_view;
use crate::lib::tuple::tie_with_2_args;
use crate::lib::unordered_map::{UnorderedMapFunctionTypeFeedback, eq};
use crate::lib::utility::{exchange_2, make_pair, pair};
use crate::lib::vector::{VectorCompilationEventCallback, VectorQueueImpl, vector};
use crate::src::api::api::Utils;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_4, BitField};
use crate::src::base::bits::{count_leading_zeros32, is_power_of_two_i32, is_power_of_two_usize};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::hashing::Hasher;
use crate::src::base::lazy_instance::LazyMutex;
use crate::src::base::logging::{check, cmp_le_impl_lhs_i32, unimplemented, unreachable, v8_fatal};
use crate::src::base::macros::{Use, use_, use_2};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::small_vector::{NewWithObject, SmallVector};
use crate::src::base::strong_alias::Validation;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{Vector, static_one_byte_vector, vector_of, vector_of_with_size};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationType, MAX_INT, WasmCodePointer};
use crate::src::copies::lib::algorithm::remove_if_trigger_callbacks_closure;
use crate::src::copies::lib::memory::{
    make_unique_async_streaming_processor, make_unique_compile_task, make_unique_queue_impl,
    make_unique_with_args_background_compile_job,
};
use crate::src::copies::lib::tuple::TupleNativeModule;
use crate::src::execution::isolate::{Isolate, SaveAndSwitchContext};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::V8;
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, TimedHistogram};
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::{is_fixed_array, is_wasm_func_ref};
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::script::Script;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::tasks::cancelable_task::{CancelableTask, CancelableTaskManager};
use crate::src::tasks::operations_barrier::{OperationsBarrier, OperationsBarrierToken};
use crate::src::utils::utils::printf;
use crate::src::wasm::module_decoder;
use crate::src::wasm::canonical_types::TypeCanonicalizer;
use crate::src::wasm::compilation_environment::{
    CompilationEnv, CompilationEvent, CompilationEventCallback, CompilationState, ReleaseAfterFinalEvent,
    WireBytesStorage,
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
use crate::src::wasm::wasm_code_pointer_table::get_process_wide_wasm_code_pointer_table;
use crate::src::wasm::wasm_constants::{
    EXTERNAL_EXACT_FUNCTION, EXTERNAL_FUNCTION, EXTERNAL_GLOBAL, MAX_POLYMORPHISM,
    OPTIMIZATION_PRIORITY_EXECUTED_ONCE_SENTINEL, OPTIMIZATION_PRIORITY_NOT_SPECIFIED_SENTINEL, SectionCode,
    UNKNOWN_SECTION_CODE,
};
use crate::src::wasm::wasm_engine::{CompilationResultResolver, get_wasm_engine, get_wasm_import_wrapper_cache};
use crate::src::wasm::wasm_features::{
    CompileTimeImport, CompileTimeImports, WasmDetectedFeature, WasmDetectedFeatures, WasmEnabledFeatures,
};
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
use crate::src::wasm::wasm_module::{
    CallSiteFeedback, CompilationPriority, FunctionTypeFeedback, ModuleWireBytes, PolymorphicCase, TruncatedUserString,
    WasmDebugSymbolsType, WasmFunction, WasmModule, WireBytesRef, declared_function_index,
};
use crate::src::wasm::wasm_objects::{FeedbackConstants, WasmFuncRef, WasmModuleObject, WasmTrustedInstanceData};
use crate::src::wasm::wasm_result::{ErrorThrower, Result, VoidResult, WasmError};
use crate::src::wasm::wasm_serialization::deserialize_native_module;
use crate::src::wasm::wasm_tier::{DebugState, ExecutionTier, ForDebugging};
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::wasm::well_known_imports::WellKnownImport;
use crate::src::zone::zone::Zone;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::base::thread_id::ThreadId, src::common::globals::MAX_UINT32,
    src::objects::oddball_predicates::is_undefined_object, src::wasm::wasm_code_manager::WasmCodeKind,
    src::wasm::wasm_engine::NativeModuleCache,
};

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
    pub has_isolate_specific_info: AtomicBool,
    pub isolate_specific_info: IsolateSpecificInfo,
    pub api_method_name: Ptr<i8>,
    pub enabled_features: WasmEnabledFeatures,
    pub detected_features: WasmDetectedFeatures,
    pub compile_imports: CompileTimeImports,
    pub start_time: TimeTicks,
    pub compilation_finished_time: TimeTicks,
    /// Copy of the module wire bytes, moved into the {new_native_module} on its
    /// creation.
    pub bytes_copy: UniqueArray<u8>,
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
    pub decoding_metrics_event: OptionalWasmModuleDecoded,
    pub step: unique_ptr<CompileStep, default_delete<CompileStep>>,
    pub background_task_manager: CancelableTaskManager,
    /// For async compilation the AsyncCompileJob is the only finisher. For
    /// streaming compilation also the AsyncStreamingProcessor has to finish before
    /// compilation can be finished.
    pub outstanding_finishers: atomic<i32, __atomic_base<i32>>,
    /// A reference to a pending foreground task, or {nullptr} if none is pending.
    pub pending_foreground_task: Ptr<AsyncCompileJobCompileTask>,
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
    pub isolate: Ptr<Isolate>,
    pub native_context: Handle_2<NativeContext>,
    /// TODO(clemensb): Move this out into the resolver.
    pub incumbent_context: Handle_2<NativeContext>,
    pub context_id: RecorderContextId,
    pub foreground_task_runner: shared_ptr<TaskRunner>,
}

impl rt::Destroy for IsolateSpecificInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateSpecificInfo) { IsolateSpecificInfo::destroy(&*this) }
}

impl AsyncCompileJob {
    /// Return the isolate that this AsyncCompileJob belongs to, or `nullptr` if
    /// this is not associated to any isolate (yet).
    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> {
        if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(
            &self.has_isolate_specific_info,
            MEMORY_ORDER_ACQUIRE,
        ) {
            return Ptr::null();
        }
        self.isolate_specific_info.isolate
    }

    /// Return the context that this AsyncCompileJob belongs to, or an empty handle
    /// if this is not associated to any isolate and context (yet).
    #[inline]
    pub unsafe fn context(&self) -> MaybeDirectHandle<NativeContext> {
        if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(
            &self.has_isolate_specific_info,
            MEMORY_ORDER_ACQUIRE,
        ) {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_handle::<NativeContext, _>(self.isolate_specific_info.native_context)
    }

    /// Decrements the number of outstanding finishers. The last caller of this
    /// function should finish the asynchronous compilation, see the comment on
    /// {outstanding_finishers}.
    #[inline]
    // DCHECK_LT(0, outstanding_finishers.load());
    pub unsafe fn decrement_and_check_finisher_count(&self) -> bool {
        self.outstanding_finishers.fetch_sub(1, MEMORY_ORDER_SEQ_CST) == 1
    }
}

impl IsolateSpecificInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            isolate: Ptr::null(),
            native_context: Handle_2::new(),
            incumbent_context: Handle_2::new(),
            context_id: RecorderContextId::new(),
            foreground_task_runner: shared_ptr::new(),
        }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().isolate = other.isolate;
        self.m().native_context = other.native_context;
        self.m().incumbent_context = other.incumbent_context;
        self.m().context_id = other.context_id;
        self.foreground_task_runner.assign_move(other.foreground_task_runner.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.foreground_task_runner.destroy(); }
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
    pub no_gc_scope: DisallowGarbageCollection,
    pub isolate: Ptr<Isolate>,
    pub instance_data: Tagged<WasmTrustedInstanceData>,
    pub module: Ptr<WasmModule>,
    /// TODO(jkummerow): Check if it makes a difference to apply any updates
    /// as a single batch at the end.
    pub mutex_guard: MutexGuard,
    pub feedback_for_function: Ptr<UnorderedMapFunctionTypeFeedback>,
    pub queue: SetI32AllocatorI32,
}

impl TransitiveTypeFeedbackProcessor {
    #[inline]
    pub unsafe fn process(
        isolate: Ptr<Isolate>,
        trusted_instance_data: Tagged<WasmTrustedInstanceData>,
        func_index: i32,
    ) {
        rt::object!(ttfp = Self::construct(isolate, trusted_instance_data));
        ttfp.queue.insert_copy(func_index.p());
        ttfp.process_queue();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // DCHECK(queue.empty());
        self.queue.destroy_2();
        self.mutex_guard.destroy();
    }

    #[inline]
    pub unsafe fn process_queue(&self) {
        while !self.queue.empty() {
            let next = self.queue.cbegin();
            self.process_function(*next.deref());
            self.queue.erase(next);
        }
    }

    #[inline]
    pub unsafe fn enqueue_callees(&self, feedback: Vector<CallSiteFeedback>) {
        for csf in rt::each(feedback.begin(), feedback.end()) {
            let mut j: i32 = 0;
            while j < csf.num_cases() {
                'next: {
                    let func = csf.function_index(j);
                    // Don't spend time on calls that have never been executed.
                    if csf.call_count(j) == 0 {
                        break 'next;
                    }
                    // Don't recompute feedback that has already been processed.
                    let existing = self.feedback_for_function.find_mut_3(Ptr::to(&mut (func as u32)));
                    if !eq(existing, self.feedback_for_function.end_mut()) && !existing.second.feedback_vector.empty() {
                        if !existing.second.needs_reprocessing_after_deopt() {
                            break 'next;
                        }
                        // DCHECK(v8_flags.wasm_deopt);
                        existing.second.set_needs_reprocessing_after_deopt(false);
                    }
                    self.queue.insert_copy(func.p());
                }
                j += 1;
            }
        }
    }
}

impl rt::Destroy for TransitiveTypeFeedbackProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut TransitiveTypeFeedbackProcessor) { TransitiveTypeFeedbackProcessor::destroy(&*this) }
}

macro_rules! trace_compile {
    ($a:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_WASM_COMPILER.to_value() {
            crate::src::utils::utils::printf($a, rt::va!());
        }
    };
}
pub(crate) use trace_compile;

macro_rules! trace_streaming {
    ($a:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_WASM_STREAMING.to_value() {
            crate::src::utils::utils::printf($a, rt::va!());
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
    pub unsafe fn destroy(&self) { self.native_module.destroy(); }

    #[inline]
    pub unsafe fn new(mut native_module: weak_ptr<NativeModule>) -> Self {
        let _native_module = rt::guard(native_module.p());
        Self { native_module: native_module.lock() }
    }

    #[inline]
    // DCHECK(native_module);
    pub unsafe fn native_module(self) -> Ptr<NativeModule> { self.native_module.get() }
}

impl rt::Destroy for BackgroundCompileScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BackgroundCompileScope) { BackgroundCompileScope::destroy(&*this) }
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
    pub num_units: [atomic<usize, __atomic_base<usize>>; CompilationPhase::NumPhases as usize],
    pub num_priority_units: atomic<usize, __atomic_base<usize>>,
    pub top_tier_compiled: UniquePtrArray<DefaultDeleteArray<[AtomicBool; 0]>, AtomicBool>,
    pub next_queue_to_add: atomic<i32, __atomic_base<i32>>,
}

impl CompilationUnitQueues {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.top_tier_compiled.destroy();
        self.big_units_queue.destroy();
        self.queues.destroy_2();
        self.queues_mutex.destroy();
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
    pub has_units: [AtomicBool; CompilationPhase::NumPhases as usize],
    /// Protected by {mutex}:
    pub units: [PriorityQueueBigUnit; CompilationPhase::NumPhases as usize],
}

impl BigUnitsQueue {
    #[inline]
    pub unsafe fn construct(&self) {
        self.mutex.construct();
        rt::construct_array(self.has_units.p().cast::<AtomicBool>(), rt::len(self.has_units.p()), |e_1| {
            *e_1.m() = AtomicBool::new()
        });
        rt::construct_array(self.units.p().cast::<PriorityQueueBigUnit>(), rt::len(self.units.p()), |e_2| {
            *e_2.m() = PriorityQueueBigUnit::new()
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QueueImpl {
    /// Number of units after which the task processing this queue should publish
    /// compilation results. Updated (reduced, using relaxed ordering) when new
    /// queues are allocated. If there is only one thread running, we can delay
    /// publishing arbitrarily.
    pub publish_limit: atomic<i32, __atomic_base<i32>>,
    pub mutex: Mutex,
    /// All fields below are protected by {mutex}.
    pub units: [vector<WasmCompilationUnit, allocator<WasmCompilationUnit>>; CompilationPhase::NumPhases as usize],
    pub nonblocking_priority_units: PriorityQueueNonblockingPriorityUnit,
    pub next_steal_task_id: i32,
}

impl QueueImpl {
    #[inline]
    pub unsafe fn construct(&self, next_steal_task_id: i32) {
        self.m().publish_limit = atomic::<i32, __atomic_base<i32>>::from_value(MAX_INT);
        self.mutex.construct();
        rt::construct_array(
            self.units.p().cast::<vector<WasmCompilationUnit, allocator<WasmCompilationUnit>>>(),
            rt::len(self.units.p()),
            |e_1| *e_1.m() = vector::<WasmCompilationUnit, allocator<WasmCompilationUnit>>::new(),
        );
        self.m().nonblocking_priority_units = PriorityQueueNonblockingPriorityUnit::new();
        self.m().next_steal_task_id = next_steal_task_id;
    }
}

impl CompilationUnitQueues {
    #[inline]
    pub unsafe fn construct(&self, num_imported_functions: i32, num_declared_functions: i32) {
        self.queues_mutex.construct();
        self.m().queues = VectorQueueImpl::new();
        self.m().num_imported_functions = num_imported_functions;
        self.m().num_declared_functions = num_declared_functions;
        self.big_units_queue.construct();
        rt::construct_array(
            self.num_units.p().cast::<atomic<usize, __atomic_base<usize>>>(),
            rt::len(self.num_units.p()),
            |e_1| *e_1.m() = atomic::<usize, __atomic_base<usize>>::new(),
        );
        self.m().num_priority_units = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().top_tier_compiled = UniquePtrArray::<DefaultDeleteArray<[AtomicBool; 0]>, AtomicBool>::new();
        self.m().next_queue_to_add = atomic::<i32, __atomic_base<i32>>::from_value(0);
        // Add one first queue, to add units to.
        self.queues.emplace_back_with_arg::<unique_ptr<QueueImpl, default_delete<QueueImpl>>, Ptr<unique_ptr<QueueImpl, default_delete<QueueImpl>>>>(Ptr::to(&mut rt::scoped(make_unique_queue_impl(0)).0));
        self.top_tier_compiled.assign_move(Ptr::to(
            &mut rt::scoped(make_unique_with_n_2::<AtomicBool>(num_declared_functions as usize)).0,
        ));
    }

    #[inline]
    pub unsafe fn get_queue_for_task(&self, task_id: i32) -> Ptr<CompilationUnitQueuesQueue> {
        let required_queues = task_id.wrapping_add(1);
        {
            let _queues_guard = rt::scoped(MutexGuard::new(self.queues_mutex.p()));
            if self.queues.size() as i32 >= required_queues {
                return self.queues.index_mut(task_id as usize).get().cast();
            }
        }
        // Otherwise increase the number of queues.
        let _queues_guard = rt::scoped(MutexGuard::new(self.queues_mutex.p()));
        let mut num_queues = self.queues.size() as i32;
        while num_queues < required_queues {
            let steal_from = num_queues + 1;
            self.queues.emplace_back_with_arg::<unique_ptr<QueueImpl, default_delete<QueueImpl>>, Ptr<unique_ptr<QueueImpl, default_delete<QueueImpl>>>>(Ptr::to(&mut rt::scoped(make_unique_queue_impl(steal_from)).0));
            num_queues += 1;
        }
        // Update the {publish_limit}s of all queues.

        // We want background threads to publish regularly (to avoid contention when
        // they are all publishing at the end). On the other side, each publishing
        // has some overhead (part of it for synchronizing between threads), so it
        // should not happen *too* often. Thus aim for 4-8 publishes per thread, but
        // distribute it such that publishing is likely to happen at different
        // times.
        let units_per_thread: i32 = rt::div(self.num_declared_functions, num_queues);
        let min = (units_per_thread / 8).max(10);
        let mut queue_id: i32 = 0;
        for queue in rt::each(self.queues.begin_mut().__i, self.queues.end_mut().__i) {
            // Set a limit between {min} and {2*min}, but not smaller than {10}.
            let limit = min.wrapping_add(rt::div(min.wrapping_mul(queue_id), num_queues));
            queue.publish_limit.store(limit, MEMORY_ORDER_RELAXED);
            queue_id = queue_id.wrapping_add(1);
        }
        self.queues.index_mut(task_id as usize).get().cast()
    }

    #[inline]
    pub unsafe fn get_next_unit(
        &self,
        queue: Ptr<CompilationUnitQueuesQueue>,
        phase: CompilationPhase,
    ) -> optional_3<WasmCompilationUnit> {
        rt::dcheck!((phase as i32) < CompilationPhase::NumPhases as i32);
        let unit = self.get_next_unit_of_phase(queue, phase as i32);
        if unit.to_bool() {
            self.num_units
                .p()
                .cast::<atomic<usize, __atomic_base<usize>>>()
                .offset(phase as isize)
                .fetch_sub(1, MEMORY_ORDER_RELAXED);
            // DCHECK_LE(1, old_units_count);
            return unit;
        }
        optional_3::new()
    }

    #[inline]
    pub unsafe fn add_units(
        &self,
        blocking_liftoff_units: Vector<WasmCompilationUnit>,
        nonblocking_units: Vector<WasmCompilationUnit>,
        module: Ptr<WasmModule>,
    ) {
        // DCHECK_LT(0, blocking_liftoff_units.size() + nonblocking_units.size());
        // Add to the individual queues in a round-robin fashion. No special care is
        // taken to balance them; they will be balanced by work stealing.
        let queue: Ptr<QueueImpl> = {
            let mut queue_to_add = self.next_queue_to_add.load(MEMORY_ORDER_RELAXED);
            let _queues_guard = rt::scoped(MutexGuard::new(self.queues_mutex.p()));
            while !self.next_queue_to_add.compare_exchange_weak(
                queue_to_add.p(),
                self.next_task_id(queue_to_add, self.queues.size()),
                MEMORY_ORDER_RELAXED,
            ) {
                // Retry with updated {queue_to_add}.
            }
            self.queues.index_mut(queue_to_add as usize).get()
        };
        let _guard = rt::scoped(MutexGuard::new(queue.mutex.p()));
        rt::scoped!(OptionalMutexGuard, big_units_guard = OptionalMutexGuard::new());
        let mut t = rt::room!([pair<CompilationPhase, Vector<WasmCompilationUnit>>; 2]);
        *t.p().cast::<pair<CompilationPhase, Vector<WasmCompilationUnit>>>().m() =
            make_pair::<CompilationPhase, Ptr<Vector<WasmCompilationUnit>>, _, _, _, _>(
                CompilationPhase::BlockingLiftoff,
                blocking_liftoff_units,
            );
        *t.p().cast::<pair<CompilationPhase, Vector<WasmCompilationUnit>>>().add(1).m() =
            make_pair::<CompilationPhase, Ptr<Vector<WasmCompilationUnit>>, _, _, _, _>(
                CompilationPhase::Nonblocking,
                nonblocking_units,
            );
        let range = initializer_list::<pair<CompilationPhase, Vector<WasmCompilationUnit>>>::of(t.p().raw());
        for pair in rt::values(range.begin(), range.end()) {
            let phase = pair.first as i32;
            let units = pair.second;
            if units.empty() {
                continue;
            }
            self.num_units
                .p()
                .cast::<atomic<usize, __atomic_base<usize>>>()
                .offset(phase as isize)
                .fetch_add(units.size(), MEMORY_ORDER_RELAXED);
            for unit in rt::values(units.begin(), units.end()) {
                let func_size = module.functions.index(unit.func_index() as usize).code.length() as usize;
                if func_size <= Self::BIG_UNITS_LIMIT {
                    queue
                        .units
                        .p()
                        .cast::<vector<WasmCompilationUnit, allocator<WasmCompilationUnit>>>()
                        .offset(phase as isize)
                        .push_back_copy(unit);
                } else {
                    if !big_units_guard.to_bool() {
                        big_units_guard
                            .emplace_with_arg_2::<Ptr<Mutex>, Ptr<Mutex>>(Ptr::to(&mut self.big_units_queue.mutex.p()));
                    }
                    AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
                        &*self.big_units_queue.has_units.p().cast::<AtomicBool>().offset(phase as isize),
                        true,
                        MEMORY_ORDER_RELAXED,
                    );
                    self.big_units_queue
                        .units
                        .p()
                        .cast::<PriorityQueueBigUnit>()
                        .offset(phase as isize)
                        .emplace(func_size, unit);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn add_nonblocking_priority_unit(&self, unit: WasmCompilationUnit, priority: usize) {
        let _queues_guard = rt::scoped(MutexGuard::new(self.queues_mutex.p()));
        // Add to the individual queues in a round-robin fashion. No special care is
        // taken to balance them; they will be balanced by work stealing.
        // Priorities should only be seen as a hint here; without balancing, we
        // might pop a unit with lower priority from one queue while other queues
        // still hold higher-priority units.
        // Since updating priorities in a std::priority_queue is difficult, we just
        // add new units with higher priorities, and use the
        // {CompilationUnitQueues::top_tier_compiled} array to discard units for
        // functions which are already being compiled.
        let mut queue_to_add = self.next_queue_to_add.load(MEMORY_ORDER_RELAXED);
        while !self.next_queue_to_add.compare_exchange_weak(
            queue_to_add.p(),
            self.next_task_id(queue_to_add, self.queues.size()),
            MEMORY_ORDER_RELAXED,
        ) {
            // Retry with updated {queue_to_add}.
        }
        let queue = self.queues.index_mut(queue_to_add as usize).get();
        let _guard = rt::scoped(MutexGuard::new(queue.mutex.p()));
        queue.nonblocking_priority_units.emplace(priority, unit);
        self.num_priority_units.fetch_add(1, MEMORY_ORDER_RELAXED);
        self.num_units[CompilationPhase::Nonblocking as usize].fetch_add(1, MEMORY_ORDER_RELAXED);
    }

    /// Get the current number of units in the queue for |phase|. This is only a
    /// momentary snapshot, it's not guaranteed that {get_next_unit} returns a unit
    /// if this method returns non-zero.
    #[inline]
    // DCHECK_LT(phase, CompilationPhase::NumPhases);
    pub unsafe fn get_size_for_phase(&self, phase: CompilationPhase) -> usize {
        self.num_units
            .p()
            .cast::<atomic<usize, __atomic_base<usize>>>()
            .offset(phase as isize)
            .load(MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn allow_another_top_tier_job(&self, func_index: u32) {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &*self.top_tier_compiled.index(self.declared_function_index(func_index as i32) as usize),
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
    pub unsafe fn destroy(&self) {
        rt::destroy_array(self.units.p().cast::<PriorityQueueBigUnit>(), rt::len(self.units.p()));
        self.mutex.destroy();
    }
}

impl QueueImpl {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.nonblocking_priority_units.destroy();
        rt::destroy_array(
            self.units.p().cast::<vector<WasmCompilationUnit, allocator<WasmCompilationUnit>>>(),
            rt::len(self.units.p()),
        );
        self.mutex.destroy();
    }
}

impl CompilationUnitQueues {
    #[inline]
    pub unsafe fn next_task_id(&self, task_id: i32, num_queues: usize) -> i32 {
        let next = task_id.wrapping_add(1);
        if next == num_queues as i32 { 0 } else { next }
    }

    #[inline]
    pub unsafe fn get_next_unit_of_phase(
        &self,
        public_queue: Ptr<CompilationUnitQueuesQueue>,
        phase: i32,
    ) -> optional_3<WasmCompilationUnit> {
        let queue = public_queue.cast::<QueueImpl>();
        // First check whether there is a priority unit. Execute that first.
        if phase == CompilationPhase::Nonblocking as i32 {
            let unit = self.get_nonblocking_priority_unit(queue);
            if unit.to_bool() {
                return unit;
            }
        }
        // Then check whether there is a big unit of that phase.
        let unit = self.get_big_unit_of_phase(phase);
        if unit.to_bool() {
            return unit;
        }
        // Finally check whether our own queue has a unit of the wanted phase. If
        // so, return it, otherwise get the task id to steal from.
        let mut steal_task_id: i32 = {
            let _mutex_guard = rt::scoped(MutexGuard::new(queue.mutex.p()));
            if !queue
                .units
                .p()
                .cast::<vector<WasmCompilationUnit, allocator<WasmCompilationUnit>>>()
                .offset(phase as isize)
                .empty()
            {
                let unit = *queue
                    .units
                    .p()
                    .cast::<vector<WasmCompilationUnit, allocator<WasmCompilationUnit>>>()
                    .offset(phase as isize)
                    .back_mut();
                queue
                    .units
                    .p()
                    .cast::<vector<WasmCompilationUnit, allocator<WasmCompilationUnit>>>()
                    .offset(phase as isize)
                    .pop_back();
                return optional_3::from_value(unit);
            }
            queue.next_steal_task_id
        };
        // Try to steal from all other queues. If this succeeds, return one of the
        // stolen units.
        {
            let _guard = rt::scoped(MutexGuard::new(self.queues_mutex.p()));
            let mut steal_trials: usize = 0;
            while steal_trials < self.queues.size() {
                if steal_task_id >= self.queues.size() as i32 {
                    steal_task_id = 0;
                }
                let unit = self.steal_units_and_get_first(queue, steal_task_id, phase);
                if unit.to_bool() {
                    return unit;
                }
                steal_trials += 1;
                steal_task_id = steal_task_id.wrapping_add(1);
            }
        }
        // If we reach here, we didn't find any unit of the requested phase.
        optional_3::new()
    }

    #[inline]
    pub unsafe fn get_big_unit_of_phase(&self, phase: i32) -> optional_3<WasmCompilationUnit> {
        // Fast path without locking.
        if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(
            &*self.big_units_queue.has_units.p().cast::<AtomicBool>().offset(phase as isize),
            MEMORY_ORDER_RELAXED,
        ) {
            return optional_3::new();
        }
        let _guard = rt::scoped(MutexGuard::new(self.big_units_queue.mutex.p()));
        if self.big_units_queue.units.p().cast::<PriorityQueueBigUnit>().offset(phase as isize).empty() {
            return optional_3::new();
        }
        let unit = self.big_units_queue.units.p().cast::<PriorityQueueBigUnit>().offset(phase as isize).top().unit;
        self.big_units_queue.units.p().cast::<PriorityQueueBigUnit>().offset(phase as isize).pop();
        if self.big_units_queue.units.p().cast::<PriorityQueueBigUnit>().offset(phase as isize).empty() {
            AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
                &*self.big_units_queue.has_units.p().cast::<AtomicBool>().offset(phase as isize),
                false,
                MEMORY_ORDER_RELAXED,
            );
        }
        optional_3::from_value(unit)
    }

    #[inline]
    pub unsafe fn get_nonblocking_priority_unit(&self, queue: Ptr<QueueImpl>) -> optional_3<WasmCompilationUnit> {
        // Fast path without locking.
        if self.num_priority_units.load(MEMORY_ORDER_RELAXED) == 0 {
            return optional_3::new();
        }
        let mut steal_task_id: i32 = {
            let _mutex_guard = rt::scoped(MutexGuard::new(queue.mutex.p()));
            while !queue.nonblocking_priority_units.empty() {
                let unit = queue.nonblocking_priority_units.top().unit;
                queue.nonblocking_priority_units.pop();
                self.num_priority_units.fetch_sub(1, MEMORY_ORDER_RELAXED);
                if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::exchange(
                    &*self.top_tier_compiled.index(self.declared_function_index(unit.func_index()) as usize),
                    true,
                    MEMORY_ORDER_RELAXED,
                ) {
                    return optional_3::from_value(unit);
                }
                self.num_units[CompilationPhase::Nonblocking as usize].fetch_sub(1, MEMORY_ORDER_RELAXED);
            }
            queue.next_steal_task_id
        };
        // Try to steal from all other queues. If this succeeds, return one of the
        // stolen units.
        {
            let _guard = rt::scoped(MutexGuard::new(self.queues_mutex.p()));
            let mut steal_trials: usize = 0;
            while steal_trials < self.queues.size() {
                if steal_task_id >= self.queues.size() as i32 {
                    steal_task_id = 0;
                }
                let unit = self.steal_nonblocking_priority_unit(queue, steal_task_id);
                if unit.to_bool() {
                    return unit;
                }
                steal_trials += 1;
                steal_task_id = steal_task_id.wrapping_add(1);
            }
        }
        optional_3::new()
    }

    /// Steal units of {wanted_phase} from {steal_from_task_id} to {queue}. Return
    /// first stolen unit (rest put in queue of {task_id}), or {nullopt} if
    /// {steal_from_task_id} had no units of {wanted_phase}.
    /// Hold a shared lock on {queues_mutex} when calling this method.
    #[inline]
    pub unsafe fn steal_units_and_get_first(
        &self,
        queue: Ptr<QueueImpl>,
        steal_from_task_id: i32,
        wanted_phase: i32,
    ) -> optional_3<WasmCompilationUnit> {
        let steal_queue = self.queues.index_mut(steal_from_task_id as usize).get();
        // Cannot steal from own queue.
        if steal_queue == queue {
            return optional_3::new();
        }
        rt::scoped!(vector<WasmCompilationUnit, allocator<WasmCompilationUnit>>, stolen = vector::<WasmCompilationUnit, allocator<WasmCompilationUnit>>::new());
        let returned_unit = optional_3::<WasmCompilationUnit>::new();
        {
            let _guard = rt::scoped(MutexGuard::new(steal_queue.mutex.p()));
            let steal_from_vector = steal_queue
                .units
                .p()
                .cast::<vector<WasmCompilationUnit, allocator<WasmCompilationUnit>>>()
                .offset(wanted_phase as isize);
            if steal_from_vector.empty() {
                return optional_3::new();
            }
            let remaining = steal_from_vector.size() / 2;
            let steal_begin = steal_from_vector.begin_mut().add(remaining as isize);
            returned_unit.assign_value_wasm_compilation_unit(steal_begin.deref());
            stolen.assign_first_2::<_, 7>(steal_begin.add(1), steal_from_vector.end_mut());
            steal_from_vector.erase_wrap_iter_ptr___wrap_iter_2::<7>(
                __wrap_iter::from_ptr(steal_begin),
                __wrap_iter::from_ptr(steal_from_vector.end_mut()),
            );
        }
        let _guard = rt::scoped(MutexGuard::new(queue.mutex.p()));
        let target_queue = queue
            .units
            .p()
            .cast::<vector<WasmCompilationUnit, allocator<WasmCompilationUnit>>>()
            .offset(wanted_phase as isize);
        target_queue.insert_copy_with_last_wasm_compilation_unit(
            __wrap_iter::from_ptr(target_queue.end_mut()),
            stolen.begin_mut(),
            stolen.end_mut(),
        );
        queue.m().next_steal_task_id = steal_from_task_id.wrapping_add(1);
        returned_unit
    }

    /// Steal one priority unit from {steal_from_task_id} to {task_id}. Return
    /// stolen unit, or {nullopt} if {steal_from_task_id} had no priority units.
    /// Hold a shared lock on {queues_mutex} when calling this method.
    #[inline]
    pub unsafe fn steal_nonblocking_priority_unit(
        &self,
        queue: Ptr<QueueImpl>,
        steal_from_task_id: i32,
    ) -> optional_3<WasmCompilationUnit> {
        let steal_queue = self.queues.index_mut(steal_from_task_id as usize).get();
        // Cannot steal from own queue.
        if steal_queue == queue {
            return optional_3::new();
        }
        let returned_unit = optional_3::<WasmCompilationUnit>::new();
        {
            let _guard = rt::scoped(MutexGuard::new(steal_queue.mutex.p()));
            loop {
                if steal_queue.nonblocking_priority_units.empty() {
                    return optional_3::new();
                }
                let mut unit = steal_queue.nonblocking_priority_units.top().unit;
                steal_queue.nonblocking_priority_units.pop();
                self.num_priority_units.fetch_sub(1, MEMORY_ORDER_RELAXED);
                if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::exchange(
                    &*self.top_tier_compiled.index(self.declared_function_index(unit.func_index()) as usize),
                    true,
                    MEMORY_ORDER_RELAXED,
                ) {
                    returned_unit.assign_value_wasm_compilation_unit(unit.p());
                    break;
                }
                self.num_units[CompilationPhase::Nonblocking as usize].fetch_sub(1, MEMORY_ORDER_RELAXED);
            }
        }
        let _guard = rt::scoped(MutexGuard::new(queue.mutex.p()));
        queue.m().next_steal_task_id = steal_from_task_id.wrapping_add(1);
        returned_unit
    }

    #[inline]
    // DCHECK_LE(num_imported_functions, func_index);
    // DCHECK_LT(func_index, num_imported_functions + num_declared_functions);
    pub unsafe fn declared_function_index(&self, func_index: i32) -> i32 {
        func_index.wrapping_sub(self.num_imported_functions)
    }
}

rt::forward!(BigUnit as NewWithObject<usize, WasmCompilationUnit>: new(func_size: usize, unit: WasmCompilationUnit) -> Self = Self::new);

impl CompilationUnitQueues {
    pub unsafe fn estimate_current_memory_consumption(&self) -> usize {
        // Not including sizeof(CompilationUnitQueues) because that's included in
        // sizeof(CompilationStateImpl).
        let mut result: usize = 0;
        {
            let _mutex_guard = rt::scoped(MutexGuard::new(self.queues_mutex.p()));
            result = result.wrapping_add(
                content_size(self.queues.p()).wrapping_add(self.queues.size().wrapping_mul(size_of::<QueueImpl>())),
            );
            for q in rt::each(self.queues.begin().__i, self.queues.end().__i) {
                let _guard = rt::scoped(MutexGuard::new(q.mutex.p()));
                result = result.wrapping_add(content_size::<WasmCompilationUnit>(q.units.p().cast()));
                result = result.wrapping_add(
                    q.nonblocking_priority_units.size().wrapping_mul(size_of::<NonblockingPriorityUnit>()),
                );
            }
        }
        {
            let _lock = rt::scoped(MutexGuard::new(self.big_units_queue.mutex.p()));
            result = result.wrapping_add(self.big_units_queue.units[0].size().wrapping_mul(size_of::<BigUnit>()));
            result = result.wrapping_add(self.big_units_queue.units[1].size().wrapping_mul(size_of::<BigUnit>()));
        }
        // For {top_tier_compiled}.
        result = result.wrapping_add(size_of::<AtomicBool>().wrapping_mul(self.num_declared_functions as usize));
        result
    }
}

impl CompilationUnitQueuesQueue {
    pub unsafe fn should_publish(&self, num_processed_units: i32) -> bool {
        let queue = self.p().cast::<QueueImpl>();
        num_processed_units >= queue.publish_limit.load(MEMORY_ORDER_RELAXED)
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
    pub native_module: Ptr<NativeModule>,
    pub native_module_weak: weak_ptr<NativeModule>,
    /// Compilation error, atomically updated. This flag can be updated and read
    /// using relaxed semantics.
    pub compile_failed: AtomicBool,
    /// True if compilation was cancelled and worker threads should return. This
    /// flag can be updated and read using relaxed semantics.
    pub compile_cancelled: AtomicBool,
    pub compilation_unit_queues: CompilationUnitQueues,
    /// This mutex protects all information of this {CompilationStateImpl} which is
    /// being accessed concurrently.
    pub mutex: Mutex,
    /// The compile job handles, initialized right after construction of
    /// {CompilationStateImpl}.
    pub blocking_liftoff_compile_job: unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub nonblocking_compile_job: unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub compilation_id: i32,
    /// Features detected to be used in this module. Features can be detected
    /// as a module is being compiled.
    pub detected_features: AtomicWasmDetectedFeatures,
    //
    // Protected by {mutex}:
    /// Abstraction over the storage of the wire bytes. Held in a shared_ptr so
    /// that background compilation jobs can keep the storage alive while
    /// compiling.
    pub wire_bytes_storage: shared_ptr<WireBytesStorage>,
    // End of fields protected by {mutex}.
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PublishState {
    /// {mutex} protects all fields below.
    pub mutex: Mutex,
    pub publish_queue: vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>,
    /// Whether the {publish_queue} contains the end of a batch.
    pub queued_batch_finished: bool,
    pub publisher_running: bool,
}

impl rt::Destroy for PublishState {
    #[inline(always)]
    unsafe fn destroy(this: *mut PublishState) { PublishState::destroy(&*this) }
}

impl CompilationStateImpl {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.blocking_liftoff_compile_job.is_valid() {
            self.blocking_liftoff_compile_job.cancel_and_detach();
        }
        if self.nonblocking_compile_job.is_valid() {
            self.nonblocking_compile_job.cancel_and_detach();
        }
        rt::destroy_array(self.publish_state.p().cast::<PublishState>(), rt::len(self.publish_state.p()));
        self.compilation_progress.destroy();
        self.callbacks.destroy_2();
        self.callbacks_mutex.destroy();
        self.wire_bytes_storage.destroy();
        self.nonblocking_compile_job.destroy::<(), (), (), ()>();
        self.blocking_liftoff_compile_job.destroy::<(), (), (), ()>();
        self.mutex.destroy();
        self.compilation_unit_queues.destroy();
        self.native_module_weak.destroy();
    }

    #[inline]
    pub unsafe fn detected_features(&self) -> WasmDetectedFeatures {
        AtomicBaseFalse::<WasmDetectedFeatures, __cxx_atomic_base_impl<WasmDetectedFeatures>>::load(
            &self.detected_features,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn allow_another_top_tier_job(&self, func_index: u32) {
        self.compilation_unit_queues.allow_another_top_tier_job(func_index);
        // Reset the stored priority; otherwise triggers might be ignored if the
        // priority is not bumped to the next power of two.
        let feedback = self.native_module.module().type_feedback.p();
        let _mutex_guard = rt::scoped(MutexGuard::new(feedback.mutex.p()));
        feedback.feedback_for_function.index_copy(func_index.p()).m().tierup_priority = 0;
    }

    #[inline]
    pub unsafe fn allow_another_top_tier_job_for_all_functions(&self) {
        let module = self.native_module.module();
        let fn_start = module.num_imported_functions;
        let fn_end = fn_start.wrapping_add(module.num_declared_functions);
        let _mutex_guard = rt::scoped(MutexGuard::new(module.type_feedback.mutex.p()));
        let feedback_map = module.type_feedback.feedback_for_function.p();
        let mut i = fn_start;
        while i < fn_end {
            self.compilation_unit_queues.allow_another_top_tier_job(i);
            // Reset the stored priority; otherwise triggers might be ignored if the
            // priority is not bumped to the next power of two.
            let it = feedback_map.find_mut_3(i.p());
            if !eq(it, feedback_map.end_mut()) {
                it.m().second.tierup_priority = 0;
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn failed(&self) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.compile_failed, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set_wire_bytes_storage(&self, mut wire_bytes_storage: shared_ptr<WireBytesStorage>) {
        let _wire_bytes_storage = rt::guard(wire_bytes_storage.p());
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.wire_bytes_storage.assign_move(wire_bytes_storage.p());
    }

    #[inline]
    pub unsafe fn get_wire_bytes_storage(&self) -> shared_ptr<WireBytesStorage> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        // DCHECK_NOT_NULL(wire_bytes_storage);
        shared_ptr::new_copy(self.wire_bytes_storage)
    }

    #[inline]
    pub unsafe fn set_compilation_id(&self, compilation_id: i32) {
        rt::dcheck!(self.compilation_id == Self::INVALID_COMPILATION_ID);
        self.m().compilation_id = compilation_id;
    }

    /// The compilation id to identify trace events linked to this compilation.
    pub const INVALID_COMPILATION_ID: i32 = -1;
}

impl PublishState {
    #[inline]
    pub unsafe fn construct(&self) {
        self.mutex.construct();
        self.m().publish_queue = vector::<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>::new();
        self.m().queued_batch_finished = false;
        self.m().publisher_running = false;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.publish_queue.destroy_2();
        self.mutex.destroy();
    }
}

pub unsafe fn impl_mut(compilation_state: Ptr<CompilationState>) -> Ptr<CompilationStateImpl> {
    compilation_state.cast()
}

pub unsafe fn impl_(compilation_state: Ptr<CompilationState>) -> Ptr<CompilationStateImpl> { compilation_state.cast() }

impl BackgroundCompileScope {
    #[inline]
    // DCHECK(native_module);
    pub unsafe fn compilation_state(self) -> Ptr<CompilationStateImpl> {
        impl_mut(self.native_module.compilation_state())
    }
}

impl CompilationStateImpl {
    pub unsafe fn estimate_current_memory_consumption(&self) -> usize {
        let mut result: usize = size_of::<Self>();
        {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            result = result.wrapping_add(self.compilation_unit_queues.estimate_current_memory_consumption());
        }
        // To read the size of {callbacks} and {compilation_progress}, we'd
        // need to acquire the {callbacks_mutex}, which can cause deadlocks
        // when that mutex is already held elsewhere and another thread calls
        // into this function. So we rely on heuristics and informed guesses
        // instead: {compilation_progress} contains an entry for every declared
        // function in the module...
        result = result.wrapping_add(size_of::<u8>() * self.native_module.module().num_declared_functions as usize);
        // ...and there are typically no more than a handful of {callbacks}.
        // Concrete subclasses of CompilationEventCallback will be bigger, but we
        // can't know that here.
        result = result.wrapping_add(
            4 * size_of::<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>>()
                + 4 * size_of::<CompilationEventCallback>(),
        );
        if V8_FLAGS.trace_wasm_offheap_memory.to_value() {
            printf(c"CompilationStateImpl: %zu\n".p(), rt::va!(result));
        }
        result
    }
}

impl BackgroundCompileScope {
    pub unsafe fn cancelled(&self) -> bool {
        eq_value_ptrrtcvoid(self.native_module, Ptr::null())
            || impl_mut(self.native_module.compilation_state()).cancelled()
    }
}

impl CompilationState {
    //
    // PIMPL implementation of {CompilationState}.

    pub unsafe fn destroy(&self) { impl_mut(self.p()).destroy(); }

    pub unsafe fn init_compile_job(&self) { impl_mut(self.p()).init_compile_job(); }

    pub unsafe fn cancel_compilation(&self) {
        impl_mut(self.p()).cancel_compilation(CancellationPolicy::CancelUnconditionally);
    }

    pub unsafe fn cancel_initial_compilation(&self) {
        impl_mut(self.p()).cancel_compilation(CancellationPolicy::CancelInitialCompilation);
    }

    pub unsafe fn set_error(&self) { impl_mut(self.p()).set_error(); }

    pub unsafe fn set_wire_bytes_storage(&self, mut wire_bytes_storage: shared_ptr<WireBytesStorage>) {
        let _wire_bytes_storage = rt::guard(wire_bytes_storage.p());
        impl_mut(self.p()).set_wire_bytes_storage(shared_ptr::new_move(wire_bytes_storage.p()));
    }

    pub unsafe fn get_wire_bytes_storage(&self) -> shared_ptr<WireBytesStorage> {
        impl_(self.p()).get_wire_bytes_storage()
    }

    pub unsafe fn add_callback(
        &self,
        mut callback: unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>,
    ) {
        let _callback = rt::guard(callback.p());
        impl_mut(self.p()).add_callback(unique_ptr::new_move(callback.p()));
    }

    pub unsafe fn tier_up_all_functions(&self) { impl_mut(self.p()).tier_up_all_functions(); }

    /// By default, only one top-tier compilation task will be executed for each
    /// function. These functions allow resetting that counter, to be used when
    /// optimized code is intentionally thrown away and should be re-created.
    pub unsafe fn allow_another_top_tier_job(&self, func_index: u32) {
        impl_mut(self.p()).allow_another_top_tier_job(func_index);
    }

    pub unsafe fn allow_another_top_tier_job_for_all_functions(&self) {
        impl_mut(self.p()).allow_another_top_tier_job_for_all_functions();
    }

    pub unsafe fn initialize_after_deserialization(&self, lazy_functions: Vector<i32>, eager_functions: Vector<i32>) {
        impl_mut(self.p()).initialize_compilation_progress_after_deserialization(lazy_functions, eager_functions);
    }

    pub unsafe fn failed(&self) -> bool { impl_(self.p()).failed() }

    pub unsafe fn set_compilation_id(&self, compilation_id: i32) {
        impl_mut(self.p()).set_compilation_id(compilation_id);
    }

    pub unsafe fn estimate_current_memory_consumption(&self) -> usize {
        impl_(self.p()).estimate_current_memory_consumption()
    }

    pub unsafe fn publish_code(
        &self,
        ret: Ptr<vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>>,
        unpublished_code: Vector<UnpublishedWasmCode>,
    ) {
        impl_mut(self.p()).publish_code(ret, unpublished_code, true);
    }

    /// The CompilationState keeps a {std::weak_ptr} back to the {NativeModule}
    /// such that it can keep it alive (by regaining a {std::shared_ptr}) in
    /// certain scopes.
    pub unsafe fn make(
        native_module: Ptr<shared_ptr<NativeModule>>,
        detected_features: WasmDetectedFeatures,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let p = rt::operator_new(size_of::<CompilationStateImpl>()).cast::<CompilationStateImpl>();
        p.construct(native_module, detected_features);
        unique_ptr::with_ptr(p.cast())
    }

    pub unsafe fn detected_features(&self) -> WasmDetectedFeatures { impl_(self.p()).detected_features() }

    /// Update the set of detected features. Returns any features that were not
    /// detected previously.
    pub unsafe fn update_detected_features(&self, detected_features: WasmDetectedFeatures) -> WasmDetectedFeatures {
        impl_mut(self.p()).update_detected_features(detected_features)
    }
}

// End of PIMPL implementation of {CompilationState}.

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
    native_module: Ptr<NativeModule>,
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
        if V8_FLAGS.liftoff.to_value() { ExecutionTier::Liftoff } else { ExecutionTier::Turbofan };
    let eager_tier_up = !V8_FLAGS.wasm_dynamic_tiering.to_value() && V8_FLAGS.wasm_tier_up.to_value();
    let nonblocking_tier: ExecutionTier = if eager_tier_up { ExecutionTier::Turbofan } else { blocking_tier };
    ExecutionTierPair { blocking_tier, nonblocking_tier }
}

pub unsafe fn get_lazy_compilation_tiers(
    native_module: Ptr<NativeModule>,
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
    if native_module.enabled_features().has_compilation_hints() {
        let priority = native_module.module().get_compilation_priority(func_index);
        if priority.to_bool() {
            // DCHECK_LE(priority->optimization_priority, OPTIMIZATION_PRIORITY_EXECUTED_ONCE_SENTINEL);
            if priority.arrow_mut().optimization_priority == OPTIMIZATION_PRIORITY_EXECUTED_ONCE_SENTINEL {
                // In this case, the function is only executed once. We do not want to
                // tier it up to Turbofan.
                tiers.nonblocking_tier = ExecutionTier::None;
            }
        }
    }
    if V8_FLAGS.wasm_tier_up_filter.to_value() >= 0
        && func_index != V8_FLAGS.wasm_tier_up_filter.to_value() as u32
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
    pub native_module: Ptr<NativeModule>,
    pub blocking_liftoff_units: vector<WasmCompilationUnit, allocator<WasmCompilationUnit>>,
    pub nonblocking_units: vector<WasmCompilationUnit, allocator<WasmCompilationUnit>>,
}

impl CompilationUnitBuilder {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.nonblocking_units.destroy();
        self.blocking_liftoff_units.destroy();
    }

    #[inline]
    pub unsafe fn new(native_module: Ptr<NativeModule>) -> Self {
        Self { native_module, blocking_liftoff_units: vector::new(), nonblocking_units: vector::new() }
    }

    #[inline]
    pub unsafe fn add_blocking_liftoff_unit(&self, func_index: i32, tier: ExecutionTier, validation: Validation) {
        self.blocking_liftoff_units.emplace_back_ref_ref(func_index, tier, ForDebugging::NotForDebugging, validation);
    }

    #[inline]
    pub unsafe fn add_nonblocking_unit(&self, func_index: i32, tier: ExecutionTier, validation: Validation) {
        self.nonblocking_units.emplace_back_ref_ref(func_index, tier, ForDebugging::NotForDebugging, validation);
    }

    #[inline]
    pub unsafe fn commit(&self) {
        if self.blocking_liftoff_units.empty() && self.nonblocking_units.empty() {
            return;
        }
        self.compilation_state().commit_compilation_units(
            vector_of(self.blocking_liftoff_units.p()),
            vector_of(self.nonblocking_units.p()),
        );
        self.clear();
    }

    #[inline]
    pub unsafe fn clear(&self) {
        self.blocking_liftoff_units.clear();
        self.nonblocking_units.clear();
    }

    #[inline]
    pub unsafe fn compilation_state(&self) -> Ptr<CompilationStateImpl> {
        impl_mut(self.native_module.compilation_state())
    }
}

impl rt::Destroy for CompilationUnitBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompilationUnitBuilder) { CompilationUnitBuilder::destroy(&*this) }
}

pub unsafe fn validate_single_function(
    ret: Ptr<VoidResult>,
    zone: Ptr<Zone>,
    module: Ptr<WasmModule>,
    func_index: i32,
    code: Vector<u8>,
    enabled_features: WasmEnabledFeatures,
    detected_features: Ptr<WasmDetectedFeatures>,
) {
    let func = module.functions.index(func_index as usize);
    let body = FunctionBody::new(func.sig, func.code.offset(), code.begin(), code.end());
    validate_function_body(ret, zone, enabled_features, module, detected_features, body.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileLazyTimingScope {
    pub counters: Ptr<Counters>,
    pub timer: ElapsedTimer,
}

impl CompileLazyTimingScope {
    #[inline]
    pub unsafe fn new(counters: Ptr<Counters>) -> Self {
        let this = Self { counters, timer: ElapsedTimer::new() };
        this.timer.start();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        let elapsed = self.timer.elapsed();
        self.counters.wasm_lazy_compile_time().add_timed_sample(elapsed);
    }
}

rt::forward!(CompileLazyTimingScope as NewWithZone<Ptr<Counters>, false, (), (), (), false>: new(counters: Ptr<Counters>) -> Self = Self::new);

/// Triggered by the WasmCompileLazy builtin.
pub unsafe fn compile_lazy(isolate: Ptr<Isolate>, native_module: Ptr<NativeModule>, func_index: i32) {
    let mut counters = isolate.counters();
    // Put the timer scope around everything, including the {CodeSpaceWriteScope}
    // and its destruction, to measure complete overhead (apart from the runtime
    // function itself, which has constant overhead).
    rt::scoped!(OptionalCompileLazyTimingScope, lazy_compile_time_scope = OptionalCompileLazyTimingScope::new());
    if TimeTicks::is_high_resolution() {
        lazy_compile_time_scope.emplace_with_arg_2::<Ptr<Ptr<Counters>>, Ptr<Counters>>(counters.p());
    }
    // DCHECK(!native_module->lazy_compile_frozen());
    if FlagValues::TRACE_WASM_LAZY_COMPILATION.to_value() {
        printf(c"Compiling wasm-function#%d.\n".p(), rt::va!(func_index));
    }
    let compilation_state = impl_mut(native_module.compilation_state());
    let is_in_debug_state = native_module.is_in_debug_state();
    let tiers = get_lazy_compilation_tiers(native_module, func_index as u32, is_in_debug_state);
    rt::dcheck!(native_module.num_imported_functions() as i128 <= func_index as i128);
    rt::dcheck!((func_index as i128) < native_module.num_functions() as i128);
    let blocking_unit = WasmCompilationUnit::new(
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
        result = blocking_unit.execute_compilation(
            env.p(),
            rt::scoped(compilation_state.get_wire_bytes_storage()).0.get(),
            native_module.counter_updates(),
            detected_features.p()
        )
    );
    compilation_state.on_detected_features(detected_features);
    // The module was fully validated before starting its execution, so lazy
    // compilation cannot fail.
    check!(result.succeeded(), c"result.succeeded()");
    rt::object!(code_ref_scope = WasmCodeRefScope::construct());
    let mut code = native_module.publish_code(native_module.add_compiled_code(result));
    if code.is_null() {
        // Publishing only fails when well-known import assumptions in TurboFan code
        // were invalidated concurrently. Simply return; jumping to the jump table
        // slot will retry lazy compilation (unless another thread compiled the
        // function in the meantime).
        rt::dcheck!(matches!(result.result_tier, ExecutionTier::Turbofan));
        return;
    }
    rt::dcheck!(func_index == code.index());
    if native_module.log_code() {
        get_wasm_engine().log_code(vector_of_with_size(code.p(), 1));
        // Log the code immediately in the current isolate.
        get_wasm_engine().log_outstanding_codes_for_isolate(isolate);
    }
    counters.wasm_lazily_compiled_functions().increment(1);
    if V8_FLAGS.wasm_lazy_compilation.to_value() && (tiers.blocking_tier as i8) < tiers.nonblocking_tier as i8 {
        let nonblocking_unit = WasmCompilationUnit::new(
            func_index,
            tiers.nonblocking_tier,
            ForDebugging::NotForDebugging,
            ALREADY_VALIDATED,
        );
        compilation_state.commit_nonblocking_compilation_unit(nonblocking_unit);
    }
}

pub unsafe fn is_cross_instance_call(obj: TaggedObject, isolate: Ptr<Isolate>) -> bool {
    obj.eq(ReadOnlyRoots::from_isolate(isolate).wasm_cross_instance_call_symbol().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackMaker {
    pub isolate: Ptr<Isolate>,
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
    pub unsafe fn destroy(&self) { self.result.destroy(); }

    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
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
        UniqueArray::<CallSiteFeedback>::new_for_overwrite_call_site_feedback(this.result.p(), num_calls as usize);
        this.seen_calls = 0;
        this.num_imported_functions = trusted_instance_data.module().num_imported_functions as i32;
        this.func_index = func_index;
        this.cache_usage = 0;
        this.has_non_inlineable_targets = false;
        this.is_megamorphic = false;
        this
    }

    #[inline]
    pub unsafe fn add_call_ref_candidate(&self, funcref: Tagged<WasmFuncRef>, count: i32) {
        let internal_function = funcref.internal(IsolateForSandbox::from_isolate(self.isolate));
        // Discard cross-instance calls, as we can only inline same-instance code.
        if internal_function.implicit_arg().base.base.ne(self.instance_data.base.base) {
            self.m().has_non_inlineable_targets = true;
            return;
        }
        // Discard imports for now.
        if internal_function.function_index() < self.num_imported_functions {
            self.m().has_non_inlineable_targets = true;
            return;
        }
        self.add_call(internal_function.function_index(), count);
    }

    #[inline]
    pub unsafe fn add_call_indirect_candidate(&self, target_truncated_obj: TaggedObject, count: i32) {
        // Discard cross-instance calls, as we can only inline same-instance code.
        if is_cross_instance_call(target_truncated_obj, self.isolate) {
            self.m().has_non_inlineable_targets = true;
            return;
        }
        let target_truncated_smi = cast::<Smi, Object, _, TaggedSmi>(target_truncated_obj);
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
        let _cmp = untrusted_code_pointer < WasmCodePointer::INDEX_SPACE_SIZE;
        rt::check!(_cmp, v8_fatal, c"untrusted_code_pointer < WasmCodePointer::kIndexSpaceSize");
        let handle = WasmCodePointer::with_value(untrusted_code_pointer);
        let entry = get_process_wide_wasm_code_pointer_table().get_entrypoint_without_signature_check(handle);
        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        let code = self.instance_data.native_module().lookup(entry);
        if code.is_null() || code.is_anonymous() {
            // Was not in the main table (e.g., because it's an imported function).
            self.m().has_non_inlineable_targets = true;
            return;
        }
        rt::dcheck!(matches!(code.kind(), WasmCodeKind::WasmFunction));
        let func_idx = code.index() as u32;
        self.add_call(func_idx as i32, count);
    }

    #[inline]
    pub unsafe fn add_call(&self, target: i32, count: i32) {
        // If we add too many calls, treat it as megamorphic.
        if self.cache_usage as usize == self.targets_cache.size() || self.is_megamorphic {
            self.m().is_megamorphic = true;
            return;
        }
        // Keep the cache sorted (using insertion-sort), highest count first.
        let mut insertion_index: i32 = 0;
        while insertion_index < self.cache_usage && *self.counts_cache.index_mut(insertion_index as usize) >= count {
            insertion_index += 1;
        }
        let mut shifted_index = self.cache_usage.wrapping_sub(1);
        while shifted_index >= insertion_index {
            *self.targets_cache.index_mut(shifted_index.wrapping_add(1) as usize).m() =
                *self.targets_cache.index_mut(shifted_index as usize);
            *self.counts_cache.index_mut(shifted_index.wrapping_add(1) as usize).m() =
                *self.counts_cache.index_mut(shifted_index as usize);
            shifted_index = shifted_index.wrapping_sub(1);
        }
        *self.targets_cache.index_mut(insertion_index as usize).m() = target;
        *self.counts_cache.index_mut(insertion_index as usize).m() = count;
        self.m().cache_usage = self.cache_usage.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn has_target_cached(&self, target: i32) -> bool {
        let end = self.targets_cache.begin_mut().add(self.cache_usage as isize);
        // DCHECK_LE(end, targets_cache.end());
        !eq_wrap_iter(find_ptr_wrap_iter_4(self.targets_cache.begin_mut(), end, target), end)
    }

    #[inline]
    pub unsafe fn add_result(&self, feedback: Ptr<CallSiteFeedback>) {
        // DCHECK_LT(seen_calls, result.size());
        self.result.index_2(self.seen_calls as usize).assign(feedback);
        self.m().seen_calls = self.seen_calls.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn finalize_call(&self) {
        if self.is_megamorphic {
            if V8_FLAGS.trace_wasm_inlining.to_value() {
                printf(c"[function %d: call #%d: megamorphic]\n".p(), rt::va!(self.func_index, self.seen_calls));
            }
            rt::object!(t = CallSiteFeedback::create_megamorphic());
            self.add_result(t);
        } else if self.cache_usage == 0 {
            self.add_result(Ptr::to(&mut rt::scoped(CallSiteFeedback::new()).0));
        } else if self.cache_usage == 1 {
            if V8_FLAGS.trace_wasm_inlining.to_value() {
                printf(
                    c"[function %d: call #%d inlineable (monomorphic)]\n".p(),
                    rt::va!(self.func_index, self.seen_calls),
                );
            }
            self.add_result(Ptr::to(
                &mut rt::scoped(CallSiteFeedback::with_function_index(
                    *self.targets_cache.index_mut(0),
                    *self.counts_cache.index_mut(0),
                ))
                .0,
            ));
        } else {
            if V8_FLAGS.trace_wasm_inlining.to_value() {
                printf(
                    c"[function %d: call #%d inlineable (polymorphic %d)]\n".p(),
                    rt::va!(self.func_index, self.seen_calls, self.cache_usage),
                );
            }
            rt::dcheck!(self.cache_usage <= MAX_POLYMORPHISM);
            let polymorphic = rt::operator_new_array(rt::array_size::<PolymorphicCase>(self.cache_usage as usize, 0))
                .cast::<PolymorphicCase>();
            let mut i: i32 = 0;
            while i < self.cache_usage {
                polymorphic.offset(i as isize).m().function_index = *self.targets_cache.index_mut(i as usize);
                polymorphic.offset(i as isize).m().absolute_call_frequency = *self.counts_cache.index_mut(i as usize);
                i += 1;
            }
            self.add_result(Ptr::to(
                &mut rt::scoped(CallSiteFeedback::with_polymorphic_cases(polymorphic, self.cache_usage)).0,
            ));
        }
        self.result
            .index_2(self.seen_calls.wrapping_sub(1) as usize)
            .set_has_non_inlineable_targets(self.has_non_inlineable_targets);
        // TODO(mliedtke): Have a better representation that merges these properties
        // into one object.
        self.m().has_non_inlineable_targets = false;
        self.m().is_megamorphic = false;
        self.m().cache_usage = 0;
    }

    #[inline]
    pub unsafe fn set_has_non_inlineable_targets(&self) { self.m().has_non_inlineable_targets = true; }

    #[inline]
    pub unsafe fn set_megamorphic(&self) { self.m().is_megamorphic = true; }

    /// {get_result} can only be called on a r-value reference to make it more
    /// obvious at call sites that {this} should not be used after this operation.
    #[inline]
    pub unsafe fn get_result(&self, ret: Ptr<UniqueArray<CallSiteFeedback>>) { ret.construct(self.result.p()); }
}

impl rt::Destroy for FeedbackMaker {
    #[inline(always)]
    unsafe fn destroy(this: *mut FeedbackMaker) { FeedbackMaker::destroy(&*this) }
}

impl TransitiveTypeFeedbackProcessor {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, trusted_instance_data: Tagged<WasmTrustedInstanceData>) {
        _ = DisallowGarbageCollection::new();
        self.m().isolate = isolate;
        self.m().instance_data = trusted_instance_data;
        self.m().module = trusted_instance_data.module();
        self.m().mutex_guard = MutexGuard::new(self.module.type_feedback.mutex.p());
        self.m().feedback_for_function = self.module.type_feedback.feedback_for_function.p();
        self.queue.construct();
    }

    pub unsafe fn process_all(isolate: Ptr<Isolate>, trusted_instance_data: Tagged<WasmTrustedInstanceData>) {
        rt::object!(ttfp = Self::construct(isolate, trusted_instance_data));
        let module = trusted_instance_data.native_module().module();
        let mut func_index = module.num_imported_functions as i32;
        while func_index < module.functions.size() as i32 {
            ttfp.queue.insert_copy(func_index.p());
            func_index = func_index.wrapping_add(1);
        }
        ttfp.process_queue();
    }

    pub unsafe fn process_function(&self, func_index: i32) {
        let which_vector = declared_function_index(self.module, func_index);
        let maybe_feedback = self.instance_data.feedback_vectors().get(which_vector as u32);
        if !is_fixed_array(maybe_feedback) {
            return;
        }
        let feedback = cast::<FixedArray, Object, _, Tagged<FixedArray>>(maybe_feedback);
        let call_targets = Vector::from_span(
            self.module
                .type_feedback
                .feedback_for_function
                .index(Ptr::to(&mut (func_index as u32)))
                .call_targets
                .as_span(),
        );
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
        let checked_feedback_length = *Ptr::to(&mut feedback.ulength()).value_move();
        // The first slot is reserved for total invocation count.
        let _cmp = checked_feedback_length as usize
            == call_targets
                .size()
                .wrapping_mul(FeedbackConstants::SLOTS_PER_INSTRUCTION as usize)
                .wrapping_add(FeedbackConstants::HEADER_SLOTS as usize);
        rt::check!(_cmp, v8_fatal, c"checked_feedback_length == call_targets.size() * FeedbackConstants::kSlotsPerInstruction + FeedbackConstants::kHeaderSlots");
        rt::scoped!(
            FeedbackMaker,
            fm = FeedbackMaker::new(
                self.isolate,
                self.instance_data,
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
            let first_slot = feedback.get(i);
            let second_slot = feedback.get(i + 1);
            if sentinel_or_target != FunctionTypeFeedback::CALL_REF
                && sentinel_or_target != FunctionTypeFeedback::CALL_INDIRECT
            {
                // Direct call counts.
                let count = Smi::to_int(first_slot);
                rt::dcheck!(Smi::to_int(second_slot) == 0);
                // TODO(dlehmann): Currently, TurboFan assumes that we add feedback even
                // if the call count is zero. Once TurboFan is gone, revisit if we can
                // avoid this (similar to how we do for call_ref/call_indirect today).
                fm.add_call(sentinel_or_target as i32, count);
            } else if is_smi_object(second_slot) && Smi::to_int(second_slot) == 0 {
                // Uninitialized call_ref or call_indirect.
                rt::dcheck!(Smi::to_int(first_slot) == 0);
                if V8_FLAGS.trace_wasm_inlining.to_value() {
                    printf(
                        c"[function %d: call #%d: uninitialized]\n".p(),
                        rt::va!(
                            func_index,
                            i.wrapping_sub(FeedbackConstants::HEADER_SLOTS as u32)
                                / FeedbackConstants::SLOTS_PER_INSTRUCTION as u32
                        ),
                    );
                }
            } else if is_wasm_func_ref(first_slot) {
                // Monomorphic call_ref.
                rt::dcheck!(sentinel_or_target == FunctionTypeFeedback::CALL_REF);
                let count = Smi::to_int(second_slot);
                fm.add_call_ref_candidate(cast::<WasmFuncRef, Object, _, _>(first_slot), count);
            } else if is_smi_object(first_slot) || is_cross_instance_call(first_slot, self.isolate) {
                // Monomorphic call_indirect.
                rt::dcheck!(sentinel_or_target == FunctionTypeFeedback::CALL_INDIRECT);
                let count = Smi::to_int(second_slot);
                fm.add_call_indirect_candidate(first_slot, count);
            } else if is_fixed_array(first_slot) {
                // Polymorphic call_ref or call_indirect.
                let polymorphic = cast::<FixedArray, Object, _, Tagged<FixedArray>>(first_slot);
                rt::dcheck!(is_undefined_object(second_slot));
                let checked_polymorphic_length = *Ptr::to(&mut polymorphic.ulength()).value_move();
                let _cmp = cmp_le_impl_lhs_i32(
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
                        let target = cast::<WasmFuncRef, Object, _, Tagged<WasmFuncRef>>(polymorphic.get(j));
                        let count = Smi::to_int(polymorphic.get(j + 1));
                        fm.add_call_ref_candidate(target, count);
                        j = j.wrapping_add(FeedbackConstants::SLOTS_PER_INSTRUCTION as u32);
                    }
                } else {
                    rt::dcheck!(sentinel_or_target == FunctionTypeFeedback::CALL_INDIRECT);
                    let mut j: u32 = 0;
                    while j < checked_polymorphic_length {
                        let target = polymorphic.get(j);
                        let count = Smi::to_int(polymorphic.get(j + 1));
                        fm.add_call_indirect_candidate(target, count);
                        j = j.wrapping_add(FeedbackConstants::SLOTS_PER_INSTRUCTION as u32);
                    }
                }
            } else if first_slot.eq(ReadOnlyRoots::from_isolate(self.isolate).megamorphic_symbol().base.base.base) {
                rt::dcheck!(is_undefined_object(second_slot));
                fm.set_megamorphic();
            } else {
                unreachable!();
            }
            if V8_FLAGS.wasm_deopt.to_value()
                && first_slot.ne(ReadOnlyRoots::from_isolate(self.isolate).megamorphic_symbol().base.base.base)
            {
                // If we already had feedback for this call, also add the already existing
                // feedback to prevent deopt loops where two different instantiations
                // (which have their own on-heap feedback vector) to "flip-flop" between
                // their inlining decisions potentially causing deopt loops.
                let existing = self.feedback_for_function.index(Ptr::to(&mut (func_index as u32))).feedback_vector.p();
                let feedback_index = (i.wrapping_sub(FeedbackConstants::HEADER_SLOTS as u32)
                    / FeedbackConstants::SLOTS_PER_INSTRUCTION as u32) as usize;
                if feedback_index < existing.size() {
                    let old_feedback = existing.index_2(feedback_index);
                    if old_feedback.has_non_inlineable_targets() {
                        fm.set_has_non_inlineable_targets();
                    }
                    if old_feedback.is_megamorphic() {
                        fm.set_megamorphic();
                    }
                    let mut j: i32 = 0;
                    while j < old_feedback.num_cases() {
                        let old_target_function_index = old_feedback.function_index(j);
                        // If the new feedback already contains the target, we do not touch
                        // the call count.
                        if !fm.has_target_cached(old_target_function_index) {
                            fm.add_call(old_target_function_index, old_feedback.call_count(j));
                            // There shouldn't be any imported functions in there as they can't
                            // be inlined. If this DCHECK is invalidated,
                            // has_non_inlineable_targets would need to be updated here to
                            // reflect that.
                            // DCHECK_GE(static_cast<uint32_t>(old_target_function_index),
                            //     instance_data->module()->num_imported_functions);
                        }
                        j += 1;
                    }
                }
            }
            fm.finalize_call();
            i = i.wrapping_add(FeedbackConstants::SLOTS_PER_INSTRUCTION as u32);
        }
        rt::object!(UniqueArray<CallSiteFeedback>, mut result = fm.get_result());
        self.enqueue_callees(Vector::from_span(result.as_span()));
        // DCHECK_EQ(result.size(), feedback_for_function[func_index].call_targets.size());
        let result_2 = result.p();
        self.feedback_for_function.index(Ptr::to(&mut (func_index as u32))).feedback_vector.assign(result_2);
        self.feedback_for_function.index(Ptr::to(&mut (func_index as u32))).m().num_invocations =
            cast::<Smi, Object, _, TaggedSmi>(feedback.get(0)).value();
        self.feedback_for_function.index(Ptr::to(&mut (func_index as u32))).m().num_executed_bytes =
            self.feedback_for_function.index(Ptr::to(&mut (func_index as u32))).used_tiering_budget;
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn initial_tiering_budget(function: Ptr<WasmFunction>) -> u32 {
    // With a single worker thread there are at most two processors. Then the
    // program itself has to wait for some of the compilation, which only pays off
    // for functions that are very hot.
    if V8::get_current_platform().number_of_worker_threads() <= 1 {
        return V8_FLAGS.wasm_tiering_budget.to_value() as u32;
    }
    // Compiling a function takes about as long as its size demands. So a small
    // function pays off its compilation after less time than a large one.
    let code_size = WasmCodeManager::estimate_liftoff_code_size(function.code.length() as i32);
    code_size
        .wrapping_mul(V8_FLAGS.wasm_tiering_runs.value().max(1) as usize)
        .min(V8_FLAGS.wasm_tiering_budget.to_value() as usize) as u32
}

/// A function which uses up its budget again and again is either waiting for its
/// optimized code, or executes a loop which it entered before that code was
/// ready. Each time costs a runtime call, hence double the budget until this
/// limit. We cannot go further, because loops in Liftoff code only check for
/// interrupts when the budget is used up.
pub unsafe fn max_tiering_budget() -> u32 {
    16usize.wrapping_mul(V8_FLAGS.wasm_tiering_budget.to_value() as usize).min(MAX_INT as usize) as u32
}

/// The next budget of a function which has already used up {priority} times its
/// {initial_budget}, as a multiple of {initial_budget}. This is a power of two,
/// such that the priority reaches all powers of two (see {trigger_tier_up}).
pub unsafe fn tiering_budget_growth(initial_budget: u32, priority: i32) -> i32 {
    let growth = (priority.max(1) as u32).min(rt::div(max_tiering_budget(), initial_budget.max(1)).max(1));
    1i32.wrapping_shl(31u32.wrapping_sub(count_leading_zeros32(growth)))
}

pub unsafe fn trigger_tier_up(
    isolate: Ptr<Isolate>,
    trusted_instance_data: Tagged<WasmTrustedInstanceData>,
    func_index: i32,
) {
    let native_module = trusted_instance_data.native_module();
    let compilation_state = impl_mut(native_module.compilation_state());
    let tiering_unit =
        WasmCompilationUnit::new(func_index, ExecutionTier::Turbofan, ForDebugging::NotForDebugging, ALREADY_VALIDATED);
    let module = native_module.module();
    let priority: i32;
    {
        let _mutex_guard = rt::scoped(MutexGuard::new(module.type_feedback.mutex.p()));
        let array_index = declared_function_index(module, func_index);
        let initial_budget = initial_tiering_budget(module.functions.index(func_index as usize));
        let feedback = module.type_feedback.feedback_for_function.index(Ptr::to(&mut (func_index as u32)));
        // Count the budget which was just used up.
        let growth = tiering_budget_growth(initial_budget, feedback.tierup_priority);
        if feedback.tierup_priority <= MAX_INT.wrapping_sub(growth) {
            feedback.m().tierup_priority = feedback.tierup_priority.wrapping_add(growth);
        }
        feedback.m().used_tiering_budget =
            feedback.used_tiering_budget.wrapping_add((initial_budget as usize).wrapping_mul(growth as usize));
        priority = feedback.tierup_priority;
        trusted_instance_data.tiering_budget_array().offset(array_index as isize).store(
            initial_budget.wrapping_mul(tiering_budget_growth(initial_budget, priority) as u32),
            MEMORY_ORDER_RELAXED,
        );
    }
    // Only create a compilation unit if this is the first time we detect this
    // function as hot (priority == 1), or if the priority increased
    // significantly. The latter is assumed to be the case if the priority
    // increased at least to four, and is a power of two.
    if priority == 2 || !is_power_of_two_i32(priority) {
        return;
    }
    // Before adding the tier-up unit or increasing priority, process type
    // feedback for best code generation.
    if V8_FLAGS.wasm_inlining.to_value() {
        // TODO(jkummerow): we could have collisions here if different instances
        // of the same module have collected different feedback. If that ever
        // becomes a problem, figure out a solution.
        TransitiveTypeFeedbackProcessor::process(isolate, trusted_instance_data, func_index);
    }
    compilation_state.add_nonblocking_priority_compilation_unit(tiering_unit, priority as usize);
}

pub unsafe fn tier_up_now_for_testing(
    isolate: Ptr<Isolate>,
    trusted_instance_data: Tagged<WasmTrustedInstanceData>,
    func_index: i32,
) {
    let native_module = trusted_instance_data.native_module();
    if V8_FLAGS.wasm_inlining.to_value() {
        TransitiveTypeFeedbackProcessor::process(isolate, trusted_instance_data, func_index);
    }
    get_wasm_engine().compile_function(native_module, func_index as u32, ExecutionTier::Turbofan);
    check!(!native_module.compilation_state().failed(), c"!native_module->compilation_state()->failed()");
}

pub unsafe fn tier_up_all_for_testing(isolate: Ptr<Isolate>, trusted_instance_data: Tagged<WasmTrustedInstanceData>) {
    let native_module = trusted_instance_data.native_module();
    let mod_ = native_module.module();
    rt::object!(code_ref_scope = WasmCodeRefScope::construct());
    let start = mod_.num_imported_functions;
    let end = start.wrapping_add(mod_.num_declared_functions);
    for func_index in start..end {
        if !native_module.has_code_with_tier(func_index, ExecutionTier::Turbofan) {
            tier_up_now_for_testing(isolate, trusted_instance_data, func_index as i32);
        }
    }
}

pub unsafe fn initialize_compilation_for_testing(native_module: Ptr<NativeModule>) {
    impl_mut(native_module.compilation_state()).initialize_compilation_progress(Ptr::null());
}

/// Publish a set of detected features in a given isolate. If this is the initial
/// compilation, also the "kWasmModuleCompilation" use counter is incremented to
/// serve as a baseline for the other detected features.
pub unsafe fn publish_detected_features(
    detected_features: WasmDetectedFeatures,
    isolate: Ptr<Isolate>,
    is_initial_compilation: bool,
) {
    // Check that every staging or shipping feature has a use counter as that is
    // the main point of tracking used features.
    let check_use_counter = move |feat: WasmDetectedFeature| -> bool {
        // Some features intentionally do not have a use counter.
        for no_use_counter_feature in rt::values_in(INTENTIONALLY_NO_USE_COUNTER.p()) {
            if feat == no_use_counter_feature {
                return true;
            }
        }
        for at_2 in rt::each_in(USE_COUNTERS.p()) {
            let feature = at_2.first;
            if feat == feature {
                return true;
            }
        }
        false
    };
    rt::object!(SmallVector<UseCounterFeature, 26>, use_counter_features = <SmallVector<UseCounterFeature, 26>>::construct());
    if is_initial_compilation {
        // Always set the WasmModuleCompilation feature as a baseline for the other
        // features. Note that we also track instantiation, but the number of
        // compilations and instantiations are pretty unrelated.
        use_counter_features.push_back(UseCounterFeature::WasmModuleCompilation);
    }
    for at_3 in rt::each_in(USE_COUNTERS.p()) {
        let pair { first: wasm_feature, second: feature } = *at_3;
        if !detected_features.contains(wasm_feature) {
            continue;
        }
        use_counter_features.push_back(feature);
    }
    if use_counter_features.empty() {
        return;
    }
    isolate.count_usage_vector(
        vector_of::<_, UseCounterFeature, SmallVector<UseCounterFeature, 26>>(use_counter_features).to_vector(),
    );
    // Help differential fuzzers avoid detecting known/intentional platform-
    // specific differences.
    if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
        if detected_features.has_relaxed_simd() {
            printf(c"Warning: This run cannot be compared across architectures.\n".p(), rt::va!());
        }
    }
}

pub static USE_COUNTERS: rt::Const<[pair<WasmDetectedFeature, UseCounterFeature>; 25]> = rt::Const::new([
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::SharedMemory,
        second: UseCounterFeature::WasmSharedMemory,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::Reftypes,
        second: UseCounterFeature::WasmRefTypes,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::Simd,
        second: UseCounterFeature::WasmSimdOpcodes,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::Threads,
        second: UseCounterFeature::WasmThreadOpcodes,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::LegacyEh,
        second: UseCounterFeature::WasmExceptionHandling,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::Memory64,
        second: UseCounterFeature::WasmMemory64,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::MultiMemory,
        second: UseCounterFeature::WasmMultiMemory,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::Gc,
        second: UseCounterFeature::WasmGC,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::GcAllocation,
        second: UseCounterFeature::WasmGCAllocation,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::ImportedStrings,
        second: UseCounterFeature::WasmImportedStrings,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::ImportedStringsUtf8,
        second: UseCounterFeature::WasmImportedStringsUtf8,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::ReturnCall,
        second: UseCounterFeature::WasmReturnCall,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::ExtendedConst,
        second: UseCounterFeature::WasmExtendedConst,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::RelaxedSimd,
        second: UseCounterFeature::WasmRelaxedSimd,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::Exnref,
        second: UseCounterFeature::WasmExnRef,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::TypedFuncref,
        second: UseCounterFeature::WasmTypedFuncRef,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::Jspi,
        second: UseCounterFeature::WasmJavaScriptPromiseIntegration,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::BranchHinting,
        second: UseCounterFeature::WasmBranchHinting,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::MultiValue,
        second: UseCounterFeature::WasmMultiValue,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::BulkMemory,
        second: UseCounterFeature::WasmBulkMemory,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::MutableGlobals,
        second: UseCounterFeature::WasmMutableGlobals,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::NonTrappingFloatToInt,
        second: UseCounterFeature::WasmNonTrappingFloatToInt,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::SignExtensionOps,
        second: UseCounterFeature::WasmSignExtensionOps,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::CustomDescriptors,
        second: UseCounterFeature::WasmCustomDescriptors,
    },
    pair::<WasmDetectedFeature, UseCounterFeature> {
        first: WasmDetectedFeature::WideArithmetic,
        second: UseCounterFeature::WasmWideArithmetic,
    },
]);

/// Some features intentionally do not have a use counter.
pub static INTENTIONALLY_NO_USE_COUNTER: rt::Const<[WasmDetectedFeature; 2]> =
    rt::Const::new([WasmDetectedFeature::Stringref, WasmDetectedFeature::GrowableStacks]);

/// Returns the start offset of a given import, for use in error messages.
/// The module_name payload is preceded by an i32v giving its length. That i32v
/// is preceded by another i32v, which is either a type index (specifying the
/// type of the previous import) or the imports count (in case of the first
/// import). So we scan backwards as long as we find non-last LEB bytes there.
pub unsafe fn import_start_offset(wire_bytes: Vector<u8>, module_name_start: u32) -> u32 {
    rt::dcheck!(0 < module_name_start);
    let mut offset = module_name_start.wrapping_sub(1); // Last byte of the string length.
    // DCHECK_EQ(wire_bytes[offset] & 0x80, 0);
    while offset > 0 && (*wire_bytes.index((offset - 1) as usize) & 0x80) != 0 {
        offset -= 1;
    }
    offset
}

/// Validates the signatures of recognized compile-time imports, and stores
/// them on the {module}'s {well_known_imports} list.
pub unsafe fn validate_and_set_builtin_imports(
    ret: Ptr<WasmError>,
    module: Ptr<WasmModule>,
    wire_bytes: Vector<u8>,
    imports: Ptr<CompileTimeImports>,
    detected: Ptr<WasmDetectedFeatures>,
) {
    if imports.empty() {
        *ret.m() = WasmError::new();
        return;
    }
    rt::scoped!(vector<WellKnownImport, allocator<WellKnownImport>>, statuses = vector::<WellKnownImport, allocator<WellKnownImport>>::new());
    statuses.reserve(module.num_imported_functions as usize);
    let mut i: usize = 0;
    while i < module.import_table.size() {
        'next: {
            let import = module.import_table.index(i);
            // When magic string imports are requested, check that imports with the
            // string constant module name are globals of the right type.
            if imports.has_string_constants(span::from_value(
                wire_bytes.sub_vector(import.module_name.offset() as usize, import.module_name.end_offset() as usize),
            )) {
                if import.kind != EXTERNAL_GLOBAL
                    || !module.globals.index(import.index as usize).type_.is_reference_to(generic_kind::EXTERN)
                    || module.globals.index(import.index as usize).mutability != false
                {
                    rt::local!(
                        name = TruncatedUserString::construct_with_start(
                            wire_bytes.data().offset(import.field_name.offset() as isize),
                            import.field_name.length() as usize
                        )
                    );
                    *ret.m() = WasmError::with_offset_and_format(
                        import_start_offset(wire_bytes, import.module_name.offset()),
                        c"String constant import #%zu \"%.*s\" must be an immutable global subtyping externref".p(),
                        rt::va!(i, name.length(), name.start()),
                    );
                    return;
                }
            }
            // Check compile-time imported functions.
            if import.kind != EXTERNAL_FUNCTION && import.kind != EXTERNAL_EXACT_FUNCTION {
                break 'next;
            }
            let module_name =
                wire_bytes.sub_vector(import.module_name.offset() as usize, import.module_name.end_offset() as usize);
            let min_interesting_length: usize = 10;
            if module_name.size() < min_interesting_length
                || !module_name
                    .sub_vector(0, 5)
                    .eq_vector(static_one_byte_vector::<6>(Ptr::new(rt::literal(b"wasm:\0"))))
            {
                statuses.push_back_move(WellKnownImport::Uninstantiated);
                break 'next;
            }
            let collection = module_name.sub_vector_from(5);
            let mut status = WellKnownImport::Uninstantiated;
            let func = module.functions.index(import.index as usize);
            let sig = module.canonical_sig_id(func.sig_index);
            let field_name = import.field_name;
            let name = wire_bytes.sub_vector(field_name.offset() as usize, field_name.end_offset() as usize);
            // Not a loop; we just want to use `break` instead of very long else-if
            // cascades.
            'once: {
                if collection.eq_vector(static_one_byte_vector::<10>(Ptr::new(rt::literal(b"js-string\0"))))
                    && imports.contains(CompileTimeImport::JsString)
                {
                    if name.eq_vector(static_one_byte_vector::<5>(Ptr::new(rt::literal(b"cast\0")))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_E_R) {
                            status = WellKnownImport::StringCast;
                            detected.add_imported_strings();
                            break 'once;
                        } else if V8_FLAGS.wasm_shared.to_value() && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_T_S)
                        {
                            status = WellKnownImport::StringCastShared;
                            detected.add_imported_strings();
                            detected.add_shared();
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, import.module_name.offset());
                            *ret.m() = {
                                WasmError::with_offset_and_format(
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".p(),
                                    rt::va!(
                                        rt::scoped(string::with_first(
                                            collection.begin(),
                                            collection.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str(),
                                        rt::scoped(string::with_first(
                                            name.begin(),
                                            name.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str()
                                    ),
                                )
                            };
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<5>(Ptr::new(rt::literal(b"test\0")))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_R) {
                            status = WellKnownImport::StringTest;
                            detected.add_imported_strings();
                            break 'once;
                        } else if V8_FLAGS.wasm_shared.to_value() && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_S)
                        {
                            status = WellKnownImport::StringTestShared;
                            detected.add_imported_strings();
                            detected.add_shared();
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, import.module_name.offset());
                            *ret.m() = {
                                WasmError::with_offset_and_format(
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".p(),
                                    rt::va!(
                                        rt::scoped(string::with_first(
                                            collection.begin(),
                                            collection.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str(),
                                        rt::scoped(string::with_first(
                                            name.begin(),
                                            name.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str()
                                    ),
                                )
                            };
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<13>(Ptr::new(rt::literal(b"fromCharCode\0")))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_E_I) {
                            status = WellKnownImport::StringFromCharCode;
                            detected.add_imported_strings();
                            break 'once;
                        } else if V8_FLAGS.wasm_shared.to_value() && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_T_I)
                        {
                            status = WellKnownImport::StringFromCharCodeShared;
                            detected.add_imported_strings();
                            detected.add_shared();
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, import.module_name.offset());
                            *ret.m() = {
                                WasmError::with_offset_and_format(
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".p(),
                                    rt::va!(
                                        rt::scoped(string::with_first(
                                            collection.begin(),
                                            collection.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str(),
                                        rt::scoped(string::with_first(
                                            name.begin(),
                                            name.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str()
                                    ),
                                )
                            };
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<14>(Ptr::new(rt::literal(b"fromCodePoint\0")))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_E_I) {
                            status = WellKnownImport::StringFromCodePoint;
                            detected.add_imported_strings();
                            break 'once;
                        } else if V8_FLAGS.wasm_shared.to_value() && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_T_I)
                        {
                            status = WellKnownImport::StringFromCodePointShared;
                            detected.add_imported_strings();
                            detected.add_shared();
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, import.module_name.offset());
                            *ret.m() = {
                                WasmError::with_offset_and_format(
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".p(),
                                    rt::va!(
                                        rt::scoped(string::with_first(
                                            collection.begin(),
                                            collection.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str(),
                                        rt::scoped(string::with_first(
                                            name.begin(),
                                            name.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str()
                                    ),
                                )
                            };
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<11>(Ptr::new(rt::literal(b"charCodeAt\0")))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_RI) {
                            status = WellKnownImport::StringCharCodeAt;
                            detected.add_imported_strings();
                            break 'once;
                        } else if V8_FLAGS.wasm_shared.to_value()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_SI)
                        {
                            status = WellKnownImport::StringCharCodeAtShared;
                            detected.add_imported_strings();
                            detected.add_shared();
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, import.module_name.offset());
                            *ret.m() = {
                                WasmError::with_offset_and_format(
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".p(),
                                    rt::va!(
                                        rt::scoped(string::with_first(
                                            collection.begin(),
                                            collection.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str(),
                                        rt::scoped(string::with_first(
                                            name.begin(),
                                            name.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str()
                                    ),
                                )
                            };
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<12>(Ptr::new(rt::literal(b"codePointAt\0")))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_RI) {
                            status = WellKnownImport::StringCodePointAt;
                            detected.add_imported_strings();
                            break 'once;
                        } else if V8_FLAGS.wasm_shared.to_value()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_SI)
                        {
                            status = WellKnownImport::StringCodePointAtShared;
                            detected.add_imported_strings();
                            detected.add_shared();
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, import.module_name.offset());
                            *ret.m() = {
                                WasmError::with_offset_and_format(
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".p(),
                                    rt::va!(
                                        rt::scoped(string::with_first(
                                            collection.begin(),
                                            collection.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str(),
                                        rt::scoped(string::with_first(
                                            name.begin(),
                                            name.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str()
                                    ),
                                )
                            };
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<7>(Ptr::new(rt::literal(b"length\0")))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_R) {
                            status = WellKnownImport::StringLength;
                            detected.add_imported_strings();
                            break 'once;
                        } else if V8_FLAGS.wasm_shared.to_value() && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_S)
                        {
                            status = WellKnownImport::StringLengthShared;
                            detected.add_imported_strings();
                            detected.add_shared();
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, import.module_name.offset());
                            *ret.m() = {
                                WasmError::with_offset_and_format(
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".p(),
                                    rt::va!(
                                        rt::scoped(string::with_first(
                                            collection.begin(),
                                            collection.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str(),
                                        rt::scoped(string::with_first(
                                            name.begin(),
                                            name.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str()
                                    ),
                                )
                            };
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<7>(Ptr::new(rt::literal(b"concat\0")))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_E_RR) {
                            status = WellKnownImport::StringConcat;
                            detected.add_imported_strings();
                            break 'once;
                        } else if V8_FLAGS.wasm_shared.to_value()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_T_SS)
                        {
                            status = WellKnownImport::StringConcatShared;
                            detected.add_imported_strings();
                            detected.add_shared();
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, import.module_name.offset());
                            *ret.m() = {
                                WasmError::with_offset_and_format(
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".p(),
                                    rt::va!(
                                        rt::scoped(string::with_first(
                                            collection.begin(),
                                            collection.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str(),
                                        rt::scoped(string::with_first(
                                            name.begin(),
                                            name.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str()
                                    ),
                                )
                            };
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<10>(Ptr::new(rt::literal(b"substring\0")))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_E_RII) {
                            status = WellKnownImport::StringSubstring;
                            detected.add_imported_strings();
                            break 'once;
                        } else if V8_FLAGS.wasm_shared.to_value()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_T_SII)
                        {
                            status = WellKnownImport::StringSubstringShared;
                            detected.add_imported_strings();
                            detected.add_shared();
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, import.module_name.offset());
                            *ret.m() = {
                                WasmError::with_offset_and_format(
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".p(),
                                    rt::va!(
                                        rt::scoped(string::with_first(
                                            collection.begin(),
                                            collection.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str(),
                                        rt::scoped(string::with_first(
                                            name.begin(),
                                            name.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str()
                                    ),
                                )
                            };
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<7>(Ptr::new(rt::literal(b"equals\0")))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_RR) {
                            status = WellKnownImport::StringEquals;
                            detected.add_imported_strings();
                            break 'once;
                        } else if V8_FLAGS.wasm_shared.to_value()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_SS)
                        {
                            status = WellKnownImport::StringEqualsShared;
                            detected.add_imported_strings();
                            detected.add_shared();
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, import.module_name.offset());
                            *ret.m() = {
                                WasmError::with_offset_and_format(
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".p(),
                                    rt::va!(
                                        rt::scoped(string::with_first(
                                            collection.begin(),
                                            collection.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str(),
                                        rt::scoped(string::with_first(
                                            name.begin(),
                                            name.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str()
                                    ),
                                )
                            };
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<8>(Ptr::new(rt::literal(b"compare\0")))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_RR) {
                            status = WellKnownImport::StringCompare;
                            detected.add_imported_strings();
                            break 'once;
                        } else if V8_FLAGS.wasm_shared.to_value()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_SS)
                        {
                            status = WellKnownImport::StringCompareShared;
                            detected.add_imported_strings();
                            detected.add_shared();
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, import.module_name.offset());
                            *ret.m() = {
                                WasmError::with_offset_and_format(
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".p(),
                                    rt::va!(
                                        rt::scoped(string::with_first(
                                            collection.begin(),
                                            collection.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str(),
                                        rt::scoped(string::with_first(
                                            name.begin(),
                                            name.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str()
                                    ),
                                )
                            };
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<18>(Ptr::new(rt::literal(b"fromCharCodeArray\0")))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_E_A16II) {
                            status = WellKnownImport::StringFromWtf16Array;
                            detected.add_imported_strings();
                            break 'once;
                        } else if V8_FLAGS.wasm_shared.to_value()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_T_AS16II)
                        {
                            status = WellKnownImport::StringFromWtf16ArrayShared;
                            detected.add_imported_strings();
                            detected.add_shared();
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, import.module_name.offset());
                            *ret.m() = {
                                WasmError::with_offset_and_format(
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".p(),
                                    rt::va!(
                                        rt::scoped(string::with_first(
                                            collection.begin(),
                                            collection.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str(),
                                        rt::scoped(string::with_first(
                                            name.begin(),
                                            name.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str()
                                    ),
                                )
                            };
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<18>(Ptr::new(rt::literal(b"intoCharCodeArray\0")))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_RA16I) {
                            status = WellKnownImport::StringToWtf16Array;
                            detected.add_imported_strings();
                            break 'once;
                        } else if V8_FLAGS.wasm_shared.to_value()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_SAS16I)
                        {
                            status = WellKnownImport::StringToWtf16ArrayShared;
                            detected.add_imported_strings();
                            detected.add_shared();
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, import.module_name.offset());
                            *ret.m() = {
                                WasmError::with_offset_and_format(
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".p(),
                                    rt::va!(
                                        rt::scoped(string::with_first(
                                            collection.begin(),
                                            collection.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str(),
                                        rt::scoped(string::with_first(
                                            name.begin(),
                                            name.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str()
                                    ),
                                )
                            };
                            return;
                        }
                    }
                } else if collection.eq_vector(static_one_byte_vector::<13>(Ptr::new(rt::literal(b"text-encoder\0"))))
                    && imports.contains(CompileTimeImport::TextEncoder)
                {
                    if name.eq_vector(static_one_byte_vector::<20>(Ptr::new(rt::literal(b"measureStringAsUTF8\0")))) {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_R) {
                            status = WellKnownImport::StringMeasureUtf8;
                            detected.add_imported_strings_utf8();
                            break 'once;
                        } else if V8_FLAGS.wasm_shared.to_value() && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_S)
                        {
                            status = WellKnownImport::StringMeasureUtf8Shared;
                            detected.add_imported_strings_utf8();
                            detected.add_shared();
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, import.module_name.offset());
                            *ret.m() = {
                                WasmError::with_offset_and_format(
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".p(),
                                    rt::va!(
                                        rt::scoped(string::with_first(
                                            collection.begin(),
                                            collection.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str(),
                                        rt::scoped(string::with_first(
                                            name.begin(),
                                            name.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str()
                                    ),
                                )
                            };
                            return;
                        }
                    }
                    if name
                        .eq_vector(static_one_byte_vector::<26>(Ptr::new(rt::literal(b"encodeStringIntoUTF8Array\0"))))
                    {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_RA8I) {
                            status = WellKnownImport::StringIntoUtf8Array;
                            detected.add_imported_strings_utf8();
                            break 'once;
                        } else if V8_FLAGS.wasm_shared.to_value()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_I_SAS8I)
                        {
                            status = WellKnownImport::StringIntoUtf8ArrayShared;
                            detected.add_imported_strings_utf8();
                            detected.add_shared();
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, import.module_name.offset());
                            *ret.m() = {
                                WasmError::with_offset_and_format(
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".p(),
                                    rt::va!(
                                        rt::scoped(string::with_first(
                                            collection.begin(),
                                            collection.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str(),
                                        rt::scoped(string::with_first(
                                            name.begin(),
                                            name.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str()
                                    ),
                                )
                            };
                            return;
                        }
                    }
                    if name.eq_vector(static_one_byte_vector::<24>(Ptr::new(rt::literal(b"encodeStringToUTF8Array\0"))))
                    {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_N8_R) {
                            status = WellKnownImport::StringToUtf8Array;
                            detected.add_imported_strings_utf8();
                            break 'once;
                        } else if V8_FLAGS.wasm_shared.to_value()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_NS8_S)
                        {
                            status = WellKnownImport::StringToUtf8ArrayShared;
                            detected.add_imported_strings_utf8();
                            detected.add_shared();
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, import.module_name.offset());
                            *ret.m() = {
                                WasmError::with_offset_and_format(
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".p(),
                                    rt::va!(
                                        rt::scoped(string::with_first(
                                            collection.begin(),
                                            collection.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str(),
                                        rt::scoped(string::with_first(
                                            name.begin(),
                                            name.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str()
                                    ),
                                )
                            };
                            return;
                        }
                    }
                } else if collection.eq_vector(static_one_byte_vector::<13>(Ptr::new(rt::literal(b"text-decoder\0"))))
                    && imports.contains(CompileTimeImport::TextDecoder)
                {
                    if name
                        .eq_vector(static_one_byte_vector::<26>(Ptr::new(rt::literal(b"decodeStringFromUTF8Array\0"))))
                    {
                        if sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_E_A8II) {
                            status = WellKnownImport::StringFromUtf8Array;
                            detected.add_imported_strings_utf8();
                            break 'once;
                        } else if V8_FLAGS.wasm_shared.to_value()
                            && sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_T_AS8II)
                        {
                            status = WellKnownImport::StringFromUtf8ArrayShared;
                            detected.add_imported_strings_utf8();
                            detected.add_shared();
                            break 'once;
                        } else {
                            let error_offset = import_start_offset(wire_bytes, import.module_name.offset());
                            *ret.m() = {
                                WasmError::with_offset_and_format(
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".p(),
                                    rt::va!(
                                        rt::scoped(string::with_first(
                                            collection.begin(),
                                            collection.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str(),
                                        rt::scoped(string::with_first(
                                            name.begin(),
                                            name.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str()
                                    ),
                                )
                            };
                            return;
                        }
                    }
                } else if collection.eq_vector(static_one_byte_vector::<14>(Ptr::new(rt::literal(b"js-prototypes\0"))))
                    && imports.contains(CompileTimeImport::JsPrototypes)
                {
                    if name.eq_vector(static_one_byte_vector::<13>(Ptr::new(rt::literal(b"configureAll\0")))) {
                        if !sig.eq(TypeCanonicalizer::PREDEFINED_SIG_INDEX_CONFIGURE_ALL) {
                            let error_offset = import_start_offset(wire_bytes, import.module_name.offset());
                            *ret.m() = {
                                WasmError::with_offset_and_format(
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".p(),
                                    rt::va!(
                                        rt::scoped(string::with_first(
                                            collection.begin(),
                                            collection.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str(),
                                        rt::scoped(string::with_first(
                                            name.begin(),
                                            name.end(),
                                            rt::zeroed!(allocator<i8>)
                                        ))
                                        .0
                                        .c_str()
                                    ),
                                )
                            };
                            return;
                        }
                        status = WellKnownImport::ConfigureAllPrototypes;
                        detected.add_custom_descriptors();
                        break 'once;
                    }
                }
            }
            statuses.push_back_copy(status);
        }
        i += 1;
    }
    // We're operating on a fresh WasmModule instance here, so we don't need to
    // check for incompatibilities with previously seen imports.
    // DCHECK_EQ(module->num_imported_functions, statuses.size());
    // The "Initialize" call is currently only safe when the decoder has allocated
    // storage, which it allocates when there is an imports section.
    if module.num_imported_functions != 0 {
        module.type_feedback.well_known_imports.initialize_well_known_import(vector_of(statuses.p()).to_vector());
    }
    *ret.m() = WasmError::new();
}

#[repr(i8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompilationExecutionResult {
    NoMoreUnits,
    Yield,
}

pub unsafe fn get_compilation_event_name(unit: WasmCompilationUnit, env: Ptr<CompilationEnv>) -> Ptr<i8> {
    let tier = unit.tier();
    if matches!(tier, ExecutionTier::Liftoff) {
        return c"wasm.BaselineCompilation".p();
    }
    if matches!(tier, ExecutionTier::Turbofan) {
        return c"wasm.TopTierCompilation".p();
    }
    if unit.func_index() < env.module.num_imported_functions as i32 {
        return c"wasm.WasmToJSWrapperCompilation".p();
    }
    c"wasm.OtherCompilation".p()
}

pub const MAIN_TASK_ID: u8 = 0;

#[cfg(not(feature = "libv8.so"))]
/// Run by the {BackgroundCompileJob} (on any thread).
pub unsafe fn execute_compilation_units(
    mut native_module: weak_ptr<NativeModule>,
    delegate: Ptr<JobDelegate>,
    phase: CompilationPhase,
) -> CompilationExecutionResult {
    let _native_module = rt::guard(native_module.p());
    // Compilation must be disabled in jitless mode.
    check!(!FlagValues::WASM_JITLESS.to_value(), c"!v8_flags.wasm_jitless");
    // These fields are initialized in a {BackgroundCompileScope} before
    // starting compilation.
    rt::scoped!(OptionalCompilationEnv, env = OptionalCompilationEnv::new());
    rt::scoped!(shared_ptr<WireBytesStorage>, wire_bytes = <shared_ptr<WireBytesStorage>>::new());
    rt::scoped!(shared_ptr<WasmModule>, module = <shared_ptr<WasmModule>>::new());
    // Task 0 is any main thread (there might be multiple from multiple isolates),
    // worker threads start at 1 (thus the "+ 1").
    const { assert!(MAIN_TASK_ID as i32 == 0) };
    let task_id: i32 =
        if !delegate.is_null() { (delegate.get_task_id() as i32).wrapping_add(1) } else { MAIN_TASK_ID as i32 };
    rt::dcheck!(0 <= task_id);
    // Collect histogram samples per compilation thread and merge into the
    // NativeModule on publication of the generated code. We can't directly use
    // the field of the NativeModule as that could die while we compile.
    rt::object!(counter_updates = DelayedCounterUpdates::construct());
    let mut global_detected_features = WasmDetectedFeatures::new();
    // Preparation (synchronized): Initialize the fields above and get the first
    // compilation unit.
    let queue: Ptr<CompilationUnitQueuesQueue>;
    let mut unit: optional_3<WasmCompilationUnit>;
    {
        rt::scoped!(
            BackgroundCompileScope,
            compile_scope = BackgroundCompileScope::new(weak_ptr::new_copy(native_module))
        );
        if compile_scope.cancelled() {
            return CompilationExecutionResult::Yield;
        }
        env.emplace_with_arg::<CompilationEnv, CompilationEnv, ()>(Ptr::to(
            &mut rt::scoped(CompilationEnv::for_module(compile_scope.native_module())).0,
        ));
        wire_bytes.assign_move(Ptr::to(&mut rt::scoped(compile_scope.compilation_state().get_wire_bytes_storage()).0));
        module.assign_move(Ptr::to(&mut rt::scoped(compile_scope.native_module().shared_module()).0));
        queue = compile_scope.compilation_state().get_queue_for_compile_task(task_id);
        unit = compile_scope.compilation_state().get_next_compilation_unit(queue, phase);
        if !unit.to_bool() {
            return CompilationExecutionResult::NoMoreUnits;
        }
    }
    if FlagValues::TRACE_WASM_COMPILER.to_value() {
        printf(c"ExecuteCompilationUnits (task id %d)\n".p(), rt::va!(task_id));
    }
    rt::scoped!(vector<WasmCompilationResult, allocator<WasmCompilationResult>>, results_to_publish = vector::<WasmCompilationResult, allocator<WasmCompilationResult>>::new());
    // The number of units in the current batch which were published before its
    // end, see {hot_function_finished} below.
    let mut num_published_early: usize = 0;
    loop {
        let current_tier = unit.arrow_mut().tier();
        get_compilation_event_name(*unit.value_mut(), env.value_mut());
        while unit.arrow_mut().tier() == current_tier {
            // Track detected features on a per-function basis before collecting them
            // into {global_detected_features}.
            let mut per_function_detected_features = WasmDetectedFeatures::new();
            // (asynchronous): Execute the compilation.
            rt::object!(
                WasmCompilationResult,
                result = unit.arrow_mut().execute_compilation(
                    env.value_mut(),
                    wire_bytes.get(),
                    counter_updates,
                    per_function_detected_features.p()
                )
            );
            global_detected_features.add_2(per_function_detected_features.base);
            let compilation_succeeded = result.succeeded();
            let result_tier = result.result_tier;
            // We don't eagerly compile import wrappers any more.
            // DCHECK_GE(unit->func_index(), env->module->num_imported_functions);
            results_to_publish.emplace_back_with_arg_2::<WasmCompilationResult, WasmCompilationResult>(result);
            let yield_ = !delegate.is_null() && delegate.should_yield();
            // (synchronized): Publish the compilation result and get the next unit.
            rt::scoped!(
                BackgroundCompileScope,
                compile_scope = BackgroundCompileScope::new(weak_ptr::new_copy(native_module))
            );
            if compile_scope.cancelled() {
                return CompilationExecutionResult::Yield;
            }
            if !compilation_succeeded {
                compile_scope.compilation_state().set_error();
                return CompilationExecutionResult::NoMoreUnits;
            }
            if matches!(unit.arrow_mut().for_debugging(), ForDebugging::NotForDebugging) && result_tier != current_tier
            {
                compile_scope.native_module().add_liftoff_bailout();
            }
            // Yield or get next unit.
            if yield_
                || !({
                    unit = compile_scope.compilation_state().get_next_compilation_unit(queue, phase);
                    unit.p()
                })
                .to_bool()
            {
                rt::object!(vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>, unpublished_code = compile_scope.native_module().add_compiled_code_vector(vector_of(results_to_publish.p())));
                compile_scope.native_module().counter_updates().add_all(counter_updates);
                // DCHECK_EQ(0, counter_updates.NumOutstandingUpdates());
                results_to_publish.clear_2();
                // Flush detected features before publishing code, which may trigger
                // {FinishedBlockingCompilation} and publish detected features.
                compile_scope.compilation_state().on_detected_features(global_detected_features);
                compile_scope.compilation_state().schedule_publish_compilation_results(
                    Ptr::to(&mut rt::scoped(vector::new_move(unpublished_code)).0),
                    phase,
                    /* batch_finished= */ true,
                );
                return if yield_ {
                    CompilationExecutionResult::Yield
                } else {
                    CompilationExecutionResult::NoMoreUnits
                };
            }
            // Publish after finishing a certain amount of units, to avoid
            // contention when all threads publish at the end.
            let batch_full = queue.should_publish(num_published_early.wrapping_add(results_to_publish.size()) as i32);
            // Also publish each time the compilation tier changes from Liftoff to
            // TurboFan, such that we immediately publish the baseline compilation
            // results to start execution, and do not wait for a batch to fill up.
            let liftoff_finished =
                unit.arrow_mut().tier() != current_tier && matches!(unit.arrow_mut().tier(), ExecutionTier::Turbofan);
            // With dynamic tiering, TurboFan compiles functions which are hot right
            // now, and their slower Liftoff code runs until the new code is
            // published. Hence do not make them wait for other units. There is no
            // contention, because compiling a function takes much longer than
            // publishing it.
            let hot_function_finished =
                V8_FLAGS.wasm_dynamic_tiering.to_value() && matches!(current_tier, ExecutionTier::Turbofan);
            let batch_finished = batch_full || liftoff_finished;
            if batch_finished || hot_function_finished {
                num_published_early =
                    if batch_finished { 0 } else { num_published_early.wrapping_add(results_to_publish.size()) };
                rt::object!(vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>, unpublished_code = compile_scope.native_module().add_compiled_code_vector(vector_of(results_to_publish.p())));
                results_to_publish.clear_2();
                // Flush detected features before publishing code, which may trigger
                // {FinishedBlockingCompilation} and publish detected features.
                compile_scope.compilation_state().on_detected_features(global_detected_features);
                global_detected_features = WasmDetectedFeatures::new();
                compile_scope.compilation_state().schedule_publish_compilation_results(
                    Ptr::to(&mut rt::scoped(vector::new_move(unpublished_code)).0),
                    phase,
                    batch_finished,
                );
            }
        }
    }
}

pub unsafe fn initialize_compilation(
    native_module: Ptr<NativeModule>,
    pgo_info: Ptr<ProfileInformation>,
) -> unique_ptr<CompilationUnitBuilder, default_delete<CompilationUnitBuilder>> {
    let compilation_state = impl_mut(native_module.compilation_state());
    let mut builder = make_unique::<_, unique_ptr<CompilationUnitBuilder, default_delete<CompilationUnitBuilder>>>(
        CompilationUnitBuilder::new(native_module),
    );
    let _builder = rt::guard(builder.p());
    compilation_state.initialize_compilation_progress(pgo_info);
    core::mem::forget(_builder);
    builder
}

pub unsafe fn validate_functions(ret: Ptr<WasmError>, native_module: Ptr<NativeModule>) {
    let mut detected_features = WasmDetectedFeatures::new();
    module_decoder::validate_functions(
        ret,
        native_module.module(),
        native_module.enabled_features(),
        native_module.wire_bytes(),
        detected_features.p(),
    );
    let _result = rt::guard(ret);
    if !ret.has_error() {
        // This function is called before the NativeModule is finished; all detected
        // features will be published afterwards anyway, so ignore the return value
        // here.
        use_!(Use::new(Ptr::to(&mut native_module.compilation_state().update_detected_features(detected_features))));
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

rt::derives!(BackgroundCompileJob, base: JobTask);

impl BackgroundCompileJob {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<BackgroundCompileJobVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.engine_barrier.destroy();
        self.native_module.destroy();
        JobTask::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        mut native_module: weak_ptr<NativeModule>,
        phase: CompilationPhase,
        isolate_group: Ptr<IsolateGroup>,
    ) -> Self {
        let _native_module = rt::guard(native_module.p());
        let mut this = Self {
            base: JobTask::new(),
            native_module: weak_ptr::new_move(native_module.p()),
            engine_barrier: get_wasm_engine().get_barrier_for_background_compile(),
            phase,
        };
        this.vptr = Ptr::new(rt::table!(BACKGROUND_COMPILE_JOB_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        rt::object!(OperationsBarrierToken, engine_scope = self.engine_barrier.try_lock());
        if !engine_scope.to_bool() {
            return;
        }
        execute_compilation_units(weak_ptr::new_copy(self.native_module), delegate, self.phase);
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        rt::scoped!(
            BackgroundCompileScope,
            compile_scope = BackgroundCompileScope::new(weak_ptr::new_copy(self.native_module))
        );
        if compile_scope.cancelled() {
            return 0;
        }
        let flag_limit = V8_FLAGS.wasm_num_compilation_tasks.value().max(1) as usize;
        // num_outstanding_compilations() does not reflect the units that running
        // workers are processing, thus add the current worker count to that number.
        flag_limit
            .min(worker_count.wrapping_add(compile_scope.compilation_state().num_outstanding_compilations(self.phase)))
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileJobVtable {
    pub destroy: unsafe fn(*mut BackgroundCompileJob),
    pub delete: unsafe fn(*mut BackgroundCompileJob),
    pub run: unsafe fn(*mut BackgroundCompileJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const BackgroundCompileJob, usize) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static BACKGROUND_COMPILE_JOB_VTABLE: rt::Const<(rt::VTable<BackgroundCompileJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BackgroundCompileJobVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
            get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
        },
    },));

pub unsafe fn get_or_compile_new_native_module(
    isolate: Ptr<Isolate>,
    enabled_features: WasmEnabledFeatures,
    detected_features: WasmDetectedFeatures,
    compile_imports: Ptr<CompileTimeImports>,
    thrower: Ptr<ErrorThrower>,
    mut module: shared_ptr<WasmModule>,
    wire_bytes: Ptr<UniqueArray<u8>>,
    compilation_id: i32,
    context_id: RecorderContextId,
    pgo_info: Ptr<ProfileInformation>,
) -> shared_ptr<NativeModule> {
    let _module = rt::guard(module.p());
    let mut start_time = TimeTicks::new();
    if TimeTicks::is_high_resolution() {
        start_time = TimeTicks::now();
    }
    let mut native_module = get_wasm_engine().maybe_get_native_module(
        Vector::from_span(wire_bytes.as_span()),
        enabled_features,
        compile_imports,
    );
    let _native_module = rt::guard(native_module.p());
    if native_module.to_bool() {
        get_wasm_engine().use_native_module_in_isolate(native_module.get(), isolate);
        let mut compile_event = WasmModuleCompiled {
            async_: false,
            streamed: false,
            cached: true,
            deserialized: false,
            lazy: V8_FLAGS.wasm_lazy_compilation.to_value(),
            success: true,
            code_size_in_bytes: native_module.generated_code_size(),
            liftoff_bailout_count: native_module.liftoff_bailout_count(),
            wall_clock_duration_in_us: -1,
        };
        if !start_time.is_null() {
            let duration = TimeTicks::now().sub(start_time);
            compile_event.wall_clock_duration_in_us = duration.in_microseconds();
        }
        isolate.metrics_recorder().delay_main_thread_event(compile_event.p(), context_id);
        core::mem::forget(_native_module);
        return native_module;
    }
    // Otherwise compile a new NativeModule.
    let code_size_estimate = WasmCodeManager::estimate_native_module_code_size(module.get());
    {
        rt::temp!(t, CompileTimeImports);
        rt::scoped!(
            shared_ptr<NativeModule>,
            t_2 = get_wasm_engine().new_native_module(
                isolate,
                enabled_features,
                detected_features,
                {
                    t.p().construct_move(compile_imports);
                    t.live()
                },
                shared_ptr::new_copy(module),
                code_size_estimate
            )
        );
        native_module.assign_move(t_2.p());
    }
    {
        rt::temp!(t, UniqueArray<u8>);
        native_module.set_wire_bytes({
            t.p().construct(wire_bytes);
            t.live()
        });
    }
    native_module.compilation_state().set_compilation_id(compilation_id);
    if !FlagValues::WASM_JITLESS.to_value() {
        let compilation_state = impl_mut(native_module.compilation_state());
        rt::scoped!(unique_ptr<CompilationUnitBuilder, default_delete<CompilationUnitBuilder>>, builder = initialize_compilation(native_module.get(), pgo_info));
        compilation_state.initialize_compilation_units(unique_ptr::new_move(builder.p()));
        compilation_state.wait_for_blocking_compile_job();
    }
    let failed = thrower.error();
    // Finally, put the new module in the cache; this can return the passed
    // NativeModule pointer, or another one (for a previously cached module).
    native_module.assign_move(Ptr::to(
        &mut rt::scoped(get_wasm_engine().update_native_module_cache(
            failed,
            shared_ptr::new_move(native_module.p()),
            isolate,
        ))
        .0,
    ));
    let mut compile_event = WasmModuleCompiled {
        async_: false,
        streamed: false,
        cached: false,
        deserialized: false,
        lazy: V8_FLAGS.wasm_lazy_compilation.to_value(),
        success: !failed,
        code_size_in_bytes: native_module.generated_code_size(),
        liftoff_bailout_count: native_module.liftoff_bailout_count(),
        wall_clock_duration_in_us: -1,
    };
    if !start_time.is_null() {
        let duration = TimeTicks::now().sub(start_time);
        isolate.counters().wasm_compile_wasm_module_time().add_timed_sample(duration);
        compile_event.wall_clock_duration_in_us = duration.in_microseconds();
    }
    isolate.metrics_recorder().delay_main_thread_event(compile_event.p(), context_id);
    if failed {
        native_module.assign_move(Ptr::to(&mut rt::scoped(<shared_ptr<NativeModule>>::new()).0));
    }
    core::mem::forget(_native_module);
    native_module
}

pub unsafe fn compile_to_native_module(
    isolate: Ptr<Isolate>,
    enabled_features: WasmEnabledFeatures,
    detected_features: WasmDetectedFeatures,
    compile_imports: Ptr<CompileTimeImports>,
    thrower: Ptr<ErrorThrower>,
    mut module: shared_ptr<WasmModule>,
    wire_bytes: Ptr<UniqueArray<u8>>,
    compilation_id: i32,
    context_id: RecorderContextId,
    pgo_info: Ptr<ProfileInformation>,
) -> shared_ptr<NativeModule> {
    let _module = rt::guard(module.p());
    rt::scoped!(
        shared_ptr<NativeModule>,
        native_module = {
            rt::object!(t = CompileTimeImports::construct_move(compile_imports));
            let a = shared_ptr::new_copy(module);
            rt::object!(t_2 = UniqueArray::<u8>::construct(wire_bytes));
            get_or_compile_new_native_module(
                isolate,
                enabled_features,
                detected_features,
                t,
                thrower,
                a,
                t_2,
                compilation_id,
                context_id,
                pgo_info,
            )
        }
    );
    if !native_module.to_bool() {
        return shared_ptr::new();
    }
    // Ensure that the code objects are logged before returning.
    get_wasm_engine().log_outstanding_codes_for_isolate(isolate);
    // Now publish all detected features of this module in the current isolate.
    publish_detected_features(native_module.compilation_state().detected_features(), isolate, true);
    shared_ptr::new_move(native_module.p())
}

/// A closure to run a compilation step (either as foreground or background
/// task) and schedule the next step(s), if any.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileStep {
    pub vptr: Ptr<rt::Table>,
}

impl CompileStep {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(COMPILE_STEP_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CompileStepVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn run(&self, job: Ptr<AsyncCompileJob>, on_foreground: bool) {
        if on_foreground {
            let _scope = rt::scoped(HandleScope::new(job.isolate_specific_info.isolate));
            rt::object!(
                saved_context = SaveAndSwitchContext::construct(
                    job.isolate_specific_info.isolate,
                    Tagged::from_tagged(job.isolate_specific_info.native_context.deref())
                )
            );
            self.dyn_run_in_foreground(job);
        } else {
            self.dyn_run_in_background(job);
        }
    }

    #[inline(always)]
    pub unsafe fn dyn_run_in_foreground(&self, p1: Ptr<AsyncCompileJob>) {
        ((*self.p().cast::<Ptr<CompileStepVtable>>()).run_in_foreground)(self.p().raw(), p1.raw())
    }

    #[inline]
    pub unsafe fn run_in_foreground(&self, p1: Ptr<AsyncCompileJob>) { unreachable!() }

    #[inline(always)]
    pub unsafe fn dyn_run_in_background(&self, p1: Ptr<AsyncCompileJob>) {
        ((*self.p().cast::<Ptr<CompileStepVtable>>()).run_in_background)(self.p().raw(), p1.raw())
    }

    #[inline]
    pub unsafe fn run_in_background(&self, p1: Ptr<AsyncCompileJob>) { unreachable!() }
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
    type_info: ptr::null(),
    slots: CompileStepVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_in_foreground: |p0, p1| unsafe { (*p0).run_in_foreground(Ptr::new(p1)) },
        run_in_background: |p0, p1| unsafe { (*p0).run_in_background(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJobCompileTask {
    pub base: CancelableTask,
    /// {job} will be cleared to cancel a pending task.
    pub job: Ptr<AsyncCompileJob>,
    pub on_foreground: bool,
}

rt::derives!(AsyncCompileJobCompileTask, base: CancelableTask);

impl AsyncCompileJobCompileTask {
    #[inline]
    pub unsafe fn construct(&self, job: Ptr<AsyncCompileJob>, on_foreground: bool) {
        CancelableTask::construct_from_cancelable_task_manager(
            self,
            if on_foreground {
                job.isolate_specific_info.isolate.cancelable_task_manager()
            } else {
                job.background_task_manager.p()
            },
        );
        self.m().vptr = Ptr::new(rt::table!(ASYNC_COMPILE_JOB_COMPILE_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(ASYNC_COMPILE_JOB_COMPILE_TASK_VTABLE, 1));
        self.m().job = job;
        self.m().on_foreground = on_foreground;
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AsyncCompileJobCompileTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(ASYNC_COMPILE_JOB_COMPILE_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(ASYNC_COMPILE_JOB_COMPILE_TASK_VTABLE, 1));
        if !self.job.is_null() && self.on_foreground {
            self.reset_pending_foreground_task();
        }
        CancelableTask::destroy(self);
    }

    #[inline]
    pub unsafe fn run_internal(&self) {
        if self.job.is_null() {
            return;
        }
        if self.on_foreground {
            self.reset_pending_foreground_task();
        }
        self.job.step.run(self.job, self.on_foreground);
        // After execution, reset {job} such that we don't try to reset the pending
        // foreground task when the task is deleted.
        self.m().job = Ptr::null();
    }

    #[inline]
    pub unsafe fn cancel(&self) {
        rt::dcheck!(!self.job.is_null());
        self.m().job = Ptr::null();
    }

    #[inline]
    pub unsafe fn reset_pending_foreground_task(&self) {
        rt::dcheck!(self.p() == self.job.pending_foreground_task);
        self.job.m().pending_foreground_task = Ptr::null();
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

#[cfg(not(feature = "libv8.so"))]
pub static ASYNC_COMPILE_JOB_COMPILE_TASK_VTABLE: rt::Const<(
    rt::VTable<AsyncCompileJobCompileTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AsyncCompileJobCompileTaskVtable {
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
        offset_to_top: -(offset_of!(AsyncCompileJobCompileTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(AsyncCompileJobCompileTask, base.base_task))
                    .cast::<AsyncCompileJobCompileTask>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(AsyncCompileJobCompileTask, base.base_task))
                    .cast::<AsyncCompileJobCompileTask>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(AsyncCompileJobCompileTask, base.base_task))
                        .cast::<rt::c_void>(),
                );
            },
            run: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
            },
        },
    },
));

impl AsyncCompileJob {
    pub unsafe fn construct(
        &self,
        enabled_features: WasmEnabledFeatures,
        compile_imports: Ptr<CompileTimeImports>,
        bytes: Ptr<UniqueArray<u8>>,
        api_method_name: Ptr<i8>,
        mut resolver: shared_ptr<CompilationResultResolver>,
        compilation_id: i32,
    ) {
        let _resolver = rt::guard(resolver.p());
        self.m().has_isolate_specific_info = AtomicBool::from_value(false);
        self.m().isolate_specific_info = IsolateSpecificInfo::new();
        self.m().api_method_name = api_method_name;
        self.m().enabled_features = enabled_features;
        self.m().detected_features = WasmDetectedFeatures::new();
        self.compile_imports.construct_move(compile_imports);
        self.m().start_time = if TimeTicks::is_high_resolution() { TimeTicks::now() } else { TimeTicks::new() };
        self.m().compilation_finished_time = TimeTicks::new();
        self.bytes_copy.construct(bytes);
        self.m().wire_bytes = ModuleWireBytes::new(Vector::from_span(self.bytes_copy.as_span()));
        self.m().resolver = shared_ptr::new_move(resolver.p());
        self.m().new_native_module = <shared_ptr<NativeModule>>::new();
        self.delayed_counters.construct();
        self.m().decoding_metrics_event = OptionalWasmModuleDecoded::new();
        self.m().step = unique_ptr::<CompileStep, default_delete<CompileStep>>::new();
        self.background_task_manager.construct();
        self.m().outstanding_finishers = atomic::<i32, __atomic_base<i32>>::from_value(1);
        self.m().pending_foreground_task = Ptr::null();
        self.m().stream = <shared_ptr<StreamingDecoder>>::new();
        self.m().compilation_id = compilation_id;
        self.m().prepared_for_removal = false;
        check!(
            !V8_FLAGS.jitless.to_value() || FlagValues::WASM_JITLESS.to_value(),
            c"!v8_flags.jitless || v8_flags.wasm_jitless"
        );
    }

    pub unsafe fn initialize_isolate_specific_info(&self, isolate: Ptr<Isolate>) {
        rt::dcheck!(isolate.thread_id().eq(ThreadId::current()));
        // DCHECK(!has_isolate_specific_info.load(std::memory_order_acquire));
        let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
        let platform = V8::get_current_platform();
        let native_context = <DirectHandle<NativeContext>>::from_handle(isolate.native_context());
        self.isolate_specific_info.assign_move(Ptr::to(
            &mut rt::scoped(IsolateSpecificInfo {
                isolate,
                native_context: isolate.global_handles().create(native_context.deref()),
                incumbent_context: isolate.global_handles().create(isolate.get_incumbent_context().deref()),
                context_id: isolate.get_or_register_recorder_context_id(native_context),
                foreground_task_runner: platform.get_foreground_task_runner(v8_isolate),
            })
            .0,
        ));
        check!(
            !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::exchange(
                &self.has_isolate_specific_info,
                true,
                MEMORY_ORDER_RELEASE
            ),
            c"!has_isolate_specific_info_.exchange(true, std::memory_order_release)"
        );
    }

    /// Start asynchronous decoding; this triggers the full asynchronous
    /// (non-streaming) compilation.
    pub unsafe fn start_async_decoding(&self) { self.do_async_decode_module(); }

    pub unsafe fn abort(&self) {
        // This will cancel all compilation.
        self.prepare_for_removal();
        Ptr::to(&mut rt::scoped(get_wasm_engine().remove_compile_job(self.p())).0);
    }

    pub unsafe fn prepare_for_removal(&self) {
        if self.prepared_for_removal {
            return;
        }
        self.m().prepared_for_removal = true;
        self.background_task_manager.cancel_and_wait();
        // If initial compilation did not finish yet we can abort it.
        if self.new_native_module.to_bool() {
            impl_mut(self.new_native_module.compilation_state())
                .cancel_compilation(CancellationPolicy::CancelInitialCompilation);
        }
        // Tell the streaming decoder that the AsyncCompileJob is not available
        // anymore.
        if self.stream.to_bool() {
            self.stream.notify_compilation_stopped();
        }
        self.cancel_pending_foreground_task();
    }
}

#[cfg(not(feature = "libv8.so"))]
/// {ValidateFunctionsStreamingJobData} holds information that is shared between
/// the {AsyncStreamingProcessor} and the {ValidateFunctionsStreamingJob}. It
/// lives in the {AsyncStreamingProcessor} and is updated from both classes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidateFunctionsStreamingJobData {
    pub units: UniqueArray<ValidateFunctionsStreamingJobDataUnit>,
    pub next_available_unit: AtomicPtr<Ptr<ValidateFunctionsStreamingJobDataUnit>>,
    pub end_of_available_units: AtomicPtr<Ptr<ValidateFunctionsStreamingJobDataUnit>>,
    pub found_error: AtomicBool,
    pub detected_features: AtomicWasmDetectedFeatures,
}

impl ValidateFunctionsStreamingJobData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            units: UniqueArray::new(),
            next_available_unit: AtomicPtr::new(),
            end_of_available_units: AtomicPtr::new(),
            found_error: AtomicBool::from_value(false),
            detected_features: AtomicWasmDetectedFeatures::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.units.destroy(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidateFunctionsStreamingJobDataUnit {
    /// {func_index == -1} represents an "invalid" unit.
    pub func_index: i32,
    pub code: Vector<u8>,
}

impl ValidateFunctionsStreamingJobDataUnit {
    /// Check whether the unit is valid.
    #[inline]
    // DCHECK_LE(-1, func_index);
    pub unsafe fn to_bool(&self) -> bool { self.func_index >= 0 }

    #[inline]
    pub unsafe fn new() -> Self { Self { func_index: -1, code: Vector::new() } }
}

impl ValidateFunctionsStreamingJobData {
    #[inline]
    pub unsafe fn initialize(&self, num_declared_functions: i32) {
        // DCHECK_NULL(units);
        {
            rt::object!(
                t = UniqueArray::<ValidateFunctionsStreamingJobDataUnit>::new_for_overwrite_usize(
                    num_declared_functions as usize
                )
            );
            self.units.assign(t);
        }
        // Initially {next == end}.
        self.next_available_unit.store(self.units.begin(), MEMORY_ORDER_RELAXED);
        self.end_of_available_units.store(self.units.begin(), MEMORY_ORDER_RELAXED);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn add_unit(&self, declared_func_index: i32, code: Vector<u8>, job_handle: Ptr<JobHandle>) {
        // DCHECK_NOT_NULL(units);
        // Write new unit to {*end}, then increment {end}. There is only one thread
        // adding new units, so no further synchronization needed.
        let mut ptr = self.end_of_available_units.load(MEMORY_ORDER_RELAXED);
        // Check invariant: {next <= end}.
        // DCHECK_LE(next_available_unit.load(std::memory_order_relaxed), ptr);
        *ptr.m() = ValidateFunctionsStreamingJobDataUnit { func_index: declared_func_index, code };
        ptr = ptr.add(1);
        // Use release semantics, so whoever loads this pointer (using acquire
        // semantics) sees all our previous stores.
        self.end_of_available_units.store(ptr, MEMORY_ORDER_RELEASE);
        let total_units_added = rt::ptr_diff(ptr, self.units.begin()) as usize;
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
            || ptr == self.units.end()
        {
            job_handle.notify_concurrency_increase();
        }
    }

    #[inline]
    pub unsafe fn num_outstanding_units(&self) -> usize {
        let next = self.next_available_unit.load(MEMORY_ORDER_RELAXED);
        let end = self.end_of_available_units.load(MEMORY_ORDER_RELAXED);
        rt::dcheck!(next <= end);
        rt::ptr_diff(end, next) as usize
    }

    /// Retrieve one unit to validate; returns an "invalid" unit if nothing is in
    /// the queue.
    #[inline]
    pub unsafe fn get_unit(&self) -> ValidateFunctionsStreamingJobDataUnit {
        // Use an acquire load to synchronize with the store in {add_unit}. All units
        // before this {end} are fully initialized and ready to execute.
        let end = self.end_of_available_units.load(MEMORY_ORDER_ACQUIRE);
        let mut next = self.next_available_unit.load(MEMORY_ORDER_RELAXED);
        while next < end {
            if self.next_available_unit.compare_exchange_weak(next.p(), next.add(1), MEMORY_ORDER_RELAXED) {
                return *next;
            }
            // Otherwise retry with updated {next} pointer.
        }
        ValidateFunctionsStreamingJobDataUnit { func_index: -1, code: Vector::new() }
    }

    #[inline]
    pub unsafe fn update_detected_features(&self, new_detected_features: WasmDetectedFeatures) {
        let mut old_features =
            AtomicBaseFalse::<WasmDetectedFeatures, __cxx_atomic_base_impl<WasmDetectedFeatures>>::load(
                &self.detected_features,
                MEMORY_ORDER_RELAXED,
            );
        while !AtomicBaseFalse::<WasmDetectedFeatures, __cxx_atomic_base_impl<WasmDetectedFeatures>>::compare_exchange_weak(&self.detected_features, old_features.p(), WasmDetectedFeatures::from_wasm_detected_feature(old_features.bitor(new_detected_features.base)), MEMORY_ORDER_RELAXED) {
            // Retry with updated {old_features}.
        }
    }
}

rt::forward!(ValidateFunctionsStreamingJobDataUnit as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidateFunctionsStreamingJob {
    pub base: JobTask,
    pub module: Ptr<WasmModule>,
    pub enabled_features: WasmEnabledFeatures,
    pub data: Ptr<ValidateFunctionsStreamingJobData>,
}

rt::derives!(ValidateFunctionsStreamingJob, base: JobTask);

impl ValidateFunctionsStreamingJob {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<ValidateFunctionsStreamingJobVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { JobTask::destroy(self); }

    #[inline]
    pub unsafe fn new(
        module: Ptr<WasmModule>,
        enabled_features: WasmEnabledFeatures,
        data: Ptr<ValidateFunctionsStreamingJobData>,
    ) -> Self {
        let mut this = Self { base: JobTask::new(), module, enabled_features, data };
        this.vptr = Ptr::new(rt::table!(VALIDATE_FUNCTIONS_STREAMING_JOB_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        rt::object!(
            validation_zone = Zone::construct(get_wasm_engine().allocator(), c"Wasm ValidateFunctionsStreamingJob".p())
        );
        let mut detected_features = WasmDetectedFeatures::new();
        loop {
            let unit = self.data.get_unit();
            if !unit.to_bool() {
                break;
            }
            validation_zone.reset();
            rt::object!(
                VoidResult,
                result = validate_single_function(
                    validation_zone,
                    self.module,
                    unit.func_index,
                    unit.code,
                    self.enabled_features,
                    detected_features.p()
                )
            );
            if result.failed() {
                AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
                    &self.data.found_error,
                    true,
                    MEMORY_ORDER_RELAXED,
                );
                break;
            }
            // After validating one function, check if we should yield.
            if delegate.should_yield() {
                break;
            }
        }
        self.data.update_detected_features(detected_features);
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        worker_count.wrapping_add(self.data.num_outstanding_units())
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidateFunctionsStreamingJobVtable {
    pub destroy: unsafe fn(*mut ValidateFunctionsStreamingJob),
    pub delete: unsafe fn(*mut ValidateFunctionsStreamingJob),
    pub run: unsafe fn(*mut ValidateFunctionsStreamingJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const ValidateFunctionsStreamingJob, usize) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static VALIDATE_FUNCTIONS_STREAMING_JOB_VTABLE: rt::Const<(rt::VTable<ValidateFunctionsStreamingJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ValidateFunctionsStreamingJobVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
            get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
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
    pub job: Ptr<AsyncCompileJob>,
    pub compilation_unit_builder: unique_ptr<CompilationUnitBuilder, default_delete<CompilationUnitBuilder>>,
    pub num_functions: i32,
    pub prefix_cache_hit: bool,
    pub before_code_section: bool,
    pub validate_functions_job_data: ValidateFunctionsStreamingJobData,
    pub validate_functions_job_handle: unique_ptr<JobHandle, default_delete<JobHandle>>,
    /// {prefix_hasher} computes a running hash of the wire bytes up to code
    /// section size, but excludes the code section itself. Used by the
    /// {NativeModuleCache} to detect potential duplicate modules.
    pub prefix_hasher: Hasher,
    pub owns_cache_entry: bool,
}

rt::derives!(AsyncStreamingProcessor, base: StreamingProcessor);

impl AsyncStreamingProcessor {
    #[inline]
    pub unsafe fn initialize_isolate_specific_info(&self, isolate: Ptr<Isolate>) {
        self.job.initialize_isolate_specific_info(isolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncStreamingProcessorVtable {
    pub destroy: unsafe fn(*mut AsyncStreamingProcessor),
    pub delete: unsafe fn(*mut AsyncStreamingProcessor),
    pub initialize_isolate_specific_info: unsafe fn(*mut AsyncStreamingProcessor, *mut Isolate),
    pub process_module_header: unsafe fn(*mut AsyncStreamingProcessor, Vector<u8>) -> bool,
    pub process_section: unsafe fn(*mut AsyncStreamingProcessor, SectionCode, Vector<u8>, u32) -> bool,
    pub process_code_section_header:
        unsafe fn(*mut AsyncStreamingProcessor, i32, u32, shared_ptr<WireBytesStorage>, usize, usize) -> bool,
    pub process_function_body: unsafe fn(*mut AsyncStreamingProcessor, Vector<u8>, u32) -> bool,
    pub on_finished_chunk: unsafe fn(*mut AsyncStreamingProcessor),
    pub on_finished_stream: unsafe fn(*mut AsyncStreamingProcessor, *mut UniqueArray<u8>, bool),
    pub on_abort: unsafe fn(*mut AsyncStreamingProcessor),
    pub deserialize: unsafe fn(*mut AsyncStreamingProcessor, Vector<u8>, *mut UniqueArray<u8>, bool) -> bool,
}

pub static ASYNC_STREAMING_PROCESSOR_VTABLE: rt::Const<(rt::VTable<AsyncStreamingProcessorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AsyncStreamingProcessorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            initialize_isolate_specific_info: |p0, p1| unsafe { (*p0).initialize_isolate_specific_info(Ptr::new(p1)) },
            process_module_header: |p0, p1| unsafe { (*p0).process_module_header(p1) },
            process_section: |p0, p1, p2, p3| unsafe { (*p0).process_section(p1, p2, p3) },
            process_code_section_header: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).process_code_section_header(p1, p2, p3, p4, p5)
            },
            process_function_body: |p0, p1, p2| unsafe { (*p0).process_function_body(p1, p2) },
            on_finished_chunk: |p0| unsafe { (*p0).on_finished_chunk() },
            on_finished_stream: |p0, p1, p2| unsafe { (*p0).on_finished_stream(Ptr::new(p1), p2) },
            on_abort: |p0| unsafe { (*p0).on_abort() },
            deserialize: |p0, p1, p2, p3| unsafe { (*p0).deserialize(p1, Ptr::new(p2), p3) },
        },
    },));

impl AsyncCompileJob {
    pub unsafe fn create_streaming_decoder(&self) -> shared_ptr<StreamingDecoder> {
        // DCHECK_NULL(stream);
        self.stream.assign_unique_ptr::<default_delete<StreamingDecoder>, _>(Ptr::to(
            &mut rt::scoped(StreamingDecoder::create(unique_ptr::<
                StreamingProcessor,
                default_delete<StreamingProcessor>,
            >::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_async_streaming_processor(self.p())).0,
            ))))
            .0,
        ));
        shared_ptr::new_copy(self.stream)
    }

    pub unsafe fn destroy(&self) {
        // Note: This destructor always runs on the foreground thread of the isolate.
        check!(self.prepared_for_removal, c"prepared_for_removal_");
        if !self.isolate_specific_info.isolate.is_null() {
            rt::dcheck!(self.isolate_specific_info.isolate.thread_id().eq(ThreadId::current()));
            GlobalHandles::destroy_with_location(self.isolate_specific_info.native_context.base.location());
            GlobalHandles::destroy_with_location(self.isolate_specific_info.incumbent_context.base.location());
        }
        self.stream.destroy();
        self.background_task_manager.destroy();
        self.step.destroy::<(), (), (), ()>();
        self.delayed_counters.destroy();
        self.new_native_module.destroy();
        self.resolver.destroy();
        self.bytes_copy.destroy();
        self.compile_imports.destroy();
        self.isolate_specific_info.destroy();
    }

    pub unsafe fn create_native_module(&self, mut module: shared_ptr<WasmModule>, code_size_estimate: usize) {
        let _module = rt::guard(module.p());
        // DCHECK_NULL(new_native_module);
        self.new_native_module.assign_move(Ptr::to(
            &mut rt::scoped(get_wasm_engine().new_unowned_native_module(
                self.enabled_features,
                self.detected_features,
                Ptr::to(&mut rt::scoped(CompileTimeImports::new_copy(self.compile_imports.p())).0),
                shared_ptr::new_move(module.p()),
                code_size_estimate,
            ))
            .0,
        ));
        {
            rt::temp!(t, UniqueArray<u8>);
            self.new_native_module.set_wire_bytes({
                t.p().construct(self.bytes_copy.p());
                t.live()
            });
        }
        self.new_native_module.compilation_state().set_compilation_id(self.compilation_id);
    }

    /// Return the module (cached or freshly allocated) and true for cache hit,
    /// false for cache miss.
    pub unsafe fn get_or_create_native_module(
        &self,
        mut module: shared_ptr<WasmModule>,
        code_size_estimate: usize,
    ) -> TupleNativeModule {
        let _module = rt::guard(module.p());
        // DCHECK_NULL(new_native_module);
        rt::scoped!(
            shared_ptr<NativeModule>,
            cached_native_module = get_wasm_engine().maybe_get_native_module(
                self.wire_bytes.module_bytes(),
                self.enabled_features,
                self.compile_imports.p()
            )
        );
        if cached_native_module.to_bool() {
            return TupleNativeModule::new(cached_native_module, Ptr::to(&mut true));
        }
        self.create_native_module(shared_ptr::new_move(module.p()), code_size_estimate);
        TupleNativeModule::new(self.new_native_module, Ptr::to(&mut false))
    }

    #[cfg(not(feature = "libv8.so"))]
    /// {finish_compile} and {Failed} invalidate the {AsyncCompileJob}, so we only
    /// allow to call them on r-value references to make this clear at call sites.
    /// This function assumes that it is executed in a HandleScope, and that a
    /// context is set on the isolate.
    pub unsafe fn finish_compile(
        &self,
        mut native_module: shared_ptr<NativeModule>,
        deserialized_module_object: DirectHandle<WasmModuleObject>,
        cache_hit: bool,
    ) {
        let _native_module = rt::guard(native_module.p());
        self.prepare_for_removal();
        let _job = rt::scoped(get_wasm_engine().remove_compile_job(self.p()));
        let isolate = self.isolate_specific_info.isolate;
        rt::dcheck!(isolate.thread_id().eq(ThreadId::current()));
        get_wasm_engine().use_native_module_in_isolate(native_module.get(), isolate);
        if self.stream.to_bool() {
            self.stream.notify_native_module_created(native_module.p());
        }
        let module = native_module.module();
        let compilation_state = impl_mut(native_module.compilation_state());
        // Update the compilation state with feature detected during module decoding
        // and (potentially) validation. We will publish all features below, in the
        // current isolate, so ignore the return value here.
        use_2!(Use::new(Ptr::to(&mut compilation_state.update_detected_features(self.detected_features))));
        // If experimental PGO via files is enabled, load profile information now that
        // we have all wire bytes and know that the module is valid.
        if V8_FLAGS.wasm_pgo_from_file.to_value() {
            rt::scoped!(unique_ptr<ProfileInformation, default_delete<ProfileInformation>>, pgo_info = load_profile_from_file(module, native_module.wire_bytes()));
            if pgo_info.to_bool() {
                compilation_state.apply_pgo_info_late(pgo_info.get());
            }
        }
        let mut module_object = deserialized_module_object;
        let is_after_deserialization = !deserialized_module_object.is_null();
        if !is_after_deserialization {
            // Prepare runtime objects.
            let source_url: string_view =
                if self.stream.to_bool() { self.stream.url().to_basic_string_view() } else { string_view::new() };
            let script = get_wasm_engine().get_or_create_script(isolate, native_module.p(), source_url);
            module_object = WasmModuleObject::make(isolate, script, MaybeDirectHandle::new());
        }
        // We should only get here if compilation succeeded.
        rt::dcheck!(!compilation_state.failed());
        let mut compile_event = WasmModuleCompiled {
            async_: true,
            streamed: !eq_value_ptrrtcvoid(self.stream, Ptr::null()),
            cached: cache_hit,
            deserialized: is_after_deserialization,
            lazy: V8_FLAGS.wasm_lazy_compilation.to_value(),
            success: true,
            code_size_in_bytes: native_module.generated_code_size(),
            liftoff_bailout_count: native_module.liftoff_bailout_count(),
            wall_clock_duration_in_us: -1,
        };
        if !self.start_time.is_null() {
            let counters = isolate.counters();
            // We will only have a compilation time if we did not get the module from
            // cache and if there was a code section.
            if !self.compilation_finished_time.is_null() {
                let compile_time = self.compilation_finished_time.sub(self.start_time);
                let histogram: Ptr<TimedHistogram> = if self.stream.to_bool() {
                    counters.wasm_streaming_compile_wasm_module_time()
                } else {
                    counters.wasm_async_compile_wasm_module_time()
                };
                histogram.add_timed_sample(compile_time);
            }
            let finish_time = TimeTicks::now().sub(self.start_time);
            // For streaming compilation, we distinguish between "compile time" and
            // "finish time" which in particular includes waiting for the download to
            // finish (but also e.g. lookup in the native module cache).
            if self.stream.to_bool() {
                counters.wasm_streaming_finish_wasm_module_time().add_timed_sample(finish_time);
            }
            // The UKM event reports the full time until the module is ready.
            compile_event.wall_clock_duration_in_us = finish_time.in_microseconds();
        }
        self.delayed_counters.publish(isolate);
        rt::dcheck!(!isolate.context().base.is_null());
        let context_id =
            isolate.get_or_register_recorder_context_id(DirectHandle::from_handle(isolate.native_context()));
        isolate.metrics_recorder().add_main_thread_event(compile_event.p(), context_id);
        // If we have a decoding metrics event (from non-streaming compilation),
        // publish it now.
        if __optional_storage_base::<WasmModuleDecoded, OptionalDestructBaseTrue<WasmModuleDecoded>>::has_value_2(
            &self.decoding_metrics_event.base,
        ) {
            isolate.metrics_recorder().add_main_thread_event(self.decoding_metrics_event.value_mut(), context_id);
        }
        // Finish the wasm script now and make it public to the debugger.
        let script = <DirectHandle<Script>>::with_object(module_object.script(), isolate);
        // DCHECK_EQ(script->type(), Script::Type::Wasm);
        let sourcemap_symbol = *module.debug_symbols.index(WasmDebugSymbolsType::SourceMap as usize);
        if !matches!(sourcemap_symbol.type_, WasmDebugSymbolsType::None_) && !sourcemap_symbol.external_url.is_empty() {
            let wire_bytes = ModuleWireBytes::new(native_module.wire_bytes());
            let external_url = wire_bytes.get_name_or_null(sourcemap_symbol.external_url);
            let src_map_str = MaybeDirectHandle::from_maybe_handle(isolate.factory().new_string_from_utf8(
                string_view::with_value(external_url.data(), external_url.size()),
                AllocationType::Old,
            ));
            script.set_source_mapping_url(
                TaggedObject::from_tagged_impl(src_map_str.to_handle_checked().deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        isolate.debug().on_after_compile(script);
        // Publish the detected features in this isolate, once initial compilation
        // is done. Validate should have detected all features.
        publish_detected_features(compilation_state.detected_features(), isolate, true);
        // Also publish any delayed counter updates in the isolate.
        native_module.counter_updates().publish(isolate);
        // We might need debug code for the module, if the debugger was enabled while
        // streaming compilation was running. Since handling this while compiling via
        // streaming is tricky, we just remove all code which may have been generated,
        // and compile debug code lazily.
        if !matches!(native_module.is_in_debug_state(), DebugState::NotDebugging) {
            rt::object!(ref_scope = WasmCodeRefScope::construct());
            native_module.remove_compiled_code(RemoveFilter::RemoveNonDebugCode);
        }
        // Finally, log all generated code (it does not matter if this happens
        // repeatedly in case the script is shared).
        native_module.log_wasm_codes(isolate, script);
        // We have to make sure that an "incumbent context" is available in case the
        // module's start function calls out to Blink.
        let backup_incumbent_context =
            Utils::to_local::<NativeContext, _, Context>(self.isolate_specific_info.incumbent_context);
        rt::object!(incumbent = BackupIncumbentScope::construct(backup_incumbent_context));
        self.resolver.on_compilation_succeeded(module_object);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn failed(&self, failure_reason: string_view) {
        self.prepare_for_removal();
        // {job} keeps the {this} pointer alive.
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, job = get_wasm_engine().remove_compile_job(self.p()));
        let isolate = self.isolate_specific_info.isolate;
        rt::dcheck!(isolate == Isolate::Current());
        if self.new_native_module.to_bool() {
            // Publish any delayed counter updates for the "unfinished" native module in
            // the isolate.
            self.new_native_module.counter_updates().publish(isolate);
        }
        // DCHECK(!failure_reason.empty());
        if isolate.has_crash_key_string_callbacks() {
            // Crash keys allocated via the embedder callback are process-wide and never
            // freed, while mutating a single CrashKey across threads requires external
            // synchronization (e.g. Crashpad's StringAnnotation::Set).
            let _guard = rt::scoped(MutexGuard::new(CRASH_KEY_MUTEX.p().pointer::<8>()));
            if CRASH_KEY_GUARD.begin() {
                *CRASH_KEY.p().m() =
                    isolate.allocate_crash_key_string(c"v8-wasm-streaming-error".p(), CrashKeySize::Size1024);
                CRASH_KEY_GUARD.end();
            }
            isolate.set_crash_key_string(*CRASH_KEY.p(), failure_reason);
        }
        // Revalidate the whole module to produce a deterministic error message.
        let validate = true;
        let mut unused_detected_features = WasmDetectedFeatures::new();
        rt::object!(
            Result<shared_ptr<WasmModule>>,
            result = decode_wasm_module(
                self.enabled_features,
                self.wire_bytes.module_bytes(),
                validate,
                unused_detected_features.p()
            )
        );
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, self.api_method_name));
        if result.failed() {
            thrower.compile_failed(result.error_move());
        } else {
            // The only possible reason why {result} might be okay is if the failure
            // was due to compile-time imports checking.
            check!(!job.compile_imports.empty(), c"!job->compile_imports_.empty()");
            rt::object!(
                WasmError,
                error = validate_and_set_builtin_imports(
                    result.value().get(),
                    self.wire_bytes.module_bytes(),
                    job.compile_imports.p(),
                    unused_detected_features.p()
                )
            );
            check!(error.has_error(), c"error.has_error()");
            thrower.compile_error(c"%s".p(), rt::va!(error.message().c_str()));
        }
        let mut compile_event = WasmModuleCompiled {
            async_: true,
            streamed: !eq_value_ptrrtcvoid(self.stream, Ptr::null()),
            cached: false,
            deserialized: false,
            lazy: V8_FLAGS.wasm_lazy_compilation.to_value(),
            success: false,
            code_size_in_bytes: 0,
            liftoff_bailout_count: 0,
            wall_clock_duration_in_us: -1,
        };
        if !self.start_time.is_null() {
            let duration = TimeTicks::now().sub(self.start_time);
            compile_event.wall_clock_duration_in_us = duration.in_microseconds();
        }
        let context_id =
            isolate.get_or_register_recorder_context_id(DirectHandle::from_handle(isolate.native_context()));
        isolate.metrics_recorder().add_main_thread_event(compile_event.p(), context_id);
        // If we have a decoding metrics event (from non-streaming compilation),
        // publish it now.
        if __optional_storage_base::<WasmModuleDecoded, OptionalDestructBaseTrue<WasmModuleDecoded>>::has_value_2(
            &self.decoding_metrics_event.base,
        ) {
            isolate.metrics_recorder().add_main_thread_event(self.decoding_metrics_event.value_mut(), context_id);
        }
        job.delayed_counters.publish(isolate);
        self.resolver.on_compilation_failed(DirectHandle::from_direct_handle_js_object(thrower.reify()));
    }
}

/// Crash keys allocated via the embedder callback are process-wide and never
/// freed, while mutating a single CrashKey across threads requires external
/// synchronization (e.g. Crashpad's StringAnnotation::Set).
pub static CRASH_KEY_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

pub static CRASH_KEY: rt::Global<Ptr<rt::c_void>> = rt::Global::zeroed();

pub static CRASH_KEY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationStateCallback {
    pub base: CompilationEventCallback,
    pub job: Ptr<AsyncCompileJob>,
}

rt::derives!(CompilationStateCallback, base: CompilationEventCallback);

impl CompilationStateCallback {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CompilationStateCallbackVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CompilationEventCallback::destroy(self); }

    #[inline]
    pub unsafe fn new(job: Ptr<AsyncCompileJob>) -> Self {
        let mut this = Self { base: CompilationEventCallback::new(), job };
        this.vptr = Ptr::new(rt::table!(COMPILATION_STATE_CALLBACK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn call(&self, event: CompilationEvent) {
        match event {
            CompilationEvent::FinishedBlockingCompilation => {
                // DCHECK(!last_event.has_value());
                if TimeTicks::is_high_resolution() {
                    self.job.m().compilation_finished_time = TimeTicks::now();
                }
                if self.job.decrement_and_check_finisher_count() {
                    // Install the native module in the cache, or reuse a conflicting one.
                    rt::scoped!(
                        shared_ptr<NativeModule>,
                        final_native_module = get_wasm_engine().update_native_module_cache(
                            false,
                            shared_ptr::new_copy(self.job.new_native_module),
                            self.job.isolate_specific_info.isolate
                        )
                    );
                    self.job.do_sync::<FinishCompilation, shared_ptr<NativeModule>, _>(final_native_module.p());
                }
            }
            // DCHECK(CompilationEvent::FinishedBlockingCompilation == last_event ||
            //     CompilationEvent::FinishedCompilationChunk == last_event);
            CompilationEvent::FinishedCompilationChunk => {}
            CompilationEvent::FailedCompilation => {
                // DCHECK(!last_event.has_value());
                if self.job.decrement_and_check_finisher_count() {
                    Ptr::to(
                        &mut rt::scoped(get_wasm_engine().update_native_module_cache(
                            true,
                            shared_ptr::new_copy(self.job.new_native_module),
                            self.job.isolate_specific_info.isolate,
                        ))
                        .0,
                    );
                    self.job.do_sync::<AsyncCompileJobFail, Ptr<[i8; 32]>, [i8; 32]>(Ptr::new(rt::literal(
                        b"CompilationStateCallback failed\0",
                    )));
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
        type_info: ptr::null(),
        slots: CompilationStateCallbackVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            call: |p0, p1| unsafe { (*p0).call(CompilationEvent::from_raw(p1)) },
            release_after_final_event: |p0| unsafe {
                Ptr::new(p0 as *mut CompilationEventCallback).release_after_final_event() as u8
            },
        },
    },));

impl AsyncCompileJob {
    pub unsafe fn start_foreground_task(&self) {
        rt::dcheck!(self.pending_foreground_task.is_null());
        rt::scoped!(unique_ptr<AsyncCompileJobCompileTask, default_delete<AsyncCompileJobCompileTask>>, new_task = make_unique_compile_task(self.p(), true));
        self.m().pending_foreground_task = new_task.get();
        // Foreground compilation can invoke JavaScript callbacks and must not run
        // nested inside an API interrupt.
        self.isolate_specific_info.foreground_task_runner.post_non_nestable_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_compile_task(new_task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_759_VALUE.p() }),
        );
    }

    pub unsafe fn cancel_pending_foreground_task(&self) {
        if self.pending_foreground_task.is_null() {
            return;
        }
        self.pending_foreground_task.cancel();
        self.m().pending_foreground_task = Ptr::null();
    }

    pub unsafe fn start_background_task(&self) {
        rt::scoped!(unique_ptr<AsyncCompileJobCompileTask, default_delete<AsyncCompileJobCompileTask>>, task = make_unique_compile_task(self.p(), false));
        // If --wasm-num-compilation-tasks=0 is passed, do only spawn foreground
        // tasks. This is used to make timing deterministic.
        if V8_FLAGS.wasm_num_compilation_tasks.to_value() > 0 {
            V8::get_current_platform().post_task_on_worker_thread(
                TaskPriority::UserBlocking,
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_compile_task(task.p()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_419_VALUE.p() }),
            );
        } else {
            self.isolate_specific_info.foreground_task_runner.post_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_compile_task(task.p()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_466_VALUE.p() }),
            );
        }
    }

    /// Switches to the compilation step {Step} and starts a foreground task to
    /// execute it.
    pub unsafe fn do_sync<Step: Copy, Args0: Copy, T: Copy>(&self, args: Ptr<T>)
    where
        Self: NextStep<T, Step, Args0>,
    {
        <Self as NextStep<T, Step, Args0>>::next_step(self, args);
        self.start_foreground_task();
    }

    /// Switches to the compilation step {Step} but does not start a task to
    /// execute it.
    pub unsafe fn next_step<const N: usize>(&self, args: Ptr<[i8; N]>) {
        self.step.reset::<(), (), (), ()>(
            rt::new_at(
                rt::operator_new(size_of::<AsyncCompileJobFail>()).cast::<AsyncCompileJobFail>(),
                AsyncCompileJobFail::new(Ptr::to(
                    &mut rt::scoped(string::with_value(args.cast(), rt::zeroed!(allocator<i8>))).0,
                )),
            )
            .cast(),
        );
    }

    pub unsafe fn do_sync_finish_compilation(
        &self,
        args: Ptr<shared_ptr<NativeModule>>,
        args_2: Ptr<Handle_2<WasmModuleObject>>,
    ) {
        self.next_step_wasm_module_object(args, args_2);
        self.start_foreground_task();
    }
}

pub trait NextStep<T, Step, Args0>: Sized {
    unsafe fn next_step(&self, args: Ptr<T>);
}

impl AsyncCompileJob {
    /// Switches to the compilation step {Step} and starts a background task to
    /// execute it.
    pub unsafe fn do_async_decode_module(&self) {
        self.next_step_2();
        self.start_background_task();
    }

    pub unsafe fn do_async_prepare_native_module(
        &self,
        args: Ptr<shared_ptr<WasmModule>>,
        args_2: Ptr<bool>,
        args_3: Ptr<bool>,
        args_4: Ptr<usize>,
    ) {
        self.next_step_bool(args, args_2, args_3, args_4);
        self.start_background_task();
    }

    pub unsafe fn next_step_2(&self) {
        self.step.reset::<(), (), (), ()>(
            rt::new_at(rt::operator_new(size_of::<DecodeModule>()).cast::<DecodeModule>(), DecodeModule::new()).cast(),
        );
    }

    pub unsafe fn next_step_string(&self, args: Ptr<string>) {
        self.step.reset::<(), (), (), ()>(
            rt::new_at(
                rt::operator_new(size_of::<AsyncCompileJobFail>()).cast::<AsyncCompileJobFail>(),
                AsyncCompileJobFail::new(Ptr::to(&mut rt::scoped(string::new_move(args)).0)),
            )
            .cast(),
        );
    }

    pub unsafe fn next_step_wasm_module_object(
        &self,
        args: Ptr<shared_ptr<NativeModule>>,
        args_2: Ptr<Handle_2<WasmModuleObject>>,
    ) {
        self.step.reset::<(), (), (), ()>(
            rt::new_at(
                rt::operator_new(size_of::<FinishCompilation>()).cast::<FinishCompilation>(),
                FinishCompilation::new(shared_ptr::new_move(args), *args_2),
            )
            .cast(),
        );
    }

    pub unsafe fn next_step_native_module(&self, args: Ptr<shared_ptr<NativeModule>>) {
        self.step.reset::<(), (), (), ()>(
            rt::new_at(
                rt::operator_new(size_of::<FinishCompilation>()).cast::<FinishCompilation>(),
                FinishCompilation::new(shared_ptr::new_move(args), Handle_2::new()),
            )
            .cast(),
        );
    }

    pub unsafe fn next_step_bool(
        &self,
        args: Ptr<shared_ptr<WasmModule>>,
        args_2: Ptr<bool>,
        args_3: Ptr<bool>,
        args_4: Ptr<usize>,
    ) {
        self.step.reset::<(), (), (), ()>(
            rt::new_at(
                rt::operator_new(size_of::<PrepareNativeModule>()).cast::<PrepareNativeModule>(),
                PrepareNativeModule::new(shared_ptr::from_shared_ptr_2(args), *args_2, *args_3, *args_4),
            )
            .cast(),
        );
    }
}

impl<const N: usize> NextStep<[i8; N], AsyncCompileJobFail, Ptr<[i8; N]>> for AsyncCompileJob {
    #[inline(always)]
    unsafe fn next_step(&self, args: Ptr<[i8; N]>) { AsyncCompileJob::next_step::<N>(self, args) }
}

rt::forward!(AsyncCompileJob as NextStep<string, AsyncCompileJobFail, string>: next_step(&self, args: Ptr<string>) = Self::next_step_string);
rt::forward!(AsyncCompileJob as NextStep<shared_ptr<NativeModule>, FinishCompilation, shared_ptr<NativeModule>>: next_step(&self, args: Ptr<shared_ptr<NativeModule>>) = Self::next_step_native_module);

/// ==========================================================================
/// Step 1: (async) Decode the module.
/// ==========================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeModule {
    pub base: CompileStep,
}

rt::derives!(DecodeModule, base: CompileStep);

impl DecodeModule {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CompileStep::new() };
        this.vptr = Ptr::new(rt::table!(DECODE_MODULE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompileStep::destroy(self); }

    #[inline]
    pub unsafe fn run_in_background(&self, job: Ptr<AsyncCompileJob>) {
        // Decode the module bytes.
        trace_compile!(c"(1) Decoding module...\n".p());
        let enabled_features = job.enabled_features;
        // This is where async (non-streaming) compilations validate function
        // bodies. See {decode_wasm_module} for an overview.
        rt::object!(
            Result<shared_ptr<WasmModule>>,
            result = decode_wasm_module_delayed_counter_updates(
                enabled_features,
                job.wire_bytes.module_bytes(),
                true,
                job.delayed_counters.p(),
                job.decoding_metrics_event.p(),
                DecodingMethod::Async,
                job.detected_features.p()
            )
        );
        if result.ok() {
            let mut module = result.value().get();
            rt::object!(
                WasmError,
                error = validate_and_set_builtin_imports(
                    module,
                    job.wire_bytes.module_bytes(),
                    job.compile_imports.p(),
                    job.detected_features.p()
                )
            );
            if error.to_bool() {
                result.assign_move(Ptr::to(
                    &mut rt::scoped(Result::<shared_ptr<WasmModule>>::from_wasm_error(Ptr::to(
                        &mut rt::scoped(WasmError::new_move(error)).0,
                    )))
                    .0,
                ));
            }
        }
        if result.failed() {
            // Decoding failure; reject the promise and clean up.
            rt::object!(string, t = add_str_copy(c"DecodeModule: ".p(), result.error().message()));
            job.do_sync::<AsyncCompileJobFail, string, _>(t);
        } else {
            // Decode passed.
            rt::scoped!(shared_ptr<WasmModule>, module = shared_ptr::new_move(result.value_move()));
            let mut code_size_estimate = WasmCodeManager::estimate_native_module_code_size(module.get());
            // start_compilation
            // functions_are_validated
            job.do_async_prepare_native_module(
                module.p(),
                Ptr::to(&mut true),
                Ptr::to(&mut true),
                code_size_estimate.p(),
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
    type_info: ptr::null(),
    slots: DecodeModuleVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_in_foreground: |p0, p1| unsafe { Ptr::new(p0 as *mut CompileStep).run_in_foreground(Ptr::new(p1)) },
        run_in_background: |p0, p1| unsafe { (*p0).run_in_background(Ptr::new(p1)) },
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
    pub module: shared_ptr<WasmModule>,
    pub start_compilation: bool,
    pub functions_are_validated: bool,
    pub code_size_estimate: usize,
}

rt::derives!(PrepareNativeModule, base: CompileStep);

impl PrepareNativeModule {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PREPARE_NATIVE_MODULE_VTABLE));
        self.module.destroy();
        CompileStep::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        mut module: shared_ptr<WasmModule>,
        start_compilation: bool,
        functions_are_validated: bool,
        code_size_estimate: usize,
    ) -> Self {
        let _module = rt::guard(module.p());
        let mut this = Self {
            base: CompileStep::new(),
            module: shared_ptr::new_move(module.p()),
            start_compilation,
            functions_are_validated,
            code_size_estimate,
        };
        this.vptr = Ptr::new(rt::table!(PREPARE_NATIVE_MODULE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run_in_background(&self, job: Ptr<AsyncCompileJob>) {
        trace_compile!(c"(2) Prepare and start compile...\n".p());
        let streaming = job.wire_bytes.length() == 0;
        rt::scoped!(shared_ptr<NativeModule>, final_native_module = <shared_ptr<NativeModule>>::new());
        let mut cache_hit = false;
        if streaming {
            // Streaming compilation already checked for cache hits.
            job.create_native_module(shared_ptr::new_copy(self.module), self.code_size_estimate);
            final_native_module.assign(job.new_native_module);
        } else {
            rt::scoped!(
                TupleNativeModule,
                t = job.get_or_create_native_module(shared_ptr::new_copy(self.module), self.code_size_estimate)
            );
            Ptr::to(&mut tie_with_2_args(final_native_module.p(), cache_hit.p())).assign_move::<bool, _>(t.p());
        }
        if cache_hit {
            rt::dcheck!(!streaming);
            // Finish compilation synchronously.
            // Pass the native module here so we know that this was a cache hit and
            // report this properly in UKM events.
            job.do_sync::<FinishCompilation, shared_ptr<NativeModule>, _>(final_native_module.p());
            return;
        }
        if !streaming && !self.functions_are_validated {
            // If we are not streaming and did not get a cache hit, we might have hit
            // the path where the streaming decoder got a prefix cache hit, but the
            // module then turned out to be invalid, and we are running it through
            // non-streaming decoding again. In this case, function bodies have not
            // been validated yet (would have happened in the {DecodeModule} phase
            // if we would not come via the non-streaming path). Thus do this now.
            rt::dcheck!(self.start_compilation);
            rt::object!(WasmError, error = validate_functions(final_native_module.deref()));
            if error.to_bool() {
                // Fail compilation synchronously.
                {
                    rt::object!(
                        string,
                        t = add_str_copy(c"PrepareNativeModule ValidateFunctions: ".p(), error.message())
                    );
                    job.do_sync::<AsyncCompileJobFail, string, _>(t);
                }
                return;
            }
        }
        let compilation_state = impl_mut(job.new_native_module.compilation_state());
        compilation_state.add_callback(
            unique_ptr::<CompilationEventCallback, default_delete<CompilationEventCallback>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique::<
                    _,
                    unique_ptr<CompilationStateCallback, default_delete<CompilationStateCallback>>,
                >(CompilationStateCallback::new(job)))
                .0,
            )),
        );
        if self.start_compilation {
            // TODO(13209): Use PGO for async compilation, if available.
            let no_profile_information: Ptr<ProfileInformation> = Ptr::null();
            rt::scoped!(unique_ptr<CompilationUnitBuilder, default_delete<CompilationUnitBuilder>>, builder = initialize_compilation(final_native_module.get(), no_profile_information));
            compilation_state.initialize_compilation_units(unique_ptr::new_move(builder.p()));
            // In single-threaded mode there are no worker tasks that will do the
            // compilation. We call {WaitForCompilationEvent} here so that the current
            // thread participates and finishes the compilation.
            if V8_FLAGS.wasm_num_compilation_tasks.to_value() == 0 || FlagValues::WASM_JITLESS.to_value() {
                compilation_state.wait_for_blocking_compile_job();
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
    unsafe fn destroy(this: *mut PrepareNativeModule) { PrepareNativeModule::destroy(&*this) }
}

pub static PREPARE_NATIVE_MODULE_VTABLE: rt::Const<(rt::VTable<PrepareNativeModuleVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PrepareNativeModuleVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run_in_foreground: |p0, p1| unsafe { Ptr::new(p0 as *mut CompileStep).run_in_foreground(Ptr::new(p1)) },
            run_in_background: |p0, p1| unsafe { (*p0).run_in_background(Ptr::new(p1)) },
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
    pub deserialized_module_object: Handle_2<WasmModuleObject>,
}

rt::derives!(FinishCompilation, base: CompileStep);

impl FinishCompilation {
    #[inline]
    pub unsafe fn new(
        mut final_native_module: shared_ptr<NativeModule>,
        deserialized_module_object: Handle_2<WasmModuleObject>,
    ) -> Self {
        let _final_native_module = rt::guard(final_native_module.p());
        let mut this = Self {
            base: CompileStep::new(),
            final_native_module: shared_ptr::new_move(final_native_module.p()),
            deserialized_module_object,
        };
        this.vptr = Ptr::new(rt::table!(FINISH_COMPILATION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FINISH_COMPILATION_VTABLE));
        GlobalHandles::destroy_with_location(self.deserialized_module_object.base.location());
        self.final_native_module.destroy();
        CompileStep::destroy(self);
    }

    #[inline]
    pub unsafe fn run_in_foreground(&self, job: Ptr<AsyncCompileJob>) {
        trace_compile!(c"(3) Compilation finished\n".p());
        let isolate = job.isolate_specific_info.isolate;
        rt::dcheck!(isolate == Isolate::Current());
        let mut deserialized_module_object = <DirectHandle<WasmModuleObject>>::new();
        if !self.deserialized_module_object.base.is_null() {
            deserialized_module_object = direct_handle_tagged::<WasmModuleObject, _, Handle_2<WasmModuleObject>>(
                self.deserialized_module_object.deref(),
                isolate,
            );
            GlobalHandles::destroy_with_location(self.deserialized_module_object.base.location());
            self.m().deserialized_module_object = Handle_2::<WasmModuleObject>::new();
        }
        // Then finalize and publish the generated module.
        // This invalidates the {AsyncCompileJob}.
        let cache_hit =
            deserialized_module_object.is_null() && !eq_value(self.final_native_module, job.new_native_module);
        job.finish_compile(shared_ptr::new_move(self.final_native_module.p()), deserialized_module_object, cache_hit);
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
        type_info: ptr::null(),
        slots: FinishCompilationVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run_in_foreground: |p0, p1| unsafe { (*p0).run_in_foreground(Ptr::new(p1)) },
            run_in_background: |p0, p1| unsafe { Ptr::new(p0 as *mut CompileStep).run_in_background(Ptr::new(p1)) },
        },
    },));

/// ==========================================================================
/// Step 4 (sync): Decoding or compilation failed.
/// ==========================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJobFail {
    pub base: CompileStep,
    pub failure_reason: string,
}

rt::derives!(AsyncCompileJobFail, base: CompileStep);

impl AsyncCompileJobFail {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(ASYNC_COMPILE_JOB_FAIL_VTABLE));
        self.failure_reason.destroy();
        CompileStep::destroy(self);
    }

    #[inline]
    pub unsafe fn new(failure_reason: Ptr<string>) -> Self {
        let mut this = Self { base: CompileStep::new(), failure_reason: string::new_move(failure_reason) };
        this.vptr = Ptr::new(rt::table!(ASYNC_COMPILE_JOB_FAIL_VTABLE));
        // DCHECK(!failure_reason.empty());
        this
    }

    #[inline]
    pub unsafe fn run_in_foreground(&self, job: Ptr<AsyncCompileJob>) {
        trace_compile!(c"(4) Async compilation failed.\n".p());
        // Fail compilation, invalidating the {AsyncCompileJob}.
        job.failed(self.failure_reason.to_basic_string_view());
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
        type_info: ptr::null(),
        slots: AsyncCompileJobFailVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run_in_foreground: |p0, p1| unsafe { (*p0).run_in_foreground(Ptr::new(p1)) },
            run_in_background: |p0, p1| unsafe { Ptr::new(p0 as *mut CompileStep).run_in_background(Ptr::new(p1)) },
        },
    },));

impl AsyncStreamingProcessor {
    pub unsafe fn construct(&self, job: Ptr<AsyncCompileJob>) {
        *self.p().cast::<StreamingProcessor>().m() = StreamingProcessor::new();
        self.m().vptr = Ptr::new(rt::table!(ASYNC_STREAMING_PROCESSOR_VTABLE));
        self.decoder.construct(job.enabled_features, job.detected_features.p());
        self.m().job = job;
        self.m().compilation_unit_builder =
            unique_ptr::<CompilationUnitBuilder, default_delete<CompilationUnitBuilder>>::from_ptrrtcvoid(Ptr::null());
        self.m().num_functions = 0;
        self.m().prefix_cache_hit = false;
        self.m().before_code_section = true;
        self.m().validate_functions_job_data = ValidateFunctionsStreamingJobData::new();
        self.m().validate_functions_job_handle = unique_ptr::<JobHandle, default_delete<JobHandle>>::new();
        self.m().prefix_hasher = Hasher::new();
        self.m().owns_cache_entry = false;
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AsyncStreamingProcessorVtable>>()).delete)(self.p().raw()) }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(&self) {
        // When we receive a context_disposed_notification before the stream ends,
        // we might still have a running validation job. Terminate that before
        // freeing {validate_functions_job_data}.
        if self.validate_functions_job_handle.to_bool() {
            self.validate_functions_job_handle.cancel();
        }
        if self.owns_cache_entry {
            get_wasm_engine().streaming_compilation_failed(
                self.prefix_hasher.hash(),
                self.job.enabled_features,
                self.job.compile_imports.p(),
            );
        }
        self.validate_functions_job_handle.destroy::<(), (), (), ()>();
        self.validate_functions_job_data.destroy();
        self.compilation_unit_builder.destroy::<(), (), (), ()>();
        self.decoder.destroy();
        StreamingProcessor::destroy(self);
    }

    /// Process the module header.
    pub unsafe fn process_module_header(&self, bytes: Vector<u8>) -> bool {
        trace_streaming!(c"Process module header...\n".p());
        self.decoder.decode_module_header(bytes);
        if !self.decoder.ok() {
            return false;
        }
        // Note: We do not include the magic bytes in the hash; they are constant
        // anyways.
        true
    }

    /// Process all sections except for the code section.
    pub unsafe fn process_section(
        &self,
        mut section_code: SectionCode,
        mut bytes: Vector<u8>,
        mut offset: u32,
    ) -> bool {
        if FlagValues::TRACE_WASM_STREAMING.to_value() {
            printf(c"Process section %d ...\n".p(), rt::va!(section_code as i32));
        }
        if self.compilation_unit_builder.to_bool() {
            // We reached a section after the code section, we do not need the
            // compilation_unit_builder anymore.
            self.commit_compilation_units();
            self.compilation_unit_builder.reset::<(), (), (), ()>(Ptr::null());
        }
        if self.before_code_section {
            // Combine section hashes until code section.
            self.prefix_hasher.add_range(bytes);
        }
        if section_code == UNKNOWN_SECTION_CODE {
            let bytes_consumed =
                ModuleDecoder::identify_unknown_section(self.decoder.p(), bytes, offset, section_code.p());
            if !self.decoder.ok() {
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
        self.decoder.decode_section(section_code, bytes, offset);
        self.decoder.ok()
    }

    /// Start the code section.
    pub unsafe fn process_code_section_header(
        &self,
        num_functions: i32,
        functions_mismatch_error_offset: u32,
        mut wire_bytes_storage: shared_ptr<WireBytesStorage>,
        code_section_start: usize,
        code_section_length: usize,
    ) -> bool {
        let _wire_bytes_storage = rt::guard(wire_bytes_storage.p());
        rt::dcheck!(0 <= code_section_length);
        self.m().before_code_section = false;
        if FlagValues::TRACE_WASM_STREAMING.to_value() {
            printf(c"Start the code section with %d functions...\n".p(), rt::va!(num_functions));
        }
        self.prefix_hasher.add(code_section_length as u32);
        if !self.decoder.check_functions_count(num_functions as u32, functions_mismatch_error_offset) {
            return false;
        }
        rt::dcheck!(code_section_start < MAX_UINT32 as usize);
        rt::dcheck!(code_section_length < MAX_UINT32 as usize);
        self.decoder
            .start_code_section(WireBytesRef::with_offset(code_section_start as u32, code_section_length as u32));
        if !get_wasm_engine().get_streaming_compilation_ownership(
            self.prefix_hasher.hash(),
            self.job.enabled_features,
            self.job.compile_imports.p(),
        ) {
            // Known prefix, wait until the end of the stream and check the cache.
            self.m().prefix_cache_hit = true;
            return true;
        }
        self.m().owns_cache_entry = true;
        // Execute the PrepareAndStartCompile step immediately and not in a separate
        // task.
        let code_size_estimate =
            WasmCodeManager::estimate_native_module_code_size_i32(num_functions, code_section_length);
        // start_compilation: false; triggered when we receive the bodies.
        // functions_are_validated: false (bodies not received yet).
        Ptr::to(
            &mut rt::scoped(PrepareNativeModule::new(
                shared_ptr::from_shared_ptr_copy_2(*self.decoder.shared_module()),
                false,
                false,
                code_size_estimate,
            ))
            .0,
        )
        .run_in_background(self.job);
        // DCHECK_NOT_NULL(job->new_native_module);
        let compilation_state = impl_mut(self.job.new_native_module.compilation_state());
        compilation_state.set_wire_bytes_storage(shared_ptr::new_move(wire_bytes_storage.p()));
        // Set outstanding_finishers to 2, because both the AsyncCompileJob and the
        // AsyncStreamingProcessor have to finish.
        self.job.outstanding_finishers.store(2, MEMORY_ORDER_SEQ_CST);
        // TODO(13209): Use PGO for streaming compilation, if available.
        let no_profile_information: Ptr<ProfileInformation> = Ptr::null();
        self.compilation_unit_builder.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(initialize_compilation(self.job.new_native_module.get(), no_profile_information)).0,
        ));
        true
    }

    /// Process a function body.
    pub unsafe fn process_function_body(&self, bytes: Vector<u8>, offset: u32) -> bool {
        if FlagValues::TRACE_WASM_STREAMING.to_value() {
            printf(c"Process function body %d ...\n".p(), rt::va!(self.num_functions));
        }
        let func_index = self.decoder.module().num_imported_functions.wrapping_add(self.num_functions as u32);
        self.m().num_functions = self.num_functions.wrapping_add(1);
        // In case of {prefix_cache_hit} we still need the function body to be
        // decoded. Otherwise a later cache miss cannot be handled.
        // Note: since {decoder} is a {ModuleDecoder}, it doesn't actually decode
        // or validate the instructions in the function body; it only sets the right
        // {WireBytesRef} on the {WasmFunction}.
        self.decoder.decode_function_body(func_index, bytes.size() as u32, offset);
        if self.prefix_cache_hit {
            // Don't compile yet if we might have a cache hit.
            return true;
        }
        let module = self.decoder.module();
        let enabled_features = self.job.enabled_features;
        // For async streaming compilation, we instruct the compile task (if any)
        // to take care of validation. For lazily compiled functions, we create a
        // validation task. See {decode_wasm_module} for an overview of the function
        // body validation strategy.
        // DCHECK_NOT_NULL(job->new_native_module);
        // The size of the function was not known yet when the {NativeModule} was
        // created.
        self.job
            .new_native_module
            .tiering_budget_array()
            .offset(declared_function_index(module, func_index as i32) as isize)
            .store(initial_tiering_budget(module.functions.index(func_index as usize)), MEMORY_ORDER_RELAXED);
        let compilation_state = impl_mut(self.job.new_native_module.compilation_state());
        let compiled = compilation_state.initialize_compilation_unit_for_single_function(
            self.compilation_unit_builder.get(),
            func_index as i32,
            MUST_VALIDATE,
        );
        if !compiled {
            if !self.validate_functions_job_handle.to_bool() {
                self.validate_functions_job_data.initialize(module.num_declared_functions as i32);
                self.validate_functions_job_handle.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(
                        V8::get_current_platform().create_job(
                            TaskPriority::UserVisible,
                            unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(Ptr::to(
                                &mut rt::scoped(make_unique::<
                                    _,
                                    unique_ptr<
                                        ValidateFunctionsStreamingJob,
                                        default_delete<ValidateFunctionsStreamingJob>,
                                    >,
                                >(ValidateFunctionsStreamingJob::new(
                                    module,
                                    enabled_features,
                                    self.validate_functions_job_data.p(),
                                )))
                                .0,
                            )),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_795_VALUE.p() }),
                        ),
                    )
                    .0,
                ));
            }
            // {bytes} is part of a section buffer owned by the streaming decoder. The
            // streaming decoder is held alive by the {AsyncCompileJob}, so we can just
            // use the {bytes} vector as long as the {AsyncCompileJob} is still running.
            self.validate_functions_job_data.add_unit(
                func_index as i32,
                bytes,
                self.validate_functions_job_handle.get(),
            );
        }
        true
    }

    pub unsafe fn commit_compilation_units(&self) {
        // DCHECK(compilation_unit_builder);
        self.compilation_unit_builder.commit();
    }

    pub unsafe fn on_finished_chunk(&self) {
        trace_streaming!(c"FinishChunk...\n".p());
        if self.compilation_unit_builder.to_bool() {
            self.commit_compilation_units();
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Finish the processing of the stream.
    pub unsafe fn on_finished_stream(&self, bytes: Ptr<UniqueArray<u8>>, after_error: bool) {
        trace_streaming!(c"Finish stream...\n".p());
        rt::scoped!(string, failure_reason = string::new());
        rt::object!(Result<shared_ptr<WasmModule>>, module_result = self.decoder.finish_decoding());
        if module_result.failed() {
            rt::object!(string, t = add_str_copy(c"ModuleDecoder: ".p(), module_result.error().message()));
            failure_reason.assign_move(t);
        } else if after_error {
            // `after_error` was passed in as true from StreamingDecoder, but
            // ModuleDecoder did not fail (e.g. unexpected EOF or varint error).
            failure_reason.assign_str_2(c"StreamingDecoder failed".p());
        }
        if self.validate_functions_job_handle.to_bool() {
            // Wait for background validation to finish, then check if a validation
            // error was found.
            // TODO(13447): Do not block here; register validation as another finisher
            // instead.
            self.validate_functions_job_handle.join();
            self.validate_functions_job_handle.reset::<(), (), (), ()>(Ptr::null());
            if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(
                &self.validate_functions_job_data.found_error,
            ) && failure_reason.empty()
            {
                failure_reason.assign_str_2(c"FunctionValidation failed".p());
            }
            let a = AtomicBaseFalse::<WasmDetectedFeatures, __cxx_atomic_base_impl<WasmDetectedFeatures>>::load(
                &self.validate_functions_job_data.detected_features,
                MEMORY_ORDER_RELAXED,
            )
            .base;
            self.job.detected_features.bitor_assign(a);
        }
        self.job.m().wire_bytes = ModuleWireBytes::new(Vector::from_span(bytes.as_span()));
        self.job.bytes_copy.assign(bytes);
        if failure_reason.empty() {
            let mut detected_imports_features = WasmDetectedFeatures::new();
            // TODO(jkummerow): We should probably do this before creating compilation
            // tasks while processing the code section.
            rt::object!(
                WasmError,
                error = validate_and_set_builtin_imports(
                    module_result.value().get(),
                    self.job.wire_bytes.module_bytes(),
                    self.job.compile_imports.p(),
                    detected_imports_features.p()
                )
            );
            if error.to_bool() {
                rt::object!(string, t = add_str_copy(c"ValidateBuiltinImports: ".p(), error.message()));
                failure_reason.assign_move(t);
            } else {
                self.job.detected_features.bitor_assign(detected_imports_features.base);
            }
        }
        // Record event metrics.
        let mut decode_event = WasmModuleDecoded {
            async_: true,
            streamed: true,
            success: failure_reason.empty(),
            module_size_in_bytes: self.job.wire_bytes.length(),
            function_count: self.num_functions as usize,
            wall_clock_duration_in_us: -1,
        };
        if !self.job.start_time.is_null() {
            let duration = TimeTicks::now().sub(self.job.start_time);
            decode_event.wall_clock_duration_in_us = duration.in_microseconds();
        }
        let isolate = self.job.isolate_specific_info.isolate;
        isolate.metrics_recorder().add_main_thread_event(decode_event.p(), self.job.isolate_specific_info.context_id);
        if !failure_reason.empty() {
            if self.owns_cache_entry {
                // Clean up the temporary cache entry.
                get_wasm_engine().streaming_compilation_failed(
                    self.prefix_hasher.hash(),
                    self.job.enabled_features,
                    self.job.compile_imports.p(),
                );
                self.m().owns_cache_entry = false;
            }
            self.job.do_sync::<AsyncCompileJobFail, string, _>(failure_reason.p());
            return;
        }
        rt::scoped!(shared_ptr<WasmModule>, module = shared_ptr::new_move(module_result.value_move()));
        rt::dcheck!(NativeModuleCache::prefix_hash(self.job.wire_bytes.module_bytes()) == self.prefix_hasher.hash());
        if self.prefix_cache_hit {
            // Restart as an asynchronous, non-streaming compilation. Most likely
            // {PrepareNativeModule} will get the native module from the cache.
            let mut code_size_estimate = WasmCodeManager::estimate_native_module_code_size(module.get());
            // start_compilation
            // functions_are_validated
            self.job.do_async_prepare_native_module(
                module.p(),
                Ptr::to(&mut true),
                Ptr::to(&mut false),
                code_size_estimate.p(),
            );
            return;
        }
        // Record the size of the wire bytes and the number of functions. In
        // synchronous and asynchronous (non-streaming) compilation, this happens in
        // {decode_wasm_module}.
        let module_size_histogram = isolate.counters().wasm_wasm_module_size_bytes();
        module_size_histogram.add_sample(self.job.wire_bytes.module_bytes().length());
        let num_functions_histogram = isolate.counters().wasm_functions_per_wasm_module();
        num_functions_histogram.add_sample(self.num_functions);
        rt::scoped!(shared_ptr<NativeModule>, final_native_module = shared_ptr::new_copy(self.job.new_native_module));
        let mut cache_hit = false;
        if !final_native_module.to_bool() {
            // We are processing a WebAssembly module without code section. Create the
            // native module now (would otherwise happen in {PrepareNativeModule} or
            // {process_code_section_header}).
            let code_size_estimate_2: usize = 0;
            {
                rt::scoped!(
                    TupleNativeModule,
                    t = self
                        .job
                        .get_or_create_native_module(shared_ptr::from_shared_ptr_2(module.p()), code_size_estimate_2)
                );
                Ptr::to(&mut tie_with_2_args(final_native_module.p(), cache_hit.p())).assign_move::<bool, _>(t.p());
            }
            if !cache_hit {
                // Modules without code sections are not initialized via the normal path
                // (as {process_code_section_header} is never called). Thus initialize
                // compilation progress here.
                impl_mut(final_native_module.compilation_state()).initialize_compilation_progress(Ptr::null());
            }
        } else {
            rt::temp!(t, UniqueArray<u8>);
            final_native_module.set_wire_bytes({
                t.p().construct(self.job.bytes_copy.p());
                t.live()
            });
        }
        if V8_FLAGS.wasm_num_compilation_tasks.to_value() == 0 || FlagValues::WASM_JITLESS.to_value() {
            // In single-threaded mode there are no worker tasks that will do the
            // compilation. We call {wait_for_blocking_compile_job} here so that the current
            // thread participates and finishes the compilation.
            impl_mut(final_native_module.compilation_state()).wait_for_blocking_compile_job();
        }
        // Only decrement the finisher count *after* setting the wire bytes. The
        // native module needs to be ready to use when the last finisher is done.
        let needs_finish = self.job.decrement_and_check_finisher_count();
        if !cache_hit && needs_finish {
            let failed = self.job.new_native_module.compilation_state().failed();
            final_native_module.assign_move(Ptr::to(
                &mut rt::scoped(get_wasm_engine().update_native_module_cache(
                    failed,
                    shared_ptr::new_copy(self.job.new_native_module),
                    isolate,
                ))
                .0,
            ));
            self.m().owns_cache_entry = false;
            if failed {
                self.job.do_sync::<AsyncCompileJobFail, Ptr<[i8; 24]>, [i8; 24]>(Ptr::new(rt::literal(
                    b"CompilationState failed\0",
                )));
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
            self.job.do_sync::<FinishCompilation, shared_ptr<NativeModule>, _>(final_native_module.p());
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn on_abort(&self) {
        trace_streaming!(c"Abort stream...\n".p());
        if self.validate_functions_job_handle.to_bool() {
            self.validate_functions_job_handle.cancel();
            self.validate_functions_job_handle.reset::<(), (), (), ()>(Ptr::null());
        }
        if self.owns_cache_entry {
            // Clean up the temporary cache entry.
            get_wasm_engine().streaming_compilation_failed(
                self.prefix_hasher.hash(),
                self.job.enabled_features,
                self.job.compile_imports.p(),
            );
            self.m().owns_cache_entry = false;
        }
        // {Abort} invalidates the {AsyncCompileJob}, which in turn deletes {this}.
        self.job.abort();
    }

    pub unsafe fn deserialize(
        &self,
        module_bytes: Vector<u8>,
        wire_bytes: Ptr<UniqueArray<u8>>,
        can_finish_synchronously: bool,
    ) -> bool {
        let isolate = self.job.isolate_specific_info.isolate;
        // deserialize_native_module assumes that it is executed in a HandleScope, and
        // that a context is set on the isolate.
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(
            saved_context = SaveAndSwitchContext::construct(
                isolate,
                Tagged::from_tagged(self.job.isolate_specific_info.native_context.deref())
            )
        );
        // TODO(clemensb): `deserialize_native_module` should actually return a
        // `shared_ptr<NativeModule>`.
        let mut module_object = <DirectHandle<WasmModuleObject>>::new();
        if !deserialize_native_module(
            isolate,
            self.job.enabled_features,
            module_bytes,
            wire_bytes,
            self.job.compile_imports.p(),
            self.job.stream.url().to_basic_string_view(),
        )
        .to_handle(module_object.p())
        {
            return false;
        }
        // DCHECK_NULL(job->new_native_module);
        rt::scoped!(CppGCManagedPtr<NativeModule>, deserialized_native_module = module_object.native_module());
        self.job.m().wire_bytes = ModuleWireBytes::new(deserialized_native_module.arrow_mut().wire_bytes());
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
            && !isolate.is_executing_api_interrupt()
            && isolate.is_javascript_execution_allowed()
        {
            self.job.finish_compile(
                deserialized_native_module.as_shared_ptr_move(),
                module_object,
                /* cache_hit= */ false,
            );
        } else {
            let mut global_module_object = isolate.global_handles().create(module_object.deref());
            self.job.do_sync_finish_compilation(
                Ptr::to(&mut rt::scoped(deserialized_native_module.as_shared_ptr_move()).0),
                global_module_object.p(),
            );
        }
        true
    }
}

impl CompilationStateImpl {
    pub unsafe fn construct(
        &self,
        native_module: Ptr<shared_ptr<NativeModule>>,
        detected_features: WasmDetectedFeatures,
    ) {
        self.m().native_module = native_module.get();
        self.m().native_module_weak = weak_ptr::from_shared_ptr(*native_module);
        self.m().compile_failed = AtomicBool::from_value(false);
        self.m().compile_cancelled = AtomicBool::from_value(false);
        self.compilation_unit_queues
            .construct(native_module.num_imported_functions() as i32, native_module.num_declared_functions() as i32);
        self.mutex.construct();
        self.m().blocking_liftoff_compile_job = unique_ptr::<JobHandle, default_delete<JobHandle>>::new();
        self.m().nonblocking_compile_job = unique_ptr::<JobHandle, default_delete<JobHandle>>::new();
        self.m().compilation_id = Self::INVALID_COMPILATION_ID;
        self.m().detected_features = AtomicWasmDetectedFeatures::from_value(detected_features);
        self.m().wire_bytes_storage = <shared_ptr<WireBytesStorage>>::new();
        self.callbacks_mutex.construct();
        self.m().callbacks = VectorCompilationEventCallback::new();
        self.m().finished_events = <EnumSet<CompilationEvent>>::new();
        self.m().outstanding_blocking_units = 0;
        self.m().bytes_since_last_chunk = 0;
        self.m().compilation_progress = UniqueArray::<u8>::new();
        self.m().last_nonblocking_compilation_timestamp = TimeTicks::new();
        rt::construct_array(self.publish_state.p().cast::<PublishState>(), rt::len(self.publish_state.p()), |e_1| {
            e_1.construct()
        });
    }

    /// Call right after the constructor, after the {compilation_state} field in
    /// the {NativeModule} has been initialized.
    pub unsafe fn init_compile_job(&self) {
        // DCHECK_NULL(blocking_liftoff_compile_job);
        // DCHECK_NULL(nonblocking_compile_job);
        // Create the job, but don't spawn workers yet. This will happen on
        // {notify_concurrency_increase}.
        self.blocking_liftoff_compile_job.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(
                V8::get_current_platform().create_job(
                    TaskPriority::UserVisible,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(Ptr::to(
                        &mut rt::scoped(make_unique_with_args_background_compile_job(
                            self.native_module_weak,
                            Ptr::to(&mut CompilationPhase::BlockingLiftoff),
                            Ptr::to(&mut IsolateGroup::current()),
                        ))
                        .0,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_720_VALUE.p() }),
                ),
            )
            .0,
        ));
        self.nonblocking_compile_job.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(
                V8::get_current_platform().create_job(
                    TaskPriority::UserVisible,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(Ptr::to(
                        &mut rt::scoped(make_unique_with_args_background_compile_job(
                            self.native_module_weak,
                            Ptr::to(&mut CompilationPhase::Nonblocking),
                            Ptr::to(&mut IsolateGroup::current()),
                        ))
                        .0,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_181_VALUE.p() }),
                ),
            )
            .0,
        ));
    }

    pub unsafe fn cancel_compilation(&self, cancellation_policy: CancellationPolicy) {
        let _callbacks_guard = rt::scoped(MutexGuard::new(self.callbacks_mutex.p()));
        if matches!(cancellation_policy, CancellationPolicy::CancelInitialCompilation)
            && self.finished_events.contains(CompilationEvent::FinishedBlockingCompilation)
        {
            // Initial compilation already finished; cannot be cancelled.
            return;
        }
        // std::memory_order_relaxed is sufficient because no other state is
        // synchronized with |compile_cancelled|.
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &self.compile_cancelled,
            true,
            MEMORY_ORDER_RELAXED,
        );
        // No more callbacks after abort.
        self.callbacks.clear_2();
    }

    pub unsafe fn cancelled(&self) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.compile_cancelled, MEMORY_ORDER_RELAXED)
    }

    /// Apply eager tier-up to the initial compilation progress, updating all
    /// internal fields accordingly.
    pub unsafe fn apply_eager_tier_up_to_initial_progress(&self, hint_idx: usize) {
        // Get old information.
        let progress = self.compilation_progress.index(hint_idx);
        let old_blocking_tier = BitField::<ExecutionTier, 0, 2, u8>::decode::<
            { BitField::<ExecutionTier, 0, 2, u8>::MASK_EXECUTION_TIER },
            { BIT_FIELD_SHIFT_0 },
        >(*progress);
        // Compute new information.
        let new_blocking_tier: ExecutionTier =
            if V8_FLAGS.liftoff.to_value() { ExecutionTier::Liftoff } else { ExecutionTier::Turbofan };
        let new_nonblocking_tier = ExecutionTier::Turbofan;
        *progress.m() = BitField::<ExecutionTier, 0, 2, u8>::update::<
            { BitField::<ExecutionTier, 0, 2, u8>::MASK_EXECUTION_TIER },
            { BIT_FIELD_SHIFT_0 },
            0,
        >(*progress, new_blocking_tier);
        *progress.m() = BitField::<ExecutionTier, 2, 2, u8>::update::<
            { BitField::<ExecutionTier, 2, 2, u8>::MASK_EXECUTION_TIER },
            { BIT_FIELD_SHIFT_2 },
            0,
        >(*progress, new_nonblocking_tier);
        // Update counter for outstanding blocking units.
        self.m().outstanding_blocking_units =
            self.outstanding_blocking_units.wrapping_add(1 - !matches!(old_blocking_tier, ExecutionTier::None) as i32);
    }

    /// Apply a compilation priority hint to initial compilation progress,
    /// updating all internal fields accordingly.
    pub unsafe fn apply_compilation_priority_to_initial_progress(
        &self,
        hint_idx: usize,
        priority: CompilationPriority,
    ) {
        // Get old information.
        let progress = self.compilation_progress.index(hint_idx);
        let old_blocking_tier = BitField::<ExecutionTier, 0, 2, u8>::decode::<
            { BitField::<ExecutionTier, 0, 2, u8>::MASK_EXECUTION_TIER },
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
            if V8_FLAGS.liftoff.to_value() { ExecutionTier::Liftoff } else { ExecutionTier::Turbofan };
        let new_nonblocking_tier: ExecutionTier =
            if optimization_priority_not_finite || !V8_FLAGS.liftoff.to_value() || V8_FLAGS.liftoff_only.to_value() {
                ExecutionTier::None
            } else {
                ExecutionTier::Turbofan
            };
        *progress.m() = BitField::<ExecutionTier, 0, 2, u8>::update::<
            { BitField::<ExecutionTier, 0, 2, u8>::MASK_EXECUTION_TIER },
            { BIT_FIELD_SHIFT_0 },
            0,
        >(*progress, new_blocking_tier);
        *progress.m() = BitField::<ExecutionTier, 2, 2, u8>::update::<
            { BitField::<ExecutionTier, 2, 2, u8>::MASK_EXECUTION_TIER },
            { BIT_FIELD_SHIFT_2 },
            0,
        >(*progress, new_nonblocking_tier);
        // Update counter for outstanding blocking units.
        self.m().outstanding_blocking_units =
            self.outstanding_blocking_units.wrapping_add(1 - !matches!(old_blocking_tier, ExecutionTier::None) as i32);
    }

    /// Use PGO information to choose a better initial compilation progress
    /// (tiering decisions).
    pub unsafe fn apply_pgo_info_to_initial_progress(&self, pgo_info: Ptr<ProfileInformation>) {
        // Functions that were executed in the profiling run are eagerly compiled to
        // Liftoff.
        let module = self.native_module.module();
        let range = pgo_info.executed_functions();
        for at_1 in rt::each(range.begin(), range.end()) {
            let func_index = *at_1 as i32;
            let progress = self.compilation_progress.index(declared_function_index(module, func_index) as usize);
            let old_blocking_tier = BitField::<ExecutionTier, 0, 2, u8>::decode::<
                { BitField::<ExecutionTier, 0, 2, u8>::MASK_EXECUTION_TIER },
                { BIT_FIELD_SHIFT_0 },
            >(*progress);
            // If the function is already marked for eager compilation, we are good.
            if !matches!(old_blocking_tier, ExecutionTier::None) {
                continue;
            }
            // Set the blocking tier to Liftoff, so we eagerly compile to Liftoff.
            // TODO(13288): Compile Liftoff code in the background, if lazy compilation
            // is enabled.
            *progress.m() = BitField::<ExecutionTier, 0, 2, u8>::update::<
                { BitField::<ExecutionTier, 0, 2, u8>::MASK_EXECUTION_TIER },
                { BIT_FIELD_SHIFT_0 },
                0,
            >(*progress, ExecutionTier::Liftoff);
            self.m().outstanding_blocking_units = self.outstanding_blocking_units.wrapping_add(1);
        }
        // Functions that were tiered up during PGO generation are eagerly compiled to
        // TurboFan (in the background, not blocking instantiation).
        let range_2 = pgo_info.tiered_up_functions();
        for at_2 in rt::each(range_2.begin(), range_2.end()) {
            let func_index = *at_2 as i32;
            let progress = self.compilation_progress.index(declared_function_index(module, func_index) as usize);
            let old_blocking_tier = BitField::<ExecutionTier, 0, 2, u8>::decode::<
                { BitField::<ExecutionTier, 0, 2, u8>::MASK_EXECUTION_TIER },
                { BIT_FIELD_SHIFT_0 },
            >(*progress);
            let old_nonblocking_tier = BitField::<ExecutionTier, 2, 2, u8>::decode::<
                { BitField::<ExecutionTier, 2, 2, u8>::MASK_EXECUTION_TIER },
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
            *progress.m() = BitField::<ExecutionTier, 2, 2, u8>::update::<
                { BitField::<ExecutionTier, 2, 2, u8>::MASK_EXECUTION_TIER },
                { BIT_FIELD_SHIFT_2 },
                0,
            >(*progress, ExecutionTier::Turbofan);
        }
    }

    /// Apply PGO information to a fully initialized compilation state. Also
    /// trigger compilation as needed.
    pub unsafe fn apply_pgo_info_late(&self, pgo_info: Ptr<ProfileInformation>) {
        let module = self.native_module.module();
        rt::scoped!(CompilationUnitBuilder, builder = CompilationUnitBuilder::new(self.native_module));
        let _guard = rt::scoped(MutexGuard::new(self.callbacks_mutex.p()));
        // Functions that were executed in the profiling run are eagerly compiled to
        // Liftoff (in the background).
        let range = pgo_info.executed_functions();
        for at_1 in rt::each(range.begin(), range.end()) {
            let func_index = *at_1 as i32;
            let progress = self.compilation_progress.index(declared_function_index(module, func_index) as usize);
            let old_blocking_tier = BitField::<ExecutionTier, 0, 2, u8>::decode::<
                { BitField::<ExecutionTier, 0, 2, u8>::MASK_EXECUTION_TIER },
                { BIT_FIELD_SHIFT_0 },
            >(*progress);
            // If the function is already marked for eager compilation, we are good.
            if !matches!(old_blocking_tier, ExecutionTier::None) {
                continue;
            }
            // If we already compiled Liftoff or TurboFan code, we are also good.
            let reached_tier = BitField::<ExecutionTier, 4, 2, u8>::decode::<
                { BitField::<ExecutionTier, 4, 2, u8>::MASK_EXECUTION_TIER },
                { BIT_FIELD_SHIFT_4 },
            >(*progress);
            if reached_tier as i8 >= ExecutionTier::Liftoff as i8 {
                continue;
            }
            // Set the blocking tier to Liftoff and schedule a compilation unit.
            *progress.m() = BitField::<ExecutionTier, 0, 2, u8>::update::<
                { BitField::<ExecutionTier, 0, 2, u8>::MASK_EXECUTION_TIER },
                { BIT_FIELD_SHIFT_0 },
                0,
            >(*progress, ExecutionTier::Liftoff);
            // Add this as a "nonblocking unit" since it does not contribute to initial
            // compilation ("blocking compilation finished" might already be triggered).
            // TODO(clemensb): Avoid scheduling both a Liftoff and a TurboFan unit, or
            // prioritize Liftoff when executing the units.
            builder.add_nonblocking_unit(func_index, ExecutionTier::Liftoff, ALREADY_VALIDATED);
        }
        // Functions that were tiered up during PGO generation are eagerly compiled to
        // TurboFan in the background.
        let range_2 = pgo_info.tiered_up_functions();
        for at_2 in rt::each(range_2.begin(), range_2.end()) {
            let func_index = *at_2 as i32;
            let progress = self.compilation_progress.index(declared_function_index(module, func_index) as usize);
            let old_blocking_tier = BitField::<ExecutionTier, 0, 2, u8>::decode::<
                { BitField::<ExecutionTier, 0, 2, u8>::MASK_EXECUTION_TIER },
                { BIT_FIELD_SHIFT_0 },
            >(*progress);
            let old_nonblocking_tier = BitField::<ExecutionTier, 2, 2, u8>::decode::<
                { BitField::<ExecutionTier, 2, 2, u8>::MASK_EXECUTION_TIER },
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
            let reached_tier = BitField::<ExecutionTier, 4, 2, u8>::decode::<
                { BitField::<ExecutionTier, 4, 2, u8>::MASK_EXECUTION_TIER },
                { BIT_FIELD_SHIFT_4 },
            >(*progress);
            if matches!(reached_tier, ExecutionTier::Turbofan) {
                continue;
            }
            // Set nonblocking tier to TurboFan and schedule a compilation unit.
            *progress.m() = BitField::<ExecutionTier, 2, 2, u8>::update::<
                { BitField::<ExecutionTier, 2, 2, u8>::MASK_EXECUTION_TIER },
                { BIT_FIELD_SHIFT_2 },
                0,
            >(*progress, ExecutionTier::Turbofan);
            builder.add_nonblocking_unit(func_index, ExecutionTier::Turbofan, ALREADY_VALIDATED);
        }
        builder.commit();
    }

    /// Initialize compilation progress. Set compilation tiers to expect for
    /// blocking and nonblocking compilation. Must be set before
    /// {commit_compilation_units} is invoked which triggers background compilation.
    pub unsafe fn initialize_compilation_progress(&self, pgo_info: Ptr<ProfileInformation>) {
        rt::dcheck!(!self.failed());
        let _guard = rt::scoped(MutexGuard::new(self.callbacks_mutex.p()));
        if !FlagValues::WASM_JITLESS.to_value() {
            let module = self.native_module.module();
            rt::dcheck!(0 == self.outstanding_blocking_units);
            // Compute the default compilation progress for all functions, and set it.
            let default_tiers = get_default_tiers_per_module(
                self.native_module,
                self.native_module.is_in_debug_state(),
                V8_FLAGS.wasm_lazy_compilation.to_value(),
            );
            let default_progress =
                BitField::<ExecutionTier, 0, 2, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(default_tiers.blocking_tier)
                    | BitField::<ExecutionTier, 2, 2, u8>::encode::<{ BIT_FIELD_SHIFT_2 }>(
                        default_tiers.nonblocking_tier,
                    )
                    | BitField::<ExecutionTier, 4, 2, u8>::encode::<{ BIT_FIELD_SHIFT_4 }>(ExecutionTier::None);
            // DCHECK_NULL(compilation_progress);
            {
                rt::object!(
                    t = UniqueArray::<u8>::make_with_init(module.num_declared_functions as usize, default_progress)
                );
                self.compilation_progress.assign(t);
            }
            if !matches!(default_tiers.blocking_tier, ExecutionTier::None) {
                self.m().outstanding_blocking_units =
                    self.outstanding_blocking_units.wrapping_add(module.num_declared_functions as i32);
            }
            if self.native_module.enabled_features().has_compilation_hints() {
                let begin = module.compilation_priorities.begin_2();
                let end = module.compilation_priorities.end_3();
                while ne_tree_const_iterator(begin, end) {
                    'next: {
                        let pair { first: function_index, second: compilation_priority } = *begin.deref();
                        // If an imported function has a compilation hint, ignore it.
                        if function_index < module.num_imported_functions {
                            break 'next;
                        }
                        let declared_function_index = function_index.wrapping_sub(module.num_imported_functions);
                        // If a function index is out of bounds, ignore it.
                        if declared_function_index >= module.num_declared_functions {
                            break 'next;
                        }
                        self.apply_compilation_priority_to_initial_progress(
                            declared_function_index as usize,
                            compilation_priority,
                        );
                    }
                    begin.inc();
                }
            }
            // Apply --wasm-eager-tier-up-function, if given.
            if V8_FLAGS.wasm_eager_tier_up_function.to_value() >= 0
                && !V8_FLAGS.liftoff_only.to_value()
                && matches!(self.native_module.is_in_debug_state(), DebugState::NotDebugging)
                && V8_FLAGS.wasm_eager_tier_up_function.to_value() as u32 >= module.num_imported_functions
                && (V8_FLAGS.wasm_eager_tier_up_function.to_value() as u32 as usize) < module.functions.size()
            {
                let func_idx = (V8_FLAGS.wasm_eager_tier_up_function.to_value() as u32)
                    .wrapping_sub(module.num_imported_functions);
                self.apply_eager_tier_up_to_initial_progress(func_idx as usize);
            }
        }
        // Apply PGO information, if available.
        if !pgo_info.is_null() {
            self.apply_pgo_info_to_initial_progress(pgo_info);
        }
        // Trigger callbacks if module needs no blocking or nonblocking compilation.
        // This can be the case for an empty or fully lazy module.
        self.trigger_outstanding_callbacks(true);
    }

    /// Adds compilation units for another function to the
    /// {CompilationUnitBuilder}. This function is the streaming compilation
    /// equivalent to {initialize_compilation_units}.
    /// Returns true if it created at least one compilation unit.
    pub unsafe fn initialize_compilation_unit_for_single_function(
        &self,
        builder: Ptr<CompilationUnitBuilder>,
        function_index: i32,
        validation: Validation,
    ) -> bool {
        if FlagValues::WASM_JITLESS.to_value() {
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
        let function_progress = *self
            .compilation_progress
            .index(declared_function_index(self.native_module.module(), function_index) as usize);
        let required_blocking_tier = BitField::<ExecutionTier, 0, 2, u8>::decode::<
            { BitField::<ExecutionTier, 0, 2, u8>::MASK_EXECUTION_TIER },
            { BIT_FIELD_SHIFT_0 },
        >(function_progress);
        let required_nonblocking_tier = BitField::<ExecutionTier, 2, 2, u8>::decode::<
            { BitField::<ExecutionTier, 2, 2, u8>::MASK_EXECUTION_TIER },
            { BIT_FIELD_SHIFT_2 },
        >(function_progress);
        let reached_tier = BitField::<ExecutionTier, 4, 2, u8>::decode::<
            { BitField::<ExecutionTier, 4, 2, u8>::MASK_EXECUTION_TIER },
            { BIT_FIELD_SHIFT_4 },
        >(function_progress);
        let mut created_units = false;
        if (reached_tier as i8) < required_blocking_tier as i8 {
            builder.add_blocking_liftoff_unit(function_index, required_blocking_tier, validation);
            created_units = true;
        }
        if (reached_tier as i8) < required_nonblocking_tier as i8 && required_blocking_tier != required_nonblocking_tier
        {
            builder.add_nonblocking_unit(function_index, required_nonblocking_tier, validation);
            created_units = true;
        }
        created_units
    }

    /// Initializes compilation units based on the information encoded in the
    /// {compilation_progress}.
    pub unsafe fn initialize_compilation_units(
        &self,
        mut builder: unique_ptr<CompilationUnitBuilder, default_delete<CompilationUnitBuilder>>,
    ) {
        let _builder = rt::guard(builder.p());
        if FlagValues::WASM_JITLESS.to_value() {
            return;
        }
        {
            let _guard = rt::scoped(MutexGuard::new(self.callbacks_mutex.p()));
            let module = self.native_module.module();
            // DCHECK_EQ(module->num_declared_functions, compilation_progress.size());
            let start = module.num_imported_functions as i32;
            let end = start.wrapping_add(module.num_declared_functions as i32);
            for func_index in start..end {
                self.initialize_compilation_unit_for_single_function(builder.get(), func_index, ALREADY_VALIDATED);
            }
        }
        builder.commit();
    }

    pub unsafe fn initialize_compilation_progress_after_deserialization(
        &self,
        lazy_functions: Vector<i32>,
        eager_functions: Vector<i32>,
    ) {
        let module = self.native_module.module();
        {
            let _guard = rt::scoped(MutexGuard::new(self.callbacks_mutex.p()));
            // DCHECK_NULL(compilation_progress);
            // Initialize the compilation progress as if everything was
            // TurboFan-compiled.
            let progress_after_turbofan_deserialization: u8 = 41;
            {
                rt::object!(
                    t = UniqueArray::<u8>::make_with_init(
                        module.num_declared_functions as usize,
                        progress_after_turbofan_deserialization
                    )
                );
                self.compilation_progress.assign(t);
            }
            // Update compilation state for lazy functions.
            let progress_for_lazy_functions: u8 = 0;
            for func_index in rt::values(lazy_functions.begin(), lazy_functions.end()) {
                *self.compilation_progress.index(declared_function_index(module, func_index) as usize).m() =
                    progress_for_lazy_functions;
            }
            // Update compilation state for eagerly compiled functions.
            let not_lazy = false;
            let default_tiers =
                get_default_tiers_per_module(self.native_module, self.native_module.is_in_debug_state(), not_lazy);
            let progress_for_eager_functions =
                BitField::<ExecutionTier, 0, 2, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(default_tiers.blocking_tier)
                    | BitField::<ExecutionTier, 2, 2, u8>::encode::<{ BIT_FIELD_SHIFT_2 }>(
                        default_tiers.nonblocking_tier,
                    )
                    | BitField::<ExecutionTier, 4, 2, u8>::encode::<{ BIT_FIELD_SHIFT_4 }>(ExecutionTier::None);
            for func_index in rt::values(eager_functions.begin(), eager_functions.end()) {
                // Check that {func_index} is not contained in {lazy_functions}.
                // DCHECK_EQ(compilation_progress[declared_function_index(module, func_index)],
                //     kProgressAfterTurbofanDeserialization);
                *self.compilation_progress.index(declared_function_index(module, func_index) as usize).m() =
                    progress_for_eager_functions;
            }
            rt::dcheck!(!matches!(default_tiers.blocking_tier, ExecutionTier::None));
            self.m().outstanding_blocking_units =
                self.outstanding_blocking_units.wrapping_add(eager_functions.size() as i32);
            // Blocking compilation is done if we do not have any Liftoff functions to
            // compile.
            if eager_functions.empty() || V8_FLAGS.wasm_lazy_compilation.to_value() {
                self.finished_events.add(CompilationEvent::FinishedBlockingCompilation);
            }
        }
        rt::scoped!(unique_ptr<CompilationUnitBuilder, default_delete<CompilationUnitBuilder>>, builder = make_unique::<_, unique_ptr<CompilationUnitBuilder, default_delete<CompilationUnitBuilder>>>(CompilationUnitBuilder::new(self.native_module)));
        self.initialize_compilation_units(unique_ptr::new_move(builder.p()));
        if !V8_FLAGS.wasm_lazy_compilation.to_value() {
            self.wait_for_blocking_compile_job();
        }
    }

    /// Add the callback to be called on compilation events. Needs to be
    /// set before {commit_compilation_units} is run to ensure that it receives all
    /// events. The callback object must support being deleted from any thread.
    pub unsafe fn add_callback(
        &self,
        mut callback: unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>,
    ) {
        let _callback = rt::guard(callback.p());
        let _callbacks_guard = rt::scoped(MutexGuard::new(self.callbacks_mutex.p()));
        // Immediately trigger events that already happened.
        {
            let mut t = rt::room!([CompilationEvent; 2]);
            *t.p().cast::<CompilationEvent>().m() = CompilationEvent::FinishedBlockingCompilation;
            *t.p().cast::<CompilationEvent>().add(1).m() = CompilationEvent::FailedCompilation;
            let range = initializer_list::<CompilationEvent>::of(t.p().raw());
            for event in rt::values(range.begin(), range.end()) {
                if self.finished_events.contains(event) {
                    callback.call(event);
                }
            }
        }
        let final_events = EnumSet::<CompilationEvent, i32> { bits: 4, _of: PhantomData };
        if !self.finished_events.contains_any(final_events) {
            self.callbacks.emplace_back_with_arg::<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>, _>(callback.p());
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Inserts new functions to compile and kicks off compilation.
    pub unsafe fn commit_compilation_units(
        &self,
        blocking_liftoff_units: Vector<WasmCompilationUnit>,
        nonblocking_units: Vector<WasmCompilationUnit>,
    ) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if !blocking_liftoff_units.empty() || !nonblocking_units.empty() {
            self.compilation_unit_queues.add_units(
                blocking_liftoff_units,
                nonblocking_units,
                self.native_module.module(),
            );
        }
        if !blocking_liftoff_units.empty() {
            // DCHECK(blocking_liftoff_compile_job->is_valid());
            self.blocking_liftoff_compile_job.notify_concurrency_increase();
        }
        if !nonblocking_units.empty() {
            // DCHECK(nonblocking_compile_job->is_valid());
            self.nonblocking_compile_job.notify_concurrency_increase();
        }
    }

    pub unsafe fn commit_nonblocking_compilation_unit(&self, mut unit: WasmCompilationUnit) {
        self.commit_compilation_units(Vector::new(), Vector::with_data(unit.p(), 1));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_nonblocking_priority_compilation_unit(&self, unit: WasmCompilationUnit, priority: usize) {
        self.compilation_unit_queues.add_nonblocking_priority_unit(unit, priority);
        // We should not have a {CodeSpaceWriteScope} open at this point, as
        // {notify_concurrency_increase} can spawn new threads which could inherit PKU
        // permissions (which would be a security issue).
        self.nonblocking_compile_job.notify_concurrency_increase();
    }

    pub unsafe fn get_queue_for_compile_task(&self, task_id: i32) -> Ptr<CompilationUnitQueuesQueue> {
        self.compilation_unit_queues.get_queue_for_task(task_id)
    }

    pub unsafe fn get_next_compilation_unit(
        &self,
        queue: Ptr<CompilationUnitQueuesQueue>,
        phase: CompilationPhase,
    ) -> optional_3<WasmCompilationUnit> {
        self.compilation_unit_queues.get_next_unit(queue, phase)
    }

    /// If {batch_finished} is false, the calling thread will publish more code
    /// soon, hence do not trigger code caching yet.
    pub unsafe fn on_finished_units(&self, code_vector: Vector<Ptr<WasmCode>>, batch_finished: bool) {
        let _guard = rt::scoped(MutexGuard::new(self.callbacks_mutex.p()));
        // Assume an order of execution tiers that represents the quality of their
        // generated code.
        const {
            assert!(
                (ExecutionTier::None as i8) < ExecutionTier::Liftoff as i8
                    && (ExecutionTier::Liftoff as i8) < ExecutionTier::Turbofan as i8,
                "Assume an order on execution tiers"
            )
        };
        // DCHECK_EQ(compilation_progress.size(), native_module->module()->num_declared_functions);
        if !FlagValues::WASM_JITLESS.to_value() {}
        let mut has_nonblocking_code = false;
        for i in 0..code_vector.size() {
            let code = *code_vector.index(i);
            rt::dcheck!(!code.is_null());
            rt::dcheck!((code.index() as i128) < self.native_module.num_functions() as i128);
            has_nonblocking_code |= matches!(code.tier(), ExecutionTier::Turbofan);
            if code.index() < self.native_module.num_imported_functions() as i32 {
                // Import wrapper.
                rt::dcheck!(matches!(code.tier(), ExecutionTier::Turbofan));
                self.m().outstanding_blocking_units = self.outstanding_blocking_units.wrapping_sub(1);
            } else {
                // Function.
                rt::dcheck!(!matches!(code.tier(), ExecutionTier::None));
                // Read function's compilation progress.
                // This view on the compilation progress may differ from the actually
                // compiled code. Any lazily compiled function does not contribute to the
                // compilation progress but may publish code to the code manager.
                let function_progress = self
                    .compilation_progress
                    .index(declared_function_index(self.native_module.module(), code.index()) as usize);
                let required_blocking_tier = BitField::<ExecutionTier, 0, 2, u8>::decode::<
                    { BitField::<ExecutionTier, 0, 2, u8>::MASK_EXECUTION_TIER },
                    { BIT_FIELD_SHIFT_0 },
                >(*function_progress);
                let reached_tier = BitField::<ExecutionTier, 4, 2, u8>::decode::<
                    { BitField::<ExecutionTier, 4, 2, u8>::MASK_EXECUTION_TIER },
                    { BIT_FIELD_SHIFT_4 },
                >(*function_progress);
                // Check whether required blocking tier is reached.
                if (reached_tier as i8) < required_blocking_tier as i8
                    && required_blocking_tier as i8 <= code.tier() as i8
                {
                    rt::dcheck!(self.outstanding_blocking_units > 0);
                    self.m().outstanding_blocking_units = self.outstanding_blocking_units.wrapping_sub(1);
                }
                if matches!(code.tier(), ExecutionTier::Turbofan) {
                    self.m().bytes_since_last_chunk =
                        self.bytes_since_last_chunk.wrapping_add(code.instructions().size());
                }
                // Update function's compilation progress.
                if code.tier() as i8 > reached_tier as i8 {
                    *function_progress.m() = BitField::<ExecutionTier, 4, 2, u8>::update::<
                        { BitField::<ExecutionTier, 4, 2, u8>::MASK_EXECUTION_TIER },
                        { BIT_FIELD_SHIFT_4 },
                        0,
                    >(*function_progress, code.tier());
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
                let published_code_is_liftoff = move |index: i32| -> bool {
                    let code = self.native_module.get_code(index as u32);
                    if code.is_null() {
                        return false;
                    }
                    code.is_liftoff()
                };
                if V8_FLAGS.wasm_deopt.to_value() && published_code_is_liftoff(code.index()) {
                    // Setting the reached tier below the blocking tier would create an
                    // inconsistent state and has actually led to crashes before (see
                    // https://crbug.com/379086474).
                    rt::dcheck!(required_blocking_tier as i8 <= ExecutionTier::Liftoff as i8);
                    *function_progress.m() = BitField::<ExecutionTier, 4, 2, u8>::update::<
                        { BitField::<ExecutionTier, 4, 2, u8>::MASK_EXECUTION_TIER },
                        { BIT_FIELD_SHIFT_4 },
                        0,
                    >(*function_progress, ExecutionTier::Liftoff);
                    self.compilation_unit_queues.allow_another_top_tier_job(code.index() as u32);
                }
                rt::dcheck!(0 <= self.outstanding_blocking_units);
            }
        }
        // Update the {last_nonblocking_compilation_timestamp} if it is set (i.e. a
        // delayed task has already been spawned).
        if has_nonblocking_code && !self.last_nonblocking_compilation_timestamp.is_null() {
            self.m().last_nonblocking_compilation_timestamp = TimeTicks::now();
        }
        self.trigger_outstanding_callbacks(batch_finished);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TriggerCodeCachingAfterTimeoutTask {
    pub base: Task,
    pub native_module: weak_ptr<NativeModule>,
}

rt::derives!(TriggerCodeCachingAfterTimeoutTask, base: Task);

impl TriggerCodeCachingAfterTimeoutTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<TriggerCodeCachingAfterTimeoutTaskVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TRIGGER_CODE_CACHING_AFTER_TIMEOUT_TASK_VTABLE));
        self.native_module.destroy();
        Task::destroy(self);
    }

    #[inline]
    pub unsafe fn new(mut native_module: weak_ptr<NativeModule>) -> Self {
        let _native_module = rt::guard(native_module.p());
        let mut this = Self { base: Task::new(), native_module: weak_ptr::new_move(native_module.p()) };
        this.vptr = Ptr::new(rt::table!(TRIGGER_CODE_CACHING_AFTER_TIMEOUT_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::scoped!(shared_ptr<NativeModule>, native_module = self.native_module.lock());
        if native_module.to_bool() {
            impl_mut(native_module.compilation_state()).trigger_caching_after_timeout();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TriggerCodeCachingAfterTimeoutTaskVtable {
    pub destroy: unsafe fn(*mut TriggerCodeCachingAfterTimeoutTask),
    pub delete: unsafe fn(*mut TriggerCodeCachingAfterTimeoutTask),
    pub run: unsafe fn(*mut TriggerCodeCachingAfterTimeoutTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static TRIGGER_CODE_CACHING_AFTER_TIMEOUT_TASK_VTABLE: rt::Const<(
    rt::VTable<TriggerCodeCachingAfterTimeoutTaskVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TriggerCodeCachingAfterTimeoutTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
    },
},));

rt::forward!(TriggerCodeCachingAfterTimeoutTask as NewWithNativeModule<weak_ptr<NativeModule>>: new(native_module: weak_ptr<NativeModule>) -> Self = Self::new);

impl CompilationStateImpl {
    /// Trigger callbacks according to the internal counters below
    /// (outstanding...). See {on_finished_units} for {batch_finished}.
    /// Hold the {callbacks_mutex} when calling this method.
    pub unsafe fn trigger_outstanding_callbacks(&self, batch_finished: bool) {
        let mut triggered_events = <EnumSet<CompilationEvent>>::new();
        if self.outstanding_blocking_units == 0 {
            triggered_events.add(CompilationEvent::FinishedBlockingCompilation);
        }
        // For dynamic tiering, trigger "compilation chunk finished" after a new chunk
        // of size {v8_flags.wasm_caching_threshold}.
        // Only emit the FinishedCompilationChunk event after
        // FinishedBlockingCompilation, and only when a non-zero amount of code has
        // been generated (the threshold flag could be set to zero).
        if V8_FLAGS.wasm_dynamic_tiering.to_value()
            && batch_finished
            && self.outstanding_blocking_units == 0
            && self.bytes_since_last_chunk > 0
            && V8_FLAGS.wasm_caching_threshold.to_value() as usize <= self.bytes_since_last_chunk
        {
            // Trigger caching immediately if
            // - there is no timeout,
            // - the hard threshold was reached, or
            // - we are running single-threaded.
            if V8_FLAGS.single_threaded.to_value()
                || V8_FLAGS.wasm_caching_timeout_ms.to_value() <= 0
                || V8_FLAGS.wasm_caching_hard_threshold.to_value() as usize <= self.bytes_since_last_chunk
            {
                triggered_events.add(CompilationEvent::FinishedCompilationChunk);
                self.m().bytes_since_last_chunk = 0;
            } else if self.last_nonblocking_compilation_timestamp.is_null() {
                // Trigger a task after the given timeout; that task will only trigger
                // caching if no new code was added until then. Otherwise, it will
                // re-schedule itself.
                V8::get_current_platform().post_delayed_task_on_worker_thread(
                    TaskPriority::UserVisible,
                    unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                        &mut rt::scoped(make_unique_with_args_2::<TriggerCodeCachingAfterTimeoutTask, _, _>(
                            self.native_module_weak,
                        ))
                        .0,
                    )),
                    1e-3 * V8_FLAGS.wasm_caching_timeout_ms.to_value() as f64,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_321_VALUE.p() }),
                );
                // Set the timestamp (will be updated by {on_finished_units} if more
                // nonblocking compilation finished before the delayed task is being run).
                self.m().last_nonblocking_compilation_timestamp = TimeTicks::now();
            }
        }
        if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.compile_failed, MEMORY_ORDER_RELAXED) {
            // *Only* trigger the "failed" event.
            triggered_events = EnumSet::<CompilationEvent, i32> { bits: 4, _of: PhantomData };
        }
        self.trigger_callbacks(triggered_events);
    }

    /// Trigger an exact set of callbacks. Hold the {callbacks_mutex} when calling
    /// this method.
    pub unsafe fn trigger_callbacks(&self, events: EnumSet<CompilationEvent>) {
        if events.empty() {
            return;
        }
        // Don't trigger past events again.
        events.sub_assign(self.finished_events);
        // There can be multiple compilation chunks, thus do not store this.
        self.finished_events.bitor_assign(events.sub_2(CompilationEvent::FinishedCompilationChunk));
        {
            let mut t = rt::room!([pair<CompilationEvent, Ptr<i8>>; 3]);
            *t.p().cast::<pair<CompilationEvent, Ptr<i8>>>().m() =
                make_pair::<CompilationEvent, Ptr<[i8; 23]>, _, Ptr<[i8; 23]>, _, _>(
                    CompilationEvent::FailedCompilation,
                    Ptr::new(rt::literal(b"wasm.CompilationFailed\0")),
                );
            *t.p().cast::<pair<CompilationEvent, Ptr<i8>>>().add(1).m() =
                make_pair::<CompilationEvent, Ptr<[i8; 33]>, _, Ptr<[i8; 33]>, _, _>(
                    CompilationEvent::FinishedBlockingCompilation,
                    Ptr::new(rt::literal(b"wasm.BlockingCompilationFinished\0")),
                );
            *t.p().cast::<pair<CompilationEvent, Ptr<i8>>>().add(2).m() =
                make_pair::<CompilationEvent, Ptr<[i8; 30]>, _, Ptr<[i8; 30]>, _, _>(
                    CompilationEvent::FinishedCompilationChunk,
                    Ptr::new(rt::literal(b"wasm.CompilationChunkFinished\0")),
                );
            let range = initializer_list::<pair<CompilationEvent, Ptr<i8>>>::of(t.p().raw());
            for event in rt::values(range.begin(), range.end()) {
                if !events.contains(event.first) {
                    continue;
                }
                rt::dcheck!(self.compilation_id != Self::INVALID_COMPILATION_ID);
                for callback in rt::each(self.callbacks.begin_mut().__i, self.callbacks.end_mut().__i) {
                    callback.call(event.first);
                }
            }
        }
        if self.outstanding_blocking_units == 0 {
            let new_end = remove_if_trigger_callbacks_closure(
                self.callbacks.begin_mut(),
                self.callbacks.end_mut(),
                TriggerCallbacksClosure { _empty: 0 },
            );
            self.callbacks.erase_wrap_iter_ptr___wrap_iter(
                __wrap_iter::from_ptr(new_end),
                __wrap_iter::from_ptr(self.callbacks.end_mut()),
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
    pub unsafe fn call(
        &self,
        callback: unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>,
    ) -> ReleaseAfterFinalEvent {
        callback.dyn_release_after_final_event()
    }
}

impl CompilationStateImpl {
    /// Called from the delayed task to trigger caching if the timeout
    /// (--wasm-caching-timeout-ms) has passed since the last top-tier compilation.
    /// This either triggers caching or re-schedules the task if more code has
    /// been compiled to the top tier in the meantime.
    pub unsafe fn trigger_caching_after_timeout(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.callbacks_mutex.p()));
        // DCHECK(!last_nonblocking_compilation_timestamp.is_null());
        // It can happen that we reached the hard threshold while waiting for the
        // timeout to expire. In that case, {bytes_since_last_chunk} was reset to
        // zero and might still be below the caching threshold (or zero), so there is
        // nothing new to cache yet.
        if self.bytes_since_last_chunk == 0
            || self.bytes_since_last_chunk < V8_FLAGS.wasm_caching_threshold.to_value() as usize
        {
            self.m().last_nonblocking_compilation_timestamp = TimeTicks::new();
            return;
        }
        let caching_time = self
            .last_nonblocking_compilation_timestamp
            .add(TimeDelta::from_milliseconds(V8_FLAGS.wasm_caching_timeout_ms.to_value() as isize));
        let time_until_caching = caching_time.sub(TimeTicks::now());
        // If we are still half a millisecond or more away from the timeout,
        // reschedule the task. Otherwise, call the caching callback.
        if ge(time_until_caching.cmp(TimeDelta::from_microseconds(500)), CmpUnspecifiedParam { _empty: 0 }) {
            let seconds_remaining = time_until_caching.in_seconds_f();
            V8::get_current_platform().post_delayed_task_on_worker_thread(
                TaskPriority::UserVisible,
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique_with_args_2::<TriggerCodeCachingAfterTimeoutTask, _, _>(
                        self.native_module_weak,
                    ))
                    .0,
                )),
                seconds_remaining,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_452_VALUE.p() }),
            );
            return;
        }
        self.trigger_callbacks(EnumSet::<CompilationEvent, i32> { bits: 2, _of: PhantomData });
        self.m().last_nonblocking_compilation_timestamp = TimeTicks::new();
        self.m().bytes_since_last_chunk = 0;
    }

    pub unsafe fn on_detected_features(&self, detected_features: WasmDetectedFeatures) {
        let new_detected_features = self.update_detected_features(detected_features);
        if new_detected_features.empty() {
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
        // DCHECK(!v8_flags.wasm_lazy_compilation || (!v8_flags.liftoff_only && v8_flags.wasm_eager_tier_up_function >=
        //     0 && static_cast<uint32_t>(v8_flags.wasm_eager_tier_up_function) >=
        //     native_module->num_imported_functions() && static_cast<uint32_t>(v8_flags.wasm_eager_tier_up_function)
        //     < native_module->num_functions()) || (native_module->enabled_features().has_compilation_hints() &&
        //     !native_module->module()->compilation_priorities.empty()));
    }

    /// Update the set of detected features; returns all features that were not
    /// detected before.
    pub unsafe fn update_detected_features(&self, detected_features: WasmDetectedFeatures) -> WasmDetectedFeatures {
        let mut old_features =
            AtomicBaseFalse::<WasmDetectedFeatures, __cxx_atomic_base_impl<WasmDetectedFeatures>>::load(
                &self.detected_features,
                MEMORY_ORDER_RELAXED,
            );
        while !AtomicBaseFalse::<WasmDetectedFeatures, __cxx_atomic_base_impl<WasmDetectedFeatures>>::compare_exchange_weak(&self.detected_features, old_features.p(), WasmDetectedFeatures::from_wasm_detected_feature(old_features.bitor(detected_features.base)), MEMORY_ORDER_RELAXED) {
            // Retry with updated {old_features}.
        }
        WasmDetectedFeatures::from_wasm_detected_feature(detected_features.sub(old_features.base))
    }

    pub unsafe fn publish_compilation_results(
        &self,
        unpublished_code: Ptr<vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>>,
        batch_finished: bool,
    ) {
        if unpublished_code.empty() {
            return;
        }
        rt::object!(
            vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>,
            t = self.publish_code(vector_of(unpublished_code), batch_finished)
        );
    }

    pub unsafe fn publish_code(
        &self,
        ret: Ptr<vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>>,
        code: Vector<UnpublishedWasmCode>,
        batch_finished: bool,
    ) {
        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        self.native_module.publish_code_vector(ret, code);
        let _published_code = rt::guard(ret);
        // Defer logging code in case wire bytes were not fully received yet.
        if self.native_module.log_code() && self.native_module.has_wire_bytes() {
            get_wasm_engine().log_code(vector_of(ret));
        }
        self.on_finished_units(vector_of(ret), batch_finished);
        core::mem::forget(_published_code);
    }

    pub unsafe fn schedule_publish_compilation_results(
        &self,
        unpublished_code: Ptr<vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>>,
        phase: CompilationPhase,
        mut batch_finished: bool,
    ) {
        let state = self.publish_state.p().cast::<PublishState>().offset(phase as isize);
        {
            let _guard = rt::scoped(MutexGuard::new(state.mutex.p()));
            if state.publisher_running {
                // Add new code to the queue and return.
                state.publish_queue.reserve_2(state.publish_queue.size().wrapping_add(unpublished_code.size()));
                for c in rt::each(unpublished_code.begin_mut().__i, unpublished_code.end_mut().__i) {
                    state.publish_queue.emplace_back_with_arg_2::<UnpublishedWasmCode, UnpublishedWasmCode>(c);
                }
                state.m().queued_batch_finished |= batch_finished;
                return;
            }
            state.m().publisher_running = true;
        }
        loop {
            self.publish_compilation_results(
                Ptr::to(&mut rt::scoped(vector::new_move(unpublished_code)).0),
                batch_finished,
            );
            unpublished_code.clear_2();
            // Keep publishing new code that came in.
            let _guard = rt::scoped(MutexGuard::new(state.mutex.p()));
            rt::dcheck!(state.publisher_running);
            if state.publish_queue.empty() {
                state.m().publisher_running = false;
                return;
            }
            unpublished_code.swap(state.publish_queue.p());
            batch_finished = exchange_2(state.queued_batch_finished.p(), false);
        }
    }

    pub unsafe fn num_outstanding_compilations(&self, phase: CompilationPhase) -> usize {
        self.compilation_unit_queues.get_size_for_phase(phase)
    }

    pub unsafe fn set_error(&self) {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &self.compile_cancelled,
            true,
            MEMORY_ORDER_RELAXED,
        );
        if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::exchange(
            &self.compile_failed,
            true,
            MEMORY_ORDER_RELAXED,
        ) {
            // Already failed before.
            return;
        }
        let _callbacks_guard = rt::scoped(MutexGuard::new(self.callbacks_mutex.p()));
        self.trigger_outstanding_callbacks(true);
        self.callbacks.clear_2();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wait_for_blocking_compile_job(&self) {
        if self.blocking_liftoff_compile_job.is_valid() {
            self.blocking_liftoff_compile_job.join();
        }
    }

    pub unsafe fn tier_up_all_functions(&self) {
        let module = self.native_module.module();
        let num_wasm_functions = module.num_declared_functions;
        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        rt::scoped!(CompilationUnitBuilder, builder = CompilationUnitBuilder::new(self.native_module));
        for i in 0..num_wasm_functions {
            let func_index = module.num_imported_functions.wrapping_add(i) as i32;
            let code = self.native_module.get_code(func_index as u32);
            if code.is_null() || !code.is_turbofan() {
                builder.add_nonblocking_unit(func_index, ExecutionTier::Turbofan, ALREADY_VALIDATED);
            }
        }
        builder.commit();
        // Join the compilation, until no compilation units are left anymore.
        let mut delegate = TierUpAllFunctionsDummyDelegate::new();
        execute_compilation_units(
            weak_ptr::new_copy(self.native_module_weak),
            delegate.p().cast(),
            CompilationPhase::Nonblocking,
        );
        // We cannot wait for other compilation threads to finish, so we explicitly
        // compile all functions which are not yet available as TurboFan code.
        for i in 0..num_wasm_functions {
            let func_index = module.num_imported_functions.wrapping_add(i);
            let code = self.native_module.get_code(func_index);
            if code.is_null() || !code.is_turbofan() {
                get_wasm_engine().compile_function(self.native_module, func_index, ExecutionTier::Turbofan);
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

rt::derives!(TierUpAllFunctionsDummyDelegate, base: JobDelegate);

impl TierUpAllFunctionsDummyDelegate {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: JobDelegate::new() };
        this.vptr = Ptr::new(rt::table!(TIER_UP_ALL_FUNCTIONS_DUMMY_DELEGATE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn should_yield(&self) -> bool { false }

    #[inline]
    pub unsafe fn is_joining_thread(&self) -> bool { true }

    #[inline]
    pub unsafe fn notify_concurrency_increase(&self) { unimplemented!() }

    #[inline]
    pub unsafe fn get_task_id(&self) -> u8 { MAIN_TASK_ID }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TierUpAllFunctionsDummyDelegateVtable {
    pub should_yield: unsafe fn(*mut TierUpAllFunctionsDummyDelegate) -> bool,
    pub notify_concurrency_increase: unsafe fn(*mut TierUpAllFunctionsDummyDelegate),
    pub get_task_id: unsafe fn(*mut TierUpAllFunctionsDummyDelegate) -> u8,
    pub is_joining_thread: unsafe fn(*const TierUpAllFunctionsDummyDelegate) -> bool,
}

#[cfg(not(feature = "libv8.so"))]
pub static TIER_UP_ALL_FUNCTIONS_DUMMY_DELEGATE_VTABLE: rt::Const<
    (rt::VTable<TierUpAllFunctionsDummyDelegateVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TierUpAllFunctionsDummyDelegateVtable {
        should_yield: |p0| unsafe { (*p0).should_yield() },
        notify_concurrency_increase: |p0| unsafe { (*p0).notify_concurrency_increase() },
        get_task_id: |p0| unsafe { (*p0).get_task_id() },
        is_joining_thread: |p0| unsafe { (*p0).is_joining_thread() },
    },
},));

pub unsafe fn compile_import_wrapper_for_test(
    isolate: Ptr<Isolate>,
    kind: ImportCallKind,
    sig: Ptr<CanonicalSig>,
    expected_arity: i32,
    suspend: Suspend,
) -> shared_ptr<WasmWrapperHandle> {
    if FlagValues::WASM_JITLESS.to_value() {
        return shared_ptr::from_ptrrtcvoid(Ptr::null());
    }
    get_wasm_import_wrapper_cache()
        .get_compiled(isolate, ImportWrapperCacheKey::new(kind, sig, expected_arity, suspend))
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/module_compiler.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
