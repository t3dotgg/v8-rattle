// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/compiler.cc, src/codegen/compiler.h

use crate::builtin_definitions::builtin;
use crate::imports::stdout;
use crate::include::{v8_isolate, v8_primitive};
use crate::include::v8_callbacks::ModifyCodeGenerationFromStringsResult;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_extension::Extension;
use crate::include::v8_internal::{KB, MB};
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::{Destroy, NULL_MAYBE, NewWithZone};
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_script::{
    BufferPolicy, CachedData, CompilationDetails, ExternalSourceStream, ExternalSourceStreamBase, InMemoryCacheResult,
    NoCacheReason, ScriptCompiler, ScriptCompilerCompileOptions, ScriptType, StreamedSource, StreamedSourceEncoding,
};
use crate::include::v8_unwinder::StateTag;
use crate::include::v8_value::Value;
use crate::lib::atomic::{AtomicBaseTrue, __atomic_base, __cxx_atomic_base_impl, __cxx_atomic_impl, atomic};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, ne_wrap_iter, reverse_iterator};
use crate::lib::memory::{
    ConstructAtClassType, ConstructWithGlobal, Delete, NewWithEntryIndex, UniquePtrArray_2, allocator, default_delete,
    make_unique, make_unique_isolate, make_unique_with_n, unique_ptr,
};
use crate::lib::optional::{NULLOPT, OptionalFnFunction_4, OptionalTimedHistogramScope, optional};
use crate::lib::string::string;
use crate::lib::unordered_map::{UnorderedMapScopeInfoHandle, UnorderedMapScopeInfoTagged, eq};
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::lib::utility::{exchange, pair};
use crate::lib::vector::{
    DeferredFinalizationJobDataList, FinalizeUnoptimizedCompilationDataList, VectorBytecodeArray, VectorScopeInfo,
    VectorSharedFunctionInfoHandle, vector,
};
use crate::src::api::api::Utils;
use crate::src::ast::{ast, ast_value_factory, modules};
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::ast_value_factory::{AstValueFactory, EmptyString};
use crate::src::ast::scopes::{DeclarationScope, DeserializationMode, Scope};
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_eq_4, check_implies, cmp_eq_impl_i32_2, cmp_eq_impl_tagged, unreachable,
    v8_fatal,
};
use crate::src::base::macros::{Use, use_2};
use crate::src::base::platform::elapsed_timer::{ElapsedTimer, ScopedTimer};
use crate::src::base::platform::platform::{PreventNonDefaultParameters, Stack, Thread, ThreadOptions};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{AllowAllocation, CreateSourcePositions, ReportStatisticsMode, SafeHeapObjectSize};
use crate::src::base::vector::ConstVector;
use crate::src::baseline::baseline::{can_compile_with_baseline, generate_baseline_code};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::background_merge_task::{
    BackgroundMergeTask, BackgroundMergeTaskState, NewCompiledDataForCachedSfi,
};
use crate::src::codegen::bailout_reason::{BailoutReason, get_bailout_reason};
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::pending_optimization_table::ManualOptimizationTable;
use crate::src::codegen::reloc_info::{RelocInfo, RelocIterator, RelocIteratorBase};
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::codegen::unoptimized_compilation_info::UnoptimizedCompilationInfo;
use crate::src::common::assert_scope::{DisallowGarbageCollection, DisallowJavascriptExecution};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationType, CachedTieringDecision, ConcurrencyMode, FUNCTION_LITERAL_ID_TOP_LEVEL,
    GarbageCollectionReason, HeapObjectReferenceType, LanguageMode, NO_SOURCE_POSITION, NativesFlag, ParseRestriction,
    ParsingWhileDebugging, PtrComprCageBase, RELAXED_LOAD, RELAXED_STORE, RELEASE_STORE, REPLMode,
    STACK_SPACE_REQUIRED_FOR_COMPILATION, ScopeType, ThreadKind, construct_language_mode, is_concurrent,
    is_synchronous, to_string_concurrency_mode,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::ptr_compr::MainCage;
use crate::src::compiler::turbofan::IsScriptAvailable;
use crate::src::compiler::turbofan_enabled::new_compilation_job;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher;
use crate::src::copies::base::logging::{
    cmp_eq_impl_compilation_job_status, cmp_eq_impl_heap_object, cmp_eq_impl_scope_type,
    cmp_eq_impl_shared_function_info,
};
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::copies::lib::memory::make_unique_background_compile_task;
use crate::src::debug::debug::Debug;
use crate::src::diagnostics::code_tracer::CodeTracerScope;
use crate::src::execution::frames::{DebuggableStackFrameIterator, FrameSummary, JavaScriptFrameSummary};
use crate::src::execution::interrupts_scope::PostponeInterruptsScope;
use crate::src::execution::isolate::{Isolate, NullContextScope, StackLimitCheck};
use crate::src::execution::local_isolate::{LocalIsolate, MutexGuardIfOffThread};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, direct_handle_tagged, direct_handle_tagged_local_isolate, handle,
    handle_local_heap, handle_local_isolate, indirect_handle_with_isolate,
};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::handles::persistent_handles::{PersistentHandles, PersistentHandlesScope};
use crate::src::heap::factory_base;
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::{
    AllocateRaw, AllocateRawWithImmortalMap, AllocationTypeForInPlaceInternalizableString, CanAllocateInReadOnlySpace,
    FactoryBase, GetAndIncNextUniqueSfiId, IndirectHandle, InitAndPublish, NewRawStringWithMap, RootsTable,
    StringTable,
};
use crate::src::heap::heap::Heap;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::{ParkingThread, UnparkedScope};
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::interpreter::{Interpreter, InterpreterCompilationJob};
use crate::src::logging::code_events::{CodeTag, Logger};
use crate::src::logging::counters::{
    AggregatedHistogramTimerScope, Counters, Histogram, NestedTimedHistogram, TimedHistogram,
};
use crate::src::logging::counters_scopes::{LazyTimedHistogramScope, NestedTimedHistogramScope, TimedHistogramScope};
use crate::src::logging::log::{
    TimerEventCompileCode, TimerEventOptimizeCode, TimerEventRecompileSynchronous, TimerEventScope, V8FileLogger,
};
use crate::src::logging::runtime_call_stats::{RuntimeCallStats, WorkerThreadRuntimeCallStats};
use crate::src::maglev::maglev_concurrent_dispatcher::{MaglevCompilationJob, MaglevConcurrentDispatcher};
use crate::src::objects::{off_heap_hash_table, shared_function_info};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{CastTraitsImpl, cast, is, try_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, code_kind_is_stored_in_optimized_code_cache, code_kind_to_string};
use crate::src::objects::compilation_cache_table::{CompilationCacheScriptLookupResult, InfoCellPair};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::debug_objects::{CoverageInfo, DebugInfo};
use crate::src::objects::feedback_cell::{ClosureCountTransition, FeedbackCell};
use crate::src::objects::feedback_vector::{FeedbackMetadata, FeedbackVector};
use crate::src::objects::fixed_array::{
    ArrayList, DEFAULT_MODE, FixedArray, Objects, Objects_2, TaggedArrayBase, TrustedFixedArray, WeakArrayList,
    WeakFixedArray,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::heap_object::{
    CastTraitsScopeInfo, HeapObject, is_bytecode_array, is_bytecode_array_heap_object, is_fixed_array,
    is_fixed_array_heap_object, is_js_error, is_native_context_heap_object,
    is_object_boilerplate_description_heap_object, is_scope_info_heap_object, is_script, is_script_heap_object,
    is_shared_function_info_heap_object, is_string,
};
use crate::src::objects::hole::TheHole;
use crate::src::objects::intl_objects::IsEqualTo;
use crate::src::objects::js_function::{BudgetModification, JSFunction};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{CastTraitsSharedFunctionInfo, Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_false_object, is_undefined, is_uninitialized_hole_object};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::{CompilationKind, OffsetFlag, Script, ScriptCompilationState, ScriptPositionInfo};
use crate::src::objects::shared_function_info::{
    InterpreterData, PreparseData, SharedFunctionInfo, SharedFunctionInfoScriptIterator, UncompiledData,
    UncompiledDataWithPreparseData,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    EqualityType, InternalizedString, SeqOneByteString, SeqTwoByteString, SharedStringAccessGuardIfNeeded, String,
};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion, make_weak};
use crate::src::objects::tagged_impl::{TaggedImpl, print, short_print};
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::{MaybeObject, Union, Union3};
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parser::Parser;
use crate::src::parsing::parsing::{parse_any, parse_program_scope_info};
use crate::src::parsing::pending_compilation_error_handler::{MessageDetails, PendingCompilationErrorHandler, SetString};
use crate::src::parsing::preparse_data::{ConsumedPreparseData, ProducedPreparseData};
use crate::src::parsing::scanner::{DebugMagicCommentLocations, Utf16CharacterStream};
use crate::src::parsing::scanner_character_streams::ScannerStream;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::isolate::{ForSandbox, IsolateForSandbox};
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::snapshot::code_serializer::{AlignedCachedData, CodeSerializer, OffThreadDeserializeData};
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS,
    TraceEventHelper,
};
use crate::src::utils::identity_map::CanonicalHandlesMap;
use crate::src::utils::utils::{BytecodeOffset, get_current_stack_position, print_f, print_f_io_file};
use crate::src::zone::accounting_allocator::AccountingAllocator;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::TracingController;

#[inline]
pub unsafe fn is_maglev_enabled() -> bool { V8_FLAGS.maglev.to_bool() }

#[inline]
pub unsafe fn is_maglev_osr_enabled() -> bool { is_maglev_enabled() && V8_FLAGS.maglev_osr.to_bool() }

/// The V8 compiler API.
///
/// This is the central hub for dispatching to the various compilers within V8.
/// Logic for which compiler to choose and how to wire compilation results into
/// the object heap should be kept inside this class.
///
/// General strategy: Scripts are translated into anonymous functions w/o
/// parameters which then can be executed. If the source code contains other
/// functions, they might be compiled and allocated as part of the compilation
/// of the source code or deferred for lazy compilation at a later point.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Compiler {
    pub _empty: u8,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ClearExceptionFlag {
    KEEP_EXCEPTION,
    CLEAR_EXCEPTION,
}

/// A base class for compilation jobs intended to run concurrent to the main
/// thread. The current state of the job can be checked using {state()}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationJob {
    pub vptr: *const rt::Table,
    pub state: CompilationJobState,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompilationJobStatus {
    SUCCEEDED,
    FAILED,
    RETRY_ON_MAIN_THREAD,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompilationJobState {
    ReadyToPrepare,
    ReadyToExecute,
    ReadyToFinalize,
    Succeeded,
    Failed,
}

impl CompilationJobStatus {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::RETRY_ON_MAIN_THREAD as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl CompilationJob {
    #[inline]
    pub unsafe fn new(initial_state: CompilationJobState) -> Self {
        Self { vptr: rt::table!(COMPILATION_JOB_VTABLE), state: initial_state }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn state(this: *const Self) -> CompilationJobState { (*this).state }

    #[inline]
    pub unsafe fn update_state(
        this: *mut Self,
        status: CompilationJobStatus,
        next_state: CompilationJobState,
    ) -> CompilationJobStatus {
        match status {
            CompilationJobStatus::SUCCEEDED => {
                (*this).state = next_state;
            }
            CompilationJobStatus::FAILED => {
                (*this).state = CompilationJobState::Failed;
            }
            CompilationJobStatus::RETRY_ON_MAIN_THREAD => {
                // Don't change the state, we'll re-try on the main thread.
            }
        }
        status
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationJobVtable {
    pub destroy: unsafe fn(*mut CompilationJob),
    pub delete: unsafe fn(*mut CompilationJob),
}

pub static COMPILATION_JOB_VTABLE: rt::Const<(rt::VTable<CompilationJobVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilationJobVtable {
        destroy: CompilationJob::destroy,
        delete: |p0| unsafe {
            CompilationJob::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

/// A base class for unoptimized compilation jobs.
///
/// The job is split into two phases which are called in sequence on
/// different threads and with different limitations:
///  1) execute_job:   Runs concurrently. No heap allocation or handle derefs.
///  2) finalize_job:  Runs on main thread. No dependency changes.
///
/// Either of phases can either fail or succeed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnoptimizedCompilationJob {
    pub base: CompilationJob,
    pub stack_limit: usize,
    pub parse_info: *mut ParseInfo,
    pub compilation_info: *mut UnoptimizedCompilationInfo,
    pub time_taken_to_execute: TimeDelta,
    pub time_taken_to_finalize: TimeDelta,
}

impl UnoptimizedCompilationJob {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const UnoptimizedCompilationJobVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompilationJob::destroy(this as *mut CompilationJob); }
}

rt::forward!(UnoptimizedCompilationJob as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl UnoptimizedCompilationJob {
    #[inline]
    pub unsafe fn new(
        stack_limit: usize,
        parse_info: *mut ParseInfo,
        compilation_info: *mut UnoptimizedCompilationInfo,
    ) -> Self {
        let mut this = Self {
            base: CompilationJob::new(CompilationJobState::ReadyToExecute),
            stack_limit,
            parse_info,
            compilation_info,
            time_taken_to_execute: TimeDelta::new(),
            time_taken_to_finalize: TimeDelta::new(),
        };
        this.base.vptr = rt::table!(UNOPTIMIZED_COMPILATION_JOB_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn parse_info(this: *const Self) -> *mut ParseInfo { (*this).parse_info }

    #[inline]
    pub unsafe fn compilation_info(this: *const Self) -> *mut UnoptimizedCompilationInfo { (*this).compilation_info }

    #[inline]
    pub unsafe fn stack_limit(this: *const Self) -> usize { (*this).stack_limit }

    #[inline]
    pub unsafe fn time_taken_to_execute(this: *const Self) -> TimeDelta { (*this).time_taken_to_execute }

    #[inline]
    pub unsafe fn time_taken_to_finalize(this: *const Self) -> TimeDelta { (*this).time_taken_to_finalize }

    #[inline]
    pub unsafe fn clear_parse_info(this: *mut Self) { (*this).parse_info = std::ptr::null_mut::<ParseInfo>(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnoptimizedCompilationJobVtable {
    pub destroy: unsafe fn(*mut UnoptimizedCompilationJob),
    pub delete: unsafe fn(*mut UnoptimizedCompilationJob),
    pub execute_job_impl: unsafe fn(*mut UnoptimizedCompilationJob) -> u32,
    pub finalize_job_impl: unsafe fn(*mut UnoptimizedCompilationJob, usize, *mut Isolate) -> u32,
    pub finalize_job_impl_2: unsafe fn(*mut UnoptimizedCompilationJob, usize, *mut LocalIsolate) -> u32,
}

pub static UNOPTIMIZED_COMPILATION_JOB_VTABLE: rt::Const<(rt::VTable<UnoptimizedCompilationJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnoptimizedCompilationJobVtable {
            destroy: UnoptimizedCompilationJob::destroy,
            delete: |p0| unsafe {
                UnoptimizedCompilationJob::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            execute_job_impl: |p0| rt::pure_virtual(),
            finalize_job_impl: |p0, p1, p2| rt::pure_virtual(),
            finalize_job_impl_2: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

/// A base class for optimized compilation jobs.
///
/// The job is split into three phases which are called in sequence on
/// different threads and with different limitations:
///  1) prepare_job:   Runs on main thread. No major limitations.
///  2) execute_job:   Runs concurrently. No heap allocation or handle derefs.
///  3) finalize_job:  Runs on main thread. No dependency changes.
///
/// Each of the three phases can either fail or succeed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizedCompilationJob {
    pub base: CompilationJob,
    pub time_taken_to_prepare: TimeDelta,
    pub time_taken_to_execute: TimeDelta,
    pub time_taken_to_finalize: TimeDelta,
    pub timer: ElapsedTimer,
    pub compiler_name: *const i8,
}

impl OptimizedCompilationJob {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const OptimizedCompilationJobVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompilationJob::destroy(this as *mut CompilationJob); }
}

rt::forward!(OptimizedCompilationJob as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl OptimizedCompilationJob {
    #[inline]
    pub unsafe fn new(compiler_name: *const i8, initial_state: CompilationJobState) -> Self {
        let mut this = Self {
            base: CompilationJob::new(initial_state),
            time_taken_to_prepare: TimeDelta::new(),
            time_taken_to_execute: TimeDelta::new(),
            time_taken_to_finalize: TimeDelta::new(),
            timer: ElapsedTimer::new(),
            compiler_name,
        };
        this.base.vptr = rt::table!(OPTIMIZED_COMPILATION_JOB_VTABLE);
        ElapsedTimer::start(&raw mut this.timer);
        this
    }

    #[inline]
    pub unsafe fn prepare_in_ms(this: *const Self) -> f64 {
        TimeDelta::in_milliseconds_f(&raw const (*this).time_taken_to_prepare)
    }

    #[inline]
    pub unsafe fn execute_in_ms(this: *const Self) -> f64 {
        TimeDelta::in_milliseconds_f(&raw const (*this).time_taken_to_execute)
    }

    #[inline]
    pub unsafe fn finalize_in_ms(this: *const Self) -> f64 {
        TimeDelta::in_milliseconds_f(&raw const (*this).time_taken_to_finalize)
    }

    #[inline]
    pub unsafe fn elapsed_time(this: *const Self) -> TimeDelta { ElapsedTimer::elapsed(&raw const (*this).timer) }

    /// Overridden by the actual implementation.
    #[inline(always)]
    pub unsafe fn prepare_job_impl(this: *mut Self, isolate: *mut Isolate) -> CompilationJobStatus {
        CompilationJobStatus::from_raw(((**(this as *const *const OptimizedCompilationJobVtable)).prepare_job_impl)(
            this, isolate,
        ))
    }

    #[inline(always)]
    pub unsafe fn execute_job_impl(
        this: *mut Self,
        stats: *mut RuntimeCallStats,
        local_heap: *mut LocalIsolate,
    ) -> CompilationJobStatus {
        CompilationJobStatus::from_raw(((**(this as *const *const OptimizedCompilationJobVtable)).execute_job_impl)(
            this, stats, local_heap,
        ))
    }

    #[inline(always)]
    pub unsafe fn finalize_job_impl(this: *mut Self, isolate: *mut Isolate) -> CompilationJobStatus {
        CompilationJobStatus::from_raw(((**(this as *const *const OptimizedCompilationJobVtable)).finalize_job_impl)(
            this, isolate,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizedCompilationJobVtable {
    pub destroy: unsafe fn(*mut OptimizedCompilationJob),
    pub delete: unsafe fn(*mut OptimizedCompilationJob),
    pub prepare_job_impl: unsafe fn(*mut OptimizedCompilationJob, *mut Isolate) -> u32,
    pub execute_job_impl: unsafe fn(*mut OptimizedCompilationJob, *mut RuntimeCallStats, *mut LocalIsolate) -> u32,
    pub finalize_job_impl: unsafe fn(*mut OptimizedCompilationJob, *mut Isolate) -> u32,
}

pub static OPTIMIZED_COMPILATION_JOB_VTABLE: rt::Const<(rt::VTable<OptimizedCompilationJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OptimizedCompilationJobVtable {
            destroy: OptimizedCompilationJob::destroy,
            delete: |p0| unsafe {
                OptimizedCompilationJob::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            prepare_job_impl: |p0, p1| rt::pure_virtual(),
            execute_job_impl: |p0, p1, p2| rt::pure_virtual(),
            finalize_job_impl: |p0, p1| rt::pure_virtual(),
        },
    },));

/// Thin wrapper to split off Turbofan-specific parts.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanCompilationJob {
    pub base: OptimizedCompilationJob,
    pub isolate: *mut Isolate,
    pub compilation_info: *mut OptimizedCompilationInfo,
    pub trace_id: usize,
}

impl TurbofanCompilationJob {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TurbofanCompilationJobVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OptimizedCompilationJob::destroy(this as *mut OptimizedCompilationJob); }
}

rt::forward!(TurbofanCompilationJob as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl TurbofanCompilationJob {
    #[inline]
    pub unsafe fn compilation_info(this: *const Self) -> *mut OptimizedCompilationInfo { (*this).compilation_info }

    #[inline(always)]
    pub unsafe fn dyn_finalize_order(this: *const Self) -> i32 {
        ((**(this as *const *const TurbofanCompilationJobVtable)).finalize_order)(this)
    }

    /// Only used for concurrent builtin generation, which needs to be
    /// deterministic and reproducible.
    #[inline]
    pub unsafe fn finalize_order(this: *const Self) -> i32 { unreachable!() }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanCompilationJobVtable {
    pub destroy: unsafe fn(*mut TurbofanCompilationJob),
    pub delete: unsafe fn(*mut TurbofanCompilationJob),
    pub prepare_job_impl: unsafe fn(*mut TurbofanCompilationJob, *mut Isolate) -> u32,
    pub execute_job_impl: unsafe fn(*mut TurbofanCompilationJob, *mut RuntimeCallStats, *mut LocalIsolate) -> u32,
    pub finalize_job_impl: unsafe fn(*mut TurbofanCompilationJob, *mut Isolate) -> u32,
    pub finalize_order: unsafe fn(*const TurbofanCompilationJob) -> i32,
}

pub static TURBOFAN_COMPILATION_JOB_VTABLE: rt::Const<(rt::VTable<TurbofanCompilationJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurbofanCompilationJobVtable {
            destroy: TurbofanCompilationJob::destroy,
            delete: |p0| unsafe {
                TurbofanCompilationJob::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            prepare_job_impl: |p0, p1| rt::pure_virtual(),
            execute_job_impl: |p0, p1, p2| rt::pure_virtual(),
            finalize_job_impl: |p0, p1| rt::pure_virtual(),
            finalize_order: TurbofanCompilationJob::finalize_order,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizeUnoptimizedCompilationData {
    pub time_taken_to_execute: TimeDelta,
    pub time_taken_to_finalize: TimeDelta,
    pub function_handle: Handle<SharedFunctionInfo>,
    pub coverage_info: MaybeHandle<CoverageInfo>,
}

impl FinalizeUnoptimizedCompilationData {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        function_handle: Handle<SharedFunctionInfo>,
        coverage_info: MaybeHandle<CoverageInfo>,
        time_taken_to_execute: TimeDelta,
        time_taken_to_finalize: TimeDelta,
    ) -> Self {
        Self { time_taken_to_execute, time_taken_to_finalize, function_handle, coverage_info }
    }

    #[inline]
    pub unsafe fn function_handle(this: *const Self) -> Handle<SharedFunctionInfo> { (*this).function_handle }

    #[inline]
    pub unsafe fn coverage_info(this: *const Self) -> MaybeDirectHandle<CoverageInfo> {
        MaybeDirectHandle::<CoverageInfo>::from_maybe_handle((*this).coverage_info)
    }

    #[inline]
    pub unsafe fn time_taken_to_execute(this: *const Self) -> TimeDelta { (*this).time_taken_to_execute }

    #[inline]
    pub unsafe fn time_taken_to_finalize(this: *const Self) -> TimeDelta { (*this).time_taken_to_finalize }
}

rt::forward!(FinalizeUnoptimizedCompilationData as NewWithEntryIndex<*mut Isolate, Handle<SharedFunctionInfo>, MaybeHandle<CoverageInfo>, TimeDelta, TimeDelta>: new(isolate: *mut Isolate, function_handle: Handle<SharedFunctionInfo>, coverage_info: MaybeHandle<CoverageInfo>, time_taken_to_execute: TimeDelta, time_taken_to_finalize: TimeDelta) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredFinalizationJobData {
    pub function_handle: Handle<SharedFunctionInfo>,
    pub job: unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>,
}

impl DeferredFinalizationJobData {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            function_handle: (*other).function_handle,
            job: unique_ptr::<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>::new_move(
                &raw mut (*other).job,
            ),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>::destroy::<(), (), ()>(
            &raw mut (*this).job,
        );
    }
}

rt::forward!(DeferredFinalizationJobData as NewWithZone<*mut DeferredFinalizationJobData, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(DeferredFinalizationJobData as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl DeferredFinalizationJobData {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        function_handle: DirectHandle<SharedFunctionInfo>,
        mut job: unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>,
    ) -> Self {
        let _job = rt::guard(&raw mut job);
        let this = Self {
            function_handle: Handle::<SharedFunctionInfo>::new(),
            job: unique_ptr::<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>::new(),
        };
        unreachable!()
    }

    #[inline]
    pub unsafe fn function_handle(self) -> Handle<SharedFunctionInfo> { self.function_handle }

    #[inline]
    pub unsafe fn job(self) -> *mut UnoptimizedCompilationJob { self.job.get() }
}

/// A wrapper around a OptimizedCompilationInfo that detaches the Handles from
/// the underlying PersistentHandlesScope and stores them in info on
/// destruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationHandleScope {
    pub persistent: PersistentHandlesScope,
    pub info: *mut OptimizedCompilationInfo,
}

impl CompilationHandleScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, info: *mut OptimizedCompilationInfo) {
        PersistentHandlesScope::construct(&raw mut (*this).persistent, isolate);
        (*this).info = info;
    }
}

impl rt::Destroy for CompilationHandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompilationHandleScope) { CompilationHandleScope::destroy(this) }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTask {
    /// Data needed for parsing and compilation. These need to be initialized
    /// before the compilation starts.
    pub isolate_for_local_isolate: *mut Isolate,
    pub flags: UnoptimizedCompileFlags,
    pub compile_state: UnoptimizedCompileState,
    pub character_stream: unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    pub stack_size: i32,
    pub worker_thread_runtime_call_stats: *mut WorkerThreadRuntimeCallStats,
    pub timer: *mut TimedHistogram,
    pub compilation_details: *mut CompilationDetails,
    /// Data needed for merging onto the main thread after background finalization.
    pub persistent_handles: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    pub outer_function_sfi: MaybeHandle<SharedFunctionInfo>,
    pub script: Handle<Script>,
    pub is_compiled_scope: shared_function_info::IsCompiledScope,
    pub finalize_unoptimized_compilation_data: FinalizeUnoptimizedCompilationDataList,
    pub jobs_to_retry_finalization_on_main_thread: DeferredFinalizationJobDataList,
    pub use_counts: SmallVector<UseCounterFeature, 8>,
    pub total_preparse_skipped: i32,
    /// The source is not available on the background thread, so the debug magic
    /// comment values are created from these locations when finalizing.
    pub debug_magic_comment_locations: DebugMagicCommentLocations,
    /// Single function data for top-level function compilation.
    pub input_shared_info: MaybeHandle<SharedFunctionInfo>,
    pub start_position: i32,
    pub end_position: i32,
    pub function_literal_id: i32,
    pub compile_hint_callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
    pub compile_hint_callback_data: *mut rt::c_void,
}

impl BackgroundCompileTask {
    #[inline]
    pub unsafe fn new_persistent_handle<T: Copy>(this: *mut Self, obj: Tagged<T>) -> Handle<T> {
        PersistentHandles::new_handle::<T>((*this).persistent_handles.arrow(), obj)
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> UnoptimizedCompileFlags { (*this).flags }
}

/// Contains all data which needs to be transmitted between threads for
/// background parsing and compiling and finalizing it on the main thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptStreamingData {
    /// Internal implementation of v8::ScriptCompiler::StreamedSource.
    pub source_stream: unique_ptr<ExternalSourceStreamBase, default_delete<ExternalSourceStreamBase>>,
    pub encoding: StreamedSourceEncoding,
    /// Task that performs background parsing and compilation.
    pub task: unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>,
}

impl rt::Destroy for ScriptStreamingData {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScriptStreamingData) { ScriptStreamingData::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundDeserializeTask {
    pub isolate_for_local_isolate: *mut Isolate,
    pub cached_data: AlignedCachedData,
    pub off_thread_data: OffThreadDeserializeData,
    pub background_merge_task: BackgroundMergeTask,
    pub timer: *mut TimedHistogram,
    pub background_time_in_microseconds: isize,
}

impl BackgroundDeserializeTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BackgroundMergeTask::destroy(&raw mut (*this).background_merge_task);
        OffThreadDeserializeData::destroy(&raw mut (*this).off_thread_data);
        AlignedCachedData::destroy(&raw mut (*this).cached_data);
    }
}

rt::forward!(BackgroundDeserializeTask as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl BackgroundDeserializeTask {
    #[inline]
    pub unsafe fn rejected(this: *const Self) -> bool { AlignedCachedData::rejected(&raw const (*this).cached_data) }

    #[inline]
    pub unsafe fn background_time_in_microseconds(this: *const Self) -> isize {
        (*this).background_time_in_microseconds
    }
}

#[inline]
pub unsafe fn is_osr(osr_offset: BytecodeOffset) -> bool { !osr_offset.is_none() }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTracer {
    pub _empty: u8,
}

impl CompilerTracer {
    #[inline]
    pub unsafe fn trace_start_baseline_compile(isolate: *mut Isolate, shared: DirectHandle<SharedFunctionInfo>) {
        if !V8_FLAGS.trace_baseline.to_bool() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
        Self::print_trace_prefix_shared_function_info(
            &raw const scope,
            c"compiling method".as_ptr(),
            shared,
            CodeKind::BASELINE,
        );
        Self::print_trace_suffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn trace_start_maglev_compile(
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
        osr: bool,
        mode: ConcurrencyMode,
    ) {
        if !V8_FLAGS.trace_opt.to_bool() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
        Self::print_trace_prefix_js_function(
            &raw const scope,
            c"compiling method".as_ptr(),
            function,
            CodeKind::MAGLEV,
        );
        if osr {
            print_f_io_file(CodeTracerScope::file(&raw const scope), c" OSR".as_ptr(), rt::va!());
        }
        print_f_io_file(
            CodeTracerScope::file(&raw const scope),
            c", mode: %s".as_ptr(),
            rt::va!(to_string_concurrency_mode(mode)),
        );
        Self::print_trace_suffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn trace_prepare_job(isolate: *mut Isolate, info: *mut OptimizedCompilationInfo, mode: ConcurrencyMode) {
        if !V8_FLAGS.trace_opt.to_bool() || !OptimizedCompilationInfo::is_optimizing(info) {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
        Self::print_trace_prefix(&raw const scope, c"compiling method".as_ptr(), info);
        if OptimizedCompilationInfo::is_osr(info) {
            print_f_io_file(CodeTracerScope::file(&raw const scope), c" OSR".as_ptr(), rt::va!());
        }
        print_f_io_file(
            CodeTracerScope::file(&raw const scope),
            c", mode: %s".as_ptr(),
            rt::va!(to_string_concurrency_mode(mode)),
        );
        Self::print_trace_suffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn trace_optimize_osr_started(
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
        osr_offset: BytecodeOffset,
        mode: ConcurrencyMode,
    ) {
        if !V8_FLAGS.trace_osr.to_bool() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
        print_f_io_file(
            CodeTracerScope::file(&raw const scope),
            c"[OSR - compilation started. function: %s, osr offset: %d, mode: %s]\n".as_ptr(),
            rt::va!(
                rt::scoped(JSFunction::debug_name_c_str(function.arrow().arrow().arrow())).0.get(),
                osr_offset.to_int(),
                to_string_concurrency_mode(mode)
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_optimize_osr_finished(
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
        osr_offset: BytecodeOffset,
    ) {
        if !V8_FLAGS.trace_osr.to_bool() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
        print_f_io_file(
            CodeTracerScope::file(&raw const scope),
            c"[OSR - compilation finished. function: %s, osr offset: %d]\n".as_ptr(),
            rt::va!(
                rt::scoped(JSFunction::debug_name_c_str(function.arrow().arrow().arrow())).0.get(),
                osr_offset.to_int()
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_optimize_osr_available(
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
        osr_offset: BytecodeOffset,
        mode: ConcurrencyMode,
    ) {
        if !V8_FLAGS.trace_osr.to_bool() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
        print_f_io_file(
            CodeTracerScope::file(&raw const scope),
            c"[OSR - available (compilation completed or cache hit). function: %s, osr offset: %d, mode: %s]\n"
                .as_ptr(),
            rt::va!(
                rt::scoped(JSFunction::debug_name_c_str(function.arrow().arrow().arrow())).0.get(),
                osr_offset.to_int(),
                to_string_concurrency_mode(mode)
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_optimize_osr_unavailable(
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
        osr_offset: BytecodeOffset,
        mode: ConcurrencyMode,
    ) {
        if !V8_FLAGS.trace_osr.to_bool() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
        print_f_io_file(
            CodeTracerScope::file(&raw const scope),
            c"[OSR - unavailable (failed or in progress). function: %s, osr offset: %d, mode: %s]\n".as_ptr(),
            rt::va!(
                rt::scoped(JSFunction::debug_name_c_str(function.arrow().arrow().arrow())).0.get(),
                osr_offset.to_int(),
                to_string_concurrency_mode(mode)
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_finish_turbofan_compile(
        isolate: *mut Isolate,
        info: *mut OptimizedCompilationInfo,
        ms_creategraph: f64,
        ms_optimize: f64,
        ms_codegen: f64,
    ) {
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
        Self::print_trace_prefix(&raw const scope, c"completed compiling".as_ptr(), info);
        if OptimizedCompilationInfo::is_osr(info) {
            print_f_io_file(CodeTracerScope::file(&raw const scope), c" OSR".as_ptr(), rt::va!());
        }
        print_f_io_file(
            CodeTracerScope::file(&raw const scope),
            c" - took %0.3f, %0.3f, %0.3f ms".as_ptr(),
            rt::va!(ms_creategraph, ms_optimize, ms_codegen),
        );
        Self::print_trace_suffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn trace_finish_baseline_compile(
        isolate: *mut Isolate,
        shared: DirectHandle<SharedFunctionInfo>,
        ms_timetaken: f64,
    ) {
        if !V8_FLAGS.trace_baseline.to_bool() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
        Self::print_trace_prefix_shared_function_info(
            &raw const scope,
            c"completed compiling".as_ptr(),
            shared,
            CodeKind::BASELINE,
        );
        print_f_io_file(CodeTracerScope::file(&raw const scope), c" - took %0.3f ms".as_ptr(), rt::va!(ms_timetaken));
        Self::print_trace_suffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn trace_finish_maglev_compile(
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
        osr: bool,
        ms_prepare: f64,
        ms_execute: f64,
        ms_finalize: f64,
    ) {
        if !V8_FLAGS.trace_opt.to_bool() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
        Self::print_trace_prefix_js_function(
            &raw const scope,
            c"completed compiling".as_ptr(),
            function,
            CodeKind::MAGLEV,
        );
        if osr {
            print_f_io_file(CodeTracerScope::file(&raw const scope), c" OSR".as_ptr(), rt::va!());
        }
        print_f_io_file(
            CodeTracerScope::file(&raw const scope),
            c" - took %0.3f, %0.3f, %0.3f ms".as_ptr(),
            rt::va!(ms_prepare, ms_execute, ms_finalize),
        );
        Self::print_trace_suffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn trace_aborted_maglev_compile(
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
        bailout_reason: BailoutReason,
    ) {
        if !V8_FLAGS.trace_opt.to_bool() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
        Self::print_trace_prefix_js_function(
            &raw const scope,
            c"aborted compiling".as_ptr(),
            function,
            CodeKind::MAGLEV,
        );
        print_f_io_file(
            CodeTracerScope::file(&raw const scope),
            c" because: %s".as_ptr(),
            rt::va!(get_bailout_reason(bailout_reason)),
        );
        Self::print_trace_suffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn trace_flushed_maglev_compile(isolate: *mut Isolate, function: DirectHandle<JSFunction>, osr: bool) {
        if !V8_FLAGS.trace_opt.to_bool() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
        Self::print_trace_prefix_js_function(
            &raw const scope,
            c"flushed compiling".as_ptr(),
            function,
            CodeKind::MAGLEV,
        );
        if osr {
            print_f_io_file(CodeTracerScope::file(&raw const scope), c" OSR".as_ptr(), rt::va!());
        }
        Self::print_trace_suffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn trace_flushed_turbofan_compile(isolate: *mut Isolate, function: DirectHandle<JSFunction>, osr: bool) {
        if !V8_FLAGS.trace_opt.to_bool() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
        Self::print_trace_prefix_js_function(
            &raw const scope,
            c"flushed compiling".as_ptr(),
            function,
            CodeKind::TURBOFAN_JS,
        );
        if osr {
            print_f_io_file(CodeTracerScope::file(&raw const scope), c" OSR".as_ptr(), rt::va!());
        }
        Self::print_trace_suffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn trace_completed_job(isolate: *mut Isolate, info: *mut OptimizedCompilationInfo) {
        if !V8_FLAGS.trace_opt.to_bool() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
        Self::print_trace_prefix(&raw const scope, c"completed optimizing".as_ptr(), info);
        if OptimizedCompilationInfo::is_osr(info) {
            print_f_io_file(CodeTracerScope::file(&raw const scope), c" OSR".as_ptr(), rt::va!());
        }
        Self::print_trace_suffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn trace_aborted_job(
        isolate: *mut Isolate,
        info: *mut OptimizedCompilationInfo,
        ms_prepare: f64,
        ms_execute: f64,
        ms_finalize: f64,
    ) {
        if !V8_FLAGS.trace_opt.to_bool() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
        Self::print_trace_prefix(&raw const scope, c"aborted optimizing".as_ptr(), info);
        if OptimizedCompilationInfo::is_osr(info) {
            print_f_io_file(CodeTracerScope::file(&raw const scope), c" OSR".as_ptr(), rt::va!());
        }
        print_f_io_file(
            CodeTracerScope::file(&raw const scope),
            c" because: %s".as_ptr(),
            rt::va!(get_bailout_reason(OptimizedCompilationInfo::bailout_reason(info))),
        );
        print_f_io_file(
            CodeTracerScope::file(&raw const scope),
            c" - took %0.3f, %0.3f, %0.3f ms".as_ptr(),
            rt::va!(ms_prepare, ms_execute, ms_finalize),
        );
        Self::print_trace_suffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn trace_optimized_code_cache_hit(
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
        osr_offset: BytecodeOffset,
        code_kind: CodeKind,
    ) {
        if !V8_FLAGS.trace_opt.to_bool() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
        Self::print_trace_prefix_js_function(
            &raw const scope,
            c"found optimized code for".as_ptr(),
            function,
            code_kind,
        );
        if is_osr(osr_offset) {
            print_f_io_file(
                CodeTracerScope::file(&raw const scope),
                c" at OSR bytecode offset %d".as_ptr(),
                rt::va!(osr_offset.to_int()),
            );
        }
        Self::print_trace_suffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn print_trace_prefix(
        scope: *const CodeTracerScope,
        header: *const i8,
        info: *mut OptimizedCompilationInfo,
    ) {
        Self::print_trace_prefix_js_function(
            scope,
            header,
            DirectHandle::<JSFunction>::from_handle(OptimizedCompilationInfo::closure(info)),
            OptimizedCompilationInfo::code_kind(info),
        );
    }

    #[inline]
    pub unsafe fn print_trace_prefix_js_function(
        scope: *const CodeTracerScope,
        header: *const i8,
        function: DirectHandle<JSFunction>,
        code_kind: CodeKind,
    ) {
        print_f_io_file(CodeTracerScope::file(scope), c"[%s ".as_ptr(), rt::va!(header));
        short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(
            function.deref().base.base,
            CodeTracerScope::file(scope),
        );
        print_f_io_file(
            CodeTracerScope::file(scope),
            c" (target %s)".as_ptr(),
            rt::va!(code_kind_to_string(code_kind)),
        );
    }

    #[inline]
    pub unsafe fn print_trace_prefix_shared_function_info(
        scope: *const CodeTracerScope,
        header: *const i8,
        shared: DirectHandle<SharedFunctionInfo>,
        code_kind: CodeKind,
    ) {
        print_f_io_file(CodeTracerScope::file(scope), c"[%s ".as_ptr(), rt::va!(header));
        short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(
            shared.deref().base.base,
            CodeTracerScope::file(scope),
        );
        print_f_io_file(
            CodeTracerScope::file(scope),
            c" (target %s)".as_ptr(),
            rt::va!(code_kind_to_string(code_kind)),
        );
    }

    #[inline]
    pub unsafe fn print_trace_suffix(scope: *const CodeTracerScope) {
        print_f_io_file(CodeTracerScope::file(scope), c"]\n".as_ptr(), rt::va!());
    }
}

impl Compiler {
    pub unsafe fn log_function_compilation(
        isolate: *mut Isolate,
        code_type: CodeTag,
        script: DirectHandle<Script>,
        shared: DirectHandle<SharedFunctionInfo>,
        vector: DirectHandle<FeedbackVector>,
        abstract_code: DirectHandle<AbstractCode>,
        kind: CodeKind,
        time_taken_ms: f64,
    ) {
        // Log the code generation. If source information is available include
        // script name and line number. Check explicitly whether logging is
        // enabled as finding the line number is not free.
        if !Isolate::is_logging_code_creation(isolate) {
            return;
        }
        let mut info = ScriptPositionInfo::new();
        Script::get_position_info_script(
            script,
            SharedFunctionInfo::start_position(shared.arrow().arrow().arrow()),
            &raw mut info,
            OffsetFlag::WithOffset,
        );
        let line_num = info.line.wrapping_add(1);
        let column_num = info.column.wrapping_add(1);
        let script_name = DirectHandle::<String>::with_object(
            if is_string(Script::name(script.arrow().arrow().arrow())) {
                cast::<TaggedObject, Tagged<String>, String, Object>(Script::name(script.arrow().arrow().arrow()))
            } else {
                <Tagged<String>>::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).empty_string())
            },
            isolate,
        );
        let log_tag = V8FileLogger::to_native_by_script(code_type, script.deref());
        Logger::code_create_event_shared_function_info_with_line(
            Isolate::logger(isolate),
            log_tag,
            abstract_code,
            shared,
            DirectHandle::<Name>::from_direct_handle(script_name),
            line_num,
            column_num,
        );
        if !vector.is_null() {
            if V8_FLAGS.log.to_bool() {
                V8FileLogger::feedback_vector_event(
                    Isolate::v8_file_logger(isolate),
                    vector.deref(),
                    abstract_code.deref(),
                );
            }
        }
        if !V8_FLAGS.log_function_events.to_bool() {
            return;
        }
        rt::scoped!(string, name = string::new());
        match kind {
            CodeKind::INTERPRETED_FUNCTION => {
                string::assign_str_2(&raw mut name, c"interpreter".as_ptr());
            }
            CodeKind::BASELINE => {
                string::assign_str_2(&raw mut name, c"baseline".as_ptr());
            }
            CodeKind::MAGLEV => {
                string::assign_str_2(&raw mut name, c"maglev".as_ptr());
            }
            CodeKind::TURBOFAN_JS => {
                string::assign_str_2(&raw mut name, c"turbofan".as_ptr());
            }
            _ => {
                unreachable!();
            }
        }
        match code_type {
            CodeTag::Eval => {
                string::add_assign_2(&raw mut name, c"-eval".as_ptr());
            }
            CodeTag::Script | CodeTag::Function => {}
            _ => {
                unreachable!();
            }
        }
        let debug_name = DirectHandle::<String>::from_handle(SharedFunctionInfo::debug_name(
            isolate,
            shared,
            AllowAllocation::new(true),
        ));
        if V8_FLAGS.log.to_bool() {
            V8FileLogger::function_event(
                Isolate::v8_file_logger(isolate),
                string::c_str(&raw const name),
                Script::id(script.arrow().arrow().arrow()),
                time_taken_ms,
                SharedFunctionInfo::start_position(shared.arrow().arrow().arrow()),
                SharedFunctionInfo::end_position(shared.arrow().arrow().arrow()),
                debug_name.deref(),
            );
        }
    }
}

pub unsafe fn origin_options_for_eval(
    script: TaggedObject,
    parsing_while_debugging: ParsingWhileDebugging,
) -> ScriptOriginOptions {
    let mut is_shared_cross_origin = matches!(parsing_while_debugging, ParsingWhileDebugging::Yes);
    let mut is_opaque = false;
    if is_script(script) {
        let script_origin_options =
            Script::origin_options(cast::<TaggedObject, Tagged<Script>, Script, Object>(script).arrow());
        if script_origin_options.is_shared_cross_origin() {
            is_shared_cross_origin = true;
        }
        if script_origin_options.is_opaque() {
            is_opaque = true;
        }
    }
    ScriptOriginOptions::with_is_shared_cross_origin(is_shared_cross_origin, is_opaque, false, false)
}

impl UnoptimizedCompilationJob {
    // ----------------------------------------------------------------------------
    // Implementation of UnoptimizedCompilationJob

    /// Executes the compile job. Can be called on a background thread.
    pub unsafe fn execute_job(this: *mut Self) -> CompilationJobStatus {
        // Delegate to the underlying implementation.
        let _t = rt::scoped(ScopedTimer::new(if V8_FLAGS.log_function_events.to_bool() {
            &raw mut (*this).time_taken_to_execute
        } else {
            std::ptr::null_mut::<TimeDelta>()
        }));
        CompilationJob::update_state(
            this as *mut CompilationJob,
            InterpreterCompilationJob::execute_job_impl(this as *mut InterpreterCompilationJob),
            CompilationJobState::ReadyToFinalize,
        )
    }

    /// Finalizes the compile job. Must be called on the main thread.
    pub unsafe fn finalize_job(
        this: *mut Self,
        shared_info: DirectHandle<SharedFunctionInfo>,
        isolate: *mut Isolate,
    ) -> CompilationJobStatus {
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        // Delegate to the underlying implementation.
        let _t = rt::scoped(ScopedTimer::new(if V8_FLAGS.log_function_events.to_bool() {
            &raw mut (*this).time_taken_to_finalize
        } else {
            std::ptr::null_mut::<TimeDelta>()
        }));
        CompilationJob::update_state(
            this as *mut CompilationJob,
            InterpreterCompilationJob::finalize_job_impl(this as *mut InterpreterCompilationJob, shared_info, isolate),
            CompilationJobState::Succeeded,
        )
    }

    /// Finalizes the compile job. Can be called on a background thread, and might
    /// return RETRY_ON_MAIN_THREAD if the finalization can't be run on the
    /// background thread, and should instead be retried on the foreground thread.
    pub unsafe fn finalize_job_local_isolate(
        this: *mut Self,
        shared_info: DirectHandle<SharedFunctionInfo>,
        isolate: *mut LocalIsolate,
    ) -> CompilationJobStatus {
        // Delegate to the underlying implementation.
        let _t = rt::scoped(ScopedTimer::new(if V8_FLAGS.log_function_events.to_bool() {
            &raw mut (*this).time_taken_to_finalize
        } else {
            std::ptr::null_mut::<TimeDelta>()
        }));
        CompilationJob::update_state(
            this as *mut CompilationJob,
            InterpreterCompilationJob::finalize_job_impl_local_isolate(
                this as *mut InterpreterCompilationJob,
                shared_info,
                isolate,
            ),
            CompilationJobState::Succeeded,
        )
    }
}

pub unsafe fn log_unoptimized_compilation(
    isolate: *mut Isolate,
    shared: DirectHandle<SharedFunctionInfo>,
    code_type: CodeTag,
    time_taken_to_execute: TimeDelta,
    time_taken_to_finalize: TimeDelta,
) {
    let abstract_code = DirectHandle::<AbstractCode>::with_object(
        cast::<Tagged<BytecodeArray>, Tagged<AbstractCode>, AbstractCode, BytecodeArray>(
            SharedFunctionInfo::get_bytecode_array_isolate(shared.arrow().arrow().arrow(), isolate),
        ),
        isolate,
    );
    let time_taken_ms = TimeDelta::in_milliseconds_f(&raw const time_taken_to_execute)
        + TimeDelta::in_milliseconds_f(&raw const time_taken_to_finalize);
    let script = DirectHandle::<Script>::with_object(
        cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
            shared.arrow().arrow().arrow(),
        )),
        isolate,
    );
    Compiler::log_function_compilation(
        isolate,
        code_type,
        script,
        shared,
        DirectHandle::<FeedbackVector>::new(),
        abstract_code,
        CodeKind::INTERPRETED_FUNCTION,
        time_taken_ms,
    );
}

impl OptimizedCompilationJob {
    // ----------------------------------------------------------------------------
    // Implementation of OptimizedCompilationJob

    pub unsafe fn prepare_job(this: *mut Self, isolate: *mut Isolate) -> CompilationJobStatus {
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        // Delegate to the underlying implementation.
        let _t = rt::scoped(ScopedTimer::new(&raw mut (*this).time_taken_to_prepare));
        CompilationJob::update_state(
            this as *mut CompilationJob,
            Self::prepare_job_impl(this, isolate),
            CompilationJobState::ReadyToExecute,
        )
    }

    pub unsafe fn execute_job(
        this: *mut Self,
        stats: *mut RuntimeCallStats,
        local_isolate: *mut LocalIsolate,
    ) -> CompilationJobStatus {
        // Delegate to the underlying implementation.
        let _t = rt::scoped(ScopedTimer::new(&raw mut (*this).time_taken_to_execute));
        CompilationJob::update_state(
            this as *mut CompilationJob,
            Self::execute_job_impl(this, stats, local_isolate),
            CompilationJobState::ReadyToFinalize,
        )
    }

    pub unsafe fn finalize_job(this: *mut Self, isolate: *mut Isolate) -> CompilationJobStatus {
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        // Delegate to the underlying implementation.
        let _t = rt::scoped(ScopedTimer::new(&raw mut (*this).time_taken_to_finalize));
        CompilationJob::update_state(
            this as *mut CompilationJob,
            Self::finalize_job_impl(this, isolate),
            CompilationJobState::Succeeded,
        )
    }

    pub unsafe fn collect_retained_maps(
        ret: *mut SmallVector<Handle<Map>, 8>,
        code: DirectHandle<Code>,
        mut canonical_handles: unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>,
    ) {
        let _canonical_handles = rt::guard(&raw mut canonical_handles);
        <SmallVector<Handle<Map>, 8>>::construct::<{ INLINE_SIZE_8 }>(ret);
        let _maps = rt::guard(ret);
        let mode_mask = RelocInfo::embedded_object_mode_mask();
        {
            rt::local!(it = RelocIterator::construct_with_code(code.deref(), mode_mask));
            while !RelocIteratorBase::<RelocInfo>::done(it as *const RelocIteratorBase<RelocInfo>) {
                let target_object = RelocInfo::target_object(RelocIteratorBase::<RelocInfo>::rinfo(
                    it as *mut RelocIteratorBase<RelocInfo>,
                ));
                if Code::is_weak_object_in_optimized_code(target_object) {
                    let mut map = <Tagged<Map>>::new();
                    if try_cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject, (), (), (), (), (), (), false>(
                        target_object,
                        &raw mut map,
                    ) {
                        // Every weak map embedded in optimized code was canonicalized into
                        // `canonical_handles` during compilation. Reuse its existing canonical
                        // PersistentHandle location and clear the map entry (`*entry =
                        // nullptr`) to deduplicate subsequent RelocInfo occurrences;
                        // `canonical_handles` is consumed and cleared at the end of this pass.
                        let entry = CanonicalHandlesMap::find_tagged(
                            canonical_handles.arrow(),
                            TaggedObject::from_tagged_impl(map.base.base),
                        );
                        let location = exchange::<*mut usize, *mut *mut rt::c_void, *mut rt::c_void>(
                            entry,
                            &mut std::ptr::null_mut::<rt::c_void>(),
                        );
                        if !location.is_null() {
                            <SmallVector<Handle<Map>, 8>>::push_back(ret, Handle::<Map>::with_location(location));
                        }
                    }
                }
                RelocIteratorBase::<RelocInfo>::next(it as *mut RelocIteratorBase<RelocInfo>);
            }
        }
        CanonicalHandlesMap::clear(canonical_handles.arrow());
        core::mem::forget(_maps);
    }

    /// Register weak object to optimized code dependencies.
    pub unsafe fn register_weak_objects_in_optimized_code(
        this: *mut Self,
        isolate: *mut Isolate,
        context: DirectHandle<NativeContext>,
        code: DirectHandle<Code>,
        maps: ConstVector<Handle<Map>>,
    ) {
        Heap::add_retained_maps(Isolate::heap_mut(isolate), context, maps);
        Code::set_can_have_weak_objects(code.arrow().arrow().arrow(), true);
    }
}

pub unsafe fn get_next_trace_id() -> usize {
    // Define a global counter for optimized compile trace ids, which
    // counts in the top 32 bits of a uint64_t. This will be mixed into
    // the TurbofanCompilationJob `this` pointer, which hopefully will
    // make the ids unique enough even when the job memory is reused
    // for future jobs.
    (AtomicBaseTrue::<u32>::post_inc(NEXT_TRACE_ID.p() as *mut AtomicBaseTrue<u32>, 0) as usize) << 32
}

/// Define a global counter for optimized compile trace ids, which
/// counts in the top 32 bits of a uint64_t. This will be mixed into
/// the TurbofanCompilationJob `this` pointer, which hopefully will
/// make the ids unique enough even when the job memory is reused
/// for future jobs.
pub static NEXT_TRACE_ID: rt::Global<atomic<u32, AtomicBaseTrue<u32>>> =
    rt::Global::new(atomic::<u32, AtomicBaseTrue<u32>> {
        base: AtomicBaseTrue::<u32> {
            base: __atomic_base::<u32, __cxx_atomic_base_impl<u32>> {
                __a: __cxx_atomic_impl::<u32, __cxx_atomic_base_impl<u32>> {
                    base: __cxx_atomic_base_impl::<u32> { __a_value: 4200006096 },
                    _of: std::marker::PhantomData,
                },
                _of: std::marker::PhantomData,
            },
        },
        _of: std::marker::PhantomData,
    });

impl TurbofanCompilationJob {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        compilation_info: *mut OptimizedCompilationInfo,
        initial_state: CompilationJobState,
    ) {
        *(this as *mut OptimizedCompilationJob) = OptimizedCompilationJob::new(c"Turbofan".as_ptr(), initial_state);
        (*this).base.base.vptr = rt::table!(TURBOFAN_COMPILATION_JOB_VTABLE);
        (*this).isolate = isolate;
        (*this).compilation_info = compilation_info;
        (*this).trace_id = get_next_trace_id() ^ this as usize;
    }

    /// Report a transient failure, try again next time. Should only be called on
    /// optimization compilation jobs.
    pub unsafe fn retry_optimization(this: *mut Self, reason: BailoutReason) -> CompilationJobStatus {
        OptimizedCompilationInfo::retry_optimization((*this).compilation_info, reason);
        CompilationJob::update_state(
            this as *mut CompilationJob,
            CompilationJobStatus::FAILED,
            CompilationJobState::Failed,
        )
    }

    /// Report a persistent failure, disable future optimization on the function.
    /// Should only be called on optimization compilation jobs.
    pub unsafe fn abort_optimization(this: *mut Self, reason: BailoutReason) -> CompilationJobStatus {
        OptimizedCompilationInfo::abort_optimization((*this).compilation_info, reason);
        CompilationJob::update_state(
            this as *mut CompilationJob,
            CompilationJobStatus::FAILED,
            CompilationJobState::Failed,
        )
    }

    pub unsafe fn cancel(this: *mut Self) { OptimizedCompilationInfo::mark_cancelled((*this).compilation_info); }

    pub unsafe fn record_compilation_stats(this: *const Self, mode: ConcurrencyMode, isolate: *mut Isolate) {
        let shared = DirectHandle::<SharedFunctionInfo>::from_handle(OptimizedCompilationInfo::shared_info(
            Self::compilation_info(this),
        ));
        if V8_FLAGS.trace_opt.to_bool() || V8_FLAGS.trace_opt_stats.to_bool() {
            let ms_creategraph = TimeDelta::in_milliseconds_f(&raw const (*this).base.time_taken_to_prepare);
            let ms_optimize = TimeDelta::in_milliseconds_f(&raw const (*this).base.time_taken_to_execute);
            let ms_codegen = TimeDelta::in_milliseconds_f(&raw const (*this).base.time_taken_to_finalize);
            if V8_FLAGS.trace_opt.to_bool() {
                CompilerTracer::trace_finish_turbofan_compile(
                    isolate,
                    Self::compilation_info(this),
                    ms_creategraph,
                    ms_optimize,
                    ms_codegen,
                );
            }
            if V8_FLAGS.trace_opt_stats.to_bool() {
                *COMPILATION_TIME.p() += ms_creategraph + ms_optimize + ms_codegen;
                *COMPILED_FUNCTIONS.p() = (*COMPILED_FUNCTIONS.p()).wrapping_add(1);
                let v = SharedFunctionInfo::source_size(shared.arrow().arrow().arrow());
                *CODE_SIZE.p() = (*CODE_SIZE.p()).wrapping_add(v);
                print_f(
                    c"[turbofan] Compiled: %d functions with %d byte source size in %fms.\n".as_ptr(),
                    rt::va!(*COMPILED_FUNCTIONS.p(), *CODE_SIZE.p(), *COMPILATION_TIME.p()),
                );
            }
        }
        // Don't record samples from machines without high-resolution timers,
        // as that can cause serious reporting issues. See the thread at
        // http://g/chrome-metrics-team/NwwJEyL8odU/discussion for more details.
        if !TimeTicks::is_high_resolution() {
            return;
        }
        let elapsed_microseconds =
            TimeDelta::in_microseconds(&OptimizedCompilationJob::elapsed_time(this as *const OptimizedCompilationJob))
                as i32;
        let counters = Isolate::counters(isolate);
        Histogram::add_sample(
            Counters::turbofan_ticks(counters),
            ((*OptimizedCompilationInfo::tick_counter(Self::compilation_info(this))).current_ticks() / 1000) as i32,
        );
        if OptimizedCompilationInfo::is_osr(Self::compilation_info(this)) {
            Histogram::add_sample(
                Counters::turbofan_osr_prepare(counters) as *mut Histogram,
                TimeDelta::in_microseconds(&raw const (*this).base.time_taken_to_prepare) as i32,
            );
            Histogram::add_sample(
                Counters::turbofan_osr_execute(counters) as *mut Histogram,
                TimeDelta::in_microseconds(&raw const (*this).base.time_taken_to_execute) as i32,
            );
            Histogram::add_sample(
                Counters::turbofan_osr_finalize(counters) as *mut Histogram,
                TimeDelta::in_microseconds(&raw const (*this).base.time_taken_to_finalize) as i32,
            );
            Histogram::add_sample(Counters::turbofan_osr_total_time(counters) as *mut Histogram, elapsed_microseconds);
            return;
        }
        Histogram::add_sample(
            Counters::turbofan_optimize_prepare(counters) as *mut Histogram,
            TimeDelta::in_microseconds(&raw const (*this).base.time_taken_to_prepare) as i32,
        );
        Histogram::add_sample(
            Counters::turbofan_optimize_execute(counters) as *mut Histogram,
            TimeDelta::in_microseconds(&raw const (*this).base.time_taken_to_execute) as i32,
        );
        Histogram::add_sample(
            Counters::turbofan_optimize_finalize(counters) as *mut Histogram,
            TimeDelta::in_microseconds(&raw const (*this).base.time_taken_to_finalize) as i32,
        );
        Histogram::add_sample(Counters::turbofan_optimize_total_time(counters) as *mut Histogram, elapsed_microseconds);
        // Compute foreground / background time.
        let mut time_background = TimeDelta::new();
        let mut time_foreground = (*this).base.time_taken_to_prepare.add((*this).base.time_taken_to_finalize);
        match mode {
            ConcurrencyMode::Concurrent => {
                TimeDelta::add_assign(&raw mut time_background, (*this).base.time_taken_to_execute);
                Histogram::add_sample(
                    Counters::turbofan_optimize_concurrent_total_time(counters) as *mut Histogram,
                    elapsed_microseconds,
                );
            }
            ConcurrencyMode::Synchronous => {
                Histogram::add_sample(
                    Counters::turbofan_optimize_non_concurrent_total_time(counters) as *mut Histogram,
                    elapsed_microseconds,
                );
                TimeDelta::add_assign(&raw mut time_foreground, (*this).base.time_taken_to_execute);
            }
        }
        Histogram::add_sample(
            Counters::turbofan_optimize_total_background(counters) as *mut Histogram,
            TimeDelta::in_microseconds(&raw const time_background) as i32,
        );
        Histogram::add_sample(
            Counters::turbofan_optimize_total_foreground(counters) as *mut Histogram,
            TimeDelta::in_microseconds(&raw const time_foreground) as i32,
        );
        if V8_FLAGS.profile_guided_optimization.to_bool()
            && matches!(
                SharedFunctionInfo::cached_tiering_decision(shared.arrow().arrow().arrow()),
                CachedTieringDecision::EarlyMaglev
            )
        {
            SharedFunctionInfo::set_cached_tiering_decision(
                shared.arrow().arrow().arrow(),
                CachedTieringDecision::EarlyTurbofan,
            );
        }
    }
}

pub static COMPILATION_TIME: rt::Global<f64> = rt::Global::new(0.0);

pub static COMPILED_FUNCTIONS: rt::Global<i32> = rt::Global::new(0);

pub static CODE_SIZE: rt::Global<i32> = rt::Global::new(0);

impl TurbofanCompilationJob {
    pub unsafe fn record_function_compilation(this: *const Self, code_type: CodeTag, isolate: *mut Isolate) {
        let abstract_code =
            DirectHandle::<AbstractCode>::from_handle(cast::<Handle<Code>, Handle<AbstractCode>, AbstractCode, Code>(
                OptimizedCompilationInfo::code(Self::compilation_info(this)),
            ));
        let time_taken_ms = TimeDelta::in_milliseconds_f(&raw const (*this).base.time_taken_to_prepare)
            + TimeDelta::in_milliseconds_f(&raw const (*this).base.time_taken_to_execute)
            + TimeDelta::in_milliseconds_f(&raw const (*this).base.time_taken_to_finalize);
        let script = DirectHandle::<Script>::with_object(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                OptimizedCompilationInfo::shared_info(Self::compilation_info(this)).arrow().arrow(),
            )),
            isolate,
        );
        let feedback_vector = DirectHandle::<FeedbackVector>::with_object(
            JSFunction::feedback_vector(
                OptimizedCompilationInfo::closure(Self::compilation_info(this)).arrow().arrow(),
            ),
            isolate,
        );
        Compiler::log_function_compilation(
            isolate,
            code_type,
            script,
            DirectHandle::<SharedFunctionInfo>::from_handle(OptimizedCompilationInfo::shared_info(
                Self::compilation_info(this),
            )),
            feedback_vector,
            abstract_code,
            OptimizedCompilationInfo::code_kind(Self::compilation_info(this)),
            time_taken_ms,
        );
    }

    /// Intended for use as a globally unique id in trace events.
    pub unsafe fn trace_id(this: *const Self) -> usize {
        // Xor together the this pointer and the optimization id, to try to make the
        // id more unique on platforms where just the `this` pointer is likely to be
        // reused.
        (*this).trace_id
    }
}

impl Compiler {
    pub unsafe fn install_interpreter_trampoline_copy(
        isolate: *mut Isolate,
        shared_info: DirectHandle<SharedFunctionInfo>,
        log_tag: CodeTag,
    ) {
        if !is_bytecode_array(
            SharedFunctionInfo::get_trusted_data(
                shared_info.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(isolate),
            )
            .base,
        ) {
            return;
        }
        let bytecode_array = DirectHandle::<BytecodeArray>::with_object(
            SharedFunctionInfo::get_bytecode_array_isolate(shared_info.arrow().arrow().arrow(), isolate),
            isolate,
        );
        let code = Builtins::CreateInterpreterEntryTrampolineForProfiling(isolate);
        let interpreter_data = Factory::new_interpreter_data(Isolate::factory(isolate), bytecode_array, code);
        if SharedFunctionInfo::has_baseline_code(shared_info.arrow().arrow().arrow()) {
            Code::set_bytecode_or_interpreter_data(
                SharedFunctionInfo::baseline_code(shared_info.arrow().arrow().arrow(), ACQUIRE_LOAD).arrow(),
                <TaggedUnion<Union<BytecodeArray, InterpreterData>>>::from_tagged::<InterpreterData>(
                    interpreter_data.deref(),
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            // is_bytecode_array
            SharedFunctionInfo::set_interpreter_data(
                shared_info.arrow().arrow().arrow(),
                isolate,
                interpreter_data.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        let script = DirectHandle::<Script>::with_object(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                shared_info.arrow().arrow().arrow(),
            )),
            isolate,
        );
        let abstract_code = cast::<DirectHandle<Code>, DirectHandle<AbstractCode>, AbstractCode, Code>(code);
        let mut info = ScriptPositionInfo::new();
        Script::get_position_info_script(
            script,
            SharedFunctionInfo::start_position(shared_info.arrow().arrow().arrow()),
            &raw mut info,
            OffsetFlag::WithOffset,
        );
        let line_num = info.line.wrapping_add(1);
        let column_num = info.column.wrapping_add(1);
        let script_name = DirectHandle::<String>::with_object(
            if is_string(Script::name(script.arrow().arrow().arrow())) {
                cast::<TaggedObject, Tagged<String>, String, Object>(Script::name(script.arrow().arrow().arrow()))
            } else {
                <Tagged<String>>::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).empty_string())
            },
            isolate,
        );
        Logger::code_create_event_shared_function_info_with_line(
            Isolate::logger(isolate),
            log_tag,
            abstract_code,
            shared_info,
            DirectHandle::<Name>::from_direct_handle(script_name),
            line_num,
            column_num,
        );
    }
}

pub unsafe fn install_unoptimized_code<IsolateT: Copy, T: Copy>(
    compilation_info: *mut UnoptimizedCompilationInfo,
    shared_info: DirectHandle<SharedFunctionInfo>,
    isolate: *mut IsolateT,
) where
    IsolateT: ast_value_factory::Factory<T> + RootsTable,
    FactoryBase<T>: factory_base::Isolate<IsolateT> + factory_base::ReadOnlyRoots,
    T: AllocateRaw,
    *const FeedbackMetadata: factory_base::Handle<IsolateT, FeedbackMetadata>,
{
    let feedback_metadata = DirectHandle::<FeedbackMetadata>::from_handle(FeedbackMetadata::make::<IsolateT, T>(
        isolate,
        UnoptimizedCompilationInfo::feedback_vector_spec(compilation_info),
    ));
    SharedFunctionInfo::set_feedback_metadata(
        shared_info.arrow().arrow().arrow(),
        feedback_metadata.deref(),
        RELEASE_STORE,
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    SharedFunctionInfo::set_age(shared_info.arrow().arrow().arrow(), 0);
    SharedFunctionInfo::set_bytecode_array(
        shared_info.arrow().arrow().arrow(),
        UnoptimizedCompilationInfo::bytecode_array(compilation_info).deref(),
    );
}

pub unsafe fn ensure_infos_array_on_script<IsolateT: Copy, T: Copy>(
    script: DirectHandle<Script>,
    parse_info: *mut ParseInfo,
    isolate: *mut IsolateT,
) where
    FactoryBase<T>: NewWeakFixedArray,
    IsolateT: ast_value_factory::Factory<T>,
{
    let script_infos_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
        Script::infos(script.arrow().arrow().arrow()).arrow() as *const FixedArrayBase,
    ));
    if script_infos_len > 0 {
        return;
    }
    let infos =
        DirectHandle::<WeakFixedArray>::from_handle(<FactoryBase<T> as NewWeakFixedArray>::new_weak_fixed_array(
            <IsolateT as ast_value_factory::Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
            ParseInfo::max_info_id(parse_info).wrapping_add(1) as u32,
            AllocationType::Old,
        ));
    Script::set_infos(script.arrow().arrow().arrow(), infos.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
}

pub trait NewWeakFixedArray: Sized {
    unsafe fn new_weak_fixed_array(this: *mut Self, length: u32, allocation: AllocationType) -> Handle<WeakFixedArray>;
}

pub unsafe fn update_shared_function_flags_after_compilation(literal: *mut FunctionLiteral) {
    let shared_info = FunctionLiteral::shared_function_info(literal).deref();
    // These fields are all initialised in ParseInfo from the SharedFunctionInfo,
    // and then set back on the literal after parse. Hence, they should already
    // match.
    SharedFunctionInfo::set_has_duplicate_parameters(
        shared_info.arrow(),
        FunctionLiteral::has_duplicate_parameters(literal),
    );
    SharedFunctionInfo::update_and_finalize_expected_nof_properties_from_estimate(shared_info.arrow(), literal);
    SharedFunctionInfo::set_scope_info(
        shared_info.arrow(),
        Scope::scope_info(FunctionLiteral::scope(literal) as *const Scope).deref(),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
}

/// Finalize a single compilation job. This function can return
/// RETRY_ON_MAIN_THREAD if the job cannot be finalized off-thread, in which case
/// it should be safe to call it again on the main thread with the same job.
pub unsafe fn finalize_single_unoptimized_compilation_job_isolate(
    job: *mut UnoptimizedCompilationJob,
    shared_info: Handle<SharedFunctionInfo>,
    isolate: *mut Isolate,
    finalize_unoptimized_compilation_data_list: *mut FinalizeUnoptimizedCompilationDataList,
) -> CompilationJobStatus {
    let compilation_info = UnoptimizedCompilationJob::compilation_info(job);
    let status = UnoptimizedCompilationJob::finalize_job(
        job,
        DirectHandle::<SharedFunctionInfo>::from_handle(shared_info),
        isolate,
    );
    if matches!(status, CompilationJobStatus::SUCCEEDED) {
        install_unoptimized_code::<Isolate, Factory>(
            compilation_info,
            DirectHandle::<SharedFunctionInfo>::from_handle(shared_info),
            isolate,
        );
        let mut coverage_info = MaybeHandle::<CoverageInfo>::new();
        if UnoptimizedCompilationInfo::has_coverage_info(compilation_info) {
            if !SharedFunctionInfo::has_coverage_info(
                shared_info.arrow().arrow(),
                Isolate::get_main_thread_isolate_unsafe(isolate),
            ) {
                coverage_info = MaybeHandle::<CoverageInfo>::from_handle::<CoverageInfo>(
                    UnoptimizedCompilationInfo::coverage_info(compilation_info),
                );
            }
        }
        FinalizeUnoptimizedCompilationDataList::emplace_back_ref::<
            *mut Isolate,
            Handle<SharedFunctionInfo>,
            MaybeHandle<CoverageInfo>,
            TimeDelta,
            TimeDelta,
            *mut *mut Isolate,
            *mut Handle<SharedFunctionInfo>,
            MaybeHandle<CoverageInfo>,
            TimeDelta,
            TimeDelta,
        >(
            finalize_unoptimized_compilation_data_list,
            isolate,
            shared_info,
            coverage_info,
            UnoptimizedCompilationJob::time_taken_to_execute(job),
            UnoptimizedCompilationJob::time_taken_to_finalize(job),
        );
    }
    status
}

pub unsafe fn finalize_single_unoptimized_compilation_job_local_isolate(
    job: *mut UnoptimizedCompilationJob,
    shared_info: Handle<SharedFunctionInfo>,
    isolate: *mut LocalIsolate,
    finalize_unoptimized_compilation_data_list: *mut FinalizeUnoptimizedCompilationDataList,
) -> CompilationJobStatus {
    let compilation_info = UnoptimizedCompilationJob::compilation_info(job);
    let status = UnoptimizedCompilationJob::finalize_job_local_isolate(
        job,
        DirectHandle::<SharedFunctionInfo>::from_handle(shared_info),
        isolate,
    );
    if matches!(status, CompilationJobStatus::SUCCEEDED) {
        install_unoptimized_code::<LocalIsolate, LocalFactory>(
            compilation_info,
            DirectHandle::<SharedFunctionInfo>::from_handle(shared_info),
            isolate,
        );
        let mut coverage_info = MaybeHandle::<CoverageInfo>::new();
        if UnoptimizedCompilationInfo::has_coverage_info(compilation_info) {
            rt::object!(
                mutex_guard =
                    MutexGuardIfOffThread::construct(LocalIsolate::shared_function_info_access(isolate), isolate)
            );
            if !SharedFunctionInfo::has_coverage_info(
                shared_info.arrow().arrow(),
                LocalIsolate::get_main_thread_isolate_unsafe(isolate),
            ) {
                coverage_info = MaybeHandle::<CoverageInfo>::from_handle::<CoverageInfo>(
                    UnoptimizedCompilationInfo::coverage_info(compilation_info),
                );
            }
        }
        FinalizeUnoptimizedCompilationDataList::emplace_back_ref::<
            *mut LocalIsolate,
            Handle<SharedFunctionInfo>,
            MaybeHandle<CoverageInfo>,
            TimeDelta,
            TimeDelta,
            *mut *mut LocalIsolate,
            *mut Handle<SharedFunctionInfo>,
            MaybeHandle<CoverageInfo>,
            TimeDelta,
            TimeDelta,
        >(
            finalize_unoptimized_compilation_data_list,
            isolate,
            shared_info,
            coverage_info,
            UnoptimizedCompilationJob::time_taken_to_execute(job),
            UnoptimizedCompilationJob::time_taken_to_finalize(job),
        );
    }
    status
}

rt::forward!(*mut UnoptimizedCompilationJob as FinalizeSingleUnoptimizedCompilationJob<Isolate>: finalize_single_unoptimized_compilation_job(job: Self, shared_info: Handle<SharedFunctionInfo>, isolate: *mut Isolate, finalize_unoptimized_compilation_data_list: *mut FinalizeUnoptimizedCompilationDataList) -> CompilationJobStatus = finalize_single_unoptimized_compilation_job_isolate);
rt::forward!(*mut UnoptimizedCompilationJob as FinalizeSingleUnoptimizedCompilationJob<LocalIsolate>: finalize_single_unoptimized_compilation_job(job: Self, shared_info: Handle<SharedFunctionInfo>, isolate: *mut LocalIsolate, finalize_unoptimized_compilation_data_list: *mut FinalizeUnoptimizedCompilationDataList) -> CompilationJobStatus = finalize_single_unoptimized_compilation_job_local_isolate);

pub unsafe fn execute_single_unoptimized_compilation_job(
    parse_info: *mut ParseInfo,
    literal: *mut FunctionLiteral,
    script: Handle<Script>,
    allocator: *mut AccountingAllocator,
    eager_inner_literals: *mut vector<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>,
    local_isolate: *mut LocalIsolate,
) -> unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>> {
    rt::scoped!(unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>, job = Interpreter::new_compilation_job(parse_info, literal, script, allocator, eager_inner_literals, local_isolate));
    if !matches!(UnoptimizedCompilationJob::execute_job(job.arrow()), CompilationJobStatus::SUCCEEDED) {
        // Compilation failed, return null.
        return unique_ptr::new();
    }
    unique_ptr::new_move(&raw mut job)
}

pub trait AllocateScopeInfos<IsolateT>: Sized {
    unsafe fn allocate_scope_infos(parse_info: *mut ParseInfo, script: DirectHandle<Script>, isolate: *mut IsolateT);
}

pub trait FinalizeSingleUnoptimizedCompilationJob<IsolateT>: Sized {
    unsafe fn finalize_single_unoptimized_compilation_job(
        job: *mut UnoptimizedCompilationJob,
        shared_info: Handle<SharedFunctionInfo>,
        isolate: *mut IsolateT,
        finalize_unoptimized_compilation_data_list: *mut FinalizeUnoptimizedCompilationDataList,
    ) -> CompilationJobStatus;
}

pub unsafe fn iteratively_execute_and_finalize_unoptimized_compilation_jobs<IsolateT: Copy>(
    mut isolate: *mut IsolateT,
    script: Handle<Script>,
    parse_info: *mut ParseInfo,
    allocator: *mut AccountingAllocator,
    is_compiled_scope: *mut shared_function_info::IsCompiledScope,
    finalize_unoptimized_compilation_data_list: *mut FinalizeUnoptimizedCompilationDataList,
    jobs_to_retry_finalization_on_main_thread: *mut DeferredFinalizationJobDataList,
) -> bool
where
    DeclarationScope: AllocateScopeInfos<IsolateT>,
    IsolateT: AsLocalIsolate + ForSandbox,
    SharedFunctionInfo: CreateAndSetUncompiledData<IsolateT> + IsCompiledScope<IsolateT>,
    *mut UnoptimizedCompilationJob: FinalizeSingleUnoptimizedCompilationJob<IsolateT>,
    *mut DeferredFinalizationJobData: ConstructAtClassType<
            *mut IsolateT,
            Handle<SharedFunctionInfo>,
            *mut unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>,
            *mut *mut IsolateT,
            *mut Handle<SharedFunctionInfo>,
            unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>,
        >,
    MessageDetails: SetString<IsolateT>,
{
    <DeclarationScope as AllocateScopeInfos<IsolateT>>::allocate_scope_infos(
        parse_info,
        DirectHandle::<Script>::from_handle(script),
        isolate,
    );
    rt::scoped!(
        vector<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>,
        functions_to_compile = vector::<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>::new()
    );
    vector::<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>::push_back_move(
        &raw mut functions_to_compile,
        ParseInfo::literal(parse_info),
    );
    let mut compilation_succeeded = true;
    while !vector::<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>::empty(&raw const functions_to_compile) {
        let literal =
            *vector::<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>::back_mut(&raw mut functions_to_compile);
        vector::<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>::pop_back(&raw mut functions_to_compile);
        let mut shared_info = FunctionLiteral::shared_function_info(literal);
        // It's possible that compilation of an outer function overflowed the stack,
        // so a literal we'd like to compile won't have its SFI yet. Skip compiling
        // the inner function in that case.
        if shared_info.base.is_null() {
            continue;
        }
        if SharedFunctionInfo::is_compiled(shared_info.arrow().arrow()) {
            continue;
        }
        rt::scoped!(unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>, job = execute_single_unoptimized_compilation_job(parse_info, literal, script, allocator, &raw mut functions_to_compile, <IsolateT as AsLocalIsolate>::as_local_isolate(isolate)));
        if !job.to_bool() {
            // Compilation failed presumably because of stack overflow, make sure
            // the shared function info contains uncompiled data for the next
            // compilation attempts.
            if !SharedFunctionInfo::has_uncompiled_data(
                shared_info.arrow().arrow(),
                IsolateForSandbox::new::<IsolateT>(isolate),
            ) {
                <SharedFunctionInfo as CreateAndSetUncompiledData<IsolateT>>::create_and_set_uncompiled_data(
                    isolate, literal,
                );
            }
            compilation_succeeded = false;
            // Proceed finalizing other functions in case they don't have uncompiled
            // data.
            continue;
        }
        update_shared_function_flags_after_compilation(literal);
        let finalization_status = <*mut UnoptimizedCompilationJob as FinalizeSingleUnoptimizedCompilationJob<
            IsolateT,
        >>::finalize_single_unoptimized_compilation_job(
            job.get(),
            shared_info,
            isolate,
            finalize_unoptimized_compilation_data_list,
        );
        match finalization_status {
            CompilationJobStatus::SUCCEEDED => {
                if literal == ParseInfo::literal(parse_info) {
                    // Ensure that the top level function is retained.
                    shared_function_info::IsCompiledScope::assign_move(
                        is_compiled_scope,
                        &mut <SharedFunctionInfo as IsCompiledScope<IsolateT>>::is_compiled_scope(
                            shared_info.arrow().arrow(),
                            isolate,
                        ),
                    );
                }
            }
            CompilationJobStatus::FAILED => {
                compilation_succeeded = false;
                // Proceed finalizing other functions in case they don't have uncompiled
                // data.
            }
            CompilationJobStatus::RETRY_ON_MAIN_THREAD => {
                // This should not happen on the main thread.
                // Clear the literal and ParseInfo to prevent further attempts to
                // access them.
                UnoptimizedCompilationInfo::clear_literal(UnoptimizedCompilationJob::compilation_info(job.arrow()));
                UnoptimizedCompilationJob::clear_parse_info(job.arrow());
                DeferredFinalizationJobDataList::emplace_back_ref_3::<
                    *mut IsolateT,
                    Handle<SharedFunctionInfo>,
                    unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>,
                    *mut Handle<SharedFunctionInfo>,
                >(
                    jobs_to_retry_finalization_on_main_thread, &raw mut isolate, &raw mut shared_info, &raw mut job
                );
            }
        }
    }
    // Report any warnings generated during compilation.
    if PendingCompilationErrorHandler::has_pending_warnings(ParseInfo::pending_error_handler(parse_info)) {
        PendingCompilationErrorHandler::prepare_warnings::<IsolateT>(
            ParseInfo::pending_error_handler(parse_info),
            isolate,
        );
    }
    compilation_succeeded
}

pub trait AsLocalIsolate: Sized {
    unsafe fn as_local_isolate(this: *mut Self) -> *mut LocalIsolate;
}

pub trait IsCompiledScope<IsolateT>: Sized {
    unsafe fn is_compiled_scope(
        this: *const SharedFunctionInfo,
        isolate: *mut IsolateT,
    ) -> shared_function_info::IsCompiledScope;
}

pub trait CreateAndSetUncompiledData<IsolateT>: Sized {
    unsafe fn create_and_set_uncompiled_data(isolate: *mut IsolateT, lit: *mut FunctionLiteral);
}

pub unsafe fn finalize_deferred_unoptimized_compilation_jobs(
    isolate: *mut Isolate,
    script: DirectHandle<Script>,
    deferred_jobs: *mut DeferredFinalizationJobDataList,
    pending_error_handler: *mut PendingCompilationErrorHandler,
    finalize_unoptimized_compilation_data_list: *mut FinalizeUnoptimizedCompilationDataList,
) -> bool {
    if DeferredFinalizationJobDataList::empty(deferred_jobs) {
        return true;
    }
    // TODO(rmcilroy): Clear native context in debug once AsmJS generates doesn't
    // rely on accessing native context during finalization.

    // Finalize the deferred compilation jobs.
    for job in rt::each(
        DeferredFinalizationJobDataList::begin_mut(deferred_jobs).__i,
        DeferredFinalizationJobDataList::end_mut(deferred_jobs).__i,
    ) {
        let shared_info = (*job).function_handle();
        if !matches!(
            finalize_single_unoptimized_compilation_job_isolate(
                (*job).job(),
                shared_info,
                isolate,
                finalize_unoptimized_compilation_data_list
            ),
            CompilationJobStatus::SUCCEEDED
        ) {
            return false;
        }
    }
    // Report any warnings generated during deferred finalization.
    if PendingCompilationErrorHandler::has_pending_warnings(pending_error_handler) {
        PendingCompilationErrorHandler::prepare_warnings::<Isolate>(pending_error_handler, isolate);
    }
    true
}

/// A wrapper to access the optimized code cache slots on the feedback vector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizedOSRCodeCache {
    pub _empty: u8,
}

impl OptimizedOSRCodeCache {
    #[inline]
    pub unsafe fn get(
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
        osr_offset: BytecodeOffset,
        code_kind: CodeKind,
    ) -> MaybeHandle<Code> {
        check!(is_osr(osr_offset), c"IsOSR(osr_offset)");
        if !code_kind_is_stored_in_optimized_code_cache(code_kind) {
            return MaybeHandle::new();
        }
        if !JSFunction::has_feedback_vector(function.arrow().arrow().arrow()) {
            return MaybeHandle::new();
        }
        let shared = JSFunction::shared(function.arrow().arrow().arrow());
        let mut code = <Tagged<Code>>::new();
        let feedback_vector = JSFunction::feedback_vector(function.arrow().arrow().arrow());
        let bytecode = Handle::<BytecodeArray>::with_object(
            SharedFunctionInfo::get_bytecode_array_isolate(shared.arrow(), isolate),
            isolate,
        );
        rt::object!(it = BytecodeArrayIterator::construct(bytecode, osr_offset.to_int()));
        // Bytecode may be different, so make sure we're at a valid OSR entry.
        sbxcheck!(
            BytecodeArrayIterator::current_bytecode_is_valid_osr_entry(it),
            c"it.CurrentBytecodeIsValidOSREntry()"
        );
        let mut maybe_code = FeedbackVector::get_optimized_osr_code(
            feedback_vector.arrow(),
            isolate,
            bytecode,
            BytecodeArrayIterator::get_slot_operand(it, 2),
        );
        if maybe_code.base.base.base.base.base.has_value() {
            code = *optional::<Tagged<Code>>::value_mut(&raw mut maybe_code);
        }
        if code.base.is_null() || (Code::kind(code.arrow()) as u8) < code_kind as u8 {
            return MaybeHandle::new();
        }
        CompilerTracer::trace_optimized_code_cache_hit(isolate, function, osr_offset, code_kind);
        MaybeHandle::from_handle::<Code>(handle::<Tagged<Code>, Code>(code, isolate))
    }

    #[inline]
    pub unsafe fn insert(
        isolate: *mut Isolate,
        function: Tagged<JSFunction>,
        osr_offset: BytecodeOffset,
        code: Tagged<Code>,
        is_function_context_specializing: bool,
    ) {
        check!(is_osr(osr_offset), c"IsOSR(osr_offset)");
        let kind = Code::kind(code.arrow());
        if !code_kind_is_stored_in_optimized_code_cache(kind) {
            return;
        }
        let feedback_vector = JSFunction::feedback_vector(function.arrow());
        let shared = JSFunction::shared(function.arrow());
        let bytecode = Handle::<BytecodeArray>::with_object(
            SharedFunctionInfo::get_bytecode_array_isolate(shared.arrow(), isolate),
            isolate,
        );
        rt::object!(it = BytecodeArrayIterator::construct(bytecode, osr_offset.to_int()));
        // Bytecode may be different, so make sure we're at a valid OSR entry.
        sbxcheck!(
            BytecodeArrayIterator::current_bytecode_is_valid_osr_entry(it),
            c"it.CurrentBytecodeIsValidOSREntry()"
        );
        FeedbackVector::set_optimized_osr_code(
            feedback_vector.arrow(),
            isolate,
            BytecodeArrayIterator::get_slot_operand(it, 2),
            code,
        );
    }
}

/// Runs prepare_job in the proper compilation scopes. Handles will be allocated
/// in a persistent handle scope that is detached and handed off to the
/// {compilation_info} after prepare_job.
pub unsafe fn prepare_job_with_handle_scope(
    job: *mut OptimizedCompilationJob,
    isolate: *mut Isolate,
    compilation_info: *mut OptimizedCompilationInfo,
    mode: ConcurrencyMode,
) -> bool {
    rt::object!(compilation = CompilationHandleScope::construct(isolate, compilation_info));
    CompilerTracer::trace_prepare_job(isolate, compilation_info, mode);
    OptimizedCompilationInfo::reopen_and_canonicalize_handles_in_new_scope(compilation_info, isolate);
    matches!(OptimizedCompilationJob::prepare_job(job, isolate), CompilationJobStatus::SUCCEEDED)
}

pub unsafe fn compile_turbofan_not_concurrent(isolate: *mut Isolate, job: *mut TurbofanCompilationJob) -> bool {
    let compilation_info = TurbofanCompilationJob::compilation_info(job);
    let _timer = rt::scoped(TimerEventScope::<TimerEventRecompileSynchronous>::new(isolate));
    if !prepare_job_with_handle_scope(
        job as *mut OptimizedCompilationJob,
        isolate,
        compilation_info,
        ConcurrencyMode::Synchronous,
    ) {
        CompilerTracer::trace_aborted_job(
            isolate,
            compilation_info,
            OptimizedCompilationJob::prepare_in_ms(job as *const OptimizedCompilationJob),
            OptimizedCompilationJob::execute_in_ms(job as *const OptimizedCompilationJob),
            OptimizedCompilationJob::finalize_in_ms(job as *const OptimizedCompilationJob),
        );
        return false;
    }
    if !matches!(
        OptimizedCompilationJob::execute_job(
            job as *mut OptimizedCompilationJob,
            Counters::runtime_call_stats(Isolate::counters(isolate)),
            Isolate::main_thread_local_isolate(isolate)
        ),
        CompilationJobStatus::SUCCEEDED
    ) {
        CompilerTracer::trace_aborted_job(
            isolate,
            compilation_info,
            OptimizedCompilationJob::prepare_in_ms(job as *const OptimizedCompilationJob),
            OptimizedCompilationJob::execute_in_ms(job as *const OptimizedCompilationJob),
            OptimizedCompilationJob::finalize_in_ms(job as *const OptimizedCompilationJob),
        );
        return false;
    }
    if !matches!(
        OptimizedCompilationJob::finalize_job(job as *mut OptimizedCompilationJob, isolate),
        CompilationJobStatus::SUCCEEDED
    ) {
        CompilerTracer::trace_aborted_job(
            isolate,
            compilation_info,
            OptimizedCompilationJob::prepare_in_ms(job as *const OptimizedCompilationJob),
            OptimizedCompilationJob::execute_in_ms(job as *const OptimizedCompilationJob),
            OptimizedCompilationJob::finalize_in_ms(job as *const OptimizedCompilationJob),
        );
        return false;
    }
    // Success!
    TurbofanCompilationJob::record_compilation_stats(job, ConcurrencyMode::Synchronous, isolate);
    if !OptimizedCompilationInfo::discard_result_for_testing(compilation_info) {
        if OptimizedCompilationInfo::is_osr(TurbofanCompilationJob::compilation_info(job)) {
            OptimizedOSRCodeCache::insert(
                isolate,
                OptimizedCompilationInfo::closure(compilation_info).deref(),
                OptimizedCompilationInfo::osr_offset(compilation_info),
                OptimizedCompilationInfo::code(compilation_info).deref(),
                OptimizedCompilationInfo::function_context_specializing(compilation_info),
            );
        } else {
            if !OptimizedCompilationInfo::function_context_specializing(compilation_info) {
                SharedFunctionInfo::set_function_context_independent_compiled(
                    OptimizedCompilationInfo::shared_info(compilation_info).arrow().arrow(),
                    true,
                );
            }
            JSFunction::update_optimized_code(
                OptimizedCompilationInfo::closure(compilation_info).arrow().arrow(),
                isolate,
                OptimizedCompilationInfo::code(compilation_info).deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }
    TurbofanCompilationJob::record_function_compilation(job, CodeTag::Function, isolate);
    true
}

pub unsafe fn compile_turbofan_concurrent(
    isolate: *mut Isolate,
    mut job: unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
) -> bool {
    let _job = rt::guard(&raw mut job);
    let compilation_info = TurbofanCompilationJob::compilation_info(job.arrow());
    let function = DirectHandle::<JSFunction>::from_handle(OptimizedCompilationInfo::closure(compilation_info));
    if !OptimizingCompileDispatcher::is_queue_available(Isolate::optimizing_compile_dispatcher(isolate)) {
        if V8_FLAGS.trace_concurrent_recompilation.to_bool() {
            print_f(c"  ** Compilation queue full, will retry optimizing ".as_ptr(), rt::va!());
            short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(function.deref().base.base, *stdout.p());
            print_f(c" later.\n".as_ptr(), rt::va!());
        }
        return false;
    }
    if Heap::high_memory_pressure(Isolate::heap_mut(isolate)) {
        if V8_FLAGS.trace_concurrent_recompilation.to_bool() {
            print_f(c"  ** High memory pressure, will retry optimizing ".as_ptr(), rt::va!());
            short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(function.deref().base.base, *stdout.p());
            print_f(c" later.\n".as_ptr(), rt::va!());
        }
        return false;
    }
    let _timer = rt::scoped(TimerEventScope::<TimerEventRecompileSynchronous>::new(isolate));
    if !prepare_job_with_handle_scope(
        job.get() as *mut OptimizedCompilationJob,
        isolate,
        compilation_info,
        ConcurrencyMode::Concurrent,
    ) {
        return false;
    }
    if !OptimizedCompilationInfo::discard_result_for_testing(compilation_info) {
        JSFunction::set_tiering_in_progress(
            function.arrow().arrow().arrow(),
            isolate,
            true,
            OptimizedCompilationInfo::osr_offset(compilation_info),
        );
    }
    // The background recompile will own this job.
    if !OptimizingCompileDispatcher::try_queue_for_optimization(
        Isolate::optimizing_compile_dispatcher(isolate),
        &raw mut job,
    ) {
        JSFunction::set_tiering_in_progress(
            function.arrow().arrow().arrow(),
            isolate,
            false,
            OptimizedCompilationInfo::osr_offset(compilation_info),
        );
        if V8_FLAGS.trace_concurrent_recompilation.to_bool() {
            print_f(c"  ** Compilation queue full, will retry optimizing ".as_ptr(), rt::va!());
            short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(function.deref().base.base, *stdout.p());
            print_f(c" later.\n".as_ptr(), rt::va!());
        }
        return false;
    }
    if V8_FLAGS.trace_concurrent_recompilation.to_bool() {
        print_f(c"  ** Queued ".as_ptr(), rt::va!());
        short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(function.deref().base.base, *stdout.p());
        print_f(c" for concurrent optimization.\n".as_ptr(), rt::va!());
    }
    true
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompileResultBehavior {
    /// Default behavior, i.e. install the result, insert into caches, etc.
    Default,
    /// Used only for stress testing. The compilation result should be discarded.
    DiscardForTesting,
}

pub unsafe fn should_optimize(code_kind: CodeKind, shared: DirectHandle<SharedFunctionInfo>) -> bool {
    match code_kind {
        CodeKind::TURBOFAN_JS => {
            V8_FLAGS.turbofan.to_bool()
                && SharedFunctionInfo::passes_filter(shared.arrow().arrow().arrow(), V8_FLAGS.turbo_filter.to_str())
        }
        CodeKind::MAGLEV => {
            is_maglev_enabled()
                && SharedFunctionInfo::passes_filter(shared.arrow().arrow().arrow(), V8_FLAGS.maglev_filter.to_str())
        }
        _ => unreachable!(),
    }
}

pub unsafe fn compile_turbofan(
    isolate: *mut Isolate,
    function: Handle<JSFunction>,
    shared: DirectHandle<SharedFunctionInfo>,
    mode: ConcurrencyMode,
    osr_offset: BytecodeOffset,
    result_behavior: CompileResultBehavior,
) -> MaybeHandle<Code> {
    let _state = rt::scoped(VMState::<{ StateTag::COMPILER as u16 }>::new(isolate));
    let _optimize_code_timer = rt::scoped(TimerEventScope::<TimerEventOptimizeCode>::new(isolate));
    rt::object!(postpone = PostponeInterruptsScope::construct(isolate, StackGuard::ALL_INTERRUPTS));
    let has_script: IsScriptAvailable =
        if is_script_heap_object(SharedFunctionInfo::script(shared.arrow().arrow().arrow())) {
            IsScriptAvailable::Yes
        } else {
            IsScriptAvailable::No
        };
    // BUG(5946): This DCHECK is necessary to make certain that we won't
    // tolerate the lack of a script without bytecode.
    rt::scoped!(unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>, job = new_compilation_job(isolate, function, has_script, osr_offset));
    if matches!(result_behavior, CompileResultBehavior::DiscardForTesting) {
        OptimizedCompilationInfo::set_discard_result_for_testing(TurbofanCompilationJob::compilation_info(job.arrow()));
    }
    if is_osr(osr_offset) {
        Isolate::count_usage(isolate, UseCounterFeature::TurboFanOsrCompileStarted);
    }
    // Prepare the job and launch concurrent compilation, or compile now.
    if is_concurrent(mode) {
        if compile_turbofan_concurrent(
            isolate,
            unique_ptr::<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>::new_move(&raw mut job),
        ) {
            return MaybeHandle::new();
        }
    } else if compile_turbofan_not_concurrent(isolate, job.get()) {
        return MaybeHandle::from_handle::<Code>(OptimizedCompilationInfo::code(
            TurbofanCompilationJob::compilation_info(job.arrow()),
        ));
    }
    if Isolate::has_exception(isolate) {
        Isolate::clear_exception(isolate);
    }
    MaybeHandle::new()
}

/// TODO(v8:7700): Record maglev compilations better.
pub unsafe fn record_maglev_function_compilation(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    code: DirectHandle<AbstractCode>,
) {
    let shared =
        DirectHandle::<SharedFunctionInfo>::with_object(JSFunction::shared(function.arrow().arrow().arrow()), isolate);
    let script = DirectHandle::<Script>::with_object(
        cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
            shared.arrow().arrow().arrow(),
        )),
        isolate,
    );
    let feedback_vector = DirectHandle::<FeedbackVector>::with_object(
        JSFunction::feedback_vector(function.arrow().arrow().arrow()),
        isolate,
    );
    // Optimistic estimate.
    let time_taken_ms: f64 = 0.0;
    Compiler::log_function_compilation(
        isolate,
        CodeTag::Function,
        script,
        shared,
        feedback_vector,
        code,
        AbstractCode::kind(code.arrow().arrow().arrow()),
        time_taken_ms,
    );
}

/// A bailout on a property of the function itself repeats on every attempt.
/// Recording it stops the tiering manager from picking Maglev again, so the
/// function tiers up to Turbofan instead of recompiling Maglev forever.
pub unsafe fn maybe_mark_maglev_compilation_failed(
    function: DirectHandle<JSFunction>,
    osr_offset: BytecodeOffset,
    reason: BailoutReason,
) {
    // The bit lives on the SharedFunctionInfo, so an OSR-only bailout must not
    // disable Maglev for the regular entry point too.
    if is_osr(osr_offset) {
        return;
    }
    match reason {
        BailoutReason::MaglevGraphBuildingFailed => {
            SharedFunctionInfo::set_maglev_compilation_failed(
                JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
                true,
            );
        }
        _ => {}
    }
}

pub unsafe fn abort_maglev_compilation_job(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    osr_offset: BytecodeOffset,
    reason: BailoutReason,
) {
    CompilerTracer::trace_aborted_maglev_compile(isolate, function, reason);
    maybe_mark_maglev_compilation_failed(function, osr_offset, reason);
    JSFunction::set_tiering_in_progress(function.arrow().arrow().arrow(), isolate, false, osr_offset);
    SharedFunctionInfo::set_cached_tiering_decision(
        JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
        CachedTieringDecision::DelayMaglev,
    );
}

pub unsafe fn compile_maglev(
    isolate: *mut Isolate,
    function: Handle<JSFunction>,
    mut mode: ConcurrencyMode,
    osr_offset: BytecodeOffset,
    result_behavior: CompileResultBehavior,
) -> MaybeHandle<Code> {
    check!(
        matches!(result_behavior, CompileResultBehavior::Default),
        c"result_behavior == CompileResultBehavior::kDefault"
    );
    // TODO(v8:7700): Tracing, see compile_turbofan.

    rt::object!(postpone = PostponeInterruptsScope::construct(isolate, StackGuard::ALL_INTERRUPTS));
    // TODO(v8:7700): See everything in compile_turbofan_concurrent.
    // - Tracing,
    // - timers,
    // - aborts on memory pressure,
    // ...

    let is_compiled_scope =
        SharedFunctionInfo::is_compiled_scope_isolate(JSFunction::shared(function.arrow().arrow()).arrow(), isolate);
    if !is_compiled_scope.is_compiled() {
        return MaybeHandle::new();
    }
    // Prepare the job.
    rt::scoped!(unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>, job = MaglevCompilationJob::make(isolate, function, osr_offset));
    if is_concurrent(mode) && !MaglevConcurrentDispatcher::is_enabled(Isolate::maglev_concurrent_dispatcher(isolate)) {
        mode = ConcurrencyMode::Synchronous;
    }
    CompilerTracer::trace_start_maglev_compile(
        isolate,
        DirectHandle::<JSFunction>::from_handle(function),
        MaglevCompilationJob::is_osr(job.arrow()),
        mode,
    );
    let status = OptimizedCompilationJob::prepare_job(job.arrow() as *mut OptimizedCompilationJob, isolate);
    if !matches!(status, CompilationJobStatus::SUCCEEDED) {
        return MaybeHandle::new();
    }
    if is_synchronous(mode) {
        let status = OptimizedCompilationJob::execute_job(
            job.arrow() as *mut OptimizedCompilationJob,
            Counters::runtime_call_stats(Isolate::counters(isolate)),
            Isolate::main_thread_local_isolate(isolate),
        );
        if matches!(status, CompilationJobStatus::FAILED) {
            // Synchronous compilation never sets tiering_in_progress, so unlike
            // finalize_maglev_compilation_job this must not reset it.
            CompilerTracer::trace_aborted_maglev_compile(
                isolate,
                DirectHandle::<JSFunction>::from_handle(function),
                (*job.arrow()).bailout_reason,
            );
            maybe_mark_maglev_compilation_failed(
                DirectHandle::<JSFunction>::from_handle(function),
                osr_offset,
                (*job.arrow()).bailout_reason,
            );
            return MaybeHandle::new();
        }
        let _cmp = cmp_eq_impl_compilation_job_status(status, CompilationJobStatus::SUCCEEDED);
        rt::check!(_cmp, v8_fatal, c"status == CompilationJob::SUCCEEDED");
        Compiler::finalize_maglev_compilation_job(job.get(), isolate);
        return MaglevCompilationJob::code(job.arrow());
    }
    // Enqueue it.
    MaglevConcurrentDispatcher::enqueue_job(Isolate::maglev_concurrent_dispatcher(isolate), &raw mut job);
    // Remember that the function is currently being processed.
    JSFunction::set_tiering_in_progress(function.arrow().arrow(), isolate, true, osr_offset);
    JSFunction::set_interrupt_budget(
        function.arrow().arrow(),
        isolate,
        BudgetModification::Raise,
        optional::<CodeKind>::from_v(CodeKind::MAGLEV),
    );
    MaybeHandle::new()
}

pub unsafe fn get_or_compile_optimized(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    mode: ConcurrencyMode,
    code_kind: CodeKind,
    osr_offset: BytecodeOffset,
    result_behavior: CompileResultBehavior,
) -> MaybeHandle<Code> {
    if is_osr(osr_offset) {
        JSFunction::trace_optimization_status(
            function.arrow().arrow().arrow(),
            c"^%s (osr %i)".as_ptr(),
            rt::va!(code_kind_to_string(code_kind), osr_offset.to_int()),
        );
    } else {
        JSFunction::trace_optimization_status(
            function.arrow().arrow().arrow(),
            c"^%s".as_ptr(),
            rt::va!(code_kind_to_string(code_kind)),
        );
    }
    let shared =
        DirectHandle::<SharedFunctionInfo>::with_object(JSFunction::shared(function.arrow().arrow().arrow()), isolate);
    // Reset the OSR urgency. If we enter a function OSR should not be triggered.
    // If we are in fact in a loop we should avoid triggering this compilation
    // request on every iteration and thereby skipping other interrupts.
    FeedbackVector::reset_osr_urgency(JSFunction::feedback_vector(function.arrow().arrow().arrow()).arrow());
    // Clear the optimization marker on the function so that we don't try to
    // re-optimize.
    if !is_osr(osr_offset) {
        JSFunction::reset_tiering_requests(function.arrow().arrow().arrow(), isolate);
        // Always reset the OSR urgency to ensure we reset it on function entry.
        let invocation_count = FeedbackVector::invocation_count_with_relaxed_load_tag(
            JSFunction::feedback_vector(function.arrow().arrow().arrow()).arrow(),
            RELAXED_LOAD,
        );
        if !(V8_FLAGS.allow_natives_syntax.to_bool()
            && ManualOptimizationTable::is_marked_for_manual_optimization(isolate, function.deref()))
            && invocation_count < V8_FLAGS.minimum_invocations_before_optimization.to_i32()
        {
            FeedbackVector::set_invocation_count(
                JSFunction::feedback_vector(function.arrow().arrow().arrow()).arrow(),
                invocation_count + 1,
                RELAXED_STORE,
            );
            return MaybeHandle::new();
        }
    }
    if SharedFunctionInfo::optimization_disabled(shared.arrow().arrow().arrow(), CodeKind::MAGLEV) {
        return MaybeHandle::new();
    }
    // Do not optimize when debugger needs to hook into every call.
    if Debug::needs_check_on_function_call(Isolate::debug(isolate)) {
        return MaybeHandle::new();
    }
    // Do not optimize if we need to be able to set break points.
    if SharedFunctionInfo::has_break_info(shared.arrow().arrow().arrow(), isolate) {
        return MaybeHandle::new();
    }
    // Do not optimize if optimization is disabled or function doesn't pass
    // turbo_filter.
    if !should_optimize(code_kind, shared) {
        return MaybeHandle::new();
    }
    if is_osr(osr_offset) {
        let mut cached_code = Handle::<Code>::new();
        if OptimizedOSRCodeCache::get(isolate, function, osr_offset, code_kind).to_handle(&raw mut cached_code) {
            return MaybeHandle::from_handle::<Code>(cached_code);
        }
        if is_osr(osr_offset) {
            // One OSR job per function at a time.
            if JSFunction::osr_tiering_in_progress(function.arrow().arrow().arrow()) {
                return MaybeHandle::new();
            }
        }
    }
    if matches!(code_kind, CodeKind::TURBOFAN_JS) {
        compile_turbofan(
            isolate,
            indirect_handle_with_isolate::<JSFunction>(function, isolate),
            shared,
            mode,
            osr_offset,
            result_behavior,
        )
    } else {
        compile_maglev(
            isolate,
            indirect_handle_with_isolate::<JSFunction>(function, isolate),
            mode,
            osr_offset,
            result_behavior,
        )
    }
}

/// When --stress-concurrent-inlining is enabled, spawn concurrent jobs in
/// addition to non-concurrent compiles to increase coverage in mjsunit tests
/// (where most interesting compiles are non-concurrent). The result of the
/// compilation is thrown out.
pub unsafe fn spawn_duplicate_concurrent_job_for_stress_testing(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    mode: ConcurrencyMode,
    code_kind: CodeKind,
) {
    // TODO(v8:7700): Support Maglev (--maglev-as-top-tier currently explicitly
    // disables --stress-concurrent-inlining).
    if matches!(code_kind, CodeKind::MAGLEV) {
        return;
    }
    if JSFunction::active_tier_is_turbofan(function.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate))
    {
        return;
    }
    let result_behavior: CompileResultBehavior = if V8_FLAGS.stress_concurrent_inlining_attach_code.to_bool() {
        CompileResultBehavior::Default
    } else {
        CompileResultBehavior::DiscardForTesting
    };
    use_2!(Use::new::<MaybeHandle<Code>>(&mut get_or_compile_optimized(
        isolate,
        function,
        ConcurrencyMode::Concurrent,
        code_kind,
        BytecodeOffset::none(),
        result_behavior
    )));
}

pub unsafe fn fail_and_clear_exception(isolate: *mut Isolate) -> bool {
    Isolate::clear_internal_exception(isolate);
    false
}

pub unsafe fn prepare_exception<IsolateT: Copy, T: Copy>(isolate: *mut IsolateT, parse_info: *mut ParseInfo) -> bool
where
    FactoryBase<T>:
        EmptyString + factory_base::ReadOnlyRoots + AllocateRawWithImmortalMap + factory_base::Isolate<IsolateT>,
    IsolateT: ast_value_factory::Factory<T> + StringTable,
    DirectHandle<InternalizedString>: IndirectHandle<IsolateT, InternalizedString>,
    PtrComprCageBase: off_heap_hash_table::New<IsolateT>,
    String: IsEqualTo<u8, IsolateT, { EqualityType::NoLengthCheck as i32 }>
        + IsEqualTo<u16, IsolateT, { EqualityType::NoLengthCheck as i32 }>,
    Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
    T: CanAllocateInReadOnlySpace + AllocationTypeForInPlaceInternalizableString,
    Tagged<SeqOneByteString>: modules::Handle<IsolateT, SeqOneByteString>,
    Tagged<SeqTwoByteString>: modules::Handle<IsolateT, SeqTwoByteString>,
    MessageDetails: SetString<IsolateT>,
{
    if PendingCompilationErrorHandler::has_pending_error(ParseInfo::pending_error_handler(parse_info)) {
        PendingCompilationErrorHandler::prepare_errors::<IsolateT, T>(
            ParseInfo::pending_error_handler(parse_info),
            isolate,
            ParseInfo::ast_value_factory(parse_info),
        );
    }
    false
}

pub unsafe fn fail_with_prepared_exception(
    isolate: *mut Isolate,
    script: Handle<Script>,
    pending_error_handler: *const PendingCompilationErrorHandler,
    flag: ClearExceptionFlag,
) -> bool {
    if matches!(flag, ClearExceptionFlag::CLEAR_EXCEPTION) {
        return fail_and_clear_exception(isolate);
    }
    if !Isolate::has_exception(isolate) {
        if PendingCompilationErrorHandler::has_pending_error(pending_error_handler) {
            PendingCompilationErrorHandler::report_errors(pending_error_handler, isolate, script);
        } else {
            Isolate::stack_overflow(isolate);
        }
    }
    false
}

pub unsafe fn fail_with_exception(
    isolate: *mut Isolate,
    script: Handle<Script>,
    parse_info: *mut ParseInfo,
    flag: ClearExceptionFlag,
) -> bool {
    prepare_exception::<Isolate, Factory>(isolate, parse_info);
    fail_with_prepared_exception(isolate, script, ParseInfo::pending_error_handler(parse_info), flag)
}

pub unsafe fn finalize_unoptimized_compilation(
    isolate: *mut Isolate,
    script: Handle<Script>,
    flags: *const UnoptimizedCompileFlags,
    compile_state: *const UnoptimizedCompileState,
    finalize_unoptimized_compilation_data_list: *const FinalizeUnoptimizedCompilationDataList,
) {
    if PendingCompilationErrorHandler::has_pending_warnings(UnoptimizedCompileState::pending_error_handler(
        compile_state,
    )) {
        PendingCompilationErrorHandler::report_warnings(
            UnoptimizedCompileState::pending_error_handler(compile_state),
            isolate,
            script,
        );
    }
    let need_source_positions = V8_FLAGS.stress_lazy_source_positions.to_bool()
        || (!(*flags).collect_source_positions() && Isolate::needs_source_positions(isolate));
    for finalize_data in rt::each(
        FinalizeUnoptimizedCompilationDataList::begin(finalize_unoptimized_compilation_data_list).__i,
        FinalizeUnoptimizedCompilationDataList::end(finalize_unoptimized_compilation_data_list).__i,
    ) {
        let mut shared_info = DirectHandle::<SharedFunctionInfo>::from_handle(
            FinalizeUnoptimizedCompilationData::function_handle(finalize_data),
        );
        // If the compilation was merged into a cached script, skip any newly
        // compiled SFI that was discarded in favor of an already-compiled cached
        // SFI, and otherwise resolve the surviving SFI from the script's SFI list.
        if SharedFunctionInfo::script(shared_info.arrow().arrow().arrow()).base.ne(script.deref().base.base) {
            continue;
        }
        if (*flags).is_toplevel() {
            let mut heap_object = TaggedHeapObject::new();
            if !<TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                Script::infos(script.arrow().arrow()).arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                SharedFunctionInfo::function_literal_id(shared_info.arrow().arrow().arrow(), RELAXED_LOAD) as u32,
            )
            .base
            .get_heap_object_if_weak_weak(&raw mut heap_object)
            {
                continue;
            }
            shared_info = direct_handle_tagged::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
                cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(heap_object),
                isolate,
            );
        }
        // It's unlikely, but possible, that the bytecode was flushed between being
        // allocated and now, so guard against that case, and against it being
        // flushed in the middle of this loop.
        let is_compiled_scope = shared_function_info::IsCompiledScope::with_shared(shared_info.deref(), isolate);
        if !is_compiled_scope.is_compiled() {
            continue;
        }
        if need_source_positions {
            SharedFunctionInfo::ensure_source_positions_available(isolate, shared_info);
        }
        let mut log_tag = CodeTag::Builtin;
        if SharedFunctionInfo::is_toplevel(shared_info.arrow().arrow().arrow()) {
            log_tag = if (*flags).is_eval() { CodeTag::Eval } else { CodeTag::Script };
        } else {
            log_tag = CodeTag::Function;
        }
        log_tag = V8FileLogger::to_native_by_script(log_tag, script.deref());
        if Isolate::interpreted_frames_native_stack(isolate)
            && Logger::is_listening_to_code_events(Isolate::logger(isolate))
        {
            Compiler::install_interpreter_trampoline_copy(isolate, shared_info, log_tag);
        }
        let mut coverage_info = DirectHandle::<CoverageInfo>::new();
        if FinalizeUnoptimizedCompilationData::coverage_info(finalize_data).to_handle(&raw mut coverage_info) {
            Debug::install_coverage_info(Isolate::debug(isolate), shared_info, coverage_info);
        }
        log_unoptimized_compilation(
            isolate,
            shared_info,
            log_tag,
            FinalizeUnoptimizedCompilationData::time_taken_to_execute(finalize_data),
            FinalizeUnoptimizedCompilationData::time_taken_to_finalize(finalize_data),
        );
    }
}

pub unsafe fn stress_lazy(isolate: *mut Isolate, script: Handle<Script>) {
    if !V8_FLAGS.stress_lazy.to_bool() {
        return;
    }
    let _scope = rt::scoped(HandleScope::new(isolate));
    let infos = DirectHandle::<WeakFixedArray>::with_object(Script::infos(script.arrow().arrow()), isolate);
    let infos_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::length(
        infos.arrow().arrow().arrow() as *const FixedArrayBase
    ));
    for i in 0..infos_len {
        let _loop_scope = rt::scoped(HandleScope::new(isolate));
        let maybe_obj = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
            infos.arrow().arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
            i,
        );
        let mut obj = TaggedHeapObject::new();
        if maybe_obj.base.get_heap_object_with_result_weak(&raw mut obj) && is_shared_function_info_heap_object(obj) {
            let shared = Handle::<SharedFunctionInfo>::with_object(
                cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(obj),
                isolate,
            );
            if !SharedFunctionInfo::is_compiled(shared.arrow().arrow()) {
                let mut is_compiled_scope = shared_function_info::IsCompiledScope::with_shared(shared.deref(), isolate);
                Compiler::compile_shared_function_info(
                    isolate,
                    shared,
                    ClearExceptionFlag::CLEAR_EXCEPTION,
                    &raw mut is_compiled_scope,
                    CreateSourcePositions::new(false),
                );
            }
        }
    }
}

pub unsafe fn finalize_unoptimized_script_compilation(
    isolate: *mut Isolate,
    script: Handle<Script>,
    flags: *const UnoptimizedCompileFlags,
    compile_state: *const UnoptimizedCompileState,
    finalize_unoptimized_compilation_data_list: *const FinalizeUnoptimizedCompilationDataList,
) {
    finalize_unoptimized_compilation(isolate, script, flags, compile_state, finalize_unoptimized_compilation_data_list);
    stress_lazy(isolate, script);
    Script::set_compilation_state(script.arrow().arrow(), ScriptCompilationState::Compiled);
}

pub unsafe fn compile_all_with_baseline(
    isolate: *mut Isolate,
    finalize_unoptimized_compilation_data_list: *const FinalizeUnoptimizedCompilationDataList,
) {
    for finalize_data in rt::each(
        FinalizeUnoptimizedCompilationDataList::begin(finalize_unoptimized_compilation_data_list).__i,
        FinalizeUnoptimizedCompilationDataList::end(finalize_unoptimized_compilation_data_list).__i,
    ) {
        let shared_info = FinalizeUnoptimizedCompilationData::function_handle(finalize_data);
        let mut is_compiled_scope = shared_function_info::IsCompiledScope::with_shared(shared_info.deref(), isolate);
        if !is_compiled_scope.is_compiled() {
            continue;
        }
        if !can_compile_with_baseline(isolate, shared_info.deref()) {
            continue;
        }
        Compiler::compile_shared_with_baseline(
            isolate,
            shared_info,
            ClearExceptionFlag::CLEAR_EXCEPTION,
            &raw mut is_compiled_scope,
        );
    }
}

/// Create shared function info for top level and shared function infos array for
/// inner functions.
pub unsafe fn create_top_level_shared_function_info<IsolateT: Copy, T: Copy>(
    parse_info: *mut ParseInfo,
    script: DirectHandle<Script>,
    isolate: *mut IsolateT,
) -> Handle<SharedFunctionInfo>
where
    FactoryBase<T>: NewWeakFixedArray
        + factory_base::ReadOnlyRoots
        + factory_base::Isolate<IsolateT>
        + EmptyString
        + NewRawStringWithMap<SeqOneByteString>
        + NewRawStringWithMap<SeqTwoByteString>,
    IsolateT: ast_value_factory::Factory<T> + GetAndIncNextUniqueSfiId + ForSandbox,
    DirectHandle<SharedFunctionInfo>: IndirectHandle<IsolateT, SharedFunctionInfo>,
    T: AllocateRaw + AllocationTypeForInPlaceInternalizableString,
    *const SharedFunctionInfo: factory_base::DirectHandle<IsolateT, SharedFunctionInfo>,
    SharedFunctionInfo: CreateAndSetUncompiledData<IsolateT>,
{
    ensure_infos_array_on_script::<IsolateT, T>(script, parse_info, isolate);
    FactoryBase::<T>::new_shared_function_info_for_literal::<IsolateT>(
        <IsolateT as ast_value_factory::Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
        ParseInfo::literal(parse_info),
        script,
        true,
    )
}

pub unsafe fn get_or_create_top_level_shared_function_info(
    parse_info: *mut ParseInfo,
    script: DirectHandle<Script>,
    isolate: *mut Isolate,
    is_compiled_scope: *mut shared_function_info::IsCompiledScope,
) -> Handle<SharedFunctionInfo> {
    ensure_infos_array_on_script::<Isolate, Factory>(script, parse_info, isolate);
    let maybe_shared = Script::find_shared_function_info::<Isolate>(script, isolate, ParseInfo::literal(parse_info));
    let mut shared = Handle::<SharedFunctionInfo>::new();
    if maybe_shared.to_handle(&raw mut shared) {
        shared_function_info::IsCompiledScope::assign_move(
            is_compiled_scope,
            &mut SharedFunctionInfo::is_compiled_scope_isolate(shared.arrow().arrow(), isolate),
        );
        return shared;
    }
    create_top_level_shared_function_info::<Isolate, Factory>(parse_info, script, isolate)
}

pub unsafe fn compile_toplevel(
    parse_info: *mut ParseInfo,
    script: Handle<Script>,
    maybe_outer_scope_info: MaybeDirectHandle<ScopeInfo>,
    isolate: *mut Isolate,
    is_compiled_scope: *mut shared_function_info::IsCompiledScope,
) -> MaybeHandle<SharedFunctionInfo> {
    let _top_level_timer = rt::scoped(TimerEventScope::<TimerEventCompileCode>::new(isolate));
    rt::object!(postpone = PostponeInterruptsScope::construct(isolate, StackGuard::ALL_INTERRUPTS));
    let _state = rt::scoped(VMState::<{ StateTag::BYTECODE_COMPILER as u16 }>::new(isolate));
    if ParseInfo::literal(parse_info).is_null()
        && !parse_program_scope_info(
            parse_info,
            DirectHandle::<Script>::from_handle(script),
            maybe_outer_scope_info,
            isolate,
            ReportStatisticsMode::new(true),
        )
    {
        fail_with_exception(isolate, script, parse_info, ClearExceptionFlag::KEEP_EXCEPTION);
        return MaybeHandle::new();
    }
    // Measure how long it takes to do the compilation; only take the
    // rest of the function into account to avoid overlap with the
    // parsing statistics.
    let rate: *mut NestedTimedHistogram = if (*ParseInfo::flags(parse_info)).is_eval() {
        Counters::compile_eval(Isolate::counters(isolate))
    } else {
        Counters::compile(Isolate::counters(isolate))
    };
    rt::object!(timer = NestedTimedHistogramScope::construct(rate, std::ptr::null_mut::<Isolate>()));
    // Create the SharedFunctionInfo and add it to the script's list.
    let shared_info = get_or_create_top_level_shared_function_info(
        parse_info,
        DirectHandle::<Script>::from_handle(script),
        isolate,
        is_compiled_scope,
    );
    rt::scoped!(
        FinalizeUnoptimizedCompilationDataList,
        finalize_unoptimized_compilation_data_list = FinalizeUnoptimizedCompilationDataList::new()
    );
    // Prepare and execute compilation of the outer-most function.
    if !iteratively_execute_and_finalize_unoptimized_compilation_jobs::<Isolate>(
        isolate,
        script,
        parse_info,
        Isolate::allocator(isolate),
        is_compiled_scope,
        &raw mut finalize_unoptimized_compilation_data_list,
        std::ptr::null_mut::<DeferredFinalizationJobDataList>(),
    ) {
        fail_with_exception(isolate, script, parse_info, ClearExceptionFlag::KEEP_EXCEPTION);
        return MaybeHandle::new();
    }
    // Character stream shouldn't be used again.
    ParseInfo::reset_character_stream(parse_info);
    finalize_unoptimized_script_compilation(
        isolate,
        script,
        ParseInfo::flags(parse_info),
        ParseInfo::state(parse_info),
        &raw const finalize_unoptimized_compilation_data_list,
    );
    if V8_FLAGS.always_sparkplug.to_bool() {
        compile_all_with_baseline(isolate, &raw const finalize_unoptimized_compilation_data_list);
    }
    MaybeHandle::from_handle::<SharedFunctionInfo>(shared_info)
}

impl CompilationHandleScope {
    pub unsafe fn destroy(this: *mut Self) {
        OptimizedCompilationInfo::set_persistent_handles(
            (*this).info,
            PersistentHandlesScope::detach(&raw mut (*this).persistent),
        );
        PersistentHandlesScope::destroy(&raw mut (*this).persistent);
    }
}

impl FinalizeUnoptimizedCompilationData {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        function_handle: Handle<SharedFunctionInfo>,
        coverage_info: MaybeHandle<CoverageInfo>,
        time_taken_to_execute: TimeDelta,
        time_taken_to_finalize: TimeDelta,
    ) {
        (*this).time_taken_to_execute = time_taken_to_execute;
        (*this).time_taken_to_finalize = time_taken_to_finalize;
        (*this).function_handle = LocalHeap::new_persistent_handle_object::<SharedFunctionInfo>(
            LocalIsolate::heap_mut(isolate),
            function_handle,
        );
        (*this).coverage_info =
            LocalHeap::new_persistent_maybe_handle::<CoverageInfo>(LocalIsolate::heap_mut(isolate), coverage_info);
    }
}

impl DeferredFinalizationJobData {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        function_handle: Handle<SharedFunctionInfo>,
        mut job: unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>,
    ) {
        let _job = rt::guard(&raw mut job);
        (*this).function_handle = LocalHeap::new_persistent_handle_object::<SharedFunctionInfo>(
            LocalIsolate::heap_mut(isolate),
            function_handle,
        );
        (*this).job =
            unique_ptr::<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>::new_move(&raw mut job);
    }
}

impl BackgroundCompileTask {
    #[cfg(not(feature = "libv8.so"))]
    /// Creates a new task that when run will parse and compile the streamed
    /// script associated with |data| and can be finalized with finalize_script.
    /// Note: does not take ownership of |data|.
    pub unsafe fn construct_with_streamed_data(
        this: *mut Self,
        streamed_data: *mut ScriptStreamingData,
        isolate: *mut Isolate,
        type_: ScriptType,
        options: ScriptCompilerCompileOptions,
        compilation_details: *mut CompilationDetails,
        compile_hint_callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
        compile_hint_callback_data: *mut rt::c_void,
    ) {
        (*this).isolate_for_local_isolate = isolate;
        (*this).flags = UnoptimizedCompileFlags::for_toplevel_compile(
            isolate,
            true,
            construct_language_mode(V8_FLAGS.use_strict.to_bool()),
            REPLMode::No,
            type_,
            (options & ScriptCompiler::EAGER_COMPILE) == 0 && V8_FLAGS.lazy_streaming.to_bool(),
        );
        (*this).compile_state = UnoptimizedCompileState::new();
        (*this).character_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(
            ScannerStream::for_external_source_stream_base(
                (*streamed_data).source_stream.get(),
                (*streamed_data).encoding,
            ),
        );
        (*this).stack_size = V8_FLAGS.stack_size.to_i32();
        (*this).worker_thread_runtime_call_stats =
            Counters::worker_thread_runtime_call_stats(Isolate::counters(isolate));
        (*this).timer = Counters::compile_script_on_background(Isolate::counters(isolate));
        (*this).compilation_details = compilation_details;
        (*this).persistent_handles = unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new();
        (*this).outer_function_sfi = MaybeHandle::<SharedFunctionInfo>::new();
        (*this).script = Handle::<Script>::new();
        (*this).is_compiled_scope = shared_function_info::IsCompiledScope::new();
        (*this).finalize_unoptimized_compilation_data = FinalizeUnoptimizedCompilationDataList::new();
        (*this).jobs_to_retry_finalization_on_main_thread = DeferredFinalizationJobDataList::new();
        <SmallVector<UseCounterFeature, 8>>::construct::<{ INLINE_SIZE_8 }>(&raw mut (*this).use_counts);
        (*this).total_preparse_skipped = 0;
        (*this).debug_magic_comment_locations = DebugMagicCommentLocations::new();
        (*this).input_shared_info = MaybeHandle::<SharedFunctionInfo>::new();
        (*this).start_position = 0;
        (*this).end_position = 0;
        (*this).function_literal_id = FUNCTION_LITERAL_ID_TOP_LEVEL;
        (*this).compile_hint_callback = compile_hint_callback;
        (*this).compile_hint_callback_data = compile_hint_callback_data;
        if (options & ScriptCompiler::PRODUCE_COMPILE_HINTS) as i32 != 0 {
            UnoptimizedCompileFlags::set_produce_compile_hints(&raw mut (*this).flags, true);
        }
        UnoptimizedCompileFlags::set_compile_hints_magic_enabled(
            &raw mut (*this).flags,
            V8_FLAGS.compile_hints_magic.to_bool()
                || (options & ScriptCompiler::FOLLOW_COMPILE_HINTS_MAGIC_COMMENT) as i32 != 0,
        );
        UnoptimizedCompileFlags::set_compile_hints_per_function_magic_enabled(
            &raw mut (*this).flags,
            V8_FLAGS.compile_hints_magic.to_bool()
                || (options & ScriptCompiler::FOLLOW_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT) as i32 != 0,
        );
    }

    /// Creates a new task that when run will parse and compile the non-top-level
    /// |shared_info| and can be finalized with finalize_function in
    /// Compiler::finalize_background_compile_task.
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        shared_info: Handle<SharedFunctionInfo>,
        mut character_stream: unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
        worker_thread_runtime_stats: *mut WorkerThreadRuntimeCallStats,
        timer: *mut TimedHistogram,
        max_stack_size: i32,
    ) {
        let _character_stream = rt::guard(&raw mut character_stream);
        (*this).isolate_for_local_isolate = isolate;
        (*this).flags = UnoptimizedCompileFlags::for_function_compile(isolate, shared_info.deref());
        (*this).compile_state = UnoptimizedCompileState::new();
        (*this).character_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::new_move(
            &raw mut character_stream,
        );
        (*this).stack_size = max_stack_size;
        (*this).worker_thread_runtime_call_stats = worker_thread_runtime_stats;
        (*this).timer = timer;
        (*this).compilation_details = std::ptr::null_mut::<CompilationDetails>();
        (*this).persistent_handles = unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new();
        (*this).outer_function_sfi = MaybeHandle::<SharedFunctionInfo>::new();
        (*this).script = Handle::<Script>::new();
        (*this).is_compiled_scope = shared_function_info::IsCompiledScope::new();
        (*this).finalize_unoptimized_compilation_data = FinalizeUnoptimizedCompilationDataList::new();
        (*this).jobs_to_retry_finalization_on_main_thread = DeferredFinalizationJobDataList::new();
        <SmallVector<UseCounterFeature, 8>>::construct::<{ INLINE_SIZE_8 }>(&raw mut (*this).use_counts);
        (*this).total_preparse_skipped = 0;
        (*this).debug_magic_comment_locations = DebugMagicCommentLocations::new();
        (*this).input_shared_info = MaybeHandle::<SharedFunctionInfo>::new();
        (*this).start_position = SharedFunctionInfo::start_position(shared_info.arrow().arrow());
        (*this).end_position = SharedFunctionInfo::end_position(shared_info.arrow().arrow());
        (*this).function_literal_id =
            SharedFunctionInfo::function_literal_id(shared_info.arrow().arrow(), RELAXED_LOAD);
        (*this).compile_hint_callback = None;
        (*this).compile_hint_callback_data = std::ptr::null_mut::<rt::c_void>();
        Utf16CharacterStream::seek((*this).character_stream.arrow(), (*this).start_position as usize);
        // Get the script out of the outer ParseInfo and turn it into a persistent
        // handle we can transfer to the background thread.
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::assign_move_unique_ptr(
            &raw mut (*this).persistent_handles,
            &mut rt::scoped(make_unique_isolate::<Isolate, PersistentHandles>(isolate)).0,
        );
        (*this).input_shared_info = MaybeHandle::<SharedFunctionInfo>::from_handle::<SharedFunctionInfo>(
            PersistentHandles::new_handle_handle::<SharedFunctionInfo>((*this).persistent_handles.arrow(), shared_info),
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        <SmallVector<UseCounterFeature, 8>>::destroy(&raw mut (*this).use_counts);
        DeferredFinalizationJobDataList::destroy_2(&raw mut (*this).jobs_to_retry_finalization_on_main_thread);
        FinalizeUnoptimizedCompilationDataList::destroy(&raw mut (*this).finalize_unoptimized_compilation_data);
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::destroy_2::<()>(
            &raw mut (*this).persistent_handles,
        );
        unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::destroy::<(), (), ()>(
            &raw mut (*this).character_stream,
        );
        UnoptimizedCompileState::destroy(&raw mut (*this).compile_state);
    }
}

rt::forward!(BackgroundCompileTask as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

pub unsafe fn set_script_fields_from_details(
    isolate: *mut Isolate,
    script: Tagged<Script>,
    script_details: *const ScriptDetails,
    no_gc: *mut DisallowGarbageCollection,
) {
    let mut script_name = Handle::<Object>::new();
    if (*script_details).name_obj.to_handle(&raw mut script_name) {
        Script::set_name(script.arrow(), script_name.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Script::set_line_offset(script.arrow(), (*script_details).line_offset);
        Script::set_column_offset(script.arrow(), (*script_details).column_offset);
    }
    // The API can provide a source map URL, but a source map URL could also have
    // been inferred by the parser from a magic comment. The API source map URL
    // takes precedence (as long as it is a non-empty string).
    let mut source_map_url = Handle::<Object>::new();
    if (*script_details).source_map_url.to_handle(&raw mut source_map_url)
        && is_string(source_map_url.deref_object())
        && String::length(cast::<TaggedObject, Tagged<String>, String, Object>(source_map_url.deref_object()).arrow())
            > 0
    {
        Script::set_source_mapping_url(
            script.arrow(),
            source_map_url.deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    let mut host_defined_options = Handle::<Object>::new();
    if (*script_details).host_defined_options.to_handle(&raw mut host_defined_options) {
        // TODO(cbruni, chromium:1244145): Remove once migrated to the context.
        if is_fixed_array(host_defined_options.deref_object()) {
            Script::set_host_defined_options(
                script.arrow(),
                cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(host_defined_options.deref_object()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }
}

impl BackgroundCompileTask {
    pub unsafe fn is_streaming_compilation(this: *const Self) -> bool {
        (*this).function_literal_id == FUNCTION_LITERAL_ID_TOP_LEVEL
    }

    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            isolate = LocalIsolate::construct(
                (*this).isolate_for_local_isolate,
                ThreadKind::Background,
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::new(isolate));
        rt::object!(handle_scope = LocalHandleScope::construct(isolate));
        rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct_from_local_isolate(isolate));
        Self::run_with_isolate(this, isolate, reusable_state);
    }

    pub unsafe fn run_on_main_thread(this: *mut Self, isolate: *mut Isolate) {
        rt::object!(handle_scope = LocalHandleScope::construct(Isolate::main_thread_local_isolate(isolate)));
        rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
        Self::run_with_isolate(this, Isolate::main_thread_local_isolate(isolate), reusable_state);
    }

    pub unsafe fn run_with_isolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        reusable_state: *mut ReusableUnoptimizedCompileState,
    ) {
        let _timer = rt::scoped(TimedHistogramScope::new(
            (*this).timer,
            std::ptr::null_mut::<Isolate>(),
            if !(*this).compilation_details.is_null() {
                &raw mut (*(*this).compilation_details).background_time_in_microseconds
            } else {
                std::ptr::null_mut::<isize>()
            },
        ));
        rt::scoped!(OptionalTimedHistogramScope, script_type_timer = OptionalTimedHistogramScope::new());
        if (*this).flags.is_toplevel() {
            OptionalTimedHistogramScope::emplace_timed_histogram(
                &raw mut script_type_timer,
                &mut if (*this).flags.is_module() {
                    Counters::compile_script_on_background_module(Isolate::counters((*this).isolate_for_local_isolate))
                } else {
                    Counters::compile_script_on_background_classic(Isolate::counters((*this).isolate_for_local_isolate))
                },
            );
        }
        let toplevel_script_compilation = (*this).flags.is_toplevel();
        rt::object!(
            info = ParseInfo::construct_local_isolate(
                isolate,
                (*this).flags,
                &raw mut (*this).compile_state,
                reusable_state,
                get_current_stack_position().wrapping_sub((*this).stack_size.wrapping_mul(KB) as usize)
            )
        );
        ParseInfo::set_character_stream(
            info,
            unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::new_move(
                &raw mut (*this).character_stream,
            ),
        );
        ParseInfo::set_compile_hint_callback_and_data(
            info,
            (*this).compile_hint_callback,
            (*this).compile_hint_callback_data,
        );
        if Self::is_streaming_compilation(this) {
            ParseInfo::set_is_streaming_compilation(info);
        }
        if toplevel_script_compilation {
            // We don't have the script source, origin, or details yet, so use default
            // values for them. These will be fixed up during the main-thread merge.
            let script = ParseInfo::create_script::<LocalIsolate, LocalFactory>(
                info,
                isolate,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<LocalFactory>::empty_string(
                    LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                )),
                MaybeDirectHandle::<FixedArray>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                ScriptOriginOptions::with_is_shared_cross_origin(
                    false,
                    false,
                    false,
                    (*ParseInfo::flags(info)).is_module(),
                ),
                NativesFlag::NOT_NATIVES_CODE,
            );
            (*this).script = LocalHeap::new_persistent_handle_object::<Script>(LocalIsolate::heap_mut(isolate), script);
        } else {
            LocalHeap::attach_persistent_handles(
                LocalIsolate::heap_mut(isolate),
                unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new_move(
                    &raw mut (*this).persistent_handles,
                ),
            );
            let shared_info =
                DirectHandle::<SharedFunctionInfo>::from_handle((*this).input_shared_info.to_handle_checked());
            (*this).script = LocalHeap::new_persistent_handle::<Tagged<Script>, Script>(
                LocalIsolate::heap_mut(isolate),
                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                    shared_info.arrow().arrow().arrow(),
                )),
            );
            ParseInfo::check_flags_for_function_from_script(info, (*this).script.deref());
            {
                rt::object!(access_guard = SharedStringAccessGuardIfNeeded::construct(isolate));
                ParseInfo::set_function_name(
                    info,
                    AstValueFactory::get_string(
                        ParseInfo::ast_value_factory(info),
                        SharedFunctionInfo::name(shared_info.arrow().arrow().arrow()),
                        access_guard,
                    ),
                );
            }
            // Get preparsed scope data from the function literal.
            if SharedFunctionInfo::has_uncompiled_data_with_preparse_data(
                shared_info.arrow().arrow().arrow(),
                IsolateForSandbox::new::<LocalIsolate>(isolate),
            ) {
                ParseInfo::set_consumed_preparse_data(
                    info,
                    ConsumedPreparseData::for_local_isolate(
                        isolate,
                        handle_local_isolate::<Tagged<PreparseData>, PreparseData>(
                            UncompiledDataWithPreparseData::preparse_data(
                                SharedFunctionInfo::uncompiled_data_with_preparse_data(
                                    shared_info.arrow().arrow().arrow(),
                                    IsolateForSandbox::new::<LocalIsolate>(isolate),
                                )
                                .arrow(),
                            ),
                            isolate,
                        ),
                    ),
                );
            }
        }
        // Update the character stream's runtime call stats.
        Utf16CharacterStream::set_runtime_call_stats(
            ParseInfo::character_stream(info),
            ParseInfo::runtime_call_stats(info),
        );
        rt::object!(parser = Parser::construct(isolate, info));
        if Self::flags(this).is_toplevel() {
            Parser::initialize_empty_scope_chain(parser, info);
        } else {
            // TODO(leszeks): Consider keeping Scope zones alive between compile tasks
            // and passing the Scope for the FunctionLiteral through here directly
            // without copying/deserializing.
            let shared_info =
                DirectHandle::<SharedFunctionInfo>::from_handle((*this).input_shared_info.to_handle_checked());
            let mut maybe_outer_scope_info = MaybeDirectHandle::<ScopeInfo>::new();
            if SharedFunctionInfo::has_outer_scope_info(shared_info.arrow().arrow().arrow()) {
                maybe_outer_scope_info =
                    MaybeDirectHandle::<ScopeInfo>::from_direct_handle(direct_handle_tagged_local_isolate::<
                        Tagged<ScopeInfo>,
                        ScopeInfo,
                    >(
                        SharedFunctionInfo::get_outer_scope_info(shared_info.arrow().arrow().arrow()),
                        isolate,
                    ));
            }
            Parser::deserialize_scope_chain::<LocalIsolate>(
                parser,
                isolate,
                info,
                maybe_outer_scope_info,
                DeserializationMode::IncludingVariables,
                DirectHandle::<Script>::from_handle((*this).script),
            );
        }
        Parser::parse_on_background(
            parser,
            isolate,
            info,
            DirectHandle::<Script>::from_handle((*this).script),
            (*this).start_position,
            (*this).end_position,
            (*this).function_literal_id,
        );
        Parser::update_statistics_script(
            parser,
            DirectHandle::<Script>::from_handle((*this).script),
            &raw mut (*this).use_counts,
            &raw mut (*this).total_preparse_skipped,
        );
        if toplevel_script_compilation {
            (*this).debug_magic_comment_locations = *Parser::debug_magic_comment_locations(parser);
        }
        let mut maybe_result = MaybeHandle::<SharedFunctionInfo>::new();
        if !ParseInfo::literal(info).is_null() {
            if toplevel_script_compilation {
                create_top_level_shared_function_info::<LocalIsolate, LocalFactory>(
                    info,
                    DirectHandle::<Script>::from_handle((*this).script),
                    isolate,
                );
            } else {
                // Clone into a placeholder SFI for storing the results.
                FunctionLiteral::set_shared_function_info(
                    ParseInfo::literal(info),
                    FactoryBase::<LocalFactory>::clone_shared_function_info::<LocalIsolate>(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                        DirectHandle::<SharedFunctionInfo>::from_handle((*this).input_shared_info.to_handle_checked()),
                    ),
                );
            }
            if iteratively_execute_and_finalize_unoptimized_compilation_jobs::<LocalIsolate>(
                isolate,
                (*this).script,
                info,
                ReusableUnoptimizedCompileState::allocator(reusable_state),
                &raw mut (*this).is_compiled_scope,
                &raw mut (*this).finalize_unoptimized_compilation_data,
                &raw mut (*this).jobs_to_retry_finalization_on_main_thread,
            ) {
                maybe_result = MaybeHandle::<SharedFunctionInfo>::from_handle::<SharedFunctionInfo>(
                    FunctionLiteral::shared_function_info(ParseInfo::literal(info)),
                );
            }
        }
        if maybe_result.base.is_null() {
            prepare_exception::<LocalIsolate, LocalFactory>(isolate, info);
        } else {
            FlagValues::ENABLE_SLOW_ASSERTS.to_bool();
        }
        (*this).outer_function_sfi =
            LocalHeap::new_persistent_maybe_handle::<SharedFunctionInfo>(LocalIsolate::heap_mut(isolate), maybe_result);
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::assign_move_unique_ptr(
            &raw mut (*this).persistent_handles,
            &mut rt::scoped(LocalHeap::detach_persistent_handles(LocalIsolate::heap_mut(isolate))).0,
        );
    }
}

/// A class which traverses the constant pools of newly compiled
/// SharedFunctionInfos and updates any pointers which need updating.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantPoolPointerForwarder {
    pub local_heap: *mut LocalHeap,
    pub old_script: DirectHandle<Script>,
    pub bytecode_arrays_to_update: VectorBytecodeArray,
    /// Indicates whether we have any shared function info to forward.
    pub has_shared_function_info_to_forward: bool,
    pub scope_infos_to_update: UnorderedMapScopeInfoHandle,
}

impl ConstantPoolPointerForwarder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapScopeInfoHandle::destroy(&raw mut (*this).scope_infos_to_update);
        VectorBytecodeArray::destroy(&raw mut (*this).bytecode_arrays_to_update);
    }

    #[inline]
    pub unsafe fn new(local_heap: *mut LocalHeap, old_script: DirectHandle<Script>) -> Self {
        Self {
            local_heap,
            old_script,
            bytecode_arrays_to_update: VectorBytecodeArray::new(),
            has_shared_function_info_to_forward: false,
            scope_infos_to_update: UnorderedMapScopeInfoHandle::new(),
        }
    }

    #[inline]
    pub unsafe fn add_bytecode_array(this: *mut Self, bytecode_array: Tagged<BytecodeArray>) {
        check!(is_bytecode_array_heap_object(bytecode_array.base), c"IsBytecodeArray(bytecode_array)");
        VectorBytecodeArray::emplace_back::<
            Tagged<BytecodeArray>,
            *mut LocalHeap,
            *mut Tagged<BytecodeArray>,
            *mut *mut LocalHeap,
        >(&raw mut (*this).bytecode_arrays_to_update, bytecode_array, (*this).local_heap);
    }

    #[inline]
    pub unsafe fn record_scope_infos(
        this: *mut Self,
        maybe_old_info: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        Self::record_scope_infos_heap_object(this, maybe_old_info.base.get_heap_object_assume_weak_weak());
    }

    /// Record all scope infos relevant for a shared function info or scope info
    /// (recorded for eval).
    #[inline]
    pub unsafe fn record_scope_infos_heap_object(this: *mut Self, info: TaggedHeapObject) {
        let mut scope_info: Tagged<ScopeInfo>;
        if is::<
            TaggedHeapObject,
            CastTraitsImpl<SharedFunctionInfo>,
            HeapObject,
            CastTraitsSharedFunctionInfo,
            (),
            false,
            (),
            CastTraitsSharedFunctionInfo,
            (),
            false,
            (),
            (),
            (),
            (),
        >(info)
        {
            // We can get an empty scope info here for a function that is racily
            // getting compiled, which is ok because we will revisit it during
            // foreground merging.
            scope_info = SharedFunctionInfo::try_get_scope_info_for_merge(
                cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(info).arrow(),
            );
            if ScopeInfo::is_empty(scope_info.arrow()) {
                return;
            }
        } else {
            scope_info = cast::<TaggedHeapObject, Tagged<ScopeInfo>, ScopeInfo, HeapObject>(info);
        }
        loop {
            let it = UnorderedMapScopeInfoHandle::find_mut_i32(
                &raw mut (*this).scope_infos_to_update,
                &ScopeInfo::unique_id_in_script(scope_info.arrow()),
            );
            if !eq::<i32, Handle<ScopeInfo>>(
                it,
                UnorderedMapScopeInfoHandle::end_mut(&raw mut (*this).scope_infos_to_update),
            ) {
                // Once we find an already recorded scope info, it need to match the one
                // on the chain.
                if (*it.arrow()).second.deref().base.base.ne(scope_info.base.base) {
                    print(info.base);
                    print((*it.arrow()).second.deref().base.base);
                    print(scope_info.base.base);
                    unreachable!();
                }
                return;
            }
            *UnorderedMapScopeInfoHandle::index_i32::<*mut i32>(
                &raw mut (*this).scope_infos_to_update,
                &mut ScopeInfo::unique_id_in_script(scope_info.arrow()),
            ) = handle_local_heap::<Tagged<ScopeInfo>, ScopeInfo>(scope_info, (*this).local_heap);
            if !ScopeInfo::has_outer_scope_info(scope_info.arrow()) {
                break;
            }
            scope_info = ScopeInfo::outer_scope_info_2(scope_info.arrow());
        }
    }

    /// Runs the update after the setup functions above specified the work to do.
    #[inline]
    pub unsafe fn iterate_and_forward_pointers(this: *mut Self) {
        let mut begin = VectorBytecodeArray::begin_mut(&raw mut (*this).bytecode_arrays_to_update);
        let end = VectorBytecodeArray::end_mut(&raw mut (*this).bytecode_arrays_to_update);
        while !eq_wrap_iter::<Handle<BytecodeArray>>(begin, end) {
            let entry = DirectHandle::<BytecodeArray>::from_handle(*begin.deref());
            LocalHeap::safepoint((*this).local_heap);
            Self::iterate_constant_pool(this, BytecodeArray::constant_pool(entry.arrow().arrow().arrow()));
            __wrap_iter::<*mut Handle<BytecodeArray>>::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn set_has_shared_function_info_to_forward(this: *mut Self) {
        (*this).has_shared_function_info_to_forward = true;
    }

    #[inline]
    pub unsafe fn has_anything_to_forward(this: *const Self) -> bool {
        (*this).has_shared_function_info_to_forward
            || !UnorderedMapScopeInfoHandle::empty(&raw const (*this).scope_infos_to_update)
    }

    /// Find an own scope info for the sfi based on the unique_id_in_script that the
    /// own scope info would have. This works even if the SFI doesn't yet have a
    /// scope info attached by computing unique_id_in_script from the SFI position.
    ///
    /// This should only directly be used for SFIs that already existed on the
    /// script. Their outer scope info will already be correct.
    #[inline]
    pub unsafe fn install_own_scope_info(this: *mut Self, sfi: Tagged<SharedFunctionInfo>) -> bool {
        let it = UnorderedMapScopeInfoHandle::find_mut_i32(
            &raw mut (*this).scope_infos_to_update,
            &SharedFunctionInfo::unique_id_in_script(sfi.arrow()),
        );
        if eq::<i32, Handle<ScopeInfo>>(
            it,
            UnorderedMapScopeInfoHandle::end_mut(&raw mut (*this).scope_infos_to_update),
        ) {
            return false;
        }
        SharedFunctionInfo::set_scope_info(
            sfi.arrow(),
            (*it.arrow()).second.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        true
    }

    /// Either replace the own scope info of the sfi, or the first outer scope info
    /// that was recorded.
    ///
    /// This has to be used for all newly created SFIs since their outer scope info
    /// also may need to be reattached.
    #[inline]
    pub unsafe fn update_scope_info(this: *mut Self, sfi: Tagged<SharedFunctionInfo>) {
        if Self::install_own_scope_info(this, sfi) {
            return;
        }
        if !SharedFunctionInfo::has_outer_scope_info(sfi.arrow()) {
            return;
        }
        let mut parent: Tagged<ScopeInfo> = if SharedFunctionInfo::has_scope_info(sfi.arrow()) {
            SharedFunctionInfo::scope_info(sfi.arrow())
        } else {
            <Tagged<ScopeInfo>>::new()
        };
        let mut outer_info = SharedFunctionInfo::get_outer_scope_info(sfi.arrow());
        let mut it = UnorderedMapScopeInfoHandle::find_mut_i32(
            &raw mut (*this).scope_infos_to_update,
            &ScopeInfo::unique_id_in_script(outer_info.arrow()),
        );
        while eq::<i32, Handle<ScopeInfo>>(
            it,
            UnorderedMapScopeInfoHandle::end_mut(&raw mut (*this).scope_infos_to_update),
        ) {
            if !ScopeInfo::has_outer_scope_info(outer_info.arrow()) {
                return;
            }
            parent = outer_info;
            outer_info = ScopeInfo::outer_scope_info_2(outer_info.arrow());
            it = UnorderedMapScopeInfoHandle::find_mut_i32(
                &raw mut (*this).scope_infos_to_update,
                &ScopeInfo::unique_id_in_script(outer_info.arrow()),
            );
        }
        if outer_info.base.base.eq((*it.arrow()).second.deref().base.base) {
            return;
        }
        Self::verify_scope_info(this, outer_info, (*it.arrow()).second.deref());
        if parent.base.is_null() {
            SharedFunctionInfo::set_raw_outer_scope_info_or_feedback_metadata(
                sfi.arrow(),
                <TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>>>::from_tagged::<ScopeInfo>(
                    (*it.arrow()).second.deref(),
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            ScopeInfo::set_outer_scope_info(
                parent.arrow(),
                (*it.arrow()).second.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }

    #[inline]
    pub unsafe fn update_standalone_scope_info(this: *mut Self, scope_info: Tagged<ScopeInfo>) {
        if !ScopeInfo::has_outer_scope_info(scope_info.arrow()) {
            return;
        }
        let mut parent = scope_info;
        let mut outer_info = ScopeInfo::outer_scope_info_2(scope_info.arrow());
        let mut it = UnorderedMapScopeInfoHandle::find_mut_i32(
            &raw mut (*this).scope_infos_to_update,
            &ScopeInfo::unique_id_in_script(outer_info.arrow()),
        );
        while eq::<i32, Handle<ScopeInfo>>(
            it,
            UnorderedMapScopeInfoHandle::end_mut(&raw mut (*this).scope_infos_to_update),
        ) {
            if !ScopeInfo::has_outer_scope_info(outer_info.arrow()) {
                return;
            }
            parent = outer_info;
            outer_info = ScopeInfo::outer_scope_info_2(outer_info.arrow());
            it = UnorderedMapScopeInfoHandle::find_mut_i32(
                &raw mut (*this).scope_infos_to_update,
                &ScopeInfo::unique_id_in_script(outer_info.arrow()),
            );
        }
        if outer_info.base.base.eq((*it.arrow()).second.deref().base.base) {
            return;
        }
        Self::verify_scope_info(this, outer_info, (*it.arrow()).second.deref());
        ScopeInfo::set_outer_scope_info(
            parent.arrow(),
            (*it.arrow()).second.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn verify_scope_info(this: *mut Self, scope_info: Tagged<ScopeInfo>, replacement: Tagged<ScopeInfo>) {
        if matches!(ScopeInfo::scope_type(replacement.arrow()), ScopeType::SCRIPT_SCOPE)
            || matches!(ScopeInfo::scope_type(replacement.arrow()), ScopeType::MODULE_SCOPE)
        {
            // During streaming compilation we might not know whether we want to parse
            // this script as a classic script or module, and do the wrong thing. In
            // case compilation succeeded, we'll only reject the result later.
            check!(
                matches!(ScopeInfo::scope_type(scope_info.arrow()), ScopeType::SCRIPT_SCOPE)
                    || matches!(ScopeInfo::scope_type(scope_info.arrow()), ScopeType::MODULE_SCOPE),
                c"scope_info->scope_type() == SCRIPT_SCOPE || scope_info->scope_type() == MODULE_SCOPE"
            );
        } else {
            check_eq!(
                ScopeInfo::end_position(replacement.arrow()),
                ScopeInfo::end_position(scope_info.arrow()),
                c"replacement->EndPosition() == scope_info->EndPosition()"
            );
            let _cmp = cmp_eq_impl_scope_type(
                ScopeInfo::scope_type(replacement.arrow()),
                ScopeInfo::scope_type(scope_info.arrow()),
            );
            rt::check!(_cmp, v8_fatal, c"replacement->scope_type() == scope_info->scope_type()");
            check_eq!(
                ScopeInfo::context_length(replacement.arrow()),
                ScopeInfo::context_length(scope_info.arrow()),
                c"replacement->ContextLength() == scope_info->ContextLength()"
            );
        }
    }

    #[inline]
    pub unsafe fn iterate_constant_pool_entry<TArray: Copy, T: Copy>(
        this: *mut Self,
        constant_pool: Tagged<TArray>,
        i: u32,
    ) where
        TArray: Objects<Object, MainCage> + Objects_2<Object>,
    {
        let obj = TaggedArrayBase::<TArray, Object, T>::get(
            constant_pool.arrow() as *const TaggedArrayBase<TArray, Object, T>,
            i,
        );
        if is_smi_object(obj) {
            return;
        }
        let heap_obj = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(obj);
        if is_fixed_array_heap_object(heap_obj) {
            // Constant pools can have nested fixed arrays, but such relationships
            // are acyclic and never more than a few layers deep, so recursion is
            // fine here.
            Self::iterate_constant_pool_nested_array(
                this,
                cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(heap_obj),
            );
        } else if (*this).has_shared_function_info_to_forward && is_shared_function_info_heap_object(heap_obj) {
            Self::visit_shared_function_info::<TArray, T>(
                this,
                constant_pool,
                i,
                cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(heap_obj),
            );
        } else if !UnorderedMapScopeInfoHandle::empty(&raw const (*this).scope_infos_to_update)
            && is_scope_info_heap_object(heap_obj)
        {
            Self::visit_scope_info::<TArray, T>(
                this,
                constant_pool,
                i,
                cast::<TaggedHeapObject, Tagged<ScopeInfo>, ScopeInfo, HeapObject>(heap_obj),
            );
        } else if is_object_boilerplate_description_heap_object(heap_obj) {
            Self::visit_object_boilerplate_description(
                this,
                cast::<TaggedHeapObject, Tagged<ObjectBoilerplateDescription>, ObjectBoilerplateDescription, HeapObject>(
                    heap_obj,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn visit_shared_function_info<TArray: Copy, T: Copy>(
        this: *mut Self,
        constant_pool: Tagged<TArray>,
        i: u32,
        sfi: Tagged<SharedFunctionInfo>,
    ) where
        TArray: Objects_2<Object>,
    {
        let maybe_old_sfi = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
            Script::infos((*this).old_script.arrow().arrow().arrow()).arrow()
                as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
            SharedFunctionInfo::function_literal_id(sfi.arrow(), RELAXED_LOAD) as u32,
        );
        if maybe_old_sfi.base.is_weak_weak() {
            TaggedArrayBase::<TArray, Object, T>::set_value(
                constant_pool.arrow() as *mut TaggedArrayBase<TArray, Object, T>,
                i,
                TaggedObject::from_tagged_impl(
                    cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(
                        maybe_old_sfi.base.get_heap_object_assume_weak_weak(),
                    )
                    .base
                    .base,
                ),
                DEFAULT_MODE,
            );
        }
    }

    #[inline]
    pub unsafe fn visit_scope_info<TArray: Copy, T: Copy>(
        this: *mut Self,
        constant_pool: Tagged<TArray>,
        i: u32,
        scope_info: Tagged<ScopeInfo>,
    ) where
        TArray: Objects_2<Object>,
    {
        let mut it = UnorderedMapScopeInfoHandle::find_mut_i32(
            &raw mut (*this).scope_infos_to_update,
            &ScopeInfo::unique_id_in_script(scope_info.arrow()),
        );
        // Try to replace the scope info itself with an already existing version.
        if !eq::<i32, Handle<ScopeInfo>>(
            it,
            UnorderedMapScopeInfoHandle::end_mut(&raw mut (*this).scope_infos_to_update),
        ) {
            if scope_info.base.base.ne((*it.arrow()).second.deref().base.base) {
                Self::verify_scope_info(this, scope_info, (*it.arrow()).second.deref());
                TaggedArrayBase::<TArray, Object, T>::set_value(
                    constant_pool.arrow() as *mut TaggedArrayBase<TArray, Object, T>,
                    i,
                    TaggedObject::from_tagged_impl((*it.arrow()).second.deref().base.base),
                    DEFAULT_MODE,
                );
            }
        } else if ScopeInfo::has_outer_scope_info(scope_info.arrow()) {
            // If we didn't find a match, but we have an outer scope info, try to
            // replace the outer scope info with an already existing outer scope
            // info. We only need to look at the direct outer scope info since we'll
            // process all scope infos that are created by this compilation task.
            let outer = ScopeInfo::outer_scope_info_2(scope_info.arrow());
            it = UnorderedMapScopeInfoHandle::find_mut_i32(
                &raw mut (*this).scope_infos_to_update,
                &ScopeInfo::unique_id_in_script(outer.arrow()),
            );
            if !eq::<i32, Handle<ScopeInfo>>(
                it,
                UnorderedMapScopeInfoHandle::end_mut(&raw mut (*this).scope_infos_to_update),
            ) && outer.base.base.ne((*it.arrow()).second.deref().base.base)
            {
                Self::verify_scope_info(this, outer, (*it.arrow()).second.deref());
                ScopeInfo::set_outer_scope_info(
                    scope_info.arrow(),
                    (*it.arrow()).second.deref(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn visit_object_boilerplate_description(
        this: *mut Self,
        boilerplate: Tagged<ObjectBoilerplateDescription>,
    ) {
        let mut idx: i32 = 0;
        while idx < ObjectBoilerplateDescription::boilerplate_properties_count(boilerplate.arrow()) {
            'next: {
                // there is an SFI at entry "idx"
                let maybe_sfi = ObjectBoilerplateDescription::value(boilerplate.arrow(), idx);
                if is_uninitialized_hole_object(maybe_sfi) {
                    break 'next;
                }
                let mut new_sfi = <Tagged<SharedFunctionInfo>>::new();
                if try_cast::<
                    TaggedObject,
                    Tagged<SharedFunctionInfo>,
                    SharedFunctionInfo,
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    false,
                >(maybe_sfi, &raw mut new_sfi)
                {
                    // The same SFI on the old script by function_literal_id
                    let maybe_old_sfi = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                        Script::infos((*this).old_script.arrow().arrow().arrow()).arrow()
                            as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                        SharedFunctionInfo::function_literal_id(new_sfi.arrow(), RELAXED_LOAD) as u32,
                    );
                    if maybe_old_sfi.base.is_weak_weak() {
                        ObjectBoilerplateDescription::set_value(
                            boilerplate.arrow(),
                            idx,
                            TaggedObject::from_tagged_impl(
                                cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(
                                    maybe_old_sfi.base.get_heap_object_assume_weak_weak(),
                                )
                                .base
                                .base,
                            ),
                        );
                    }
                }
            }
            idx += 1;
        }
    }

    #[inline]
    pub unsafe fn iterate_constant_pool(this: *mut Self, constant_pool: Tagged<TrustedFixedArray>) {
        let length = *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
            constant_pool.arrow() as *const TrustedFixedArrayBase
        ));
        for i in 0..length {
            Self::iterate_constant_pool_entry::<TrustedFixedArray, TrustedFixedArrayBase>(this, constant_pool, i);
        }
    }

    #[inline]
    pub unsafe fn iterate_constant_pool_nested_array(this: *mut Self, nested_array: Tagged<FixedArray>) {
        let length = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            nested_array.arrow() as *const FixedArrayBase
        ));
        for i in 0..length {
            Self::iterate_constant_pool_entry::<FixedArray, FixedArrayBase>(this, nested_array, i);
        }
    }
}

impl rt::Destroy for ConstantPoolPointerForwarder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstantPoolPointerForwarder) { ConstantPoolPointerForwarder::destroy(this) }
}

impl BackgroundMergeTask {
    /// Step 1: on the main thread, check whether the Isolate compilation cache
    /// contains the script.
    pub unsafe fn set_up_on_main_thread_string(
        this: *mut Self,
        isolate: *mut Isolate,
        source_text: Handle<String>,
        script_details: *const ScriptDetails,
        language_mode: LanguageMode,
    ) {
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let lookup_result = CompilationCache::lookup_script(
            Isolate::compilation_cache(isolate),
            source_text,
            script_details,
            language_mode,
        );
        let mut script = DirectHandle::<Script>::new();
        if !CompilationCacheScriptLookupResult::script(&raw const lookup_result)
            .to_handle_direct_handle(&raw mut script)
        {
            (*this).state = BackgroundMergeTaskState::Done;
            return;
        }
        if CompilationCacheScriptLookupResult::is_compiled_scope(&raw const lookup_result).is_compiled() {
            // There already exists a compiled top-level SFI, so the main thread will
            // discard the background serialization results and use the top-level SFI
            // from the cache, assuming the top-level SFI is still compiled by then.
            // Thus, there is no need to keep the Script pointer for background merging.
            // Do nothing in this case.
            (*this).state = BackgroundMergeTaskState::Done;
        } else {
            // A background merge is required.
            Self::set_up_on_main_thread(this, isolate, script);
        }
    }
}

pub unsafe fn verify_code_merge(isolate: *mut Isolate, script: DirectHandle<Script>) {
    // Check that:
    //   * There aren't any duplicate scope info. Every scope/context should
    //     correspond to at most one scope info.
    //   * All published SFIs refer to the old script (i.e. we chose new vs old
    //     correctly, and updated new SFIs where needed).
    //   * All constant pool SFI entries point to an SFI referring to the old
    //     script (i.e. references were updated correctly).
    rt::scoped!(UnorderedMapScopeInfoTagged, scope_infos = UnorderedMapScopeInfoTagged::new());
    let scope_infos = &raw mut scope_infos;
    let verify_scope_info = move |mut scope_info: Tagged<ScopeInfo>| {
        loop {
            let it = UnorderedMapScopeInfoTagged::find_mut_i32(
                scope_infos,
                &ScopeInfo::unique_id_in_script(scope_info.arrow()),
            );
            if !eq::<i32, Tagged<ScopeInfo>>(it, UnorderedMapScopeInfoTagged::end_mut(scope_infos)) {
                if (*it.arrow()).second.base.base.ne(scope_info.base.base) {
                    Isolate::push_params_and_die(
                        isolate,
                        c"duplicate scope info unique id".as_ptr(),
                        (*it.arrow()).second.base.base.ptr() as *mut rt::c_void,
                        scope_info.base.base.ptr() as *mut rt::c_void,
                        std::ptr::null_mut::<rt::c_void>(),
                        std::ptr::null_mut::<rt::c_void>(),
                        std::ptr::null_mut::<rt::c_void>(),
                        std::ptr::null_mut::<rt::c_void>(),
                    );
                }
                break;
            }
            *UnorderedMapScopeInfoTagged::index_i32::<()>(
                scope_infos,
                &mut ScopeInfo::unique_id_in_script(scope_info.arrow()),
            ) = scope_info;
            if !ScopeInfo::has_outer_scope_info(scope_info.arrow()) {
                break;
            }
            scope_info = ScopeInfo::outer_scope_info_2(scope_info.arrow());
        }
    };
    let script_infos_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
        Script::infos(script.arrow().arrow().arrow()).arrow() as *const FixedArrayBase,
    ));
    for info_idx in 0..script_infos_len {
        if !<TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
            Script::infos(script.arrow().arrow().arrow()).arrow()
                as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
            info_idx,
        )
        .base
        .is_weak_weak()
        {
            continue;
        }
        let info = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
            Script::infos(script.arrow().arrow().arrow()).arrow()
                as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
            info_idx,
        )
        .base
        .get_heap_object_assume_weak_weak();
        let mut scope_info: Tagged<ScopeInfo> = if is::<
            TaggedHeapObject,
            CastTraitsImpl<SharedFunctionInfo>,
            HeapObject,
            CastTraitsSharedFunctionInfo,
            (),
            false,
            (),
            CastTraitsSharedFunctionInfo,
            (),
            false,
            (),
            (),
            (),
            (),
        >(info)
        {
            let sfi = cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(info);
            let _cmp = cmp_eq_impl_heap_object(SharedFunctionInfo::script(sfi.arrow()), script.deref());
            rt::check!(_cmp, v8_fatal, c"sfi->script() == *script");
            if SharedFunctionInfo::has_bytecode_array(sfi.arrow()) {
                let bytecode = SharedFunctionInfo::get_bytecode_array_isolate(sfi.arrow(), isolate);
                let constant_pool = BytecodeArray::constant_pool(bytecode.arrow());
                let constant_pool_len = *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
                    constant_pool.arrow() as *const TrustedFixedArrayBase,
                ));
                for constant_idx in 0..constant_pool_len {
                    let entry = TaggedArrayBase::<TrustedFixedArray, Object, TrustedFixedArrayBase>::get(
                        constant_pool.arrow()
                            as *const TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase>,
                        constant_idx,
                    );
                    if is::<
                        TaggedObject,
                        CastTraitsImpl<SharedFunctionInfo>,
                        Object,
                        CastTraitsSharedFunctionInfo,
                        (),
                        false,
                        (),
                        CastTraitsSharedFunctionInfo,
                        (),
                        false,
                        (),
                        (),
                        (),
                        (),
                    >(entry)
                    {
                        let inner_sfi =
                            cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(entry);
                        let id = SharedFunctionInfo::function_literal_id(inner_sfi.arrow(), RELAXED_LOAD);
                        let _cmp = cmp_eq_impl_shared_function_info(
                            make_weak::<SharedFunctionInfo>(inner_sfi),
                            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                                Script::infos(script.arrow().arrow().arrow()).arrow()
                                    as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                                id as u32,
                            ),
                        );
                        rt::check!(_cmp, v8_fatal, c"MakeWeak(inner_sfi) == script->infos()->get(id)");
                        let _cmp =
                            cmp_eq_impl_heap_object(SharedFunctionInfo::script(inner_sfi.arrow()), script.deref());
                        rt::check!(_cmp, v8_fatal, c"inner_sfi->script() == *script");
                    } else if is::<
                        TaggedObject,
                        CastTraitsImpl<ScopeInfo>,
                        Object,
                        CastTraitsScopeInfo,
                        (),
                        false,
                        (),
                        CastTraitsScopeInfo,
                        (),
                        false,
                        (),
                        (),
                        (),
                        (),
                    >(entry)
                    {
                        verify_scope_info(cast::<TaggedObject, Tagged<ScopeInfo>, ScopeInfo, Object>(entry));
                    }
                }
            }
            if SharedFunctionInfo::has_scope_info(sfi.arrow()) {
                SharedFunctionInfo::scope_info(sfi.arrow())
            } else if SharedFunctionInfo::has_outer_scope_info(sfi.arrow()) {
                SharedFunctionInfo::get_outer_scope_info(sfi.arrow())
            } else {
                continue;
            }
        } else {
            cast::<TaggedHeapObject, Tagged<ScopeInfo>, ScopeInfo, HeapObject>(info)
        };
        verify_scope_info(scope_info);
    }
}

impl BackgroundMergeTask {
    /// Alternative step 1: on the main thread, if the caller has already looked up
    /// the script in the Isolate compilation cache, set up the necessary
    /// persistent data for the background merge.
    pub unsafe fn set_up_on_main_thread(this: *mut Self, isolate: *mut Isolate, cached_script: DirectHandle<Script>) {
        if V8_FLAGS.verify_code_merge.to_bool() {
            verify_code_merge(isolate, cached_script);
        }
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::assign_move_unique_ptr(
            &raw mut (*this).persistent_handles,
            &mut rt::scoped(make_unique_isolate::<Isolate, PersistentHandles>(isolate)).0,
        );
        (*this).state = BackgroundMergeTaskState::PendingBackgroundWork;
        (*this).cached_script = MaybeHandle::<Script>::from_handle::<Script>(PersistentHandles::new_handle::<Script>(
            (*this).persistent_handles.arrow(),
            cached_script.deref(),
        ));
    }
}

pub static FORCE_GC_DURING_NEXT_MERGE_FOR_TESTING: rt::Global<bool> = rt::Global::new(false);

impl BackgroundMergeTask {
    pub unsafe fn force_gc_during_next_merge_for_testing() { *FORCE_GC_DURING_NEXT_MERGE_FOR_TESTING.p() = true; }

    /// Step 2: on the background thread, update pointers in the new Script's
    /// object graph to point to corresponding objects from the cached Script where
    /// appropriate. May only be called if has_pending_background_work returned true.
    pub unsafe fn begin_merge_in_background(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        new_script: DirectHandle<Script>,
    ) {
        let local_heap = LocalIsolate::heap_mut(isolate);
        LocalHeap::attach_persistent_handles(
            local_heap,
            unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new_move(
                &raw mut (*this).persistent_handles,
            ),
        );
        rt::object!(handle_scope = LocalHandleScope::construct_from_local_heap(local_heap));
        let old_script = DirectHandle::<Script>::from_handle((*this).cached_script.to_handle_checked());
        rt::scoped!(
            ConstantPoolPointerForwarder,
            forwarder = ConstantPoolPointerForwarder::new(local_heap, old_script)
        );
        let maybe_old_toplevel_sfi = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
            Script::infos(old_script.arrow().arrow().arrow()).arrow()
                as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
            FUNCTION_LITERAL_ID_TOP_LEVEL as u32,
        );
        if maybe_old_toplevel_sfi.base.is_weak_weak() {
            let old_toplevel_sfi = cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(
                maybe_old_toplevel_sfi.base.get_heap_object_assume_weak_weak(),
            );
            (*this).toplevel_sfi_from_cached_script = MaybeHandle::<SharedFunctionInfo>::from_handle::<
                SharedFunctionInfo,
            >(LocalHeap::new_persistent_handle::<
                Tagged<SharedFunctionInfo>,
                SharedFunctionInfo,
            >(local_heap, old_toplevel_sfi));
        }
        // Iterate the SFI lists on both Scripts to set up the forwarding table and
        // follow-up worklists for the main thread.
        let old_script_infos_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            Script::infos(old_script.arrow().arrow().arrow()).arrow() as *const FixedArrayBase,
        ));
        let new_script_infos_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            Script::infos(new_script.arrow().arrow().arrow()).arrow() as *const FixedArrayBase,
        ));
        check_eq_2!(old_script_infos_len, new_script_infos_len, c"old_script_infos_len == new_script_infos_len");
        for i in 0..old_script_infos_len {
            let maybe_new_sfi = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                Script::infos(new_script.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                i,
            );
            // Acquire-load: pairs with the release-store in
            // SharedFunctionInfo::set_script so that a freshly-published SFI's field
            // initialisation is visible before we dereference it below.
            let maybe_old_info = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get_with_acquire_load_tag::<
                TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
            >(
                Script::infos(old_script.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                i,
                ACQUIRE_LOAD,
            );
            // We might have scope infos in the table if it's deserialized from a code
            // cache.
            if maybe_new_sfi.base.is_weak_weak()
                && is::<
                    TaggedHeapObject,
                    CastTraitsImpl<SharedFunctionInfo>,
                    HeapObject,
                    CastTraitsSharedFunctionInfo,
                    (),
                    false,
                    (),
                    CastTraitsSharedFunctionInfo,
                    (),
                    false,
                    (),
                    (),
                    (),
                    (),
                >(maybe_new_sfi.base.get_heap_object_assume_weak_weak())
            {
                let new_sfi = cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(
                    maybe_new_sfi.base.get_heap_object_assume_weak_weak(),
                );
                if maybe_old_info.base.is_weak_weak() {
                    ConstantPoolPointerForwarder::set_has_shared_function_info_to_forward(&raw mut forwarder);
                    // The old script and the new script both have SharedFunctionInfos for
                    // this function literal.
                    let old_sfi = cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(
                        maybe_old_info.base.get_heap_object_assume_weak_weak(),
                    );
                    // Make sure to allocate a persistent handle to the old sfi whether or
                    // not it or the new sfi have bytecode -- this is necessary to keep the
                    // old sfi reference in the old script list alive, so that pointers to
                    // the new sfi are redirected to the old sfi.
                    let old_sfi_handle = LocalHeap::new_persistent_handle::<
                        Tagged<SharedFunctionInfo>,
                        SharedFunctionInfo,
                    >(local_heap, old_sfi);
                    if SharedFunctionInfo::has_bytecode_array(old_sfi.arrow()) {
                        // Reset the old SFI's bytecode age so that it won't likely get
                        // flushed right away. This operation might be racing against
                        // concurrent modification by another thread, but such a race is not
                        // catastrophic.
                        SharedFunctionInfo::set_age(old_sfi.arrow(), 0);
                    } else if SharedFunctionInfo::has_bytecode_array(new_sfi.arrow()) {
                        // Also push the old_sfi to make sure it stays alive / isn't replaced.
                        vector::<NewCompiledDataForCachedSfi, allocator<NewCompiledDataForCachedSfi>>::push_back_move(
                            &raw mut (*this).new_compiled_data_for_cached_sfis,
                            NewCompiledDataForCachedSfi {
                                cached_sfi: old_sfi_handle,
                                new_sfi: LocalHeap::new_persistent_handle::<
                                    Tagged<SharedFunctionInfo>,
                                    SharedFunctionInfo,
                                >(local_heap, new_sfi),
                            },
                        );
                        if SharedFunctionInfo::has_scope_info(old_sfi.arrow()) {
                            SharedFunctionInfo::set_scope_info(
                                new_sfi.arrow(),
                                SharedFunctionInfo::scope_info(old_sfi.arrow()),
                                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                            );
                        } else {
                            let outer_info = SharedFunctionInfo::try_get_outer_scope_info(old_sfi.arrow());
                            if !ScopeInfo::is_empty(outer_info.arrow()) {
                                ScopeInfo::set_outer_scope_info(
                                    SharedFunctionInfo::scope_info(new_sfi.arrow()).arrow(),
                                    outer_info,
                                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                                );
                            }
                        }
                        ConstantPoolPointerForwarder::add_bytecode_array(
                            &raw mut forwarder,
                            SharedFunctionInfo::get_bytecode_array_local_isolate(new_sfi.arrow(), isolate),
                        );
                    }
                } else {
                    // The old script didn't have a SharedFunctionInfo for this function
                    // literal, so it can use the new SharedFunctionInfo.
                    SharedFunctionInfo::set_script(
                        new_sfi.arrow(),
                        old_script.deref().base,
                        RELEASE_STORE,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    VectorSharedFunctionInfoHandle::push_back_move(
                        &raw mut (*this).used_new_sfis,
                        LocalHeap::new_persistent_handle::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
                            local_heap, new_sfi,
                        ),
                    );
                    if SharedFunctionInfo::has_bytecode_array(new_sfi.arrow()) {
                        ConstantPoolPointerForwarder::add_bytecode_array(
                            &raw mut forwarder,
                            SharedFunctionInfo::get_bytecode_array_local_isolate(new_sfi.arrow(), isolate),
                        );
                    }
                }
            } else if maybe_new_sfi.base.is_weak_weak()
                && is::<
                    TaggedHeapObject,
                    CastTraitsImpl<ScopeInfo>,
                    HeapObject,
                    CastTraitsScopeInfo,
                    (),
                    false,
                    (),
                    CastTraitsScopeInfo,
                    (),
                    false,
                    (),
                    (),
                    (),
                    (),
                >(maybe_new_sfi.base.get_heap_object_assume_weak_weak())
            {
                if !maybe_old_info.base.is_weak_weak() {
                    VectorScopeInfo::push_back_move(
                        &raw mut (*this).used_new_scope_infos,
                        LocalHeap::new_persistent_handle::<Tagged<ScopeInfo>, ScopeInfo>(
                            local_heap,
                            cast::<TaggedHeapObject, Tagged<ScopeInfo>, ScopeInfo, HeapObject>(
                                maybe_new_sfi.base.get_heap_object_assume_weak_weak(),
                            ),
                        ),
                    );
                }
            }
            if maybe_old_info.base.is_weak_weak() {
                let mut sfi = <Tagged<SharedFunctionInfo>>::new();
                if try_cast::<
                    TaggedHeapObject,
                    Tagged<SharedFunctionInfo>,
                    SharedFunctionInfo,
                    HeapObject,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    false,
                >(maybe_old_info.base.get_heap_object_assume_weak_weak(), &raw mut sfi)
                {
                    if !SharedFunctionInfo::has_scope_info(sfi.arrow()) {
                        UnorderedSetI32EqualTo::insert(&raw mut (*this).sfis_without_scope_info, &mut (i as i32));
                    }
                }
                ConstantPoolPointerForwarder::record_scope_infos(&raw mut forwarder, maybe_old_info);
                // If the old script has a SFI, point to it from the new script to
                // indicate we've already seen it and we'll reuse it if necessary (if
                // newly compiled bytecode points to it).
                <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
                    Script::infos(new_script.arrow().arrow().arrow()).arrow()
                        as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
                    i,
                    maybe_old_info,
                    DEFAULT_MODE,
                );
            }
        }
        // Since we are walking the script infos weak list both when figuring out
        // which SFIs to merge above, and actually merging them below, make sure that
        // a GC here which clears any dead weak refs or flushes any bytecode doesn't
        // break anything.
        if *FORCE_GC_DURING_NEXT_MERGE_FOR_TESTING.p() {
            // This GC is only synchronous on the main thread at the moment.
            Heap::collect_all_available_garbage(LocalHeap::as_heap(local_heap), GarbageCollectionReason::Testing);
        }
        if ConstantPoolPointerForwarder::has_anything_to_forward(&raw const forwarder) {
            let mut begin = VectorSharedFunctionInfoHandle::begin_mut(&raw mut (*this).used_new_sfis);
            let end = VectorSharedFunctionInfoHandle::end_mut(&raw mut (*this).used_new_sfis);
            while !eq_wrap_iter::<Handle<SharedFunctionInfo>>(begin, end) {
                let new_sfi = DirectHandle::<SharedFunctionInfo>::from_handle(*begin.deref());
                ConstantPoolPointerForwarder::update_scope_info(&raw mut forwarder, new_sfi.deref());
                __wrap_iter::<*mut Handle<SharedFunctionInfo>>::inc(&raw mut begin);
            }
            let mut begin_2 = VectorScopeInfo::begin_mut(&raw mut (*this).used_new_scope_infos);
            let end_2 = VectorScopeInfo::end_mut(&raw mut (*this).used_new_scope_infos);
            while !eq_wrap_iter::<Handle<ScopeInfo>>(begin_2, end_2) {
                let new_scope = DirectHandle::<ScopeInfo>::from_handle(*begin_2.deref());
                ConstantPoolPointerForwarder::update_standalone_scope_info(&raw mut forwarder, new_scope.deref());
                __wrap_iter::<*mut Handle<ScopeInfo>>::inc(&raw mut begin_2);
            }
            for new_compiled_data in rt::each(
                vector::<NewCompiledDataForCachedSfi, allocator<NewCompiledDataForCachedSfi>>::begin_mut(
                    &raw mut (*this).new_compiled_data_for_cached_sfis,
                )
                .__i,
                vector::<NewCompiledDataForCachedSfi, allocator<NewCompiledDataForCachedSfi>>::end_mut(
                    &raw mut (*this).new_compiled_data_for_cached_sfis,
                )
                .__i,
            ) {
                // It's possible that new_compiled_data.cached_sfi had
                // scope_info()->IsEmpty() while an inner function has scope info if the
                // cached_sfi was recreated when an outer function was recompiled. If so,
                // new_compiled_data.new_sfi does not have a reused scope info yet, and
                // we'll have found it when we visited the inner function. Try to pick it
                // up here.
                ConstantPoolPointerForwarder::install_own_scope_info(
                    &raw mut forwarder,
                    (*new_compiled_data).new_sfi.deref(),
                );
            }
            ConstantPoolPointerForwarder::iterate_and_forward_pointers(&raw mut forwarder);
        }
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::assign_move_unique_ptr(
            &raw mut (*this).persistent_handles,
            &mut rt::scoped(LocalHeap::detach_persistent_handles(local_heap)).0,
        );
        (*this).state = BackgroundMergeTaskState::PendingForegroundWork;
    }

    /// Step 3: on the main thread again, complete the merge so that all relevant
    /// objects are reachable from the cached Script. May only be called if
    /// has_pending_foreground_work returned true. Returns the top-level
    /// SharedFunctionInfo that should be used.
    pub unsafe fn complete_merge_in_foreground(
        this: *mut Self,
        isolate: *mut Isolate,
        new_script: DirectHandle<Script>,
    ) -> Handle<SharedFunctionInfo> {
        rt::scoped!(HandleScope, handle_scope = HandleScope::new(isolate));
        let old_script = DirectHandle::<Script>::from_handle((*this).cached_script.to_handle_checked());
        rt::scoped!(
            ConstantPoolPointerForwarder,
            forwarder = ConstantPoolPointerForwarder::new(Isolate::main_thread_local_heap(isolate), old_script)
        );
        // Find infos that didn't exist during the background work, but do now. This
        // means a re-merge is necessary. Potential references to the new script's SFI
        // need to be updated to point to the cached script's SFI instead. The cached
        // script's SFI's outer scope infos need to be used by the new script's outer
        // SFIs.
        let old_script_infos_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            Script::infos(old_script.arrow().arrow().arrow()).arrow() as *const FixedArrayBase,
        ));
        for i in 0..old_script_infos_len {
            let maybe_old_info = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                Script::infos(old_script.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                i,
            );
            let maybe_new_info = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                Script::infos(new_script.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                i,
            );
            if maybe_old_info.base.is_weak_weak() {
                if maybe_new_info.base.ne(maybe_old_info.base)
                    && is::<
                        TaggedHeapObject,
                        CastTraitsImpl<SharedFunctionInfo>,
                        HeapObject,
                        CastTraitsSharedFunctionInfo,
                        (),
                        false,
                        (),
                        CastTraitsSharedFunctionInfo,
                        (),
                        false,
                        (),
                        (),
                        (),
                        (),
                    >(maybe_old_info.base.get_heap_object_assume_weak_weak())
                {
                    ConstantPoolPointerForwarder::set_has_shared_function_info_to_forward(&raw mut forwarder);
                }
                ConstantPoolPointerForwarder::record_scope_infos(&raw mut forwarder, maybe_old_info);
            }
        }
        // If we found anything in the pass before, update the new data that we'll
        // merge in before actually merging it in.
        if ConstantPoolPointerForwarder::has_anything_to_forward(&raw const forwarder) {
            let mut begin = VectorSharedFunctionInfoHandle::begin_mut(&raw mut (*this).used_new_sfis);
            let end = VectorSharedFunctionInfoHandle::end_mut(&raw mut (*this).used_new_sfis);
            while !eq_wrap_iter::<Handle<SharedFunctionInfo>>(begin, end) {
                let new_sfi = DirectHandle::<SharedFunctionInfo>::from_handle(*begin.deref());
                ConstantPoolPointerForwarder::update_scope_info(&raw mut forwarder, new_sfi.deref());
                if SharedFunctionInfo::has_bytecode_array(new_sfi.arrow().arrow().arrow()) {
                    ConstantPoolPointerForwarder::add_bytecode_array(
                        &raw mut forwarder,
                        SharedFunctionInfo::get_bytecode_array_isolate(new_sfi.arrow().arrow().arrow(), isolate),
                    );
                }
                __wrap_iter::<*mut Handle<SharedFunctionInfo>>::inc(&raw mut begin);
            }
            let mut begin_2 = VectorScopeInfo::begin_mut(&raw mut (*this).used_new_scope_infos);
            let end_2 = VectorScopeInfo::end_mut(&raw mut (*this).used_new_scope_infos);
            while !eq_wrap_iter::<Handle<ScopeInfo>>(begin_2, end_2) {
                let new_scope = DirectHandle::<ScopeInfo>::from_handle(*begin_2.deref());
                ConstantPoolPointerForwarder::update_standalone_scope_info(&raw mut forwarder, new_scope.deref());
                __wrap_iter::<*mut Handle<ScopeInfo>>::inc(&raw mut begin_2);
            }
            for new_compiled_data in rt::each(
                vector::<NewCompiledDataForCachedSfi, allocator<NewCompiledDataForCachedSfi>>::begin_mut(
                    &raw mut (*this).new_compiled_data_for_cached_sfis,
                )
                .__i,
                vector::<NewCompiledDataForCachedSfi, allocator<NewCompiledDataForCachedSfi>>::end_mut(
                    &raw mut (*this).new_compiled_data_for_cached_sfis,
                )
                .__i,
            ) {
                // Unconditionally track the new_compiled_data for updating, even if we
                // might not use it because old_sfi is already compiled. It's possible
                // that the old_sfi bytecode is dropped before we decide whether to
                // actually copy it.
                let sfi = (*new_compiled_data).new_sfi.deref();
                ConstantPoolPointerForwarder::update_scope_info(&raw mut forwarder, sfi);
                if SharedFunctionInfo::has_bytecode_array((*new_compiled_data).new_sfi.arrow().arrow()) {
                    ConstantPoolPointerForwarder::add_bytecode_array(
                        &raw mut forwarder,
                        SharedFunctionInfo::get_bytecode_array_isolate(
                            (*new_compiled_data).new_sfi.arrow().arrow(),
                            isolate,
                        ),
                    );
                }
            }
            ConstantPoolPointerForwarder::iterate_and_forward_pointers(&raw mut forwarder);
        }
        let mut compiled_data_it =
            vector::<NewCompiledDataForCachedSfi, allocator<NewCompiledDataForCachedSfi>>::rbegin_mut(
                &raw mut (*this).new_compiled_data_for_cached_sfis,
            );
        // Release the compiled data backwards to make sure that subtrees are always
        // consistent. Infos in the table are ordered by nesting, so this ensures that
        // e.g. by the time we release bytecode, its scope infos and sfis are already
        // in the table as well.
        // This is important because other background merge tasks as well as
        // concurrently running optimizing compile jobs might be looking at what we
        // release here.
        for index in 0..old_script_infos_len {
            let i = (old_script_infos_len - 1).wrapping_sub(index);
            let maybe_old_info = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                Script::infos(old_script.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                i,
            );
            let maybe_new_info = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                Script::infos(new_script.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                i,
            );
            if maybe_new_info.base.eq(maybe_old_info.base) {
                if ne_wrap_iter::<*mut NewCompiledDataForCachedSfi>(
                    compiled_data_it,
                    vector::<NewCompiledDataForCachedSfi, allocator<NewCompiledDataForCachedSfi>>::rend_mut(
                        &raw mut (*this).new_compiled_data_for_cached_sfis,
                    ),
                ) && SharedFunctionInfo::function_literal_id(
                    (*compiled_data_it.arrow()).cached_sfi.arrow().arrow(),
                    RELAXED_LOAD,
                ) >= i as i32
                {
                    let _cmp = cmp_eq_impl_i32_2(
                        SharedFunctionInfo::function_literal_id(
                            (*compiled_data_it.arrow()).cached_sfi.arrow().arrow(),
                            RELAXED_LOAD,
                        ),
                        i,
                    );
                    rt::check!(_cmp, v8_fatal, c"compiled_data_it->cached_sfi->function_literal_id(kRelaxedLoad) == i");
                    let sfi = (*compiled_data_it.arrow()).cached_sfi.deref();
                    if !SharedFunctionInfo::is_compiled(sfi.arrow())
                        && SharedFunctionInfo::is_compiled((*compiled_data_it.arrow()).new_sfi.arrow().arrow())
                    {
                        // Updating existing DebugInfos is not supported, but we don't expect
                        // uncompiled SharedFunctionInfos to contain DebugInfos.
                        // The goal here is to copy every field except script from
                        // new_sfi to cached_sfi. The safest way to do so (including a DCHECK
                        // that no fields were skipped) is to first copy the script from
                        // cached_sfi to new_sfi, and then copy every field using copy_from.
                        SharedFunctionInfo::set_script(
                            (*compiled_data_it.arrow()).new_sfi.arrow().arrow(),
                            SharedFunctionInfo::script_with_acquire_load_tag(sfi.arrow(), ACQUIRE_LOAD),
                            RELEASE_STORE,
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                        SharedFunctionInfo::copy_from(
                            sfi.arrow(),
                            (*compiled_data_it.arrow()).new_sfi.deref(),
                            IsolateForSandbox::new::<Isolate>(isolate),
                        );
                    }
                    reverse_iterator::<__wrap_iter<*mut NewCompiledDataForCachedSfi>>::post_inc(
                        &raw mut compiled_data_it,
                        0,
                    );
                }
            } else if !maybe_old_info.base.is_weak_weak() {
                // Standalone eval ScopeInfos are only recorded for scopes within their
                // owning closure, so if the slot in old_script was cleared, the ScopeInfo
                // itself cannot still be alive in old_script.
                <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value_release_store_tag::<
                    TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
                >(
                    Script::infos(old_script.arrow().arrow().arrow()).arrow()
                        as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
                    i,
                    maybe_new_info,
                    RELEASE_STORE,
                    DEFAULT_MODE,
                );
            }
        }
        let maybe_toplevel_sfi = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
            Script::infos(old_script.arrow().arrow().arrow()).arrow()
                as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
            FUNCTION_LITERAL_ID_TOP_LEVEL as u32,
        );
        check!(maybe_toplevel_sfi.base.is_weak_weak(), c"maybe_toplevel_sfi.IsWeak()");
        let result = handle::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
            cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(
                maybe_toplevel_sfi.base.get_heap_object_assume_weak_weak(),
            ),
            isolate,
        );
        (*this).state = BackgroundMergeTaskState::Done;
        if Isolate::needs_source_positions(isolate) {
            Script::init_line_ends(isolate, old_script);
            SharedFunctionInfo::ensure_source_positions_available(
                isolate,
                DirectHandle::<SharedFunctionInfo>::from_handle(result),
            );
        }
        if V8_FLAGS.verify_code_merge.to_bool() {
            verify_code_merge(isolate, old_script);
        }
        HandleScope::close_and_escape::<SharedFunctionInfo>(&raw mut handle_scope, result)
    }
}

impl BackgroundCompileTask {
    pub unsafe fn finalize_script(
        this: *mut Self,
        isolate: *mut Isolate,
        source: DirectHandle<String>,
        script_details: *const ScriptDetails,
        maybe_cached_script: MaybeDirectHandle<Script>,
    ) -> MaybeHandle<SharedFunctionInfo> {
        let origin_options = (*script_details).origin_options;
        let mut maybe_result = MaybeDirectHandle::<SharedFunctionInfo>::new();
        let mut script = (*this).script;
        // We might not have been able to finalize all jobs on the background
        // thread, so finalize those deferred jobs now.
        if finalize_deferred_unoptimized_compilation_jobs(
            isolate,
            DirectHandle::<Script>::from_handle(script),
            &raw mut (*this).jobs_to_retry_finalization_on_main_thread,
            UnoptimizedCompileState::pending_error_handler_mut(&raw mut (*this).compile_state),
            &raw mut (*this).finalize_unoptimized_compilation_data,
        ) {
            maybe_result = MaybeDirectHandle::<SharedFunctionInfo>::from_maybe_handle((*this).outer_function_sfi);
        }
        let mut cached_script = DirectHandle::<Script>::new();
        if maybe_cached_script.to_handle(&raw mut cached_script) && !maybe_result.is_null() {
            rt::object!(merge = BackgroundMergeTask::construct());
            BackgroundMergeTask::set_up_on_main_thread(merge, isolate, cached_script);
            check!(BackgroundMergeTask::has_pending_background_work(merge), c"merge.HasPendingBackgroundWork()");
            BackgroundMergeTask::begin_merge_in_background(
                merge,
                Isolate::as_local_isolate(isolate),
                DirectHandle::<Script>::from_handle(script),
            );
            check!(BackgroundMergeTask::has_pending_foreground_work(merge), c"merge.HasPendingForegroundWork()");
            let mut result =
                DirectHandle::<SharedFunctionInfo>::from_handle(BackgroundMergeTask::complete_merge_in_foreground(
                    merge,
                    isolate,
                    DirectHandle::<Script>::from_handle(script),
                ));
            maybe_result = MaybeDirectHandle::<SharedFunctionInfo>::from_direct_handle(result);
            script = handle::<Tagged<Script>, Script>(
                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                    result.arrow().arrow().arrow(),
                )),
                isolate,
            );
        } else {
            Script::set_source_isolate(isolate, DirectHandle::<Script>::from_handle(script), source);
            Script::set_origin_options(script.arrow().arrow(), origin_options);
            // The one post-hoc fix-up: Add the script to the script list.
            let mut scripts =
                DirectHandle::<WeakArrayList>::from_handle(Factory::script_list(Isolate::factory(isolate)));
            scripts = WeakArrayList::append(
                isolate,
                scripts,
                MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_handle_script(script)),
                AllocationType::Young,
            );
            Heap::set_root_script_list(
                Isolate::heap_mut(isolate),
                TaggedObject::from_tagged_impl(scripts.deref().base.base),
            );
            // Set the script fields after finalization, to keep this path the same
            // between main-thread and off-thread finalization.
            let mut no_gc = DisallowGarbageCollection::new();
            set_script_fields_from_details(isolate, script.deref(), script_details, &raw mut no_gc);
            // After set_script_fields_from_details, so that a source map URL provided
            // through the API takes precedence. The locations come from the streamed
            // source; the embedder is expected to pass the same source here, but an
            // out-of-bounds location is ignored.
            Parser::set_debug_magic_comment_fields(
                isolate,
                DirectHandle::<Script>::from_handle(script),
                source,
                &raw const (*this).debug_magic_comment_locations,
            );
            if V8_FLAGS.log.to_bool() {
                V8FileLogger::script_details(Isolate::v8_file_logger(isolate), script.deref());
            }
        }
        Self::report_statistics(this, isolate);
        let mut result = DirectHandle::<SharedFunctionInfo>::new();
        if !maybe_result.to_handle(&raw mut result) {
            fail_with_prepared_exception(
                isolate,
                script,
                UnoptimizedCompileState::pending_error_handler_mut(&raw mut (*this).compile_state),
                ClearExceptionFlag::KEEP_EXCEPTION,
            );
            return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
        }
        finalize_unoptimized_script_compilation(
            isolate,
            script,
            &raw const (*this).flags,
            &raw const (*this).compile_state,
            &raw const (*this).finalize_unoptimized_compilation_data,
        );
        MaybeHandle::from_handle::<SharedFunctionInfo>(handle::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
            result.deref(),
            isolate,
        ))
    }

    pub unsafe fn finalize_function(this: *mut Self, isolate: *mut Isolate, flag: ClearExceptionFlag) -> bool {
        let mut maybe_result = MaybeDirectHandle::<SharedFunctionInfo>::new();
        let input_shared_info =
            DirectHandle::<SharedFunctionInfo>::from_handle((*this).input_shared_info.to_handle_checked());
        // We might not have been able to finalize all jobs on the background
        // thread, so finalize those deferred jobs now.
        if finalize_deferred_unoptimized_compilation_jobs(
            isolate,
            DirectHandle::<Script>::from_handle((*this).script),
            &raw mut (*this).jobs_to_retry_finalization_on_main_thread,
            UnoptimizedCompileState::pending_error_handler_mut(&raw mut (*this).compile_state),
            &raw mut (*this).finalize_unoptimized_compilation_data,
        ) {
            maybe_result = MaybeDirectHandle::<SharedFunctionInfo>::from_maybe_handle((*this).outer_function_sfi);
        }
        Self::report_statistics(this, isolate);
        let mut result = DirectHandle::<SharedFunctionInfo>::new();
        if !maybe_result.to_handle(&raw mut result) {
            fail_with_prepared_exception(
                isolate,
                (*this).script,
                UnoptimizedCompileState::pending_error_handler_mut(&raw mut (*this).compile_state),
                flag,
            );
            return false;
        }
        finalize_unoptimized_compilation(
            isolate,
            (*this).script,
            &raw const (*this).flags,
            &raw const (*this).compile_state,
            &raw const (*this).finalize_unoptimized_compilation_data,
        );
        // Move the compiled data from the placeholder SFI back to the real SFI.
        SharedFunctionInfo::copy_from(
            input_shared_info.arrow().arrow().arrow(),
            result.deref(),
            IsolateForSandbox::new::<Isolate>(isolate),
        );
        true
    }

    pub unsafe fn report_statistics(this: *mut Self, isolate: *mut Isolate) {
        // Update use-counts.
        for feature in rt::values(
            <SmallVector<UseCounterFeature, 8>>::begin_mut(&raw mut (*this).use_counts),
            <SmallVector<UseCounterFeature, 8>>::end_mut(&raw mut (*this).use_counts),
        ) {
            Isolate::count_usage(isolate, feature);
        }
    }
}

impl BackgroundDeserializeTask {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        mut cached_data: unique_ptr<CachedData, default_delete<CachedData>>,
    ) {
        let _cached_data = rt::guard(&raw mut cached_data);
        (*this).isolate_for_local_isolate = isolate;
        AlignedCachedData::construct(
            &raw mut (*this).cached_data,
            (*cached_data.arrow()).data,
            (*cached_data.arrow()).length,
        );
        (*this).off_thread_data = OffThreadDeserializeData::new();
        BackgroundMergeTask::construct(&raw mut (*this).background_merge_task);
        (*this).timer = Counters::deserialize_script_on_background(Isolate::counters(isolate));
        (*this).background_time_in_microseconds = 0;
        // If the passed in cached data has ownership of the buffer, move it to the
        // task.
        if matches!((*cached_data.arrow()).buffer_policy, BufferPolicy::BufferOwned)
            && !AlignedCachedData::has_data_ownership(&raw const (*this).cached_data)
        {
            (*cached_data.arrow()).buffer_policy = BufferPolicy::BufferNotOwned;
            AlignedCachedData::acquire_data_ownership(&raw mut (*this).cached_data);
        }
    }
}

rt::forward!(BackgroundDeserializeTask as ConstructWithGlobal<Isolate, CachedData>: construct(this: *mut Self, isolate: *mut Isolate, cached_data: unique_ptr<CachedData, default_delete<CachedData>>) = Self::construct);

impl BackgroundDeserializeTask {
    pub unsafe fn run(this: *mut Self) {
        let _timer = rt::scoped(TimedHistogramScope::new(
            (*this).timer,
            std::ptr::null_mut::<Isolate>(),
            &raw mut (*this).background_time_in_microseconds,
        ));
        rt::scoped!(
            LazyTimedHistogramScope,
            script_type_timer = LazyTimedHistogramScope::new(std::ptr::null_mut::<isize>())
        );
        rt::object!(
            isolate = LocalIsolate::construct(
                (*this).isolate_for_local_isolate,
                ThreadKind::Background,
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::new(isolate));
        rt::object!(handle_scope = LocalHandleScope::construct(isolate));
        CodeSerializer::start_deserialize_off_thread(
            isolate,
            &raw mut (*this).cached_data,
            &raw mut (*this).off_thread_data,
        );
        if OffThreadDeserializeData::has_result(&raw const (*this).off_thread_data) {
            let script = OffThreadDeserializeData::get_only_script(
                &raw mut (*this).off_thread_data,
                LocalIsolate::heap_mut(isolate),
            )
            .deref();
            LazyTimedHistogramScope::set_histogram(
                &raw mut script_type_timer,
                if Script::origin_options(script.arrow()).is_module() {
                    Counters::deserialize_script_on_background_module(Isolate::counters(
                        (*this).isolate_for_local_isolate,
                    ))
                } else {
                    Counters::deserialize_script_on_background_classic(Isolate::counters(
                        (*this).isolate_for_local_isolate,
                    ))
                },
            );
            FlagValues::ENABLE_SLOW_ASSERTS.to_bool();
        }
    }

    /// Checks the Isolate compilation cache to see whether it will be necessary to
    /// merge the newly deserialized objects into an existing Script. This can
    /// change the value of should_merge_with_existing_script, and embedders should
    /// check the latter after calling this. May only be called on a thread where
    /// the Isolate is currently entered.
    pub unsafe fn source_text_available(
        this: *mut Self,
        isolate: *mut Isolate,
        source_text: Handle<String>,
        script_details: *const ScriptDetails,
    ) {
        if !CodeSerializer::notify_source_text_available(
            isolate,
            &raw mut (*this).off_thread_data,
            &raw const (*this).cached_data,
            DirectHandle::<String>::from_handle(source_text),
            script_details,
        ) {
            return;
        }
        let language_mode = construct_language_mode(V8_FLAGS.use_strict.to_bool());
        BackgroundMergeTask::set_up_on_main_thread_string(
            &raw mut (*this).background_merge_task,
            isolate,
            source_text,
            script_details,
            language_mode,
        );
    }

    /// Returns whether the embedder should call merge_with_existing_script. This
    /// function may be called from any thread, any number of times, but its return
    /// value is only meaningful after source_text_available has completed.
    pub unsafe fn should_merge_with_existing_script(this: *const Self) -> bool {
        BackgroundMergeTask::has_pending_background_work(&raw const (*this).background_merge_task)
            && OffThreadDeserializeData::has_result(&raw const (*this).off_thread_data)
    }

    /// Partially merges newly deserialized objects into an existing Script with
    /// the same source, as provided by source_text_available, and generates a list
    /// of follow-up work for the main thread. May be called from any thread, only
    /// once.
    pub unsafe fn merge_with_existing_script(this: *mut Self) {
        rt::object!(
            isolate = LocalIsolate::construct(
                (*this).isolate_for_local_isolate,
                ThreadKind::Background,
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::new(isolate));
        rt::object!(handle_scope = LocalHandleScope::construct_from_local_heap(LocalIsolate::heap_mut(isolate)));
        BackgroundMergeTask::begin_merge_in_background(
            &raw mut (*this).background_merge_task,
            isolate,
            OffThreadDeserializeData::get_only_script(
                &raw mut (*this).off_thread_data,
                LocalIsolate::heap_mut(isolate),
            ),
        );
    }

    pub unsafe fn finish(
        this: *mut Self,
        isolate: *mut Isolate,
        source: DirectHandle<String>,
        script_details: *const ScriptDetails,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        CodeSerializer::finish_off_thread_deserialize(
            isolate,
            &raw mut (*this).off_thread_data,
            &raw mut (*this).cached_data,
            source,
            script_details,
            &raw mut (*this).background_merge_task,
        )
    }
}

impl Compiler {
    // ----------------------------------------------------------------------------
    // Implementation of Compiler

    /// Collect source positions for a function that has already been compiled to
    /// bytecode, but for which source positions were not collected (e.g. because
    /// they were not immediately needed).
    pub unsafe fn collect_source_positions(
        isolate: *mut Isolate,
        shared_info: DirectHandle<SharedFunctionInfo>,
    ) -> bool {
        // Source position collection should be context independent.
        rt::object!(null_context_scope = NullContextScope::construct(isolate));
        // Collecting source positions requires allocating a new source position
        // table.
        let bytecode = handle::<Tagged<BytecodeArray>, BytecodeArray>(
            SharedFunctionInfo::get_bytecode_array_isolate(shared_info.arrow().arrow().arrow(), isolate),
            isolate,
        );
        // TODO(v8:8510): Push the CLEAR_EXCEPTION flag or something like it down into
        // the parser so it aborts without setting an exception, which then
        // gets thrown. This would avoid the situation where potentially we'd reparse
        // several times (running out of stack each time) before hitting this limit.
        if get_current_stack_position() < StackGuard::real_climit(Isolate::stack_guard(isolate)) {
            // Stack is already exhausted.
            return false;
        }
        // Unfinalized scripts don't yet have the proper source string attached and
        // thus can't be reparsed.
        if Script::is_maybe_unfinalized(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                shared_info.arrow().arrow().arrow(),
            ))
            .arrow(),
            isolate,
        ) {
            return false;
        }
        let _state = rt::scoped(VMState::<{ StateTag::BYTECODE_COMPILER as u16 }>::new(isolate));
        rt::object!(postpone = PostponeInterruptsScope::construct(isolate, StackGuard::ALL_INTERRUPTS));
        rt::object!(
            timer = NestedTimedHistogramScope::construct(
                Counters::collect_source_positions(Isolate::counters(isolate)),
                std::ptr::null_mut::<Isolate>()
            )
        );
        // Set up parse info.
        let mut flags = UnoptimizedCompileFlags::for_function_compile(isolate, shared_info.deref());
        UnoptimizedCompileFlags::set_collect_source_positions(&raw mut flags, true);
        UnoptimizedCompileFlags::set_is_reparse(&raw mut flags, true);
        // Prevent parallel tasks from being spawned by this job.
        UnoptimizedCompileFlags::set_post_parallel_compile_tasks_for_eager_toplevel(&raw mut flags, false);
        UnoptimizedCompileFlags::set_post_parallel_compile_tasks_for_lazy(&raw mut flags, false);
        rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
        rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
        rt::object!(parse_info = ParseInfo::construct(isolate, flags, &raw mut compile_state, reusable_state));
        // Parse and update ParseInfo with the results. Don't update parsing
        // statistics since we've already parsed the code before.
        if !parse_any(parse_info, shared_info, isolate, ReportStatisticsMode::new(false)) {
            // Parsing failed probably as a result of stack exhaustion.
            return fail_and_clear_exception(isolate);
        }
        // Character stream shouldn't be used again.
        ParseInfo::reset_character_stream(parse_info);
        // Generate the unoptimized bytecode.
        // TODO(v8:8510): Consider forcing preparsing of inner functions to avoid
        // wasting time fully parsing them when they won't ever be used.
        rt::scoped!(unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>, job = unique_ptr::<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>::new());
        unique_ptr::<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>::assign_move::<(), (), ()>(
            &raw mut job,
            &mut rt::scoped(Interpreter::new_source_position_collection_job(
                parse_info,
                ParseInfo::literal(parse_info),
                bytecode,
                Isolate::allocator(isolate),
                Isolate::main_thread_local_isolate(isolate),
            ))
            .0,
        );
        if !job.to_bool()
            || !matches!(UnoptimizedCompilationJob::execute_job(job.arrow()), CompilationJobStatus::SUCCEEDED)
            || !matches!(
                UnoptimizedCompilationJob::finalize_job(job.arrow(), shared_info, isolate),
                CompilationJobStatus::SUCCEEDED
            )
        {
            // Recompiling failed probably as a result of stack exhaustion.
            return fail_and_clear_exception(isolate);
        }
        // If debugging, make sure that instrumented bytecode has the source position
        // table set on it as well.
        let mut debug_info = SharedFunctionInfo::try_get_debug_info(shared_info.arrow().arrow().arrow(), isolate);
        if debug_info.to_bool() {
            if DebugInfo::has_instrumented_bytecode_array(
                (*optional::<Tagged<DebugInfo>>::value_mut(&raw mut debug_info)).arrow(),
            ) {
                let source_position_table = BytecodeArray::source_position_table(
                    UnoptimizedCompilationInfo::bytecode_array(UnoptimizedCompilationJob::compilation_info(
                        job.arrow(),
                    ))
                    .arrow()
                    .arrow(),
                );
                BytecodeArray::set_source_position_table(
                    DebugInfo::debug_bytecode_array_with_isolate(
                        (*optional::<Tagged<DebugInfo>>::value_mut(&raw mut debug_info)).arrow(),
                        isolate,
                    )
                    .arrow(),
                    source_position_table,
                    RELEASE_STORE,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        true
    }

    // ===========================================================================
    // The following family of methods ensures a given function is compiled. The
    // general contract is that failures will be reported by returning {false},
    // whereas successful compilation ensures the {is_compiled} predicate on the
    // given function holds (except for live-edit, which compiles the world).

    pub unsafe fn compile_shared_function_info(
        isolate: *mut Isolate,
        shared_info: Handle<SharedFunctionInfo>,
        flag: ClearExceptionFlag,
        is_compiled_scope: *mut shared_function_info::IsCompiledScope,
        create_source_positions_flag: CreateSourcePositions,
    ) -> bool {
        // We should never reach here if the function is already compiled.
        let _state = rt::scoped(VMState::<{ StateTag::BYTECODE_COMPILER as u16 }>::new(isolate));
        rt::object!(postpone = PostponeInterruptsScope::construct(isolate, StackGuard::ALL_INTERRUPTS));
        let _compile_timer = rt::scoped(TimerEventScope::<TimerEventCompileCode>::new(isolate));
        let _timer = rt::scoped(AggregatedHistogramTimerScope::new(Counters::compile_lazy(Isolate::counters(isolate))));
        let script = Handle::<Script>::with_object(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                shared_info.arrow().arrow(),
            )),
            isolate,
        );
        // Set up parse info.
        let mut flags = UnoptimizedCompileFlags::for_function_compile(isolate, shared_info.deref());
        if *CreateSourcePositions::to_bool(&raw const create_source_positions_flag) {
            UnoptimizedCompileFlags::set_collect_source_positions(&raw mut flags, true);
        }
        rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
        rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
        rt::object!(parse_info = ParseInfo::construct(isolate, flags, &raw mut compile_state, reusable_state));
        // Check if the compiler dispatcher has shared_info enqueued for compile.
        let dispatcher = Isolate::lazy_compile_dispatcher(isolate);
        if !dispatcher.is_null()
            && LazyCompileDispatcher::is_enqueued(
                dispatcher,
                DirectHandle::<SharedFunctionInfo>::from_handle(shared_info),
            )
        {
            if !LazyCompileDispatcher::finish_now(
                dispatcher,
                DirectHandle::<SharedFunctionInfo>::from_handle(shared_info),
            ) {
                return fail_with_exception(isolate, script, parse_info, flag);
            }
            shared_function_info::IsCompiledScope::assign_move(
                is_compiled_scope,
                &mut SharedFunctionInfo::is_compiled_scope_isolate(shared_info.arrow().arrow(), isolate),
            );
            return true;
        }
        if SharedFunctionInfo::has_uncompiled_data_with_preparse_data(
            shared_info.arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(isolate),
        ) {
            ParseInfo::set_consumed_preparse_data(
                parse_info,
                ConsumedPreparseData::for_(
                    isolate,
                    handle::<Tagged<PreparseData>, PreparseData>(
                        UncompiledDataWithPreparseData::preparse_data(
                            SharedFunctionInfo::uncompiled_data_with_preparse_data(
                                shared_info.arrow().arrow(),
                                IsolateForSandbox::new::<Isolate>(isolate),
                            )
                            .arrow(),
                        ),
                        isolate,
                    ),
                ),
            );
        }
        // Parse and update ParseInfo with the results.
        if !parse_any(
            parse_info,
            DirectHandle::<SharedFunctionInfo>::from_handle(shared_info),
            isolate,
            ReportStatisticsMode::new(true),
        ) {
            return fail_with_exception(isolate, script, parse_info, flag);
        }
        FunctionLiteral::set_shared_function_info(ParseInfo::literal(parse_info), shared_info);
        // Generate the unoptimized bytecode.
        rt::scoped!(
            FinalizeUnoptimizedCompilationDataList,
            finalize_unoptimized_compilation_data_list = FinalizeUnoptimizedCompilationDataList::new()
        );
        if !iteratively_execute_and_finalize_unoptimized_compilation_jobs::<Isolate>(
            isolate,
            script,
            parse_info,
            Isolate::allocator(isolate),
            is_compiled_scope,
            &raw mut finalize_unoptimized_compilation_data_list,
            std::ptr::null_mut::<DeferredFinalizationJobDataList>(),
        ) {
            return fail_with_exception(isolate, script, parse_info, flag);
        }
        finalize_unoptimized_compilation(
            isolate,
            script,
            &raw const flags,
            &raw const compile_state,
            &raw const finalize_unoptimized_compilation_data_list,
        );
        if V8_FLAGS.always_sparkplug.to_bool() {
            compile_all_with_baseline(isolate, &raw const finalize_unoptimized_compilation_data_list);
        }
        if Script::produce_compile_hints(script.arrow().arrow()) {
            // Log lazy function compilation.
            let mut list: DirectHandle<ArrayList> =
                if is_undefined(Script::compiled_lazy_function_positions(script.arrow().arrow()).base) {
                    let initial_lazy_function_position_list_size: u32 = 100;
                    ArrayList::make_isolate(isolate, initial_lazy_function_position_list_size, AllocationType::Young)
                } else {
                    direct_handle_tagged::<Tagged<ArrayList>, ArrayList>(
                        cast::<
                            TaggedUnion<Union<ArrayList, Undefined>>,
                            Tagged<ArrayList>,
                            ArrayList,
                            Union<ArrayList, Undefined>,
                        >(Script::compiled_lazy_function_positions(script.arrow().arrow())),
                        isolate,
                    )
                };
            list = ArrayList::add(
                isolate,
                list,
                Smi::from_int(SharedFunctionInfo::start_position(shared_info.arrow().arrow())),
                AllocationType::Young,
            );
            Script::set_compiled_lazy_function_positions(
                script.arrow().arrow(),
                <TaggedUnion<Union<ArrayList, Undefined>>>::from_tagged::<ArrayList>(list.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        true
    }

    pub unsafe fn compile(
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
        flag: ClearExceptionFlag,
        is_compiled_scope: *mut shared_function_info::IsCompiledScope,
    ) -> bool {
        // We should never reach here if the function is already compiled or
        // optimized.
        // Reset the JSFunction if we are recompiling due to the bytecode having been
        // flushed.
        JSFunction::reset_if_code_flushed(
            function.arrow().arrow().arrow(),
            isolate,
            &mut rt::scoped(OptionalFnFunction_4::from_nullopt_t(NULLOPT)).0,
        );
        let shared_info =
            Handle::<SharedFunctionInfo>::with_object(JSFunction::shared(function.arrow().arrow().arrow()), isolate);
        // Ensure shared function info is compiled.
        shared_function_info::IsCompiledScope::assign_move(
            is_compiled_scope,
            &mut SharedFunctionInfo::is_compiled_scope_isolate(shared_info.arrow().arrow(), isolate),
        );
        if !(*is_compiled_scope).is_compiled()
            && !Self::compile_shared_function_info(
                isolate,
                shared_info,
                flag,
                is_compiled_scope,
                CreateSourcePositions::new(false),
            )
        {
            return false;
        }
        let code = DirectHandle::<Code>::with_object(
            SharedFunctionInfo::get_code(shared_info.arrow().arrow(), isolate),
            isolate,
        );
        // Initialize the feedback cell for this JSFunction and reset the interrupt
        // budget for feedback vector allocation even if there is a closure feedback
        // cell array. We are re-compiling when we have a closure feedback cell array
        // which means we are compiling after a bytecode flush.
        // TODO(verwaest/mythria): Investigate if allocating feedback vector
        // immediately after a flush would be better.
        JSFunction::initialize_feedback_cell(isolate, function, is_compiled_scope, true);
        JSFunction::reset_tiering_requests(function.arrow().arrow().arrow(), isolate);
        JSFunction::update_code(
            function.arrow().arrow().arrow(),
            isolate,
            code.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Install a feedback vector if necessary.
        if matches!(Code::kind(code.arrow().arrow().arrow()), CodeKind::BASELINE) {
            JSFunction::ensure_feedback_vector(isolate, function, is_compiled_scope);
        }
        // Check postconditions on success.
        true
    }

    pub unsafe fn compile_shared_with_baseline(
        isolate: *mut Isolate,
        shared: Handle<SharedFunctionInfo>,
        flag: ClearExceptionFlag,
        is_compiled_scope: *mut shared_function_info::IsCompiledScope,
    ) -> bool {
        // We shouldn't be passing uncompiled functions into this function.
        // Early return for already baseline-compiled functions.
        if SharedFunctionInfo::has_baseline_code(shared.arrow().arrow()) {
            return true;
        }
        // Check if we actually can compile with baseline.
        if !can_compile_with_baseline(isolate, shared.deref()) {
            return false;
        }
        let check = StackLimitCheck::new(isolate);
        if StackLimitCheck::js_has_overflowed(&raw const check, (STACK_SPACE_REQUIRED_FOR_COMPILATION * KB) as usize) {
            if matches!(flag, ClearExceptionFlag::KEEP_EXCEPTION) {
                Isolate::stack_overflow(isolate);
            }
            return false;
        }
        CompilerTracer::trace_start_baseline_compile(isolate, DirectHandle::<SharedFunctionInfo>::from_handle(shared));
        let mut code = DirectHandle::<Code>::new();
        let mut time_taken = TimeDelta::new();
        {
            let _timer = rt::scoped(ScopedTimer::new(
                if V8_FLAGS.trace_baseline.to_bool() || V8_FLAGS.log_function_events.to_bool() {
                    &raw mut time_taken
                } else {
                    std::ptr::null_mut::<TimeDelta>()
                },
            ));
            if !generate_baseline_code(isolate, shared).to_handle(&raw mut code) {
                // TODO(leszeks): This can only fail because of an OOM. Do we want to
                // report these somehow, or silently ignore them?
                return false;
            }
            SharedFunctionInfo::set_baseline_code(
                shared.arrow().arrow(),
                code.deref(),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            SharedFunctionInfo::set_age(shared.arrow().arrow(), 0);
        }
        let time_taken_ms = TimeDelta::in_milliseconds_f(&raw const time_taken);
        CompilerTracer::trace_finish_baseline_compile(
            isolate,
            DirectHandle::<SharedFunctionInfo>::from_handle(shared),
            time_taken_ms,
        );
        if is_script_heap_object(SharedFunctionInfo::script(shared.arrow().arrow())) {
            Self::log_function_compilation(
                isolate,
                CodeTag::Function,
                direct_handle_tagged::<Tagged<Script>, Script>(
                    cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                        shared.arrow().arrow(),
                    )),
                    isolate,
                ),
                DirectHandle::<SharedFunctionInfo>::from_handle(shared),
                DirectHandle::<FeedbackVector>::new(),
                cast::<DirectHandle<Code>, DirectHandle<AbstractCode>, AbstractCode, Code>(code),
                CodeKind::BASELINE,
                time_taken_ms,
            );
        }
        true
    }

    pub unsafe fn compile_baseline(
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
        flag: ClearExceptionFlag,
        is_compiled_scope: *mut shared_function_info::IsCompiledScope,
    ) -> bool {
        let shared =
            Handle::<SharedFunctionInfo>::with_object(JSFunction::shared(function.arrow().arrow().arrow()), isolate);
        if !Self::compile_shared_with_baseline(isolate, shared, flag, is_compiled_scope) {
            return false;
        }
        // Baseline code needs a feedback vector.
        JSFunction::ensure_feedback_vector(isolate, function, is_compiled_scope);
        let baseline_code = SharedFunctionInfo::baseline_code(shared.arrow().arrow(), ACQUIRE_LOAD);
        JSFunction::update_code_keep_tiering_requests(
            function.arrow().arrow().arrow(),
            isolate,
            baseline_code,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        true
    }

    pub unsafe fn compile_toplevel(
        parse_info: *mut ParseInfo,
        script: Handle<Script>,
        isolate: *mut Isolate,
        is_compiled_scope: *mut shared_function_info::IsCompiledScope,
    ) -> MaybeHandle<SharedFunctionInfo> {
        compile_toplevel(
            parse_info,
            script,
            MaybeDirectHandle::<ScopeInfo>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            isolate,
            is_compiled_scope,
        )
    }

    /// Finalize and install code from previously run background compile task.
    pub unsafe fn finalize_background_compile_task(
        task: *mut BackgroundCompileTask,
        isolate: *mut Isolate,
        flag: ClearExceptionFlag,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new(isolate));
        if !BackgroundCompileTask::finalize_function(task, isolate, flag) {
            return false;
        }
        true
    }

    pub unsafe fn compile_optimized(
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
        mode: ConcurrencyMode,
        code_kind: CodeKind,
    ) {
        JSFunction::trace_optimization_status(
            function.arrow().arrow().arrow(),
            c"^%s".as_ptr(),
            rt::va!(code_kind_to_string(code_kind)),
        );
        if V8_FLAGS.stress_concurrent_inlining.to_bool()
            && Isolate::concurrent_recompilation_enabled(isolate)
            && is_synchronous(mode)
            && Isolate::node_observer(isolate).is_null()
        {
            spawn_duplicate_concurrent_job_for_stress_testing(isolate, function, mode, code_kind);
        }
        let mut code = DirectHandle::<Code>::new();
        if !get_or_compile_optimized(
            isolate,
            function,
            mode,
            code_kind,
            BytecodeOffset::none(),
            CompileResultBehavior::Default,
        )
        .to_handle_direct_handle(&raw mut code)
        {
            // We can get here from compile_lazy when we have requested optimized code
            // which isn't yet ready. Without Leaptiering, we'll already have set the
            // function's code to the bytecode/baseline code on the SFI. However, in the
            // leaptiering case, we potentially need to do this now.
            if !JSFunction::is_compiled(function.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate)) {
                JSFunction::update_code_keep_tiering_requests(
                    function.arrow().arrow().arrow(),
                    isolate,
                    SharedFunctionInfo::get_code(JSFunction::shared(function.arrow().arrow().arrow()).arrow(), isolate),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
    }

    // ===========================================================================
    // The following family of methods instantiates new functions for scripts or
    // function literals. The decision whether those functions will be compiled,
    // is left to the discretion of the compiler.
    //
    // Please note this interface returns shared function infos.  This means you
    // need to call Factory::NewFunctionFromSharedFunctionInfo before you have a
    // real function with a context.

    /// Create a (bound) function for a String source within a context for eval.
    pub unsafe fn get_function_from_eval(
        isolate: *mut Isolate,
        source: DirectHandle<String>,
        mut outer_info: DirectHandle<SharedFunctionInfo>,
        context: DirectHandle<Context>,
        language_mode: LanguageMode,
        restriction: ParseRestriction,
        parameters_end_pos: i32,
        mut eval_position: i32,
        parsing_while_debugging: ParsingWhileDebugging,
        private_name_lookup_skips_outer_class: bool,
    ) -> MaybeDirectHandle<JSFunction> {
        // The cache lookup key needs to be aware of the separation between the
        // parameters and the body to prevent this valid invocation:
        //   Function("", "function anonymous(\n/**/) {\n}");
        // from adding an entry that falsely approves this invalid invocation:
        //   Function("\n/**/) {\nfunction anonymous(", "}");
        // The actual eval_position for indirect eval and create_dynamic_function
        // is unused (just 0), which means it's an available field to use to indicate
        // this separation. But to make sure we're not causing other false hits, we
        // negate the scope position.
        let mut eval_cache_position = eval_position;
        if matches!(restriction, ParseRestriction::ONLY_SINGLE_FUNCTION_LITERAL)
            && parameters_end_pos != NO_SOURCE_POSITION
        {
            // use the parameters_end_pos as the eval_position in the eval cache.
            eval_cache_position = parameters_end_pos.wrapping_neg();
        }
        let mut compilation_kind = CompilationKind::Host;
        let mut allow_eval_cache = true;
        if eval_position == NO_SOURCE_POSITION {
            compilation_kind = if matches!(restriction, ParseRestriction::ONLY_SINGLE_FUNCTION_LITERAL) {
                CompilationKind::FunctionConstructor
            } else {
                CompilationKind::IndirectEval
            };
            // If the position is missing, attempt to get the code offset by
            // walking the stack. Do not translate the code offset into source
            // position, but store it as negative value for lazy translation.
            rt::local!(it = DebuggableStackFrameIterator::construct(isolate));
            if !DebuggableStackFrameIterator::done(it) && DebuggableStackFrameIterator::is_javascript(it) {
                rt::object!(FrameSummary, summary = DebuggableStackFrameIterator::get_top_valid_frame(it));
                outer_info = direct_handle_tagged::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
                    JSFunction::shared(
                        JavaScriptFrameSummary::function(FrameSummary::as_java_script(summary)).arrow().arrow(),
                    ),
                    isolate,
                );
                eval_position = FrameSummary::code_offset(summary).wrapping_neg();
            } else {
                eval_position = 0;
                allow_eval_cache = false;
            }
        } else {
            compilation_kind = CompilationKind::DirectEval;
        }
        let compilation_cache = Isolate::compilation_cache(isolate);
        let mut eval_result = InfoCellPair::new();
        if allow_eval_cache {
            eval_result = CompilationCache::lookup_eval(
                compilation_cache,
                source,
                outer_info,
                context,
                language_mode,
                eval_cache_position,
            );
        }
        if InfoCellPair::has_js_function(&raw const eval_result) {
            let mut result = direct_handle_tagged::<Tagged<JSFunction>, JSFunction>(
                InfoCellPair::js_function(&raw const eval_result),
                isolate,
            );
            let _cmp = cmp_eq_impl_tagged::<ScopeInfo, ScopeInfo>(
                Context::scope_info(JSFunction::context(result.arrow().arrow().arrow()).arrow()),
                Context::scope_info(context.arrow().arrow().arrow()),
            );
            rt::check!(_cmp, v8_fatal, c"result->context()->scope_info() == context->scope_info()");
            let feedback_cell = JSFunction::raw_feedback_cell(result.arrow().arrow().arrow());
            let cell_transition = FeedbackCell::increment_closure_count(feedback_cell.arrow(), isolate);
            if matches!(cell_transition, ClosureCountTransition::OneToMany)
                && Code::is_context_specialized(
                    JSFunction::code(result.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate))
                        .arrow(),
                )
            {
                JSFunction::update_code(
                    result.arrow().arrow().arrow(),
                    isolate,
                    Builtins::code_handle(Isolate::builtins(isolate), builtin::CompileLazy).deref(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            JSFunction::set_context_release_store_tag(
                result.arrow().arrow().arrow(),
                context.deref(),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return MaybeDirectHandle::from_direct_handle(result);
        }
        let mut shared_info = DirectHandle::<SharedFunctionInfo>::new();
        let mut is_compiled_scope = shared_function_info::IsCompiledScope::new();
        let script: Handle<Script>;
        if InfoCellPair::has_shared(&raw const eval_result) {
            // Make sure that the scope_info of the context we're eval-ing in matches
            // the scope_info we compiled the code for.
            check_implies!(!is_native_context_heap_object(context.deref().base), SharedFunctionInfo::get_outer_scope_info(InfoCellPair::shared(&raw const eval_result).arrow()).base.base.eq(Context::scope_info(context.arrow().arrow().arrow()).base.base), c"!IsNativeContext(*context) implies eval_result.shared()->GetOuterScopeInfo() == context->scope_info()");
            shared_info =
                DirectHandle::<SharedFunctionInfo>::with_object(InfoCellPair::shared(&raw const eval_result), isolate);
            script = Handle::<Script>::with_object(
                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                    shared_info.arrow().arrow().arrow(),
                )),
                isolate,
            );
            is_compiled_scope =
                SharedFunctionInfo::is_compiled_scope_isolate(shared_info.arrow().arrow().arrow(), isolate);
        } else {
            let mut flags = UnoptimizedCompileFlags::for_toplevel_compile(
                isolate,
                true,
                language_mode,
                REPLMode::No,
                ScriptType::Classic,
                V8_FLAGS.lazy_eval.to_bool(),
            );
            UnoptimizedCompileFlags::set_is_eval(&raw mut flags, true);
            UnoptimizedCompileFlags::set_parsing_while_debugging(&raw mut flags, parsing_while_debugging);
            UnoptimizedCompileFlags::set_private_name_lookup_skips_outer_class(
                &raw mut flags,
                private_name_lookup_skips_outer_class,
            );
            UnoptimizedCompileFlags::set_parse_restriction(&raw mut flags, restriction);
            rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
            rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
            rt::object!(parse_info = ParseInfo::construct(isolate, flags, &raw mut compile_state, reusable_state));
            ParseInfo::set_parameters_end_pos(parse_info, parameters_end_pos);
            let mut maybe_outer_scope_info = MaybeDirectHandle::<ScopeInfo>::new();
            if !is_native_context_heap_object(context.deref().base) {
                maybe_outer_scope_info = MaybeDirectHandle::<ScopeInfo>::from_direct_handle(direct_handle_tagged::<
                    Tagged<ScopeInfo>,
                    ScopeInfo,
                >(
                    Context::scope_info(context.arrow().arrow().arrow()),
                    isolate,
                ));
            }
            script = ParseInfo::create_script::<Isolate, Factory>(
                parse_info,
                isolate,
                source,
                MaybeDirectHandle::<FixedArray>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                origin_options_for_eval(
                    TaggedObject::from_tagged_impl(SharedFunctionInfo::script(outer_info.arrow().arrow().arrow()).base),
                    parsing_while_debugging,
                ),
                NativesFlag::NOT_NATIVES_CODE,
            );
            Script::set_outer_language_mode(script.arrow().arrow(), language_mode);
            Script::set_compilation_kind(script.arrow().arrow(), compilation_kind);
            Script::set_eval_from_shared(
                script.arrow().arrow(),
                outer_info.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            Script::set_eval_from_position(script.arrow().arrow(), eval_position);
            if !maybe_outer_scope_info.is_null() {
                Script::set_eval_from_scope_info(
                    script.arrow().arrow(),
                    TaggedObject::from_tagged_impl(maybe_outer_scope_info.to_handle_checked().deref().base.base),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            if !compile_toplevel(parse_info, script, maybe_outer_scope_info, isolate, &raw mut is_compiled_scope)
                .to_handle_direct_handle(&raw mut shared_info)
            {
                return MaybeDirectHandle::new();
            }
            if !ParseInfo::allow_eval_cache(parse_info) {
                allow_eval_cache = false;
            }
        }
        // If caller is strict mode, the result must be in strict mode as well.
        let result: DirectHandle<JSFunction>;
        if InfoCellPair::has_shared(&raw const eval_result) {
            {
                rt::local!(t = JSFunctionBuilder::construct(isolate, shared_info, context));
                result = DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(
                    JSFunctionBuilder::set_allocation_type(t, AllocationType::Young),
                ));
            }
            // TODO(mythria): I don't think we need this here. post_instantiation
            // already initializes feedback cell.
            JSFunction::initialize_feedback_cell(isolate, result, &raw mut is_compiled_scope, true);
            if allow_eval_cache {
                // Make sure to cache this result.
                DirectHandle::<FeedbackCell>::with_object(
                    JSFunction::raw_feedback_cell(result.arrow().arrow().arrow()),
                    isolate,
                );
                CompilationCache::update_eval(
                    compilation_cache,
                    source,
                    outer_info,
                    result,
                    language_mode,
                    eval_cache_position,
                );
            }
        } else {
            {
                rt::local!(t = JSFunctionBuilder::construct(isolate, shared_info, context));
                result = DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(
                    JSFunctionBuilder::set_allocation_type(t, AllocationType::Young),
                ));
            }
            // TODO(mythria): I don't think we need this here. post_instantiation
            // already initializes feedback cell.
            JSFunction::initialize_feedback_cell(isolate, result, &raw mut is_compiled_scope, true);
            if allow_eval_cache {
                CompilationCache::put_eval(compilation_cache, source, outer_info, result, eval_cache_position);
            }
            if Isolate::dynamic_script_callback(isolate).is_some()
                && !SharedFunctionInfo::is_user_java_script(Script::eval_from_shared(script.arrow().arrow()).arrow())
            {
                let _state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new(isolate));
                let native_context = DirectHandle::<NativeContext>::with_object(
                    Context::native_context(context.arrow().arrow().arrow()),
                    isolate,
                );
                rt::known(Isolate::dynamic_script_callback(isolate))(
                    rt::same_bytes(Utils::to_local_native_context(native_context)),
                    Script::id(script.arrow().arrow()),
                );
            }
        }
        check!(is_compiled_scope.is_compiled(), c"is_compiled_scope.is_compiled()");
        MaybeDirectHandle::from_direct_handle(result)
    }
}

/// Check whether embedder allows code generation in this context.
/// (via v8::Isolate::set_modify_code_generation_from_strings_callback)
pub unsafe fn modify_code_generation_from_strings(
    isolate: *mut Isolate,
    context: DirectHandle<NativeContext>,
    source: *mut Handle<Object>,
    is_code_like: bool,
) -> bool {
    // Callback set. Run it, and use the return value as source, or block
    // execution if it's not set.
    let _state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new(isolate));
    let mut result: ModifyCodeGenerationFromStringsResult = rt::known(Isolate::modify_code_gen_callback(isolate))(
        rt::same_bytes(Utils::to_local_native_context(context)),
        rt::same_bytes(Utils::to_local::<Object, Value>(*source)),
        is_code_like,
    );
    if result.codegen_allowed && !result.modified_source.is_empty() {
        // Use the new source (which might be the same as the old source).
        *source =
            Handle::<Object>::from_handle::<String>(Utils::open_handle_ptr(Local::<v8_primitive::String>::deref(
                &MaybeLocal::<v8_primitive::String>::to_local_checked(&raw mut result.modified_source),
            )));
    }
    result.codegen_allowed
}

impl Compiler {
    // Run Embedder-mandated checks before generating code from a string.
    //
    // Returns a string to be used for compilation, or a flag that an object type
    // was encountered that is neither a string, nor something the embedder knows
    // how to handle.
    //
    // Returns: (assuming: std::tie(source, unknown_object))
    // - !source.is_null(): compilation allowed, source contains the source string.
    // - unknown_object is true: compilation allowed, but we don't know how to
    //                           deal with source_object.
    // - source.is_null() && !unknown_object: compilation should be blocked.
    //
    // - !source_is_null() and unknown_object can't be true at the same time.

    /// Decompose get_function_from_string into two functions, to allow callers to
    /// deal separately with a case of object not handled by the embedder.
    pub unsafe fn validate_dynamic_compilation_source(
        isolate: *mut Isolate,
        context: DirectHandle<NativeContext>,
        original_source: Handle<Object>,
        is_code_like: bool,
    ) -> pair<MaybeDirectHandle<String>, bool> {
        // Check if the context unconditionally allows code gen from strings.
        // allow_code_gen_from_strings can be many things, so we'll always check
        // against the 'false' literal, so that e.g. undefined and 'true' are treated
        // the same.
        if !is_false_object(Context::allow_code_gen_from_strings(context.arrow().arrow().arrow() as *const Context))
            && is_string(original_source.deref_object())
        {
            return pair::<MaybeDirectHandle<String>, bool>::with_u1_move_2::<Handle<String>, String>(
                cast::<Handle<Object>, Handle<String>, String, Object>(original_source),
                false,
            );
        }
        // Check if the context wants to block or modify this source object.
        // Double-check that we really have a string now.
        // (Let modify_code_gen_callback decide, if it's been set.)
        if Isolate::modify_code_gen_callback(isolate).is_some() {
            let mut modified_source = original_source;
            if !modify_code_generation_from_strings(isolate, context, &raw mut modified_source, is_code_like) {
                return pair::<MaybeDirectHandle<String>, bool>::with_u1_move_2::<MaybeHandle<String>, String>(
                    MaybeHandle::<String>::new(),
                    false,
                );
            }
            if !is_string(modified_source.deref_object()) {
                return pair::<MaybeDirectHandle<String>, bool>::with_u1_move_2::<MaybeHandle<String>, String>(
                    MaybeHandle::<String>::new(),
                    true,
                );
            }
            return pair::<MaybeDirectHandle<String>, bool>::with_u1_move_2::<Handle<String>, String>(
                cast::<Handle<Object>, Handle<String>, String, Object>(modified_source),
                false,
            );
        }
        if !is_false_object(Context::allow_code_gen_from_strings(context.arrow().arrow().arrow() as *const Context))
            && Object::is_code_like(original_source.deref_object(), isolate)
        {
            // Codegen is unconditionally allowed, and we're been given a CodeLike
            // object. Stringify.
            let stringified_source = Object::to_string_object_handle(isolate, original_source);
            return pair::<MaybeDirectHandle<String>, bool>::with_u1_move_2::<MaybeHandle<String>, String>(
                stringified_source,
                stringified_source.base.is_null(),
            );
        }
        // If unconditional codegen was disabled, and no callback defined, we block
        // strings and allow all other objects.
        pair::<MaybeDirectHandle<String>, bool>::with_u1_move_2::<MaybeHandle<String>, String>(
            MaybeHandle::<String>::new(),
            !is_string(original_source.deref_object()),
        )
    }

    pub unsafe fn get_function_from_validated_string(
        isolate: *mut Isolate,
        native_context: DirectHandle<NativeContext>,
        source: MaybeDirectHandle<String>,
        restriction: ParseRestriction,
        parameters_end_pos: i32,
    ) -> MaybeDirectHandle<JSFunction> {
        // Raise an EvalError if we did not receive a string.
        if source.is_null() {
            let error_message = Context::error_message_for_code_generation_from_strings(
                native_context.arrow().arrow().arrow() as *mut Context,
            );
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_eval_error_with_args_object(
                        Isolate::factory(isolate),
                        MessageTemplate::CodeGenFromStrings,
                        error_message,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Compile source string in the native context.
        let eval_position = NO_SOURCE_POSITION;
        let outer_info = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(
                Context::empty_function(native_context.arrow().arrow().arrow() as *const Context).arrow(),
            ),
            isolate,
        );
        Self::get_function_from_eval(
            isolate,
            source.to_handle_checked(),
            outer_info,
            DirectHandle::<Context>::from_direct_handle_native_context(native_context),
            LanguageMode::Sloppy,
            restriction,
            parameters_end_pos,
            eval_position,
            ParsingWhileDebugging::No,
            false,
        )
    }

    /// Create a (bound) function for a String source within a context for eval.
    pub unsafe fn get_function_from_string(
        isolate: *mut Isolate,
        context: DirectHandle<NativeContext>,
        source: Handle<Object>,
        parameters_end_pos: i32,
        is_code_like: bool,
    ) -> MaybeDirectHandle<JSFunction> {
        let validated_source = Self::validate_dynamic_compilation_source(isolate, context, source, is_code_like).first;
        Self::get_function_from_validated_string(
            isolate,
            context,
            validated_source,
            ParseRestriction::ONLY_SINGLE_FUNCTION_LITERAL,
            parameters_end_pos,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCompileTimerScope {
    pub isolate: *mut Isolate,
    pub histogram_scope: LazyTimedHistogramScope,
    /// TODO(leszeks): This timer is the sum of the other times, consider removing
    /// it to save space.
    pub all_scripts_histogram_scope: NestedTimedHistogramScope,
    pub script_type_histogram_scope: NestedTimedHistogramScope,
    pub no_cache_reason: NoCacheReason,
    pub hit_isolate_cache: bool,
    pub consuming_code_cache: bool,
    pub consuming_code_cache_failed: bool,
}

/// TODO(leszeks): There are too many blink-specific entries in this enum,
/// figure out a way to push produce/hit-isolate-cache/consume/consume-failed
/// back up the API and log them in blink instead.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CacheBehaviour {
    ProduceCodeCache,
    HitIsolateCacheWhenNoCache,
    ConsumeCodeCache,
    ConsumeCodeCacheFailed,
    NoCacheBecauseInlineScript,
    NoCacheBecauseScriptTooSmall,
    NoCacheBecauseCacheTooCold,
    NoCacheNoReason,
    NoCacheBecauseNoResource,
    NoCacheBecauseInspector,
    NoCacheBecauseCachingDisabled,
    NoCacheBecauseModule,
    NoCacheBecauseStreamingSource,
    NoCacheBecauseV8Extension,
    HitIsolateCacheWhenProduceCodeCache,
    HitIsolateCacheWhenConsumeCodeCache,
    NoCacheBecauseExtensionModule,
    NoCacheBecausePacScript,
    NoCacheBecauseInDocumentWrite,
    NoCacheBecauseResourceWithNoCacheHandler,
    HitIsolateCacheWhenStreamingSource,
    NoCacheBecauseStaticCodeCache,
    NoCacheBecauseInlineScriptCacheTooCold,
    Count,
}

impl ScriptCompileTimerScope {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        no_cache_reason: NoCacheReason,
        script_type: ScriptType,
        compilation_details: *mut CompilationDetails,
    ) {
        (*this).isolate = isolate;
        (*this).histogram_scope =
            LazyTimedHistogramScope::new(&raw mut (*compilation_details).foreground_time_in_microseconds);
        NestedTimedHistogramScope::construct(
            &raw mut (*this).all_scripts_histogram_scope,
            Counters::compile_script(Isolate::counters(isolate)),
            std::ptr::null_mut::<Isolate>(),
        );
        NestedTimedHistogramScope::construct(
            &raw mut (*this).script_type_histogram_scope,
            if matches!(script_type, ScriptType::Module) {
                Counters::compile_script_module(Isolate::counters(isolate))
            } else {
                Counters::compile_script_classic(Isolate::counters(isolate))
            },
            std::ptr::null_mut::<Isolate>(),
        );
        (*this).no_cache_reason = no_cache_reason;
        (*this).hit_isolate_cache = false;
        (*this).consuming_code_cache = false;
        (*this).consuming_code_cache_failed = false;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        let cache_behaviour = Self::get_cache_behaviour(this);
        let cache_behaviour_histogram = Counters::compile_script_cache_behaviour(Isolate::counters((*this).isolate));
        // Sanity check that the histogram has exactly one bin per enum entry.
        Histogram::add_sample(cache_behaviour_histogram, cache_behaviour as i32);
        LazyTimedHistogramScope::set_histogram(
            &raw mut (*this).histogram_scope,
            Self::get_cache_behaviour_timed_histogram(this, cache_behaviour),
        );
        NestedTimedHistogramScope::destroy(&raw mut (*this).script_type_histogram_scope);
        NestedTimedHistogramScope::destroy(&raw mut (*this).all_scripts_histogram_scope);
        LazyTimedHistogramScope::destroy(&raw mut (*this).histogram_scope);
    }

    #[inline]
    pub unsafe fn set_hit_isolate_cache(this: *mut Self) { (*this).hit_isolate_cache = true; }

    #[inline]
    pub unsafe fn set_consuming_code_cache(this: *mut Self) { (*this).consuming_code_cache = true; }

    #[inline]
    pub unsafe fn set_consuming_code_cache_failed(this: *mut Self) { (*this).consuming_code_cache_failed = true; }

    #[inline]
    pub unsafe fn get_cache_behaviour(this: *mut Self) -> CacheBehaviour {
        if (*this).consuming_code_cache {
            if (*this).hit_isolate_cache {
                return CacheBehaviour::HitIsolateCacheWhenConsumeCodeCache;
            } else if (*this).consuming_code_cache_failed {
                return CacheBehaviour::ConsumeCodeCacheFailed;
            }
            return CacheBehaviour::ConsumeCodeCache;
        }
        if (*this).hit_isolate_cache {
            // A roundabout way of knowing the embedder is going to produce a code
            // cache (which is done by a separate API call later) is to check whether
            // no_cache_reason is
            // ScriptCompiler::NoCacheBecauseDeferredProduceCodeCache.
            if matches!((*this).no_cache_reason, NoCacheReason::NoCacheBecauseDeferredProduceCodeCache) {
                return CacheBehaviour::HitIsolateCacheWhenProduceCodeCache;
            } else if matches!((*this).no_cache_reason, NoCacheReason::NoCacheBecauseStreamingSource) {
                return CacheBehaviour::HitIsolateCacheWhenStreamingSource;
            }
            return CacheBehaviour::HitIsolateCacheWhenNoCache;
        }
        match (*this).no_cache_reason {
            NoCacheReason::NoCacheBecauseInlineScript => CacheBehaviour::NoCacheBecauseInlineScript,
            NoCacheReason::NoCacheBecauseScriptTooSmall => CacheBehaviour::NoCacheBecauseScriptTooSmall,
            NoCacheReason::NoCacheBecauseCacheTooCold => CacheBehaviour::NoCacheBecauseCacheTooCold,
            NoCacheReason::NoCacheNoReason => CacheBehaviour::NoCacheNoReason,
            NoCacheReason::NoCacheBecauseNoResource => CacheBehaviour::NoCacheBecauseNoResource,
            NoCacheReason::NoCacheBecauseInspector => CacheBehaviour::NoCacheBecauseInspector,
            NoCacheReason::NoCacheBecauseCachingDisabled => CacheBehaviour::NoCacheBecauseCachingDisabled,
            NoCacheReason::NoCacheBecauseModule => CacheBehaviour::NoCacheBecauseModule,
            NoCacheReason::NoCacheBecauseStreamingSource => CacheBehaviour::NoCacheBecauseStreamingSource,
            NoCacheReason::NoCacheBecauseV8Extension => CacheBehaviour::NoCacheBecauseV8Extension,
            NoCacheReason::NoCacheBecauseExtensionModule => CacheBehaviour::NoCacheBecauseExtensionModule,
            NoCacheReason::NoCacheBecausePacScript => CacheBehaviour::NoCacheBecausePacScript,
            NoCacheReason::NoCacheBecauseInDocumentWrite => CacheBehaviour::NoCacheBecauseInDocumentWrite,
            NoCacheReason::NoCacheBecauseResourceWithNoCacheHandler => {
                CacheBehaviour::NoCacheBecauseResourceWithNoCacheHandler
            }
            NoCacheReason::NoCacheBecauseDeferredProduceCodeCache => CacheBehaviour::ProduceCodeCache,
            NoCacheReason::NoCacheBecauseStaticCodeCache => CacheBehaviour::NoCacheBecauseStaticCodeCache,
            NoCacheReason::NoCacheBecauseInlineScriptCacheTooCold => {
                CacheBehaviour::NoCacheBecauseInlineScriptCacheTooCold
            }
        }
    }

    #[inline]
    pub unsafe fn get_cache_behaviour_timed_histogram(
        this: *mut Self,
        cache_behaviour: CacheBehaviour,
    ) -> *mut TimedHistogram {
        match cache_behaviour {
            // Even if we hit the isolate's compilation cache, we currently recompile
            // when we want to produce the code cache.
            CacheBehaviour::ProduceCodeCache | CacheBehaviour::HitIsolateCacheWhenProduceCodeCache => {
                Counters::compile_script_with_produce_cache(Isolate::counters((*this).isolate))
            }
            CacheBehaviour::HitIsolateCacheWhenNoCache
            | CacheBehaviour::HitIsolateCacheWhenConsumeCodeCache
            | CacheBehaviour::HitIsolateCacheWhenStreamingSource => {
                Counters::compile_script_with_isolate_cache_hit(Isolate::counters((*this).isolate))
            }
            CacheBehaviour::ConsumeCodeCacheFailed => {
                Counters::compile_script_consume_failed(Isolate::counters((*this).isolate))
            }
            CacheBehaviour::ConsumeCodeCache => {
                Counters::compile_script_with_consume_cache(Isolate::counters((*this).isolate))
            }
            // Note that this only counts the finalization part of streaming, the
            // actual streaming compile is counted by BackgroundCompileTask into
            // "compile_script_on_background".
            CacheBehaviour::NoCacheBecauseStreamingSource => {
                Counters::compile_script_streaming_finalization(Isolate::counters((*this).isolate))
            }
            CacheBehaviour::NoCacheBecauseInlineScript => {
                Counters::compile_script_no_cache_because_inline_script(Isolate::counters((*this).isolate))
            }
            CacheBehaviour::NoCacheBecauseScriptTooSmall => {
                Counters::compile_script_no_cache_because_script_too_small(Isolate::counters((*this).isolate))
            }
            CacheBehaviour::NoCacheBecauseCacheTooCold | CacheBehaviour::NoCacheBecauseInlineScriptCacheTooCold => {
                Counters::compile_script_no_cache_because_cache_too_cold(Isolate::counters((*this).isolate))
            }
            // Aggregate all the other "no cache" counters into a single histogram, to
            // save space.
            // TODO(leszeks): Consider counting separately once modules are more
            // common.
            CacheBehaviour::NoCacheNoReason
            | CacheBehaviour::NoCacheBecauseNoResource
            | CacheBehaviour::NoCacheBecauseInspector
            | CacheBehaviour::NoCacheBecauseCachingDisabled
            | CacheBehaviour::NoCacheBecauseModule
            | CacheBehaviour::NoCacheBecauseV8Extension
            | CacheBehaviour::NoCacheBecauseExtensionModule
            | CacheBehaviour::NoCacheBecausePacScript
            | CacheBehaviour::NoCacheBecauseInDocumentWrite
            | CacheBehaviour::NoCacheBecauseResourceWithNoCacheHandler
            | CacheBehaviour::NoCacheBecauseStaticCodeCache => {
                Counters::compile_script_no_cache_other(Isolate::counters((*this).isolate))
            }
            CacheBehaviour::Count => unreachable!(),
        }
    }
}

impl rt::Destroy for ScriptCompileTimerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScriptCompileTimerScope) { ScriptCompileTimerScope::destroy(this) }
}

pub unsafe fn new_script(
    isolate: *mut Isolate,
    parse_info: *mut ParseInfo,
    source: DirectHandle<String>,
    script_details: ScriptDetails,
    natives: NativesFlag,
) -> Handle<Script> {
    // Create a script object describing the script to be compiled.
    let script = ParseInfo::create_script::<Isolate, Factory>(
        parse_info,
        isolate,
        source,
        MaybeDirectHandle::<FixedArray>::from_maybe_handle(script_details.wrapped_arguments),
        script_details.origin_options,
        natives,
    );
    let mut no_gc = DisallowGarbageCollection::new();
    set_script_fields_from_details(isolate, script.deref(), &raw const script_details, &raw mut no_gc);
    if V8_FLAGS.log.to_bool() {
        V8FileLogger::script_details(Isolate::v8_file_logger(isolate), script.deref());
    }
    script
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn compile_script_on_main_thread(
    flags: UnoptimizedCompileFlags,
    source: DirectHandle<String>,
    script_details: *const ScriptDetails,
    natives: NativesFlag,
    extension: *mut Extension,
    isolate: *mut Isolate,
    maybe_script: MaybeHandle<Script>,
    is_compiled_scope: *mut shared_function_info::IsCompiledScope,
    compile_hint_callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
    compile_hint_callback_data: *mut rt::c_void,
) -> MaybeDirectHandle<SharedFunctionInfo> {
    rt::object!(
        main_thread_timer = NestedTimedHistogramScope::construct(
            Counters::compile_script_main_thread(Isolate::counters(isolate)),
            std::ptr::null_mut::<Isolate>()
        )
    );
    rt::object!(
        main_thread_script_type_timer = NestedTimedHistogramScope::construct(
            if flags.is_module() {
                Counters::compile_script_main_thread_module(Isolate::counters(isolate))
            } else {
                Counters::compile_script_main_thread_classic(Isolate::counters(isolate))
            },
            std::ptr::null_mut::<Isolate>()
        )
    );
    rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
    rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
    rt::object!(parse_info = ParseInfo::construct(isolate, flags, &raw mut compile_state, reusable_state));
    ParseInfo::set_extension(parse_info, extension);
    ParseInfo::set_compile_hint_callback_and_data(parse_info, compile_hint_callback, compile_hint_callback_data);
    let mut script = Handle::<Script>::new();
    if !maybe_script.to_handle(&raw mut script) {
        script = new_script(isolate, parse_info, source, *script_details, natives);
    }
    MaybeDirectHandle::from_maybe_handle(Compiler::compile_toplevel(parse_info, script, isolate, is_compiled_scope))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressBackgroundCompileThread {
    pub base: ParkingThread,
    pub source: Handle<String>,
    pub streamed_source: StreamedSource,
}

impl StressBackgroundCompileThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(STRESS_BACKGROUND_COMPILE_THREAD_VTABLE);
        StreamedSource::destroy(&raw mut (*this).streamed_source);
        ParkingThread::destroy(this as *mut ParkingThread);
    }
}

/// Dummy external source stream which returns the whole source in one go.
/// TODO(leszeks): Also test chunking the data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceStream {
    pub base: ExternalSourceStream,
    pub source_length: u32,
    pub source_buffer: UniquePtrArray_2<[u16; 0], *mut u16>,
    pub done: bool,
}

impl SourceStream {
    #[inline]
    pub unsafe fn new(source: DirectHandle<String>, isolate: *mut Isolate) -> Self {
        let mut this = Self {
            base: ExternalSourceStream::new(),
            source_length: 0,
            source_buffer: UniquePtrArray_2::<[u16; 0], *mut u16>::new(),
            done: false,
        };
        this.base.base.vptr = rt::table!(SOURCE_STREAM_VTABLE);
        this.source_length = String::length(source.arrow().arrow().arrow());
        UniquePtrArray_2::<[u16; 0], *mut u16>::assign_move(
            &raw mut this.source_buffer,
            &mut rt::scoped(make_unique_with_n::<u16>(this.source_length as usize)).0,
        );
        String::write_to_flat::<u16>(source.deref(), this.source_buffer.get(), 0, this.source_length);
        this
    }

    #[inline]
    pub unsafe fn get_more_data(this: *mut Self, src: *mut *const u8) -> usize {
        if (*this).done {
            return 0;
        }
        *src = UniquePtrArray_2::<[u16; 0], *mut u16>::release(&raw mut (*this).source_buffer) as *const u8;
        (*this).done = true;
        (*this).source_length.wrapping_mul(2) as usize
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceStreamVtable {
    pub destroy: unsafe fn(*mut SourceStream),
    pub delete: unsafe fn(*mut SourceStream),
    pub get_more_data: unsafe fn(*mut SourceStream, *mut *const u8) -> usize,
}

impl StressBackgroundCompileThread {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        source: Handle<String>,
        script_details: *const ScriptDetails,
    ) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"StressBackgroundCompileThread".as_ptr(), 2 * MB),
        );
        *(this as *mut *const rt::Table) = rt::table!(STRESS_BACKGROUND_COMPILE_THREAD_VTABLE);
        (*this).source = source;
        StreamedSource::construct_external_source_stream(
            &raw mut (*this).streamed_source,
            unique_ptr::<ExternalSourceStream, default_delete<ExternalSourceStream>>::from_unique_ptr::<
                unique_ptr<SourceStream, default_delete<SourceStream>>,
                SourceStream,
            >(
                &mut rt::scoped(make_unique::<SourceStream, unique_ptr<SourceStream, default_delete<SourceStream>>>(
                    SourceStream::new(DirectHandle::<String>::from_handle(source), isolate),
                ))
                .0,
            ),
            StreamedSourceEncoding::TWO_BYTE,
        );
        let type_: ScriptType =
            if (*script_details).origin_options.is_module() { ScriptType::Module } else { ScriptType::Classic };
        {
            rt::temp!(t, unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>);
            *t.p() = make_unique_background_compile_task(
                Self::data(this),
                isolate,
                type_,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                StreamedSource::compilation_details(&raw mut (*this).streamed_source),
                None,
                std::ptr::null_mut::<rt::c_void>(),
            );
            let a = t.live();
            unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::assign_move_unique_ptr(
                &raw mut (*Self::data(this)).task,
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) { BackgroundCompileTask::run((*Self::data(this)).task.arrow()); }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut ScriptStreamingData {
        StreamedSource::impl_(&raw const (*this).streamed_source)
    }
}

impl SourceStream {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SourceStreamVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(SOURCE_STREAM_VTABLE);
        UniquePtrArray_2::<[u16; 0], *mut u16>::destroy(&raw mut (*this).source_buffer);
        ExternalSourceStream::destroy(this as *mut ExternalSourceStream);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub static SOURCE_STREAM_VTABLE: rt::Const<(rt::VTable<SourceStreamVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SourceStreamVtable {
        destroy: SourceStream::destroy,
        delete: |p0| unsafe {
            SourceStream::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_more_data: SourceStream::get_more_data,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressBackgroundCompileThreadVtable {
    pub destroy: unsafe fn(*mut StressBackgroundCompileThread),
    pub delete: unsafe fn(*mut StressBackgroundCompileThread),
    pub run: unsafe fn(*mut StressBackgroundCompileThread),
    pub notify_started_and_dispatch: unsafe fn(*mut StressBackgroundCompileThread),
    pub dispatch: unsafe fn(*mut StressBackgroundCompileThread),
}

impl rt::Destroy for StressBackgroundCompileThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut StressBackgroundCompileThread) { StressBackgroundCompileThread::destroy(this) }
}

pub static STRESS_BACKGROUND_COMPILE_THREAD_VTABLE: rt::Const<(rt::VTable<StressBackgroundCompileThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StressBackgroundCompileThreadVtable {
            destroy: StressBackgroundCompileThread::destroy,
            delete: |p0| unsafe {
                StressBackgroundCompileThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: StressBackgroundCompileThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(SourceStream as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

pub unsafe fn can_background_compile(
    script_details: *const ScriptDetails,
    extension: *mut Extension,
    compile_options: ScriptCompilerCompileOptions,
    natives: NativesFlag,
) -> bool {
    // TODO(leszeks): Remove the module check once background compilation of
    // modules is supported.
    !(*script_details).origin_options.is_module()
        && extension.is_null()
        && matches!((*script_details).repl_mode, REPLMode::No)
        && compile_options == ScriptCompiler::NO_COMPILE_OPTIONS
        && matches!(natives, NativesFlag::NOT_NATIVES_CODE)
}

pub unsafe fn compilation_exception_is_range_error(isolate: *mut Isolate, obj: DirectHandle<Object>) -> bool {
    if !is_js_error(obj.deref_object()) {
        return false;
    }
    let js_obj = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(obj);
    let mut constructor = DirectHandle::<JSReceiver>::new();
    if !JSReceiver::get_constructor(isolate, js_obj).to_handle_2::<JSReceiver>(&raw mut constructor) {
        return false;
    }
    constructor.deref().base.base.eq(Isolate::range_error_function(isolate).deref().base.base)
}

pub unsafe fn compile_script_on_both_background_and_main_thread(
    source: Handle<String>,
    script_details: *const ScriptDetails,
    isolate: *mut Isolate,
    is_compiled_scope: *mut shared_function_info::IsCompiledScope,
) -> MaybeDirectHandle<SharedFunctionInfo> {
    // Start a background thread compiling the script.
    rt::object!(background_compile_thread = StressBackgroundCompileThread::construct(isolate, source, script_details));
    let mut flags_copy =
        BackgroundCompileTask::flags((*StressBackgroundCompileThread::data(background_compile_thread)).task.arrow());
    check!(Thread::start(background_compile_thread as *mut Thread), c"background_compile_thread.Start()");
    let mut main_thread_had_stack_overflow = false;
    // In parallel, compile on the main thread to flush out any data races.
    let main_thread_maybe_result: MaybeDirectHandle<SharedFunctionInfo>;
    {
        let mut inner_is_compiled_scope = shared_function_info::IsCompiledScope::new();
        // The background thread should also create any relevant exceptions, so we
        // can ignore the main-thread created ones.
        // TODO(leszeks): Maybe verify that any thrown (or unthrown) exceptions are
        // equivalent.
        rt::object!(ignore_try_catch = TryCatch::construct(isolate as *mut v8_isolate::Isolate));
        UnoptimizedCompileFlags::set_script_id(&raw mut flags_copy, Script::TEMPORARY_SCRIPT_ID);
        main_thread_maybe_result = compile_script_on_main_thread(
            flags_copy,
            DirectHandle::<String>::from_handle(source),
            script_details,
            NativesFlag::NOT_NATIVES_CODE,
            std::ptr::null_mut::<Extension>(),
            isolate,
            MaybeHandle::<Script>::new(),
            &raw mut inner_is_compiled_scope,
            None,
            std::ptr::null_mut::<rt::c_void>(),
        );
        if main_thread_maybe_result.is_null() {
            // Assume all range errors are stack overflows.
            main_thread_had_stack_overflow = compilation_exception_is_range_error(
                isolate,
                direct_handle_tagged::<TaggedObject, Object>(Isolate::exception(isolate), isolate),
            );
            Isolate::clear_exception(isolate);
        }
    }
    // Join with background thread and finalize compilation.
    ParkingThread::parked_join_local_isolate(
        background_compile_thread as *mut ParkingThread,
        Isolate::main_thread_local_isolate(isolate),
    );
    let mut compilation_details = CompilationDetails::new();
    let maybe_result = Compiler::get_shared_function_info_for_streamed_script(
        isolate,
        source,
        script_details,
        StressBackgroundCompileThread::data(background_compile_thread),
        is_compiled_scope,
        &raw mut compilation_details,
    );
    // Either both compiles should succeed, or both should fail. The one exception
    // to this is that the main-thread compilation might stack overflow while the
    // background compilation doesn't, so relax the check to include this case.
    // TODO(leszeks): Compare the contents of the results of the two compiles.
    if main_thread_had_stack_overflow {
        check!(main_thread_maybe_result.is_null(), c"main_thread_maybe_result.is_null()");
    } else {
        check_eq_4!(
            maybe_result.is_null(),
            main_thread_maybe_result.is_null(),
            c"maybe_result.is_null() == main_thread_maybe_result.is_null()"
        );
    }
    maybe_result
}

pub unsafe fn categorize_lookup_result(
    lookup_result: *const CompilationCacheScriptLookupResult,
) -> InMemoryCacheResult {
    if !CompilationCacheScriptLookupResult::toplevel_sfi(lookup_result).base.is_null() {
        InMemoryCacheResult::Hit
    } else if !CompilationCacheScriptLookupResult::script(lookup_result).base.is_null() {
        InMemoryCacheResult::Partial
    } else {
        InMemoryCacheResult::Miss
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn get_shared_function_info_for_script_impl(
    isolate: *mut Isolate,
    source: Handle<String>,
    script_details: *const ScriptDetails,
    extension: *mut Extension,
    cached_data: *mut AlignedCachedData,
    deserialize_task: *mut BackgroundDeserializeTask,
    compile_hint_callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
    compile_hint_callback_data: *mut rt::c_void,
    compile_options: ScriptCompilerCompileOptions,
    no_cache_reason: NoCacheReason,
    natives: NativesFlag,
    compilation_details: *mut CompilationDetails,
) -> MaybeDirectHandle<SharedFunctionInfo> {
    let script_type: ScriptType =
        if (*script_details).origin_options.is_module() { ScriptType::Module } else { ScriptType::Classic };
    rt::object!(
        compile_timer = ScriptCompileTimerScope::construct(isolate, no_cache_reason, script_type, compilation_details)
    );
    if (compile_options & ScriptCompiler::CONSUME_CODE_CACHE) as i32 != 0 {
        // Have to have exactly one of cached_data or deserialize_task.
    }
    (*compilation_details).background_time_in_microseconds = if !deserialize_task.is_null() {
        BackgroundDeserializeTask::background_time_in_microseconds(deserialize_task)
    } else {
        0
    };
    let language_mode = construct_language_mode(V8_FLAGS.use_strict.to_bool());
    let compilation_cache = Isolate::compilation_cache(isolate);
    // For extensions or REPL mode scripts neither do a compilation cache lookup,
    // nor put the compilation result back into the cache.
    let use_compilation_cache = extension.is_null() && matches!((*script_details).repl_mode, REPLMode::No);
    let mut maybe_result = MaybeDirectHandle::<SharedFunctionInfo>::new();
    let mut maybe_script = MaybeHandle::<Script>::new();
    let mut is_compiled_scope = shared_function_info::IsCompiledScope::new();
    if use_compilation_cache {
        let can_consume_code_cache = (compile_options & ScriptCompiler::CONSUME_CODE_CACHE) as i32 != 0
            && !Isolate::requires_bytecode_for_code_coverage(isolate);
        if can_consume_code_cache {
            ScriptCompileTimerScope::set_consuming_code_cache(compile_timer);
        }
        // First check per-isolate compilation cache.
        let lookup_result = CompilationCache::lookup_script(compilation_cache, source, script_details, language_mode);
        (*compilation_details).in_memory_cache_result = categorize_lookup_result(&raw const lookup_result);
        maybe_script = CompilationCacheScriptLookupResult::script(&raw const lookup_result);
        maybe_result = MaybeDirectHandle::<SharedFunctionInfo>::from_maybe_handle(
            CompilationCacheScriptLookupResult::toplevel_sfi(&raw const lookup_result),
        );
        is_compiled_scope = CompilationCacheScriptLookupResult::is_compiled_scope(&raw const lookup_result);
        if !maybe_result.is_null() {
            ScriptCompileTimerScope::set_hit_isolate_cache(compile_timer);
        } else if can_consume_code_cache {
            ScriptCompileTimerScope::set_consuming_code_cache(compile_timer);
            // Then check cached code provided by embedder.
            rt::object!(
                timer = NestedTimedHistogramScope::construct(
                    Counters::compile_deserialize(Isolate::counters(isolate)),
                    std::ptr::null_mut::<Isolate>()
                )
            );
            rt::object!(
                script_type_timer = NestedTimedHistogramScope::construct(
                    if matches!(script_type, ScriptType::Module) {
                        Counters::compile_deserialize_module(Isolate::counters(isolate))
                    } else {
                        Counters::compile_deserialize_classic(Isolate::counters(isolate))
                    },
                    std::ptr::null_mut::<Isolate>()
                )
            );
            if !deserialize_task.is_null() {
                // If there's a cache consume task, finish it.
                maybe_result = BackgroundDeserializeTask::finish(
                    deserialize_task,
                    isolate,
                    DirectHandle::<String>::from_handle(source),
                    script_details,
                );
                // It is possible at this point that there is a Script object for this
                // script in the compilation cache (held in the variable maybe_script),
                // which does not match maybe_result->script(). This could happen any of
                // three ways:
                // 1. The embedder didn't call MergeWithExistingScript.
                // 2. At the time the embedder called SourceTextAvailable, there was not
                //    yet a Script in the compilation cache, but it arrived sometime
                //    later.
                // 3. At the time the embedder called SourceTextAvailable, there was a
                //    Script available, and the new content has been merged into that
                //    Script. However, since then, the Script was replaced in the
                //    compilation cache, such as by another evaluation of the script
                //    hitting case 2, or DevTools clearing the cache.
                // This is okay; the new Script object will replace the current Script
                // held by the compilation cache. Both Scripts may remain in use
                // indefinitely, causing increased memory usage, but these cases are
                // sufficiently unlikely, and ensuring a correct merge in the third case
                // would be non-trivial.
            } else {
                rt::object!(
                    main_thread_timer = NestedTimedHistogramScope::construct(
                        Counters::compile_deserialize_main_thread(Isolate::counters(isolate)),
                        std::ptr::null_mut::<Isolate>()
                    )
                );
                rt::object!(
                    main_thread_script_type_timer = NestedTimedHistogramScope::construct(
                        if matches!(script_type, ScriptType::Module) {
                            Counters::compile_deserialize_main_thread_module(Isolate::counters(isolate))
                        } else {
                            Counters::compile_deserialize_main_thread_classic(Isolate::counters(isolate))
                        },
                        std::ptr::null_mut::<Isolate>()
                    )
                );
                maybe_result = CodeSerializer::deserialize(
                    isolate,
                    cached_data,
                    DirectHandle::<String>::from_handle(source),
                    script_details,
                    MaybeDirectHandle::<Script>::from_maybe_handle(maybe_script),
                );
            }
            let mut consuming_code_cache_succeeded = false;
            let mut result = DirectHandle::<SharedFunctionInfo>::new();
            if maybe_result.to_handle(&raw mut result) {
                is_compiled_scope =
                    SharedFunctionInfo::is_compiled_scope_isolate(result.arrow().arrow().arrow(), isolate);
                if is_compiled_scope.is_compiled() {
                    consuming_code_cache_succeeded = true;
                    // Promote to per-isolate compilation cache.
                    CompilationCache::put_script(compilation_cache, source, language_mode, result);
                }
            }
            if !consuming_code_cache_succeeded {
                // Deserializer failed. Fall through to compile.
                ScriptCompileTimerScope::set_consuming_code_cache_failed(compile_timer);
            }
        }
    }
    if maybe_result.is_null() {
        // No cache entry found compile the script.
        if V8_FLAGS.stress_background_compile.to_bool()
            && can_background_compile(script_details, extension, compile_options, natives)
        {
            // If the --stress-background-compile flag is set, do the actual
            // compilation on a background thread, and wait for its result.
            maybe_result = compile_script_on_both_background_and_main_thread(
                source,
                script_details,
                isolate,
                &raw mut is_compiled_scope,
            );
        } else {
            let mut flags = UnoptimizedCompileFlags::for_toplevel_compile(
                isolate,
                matches!(natives, NativesFlag::NOT_NATIVES_CODE),
                language_mode,
                (*script_details).repl_mode,
                script_type,
                V8_FLAGS.lazy.to_bool(),
            );
            UnoptimizedCompileFlags::set_is_eager(
                &raw mut flags,
                (compile_options & ScriptCompiler::EAGER_COMPILE) as i32 != 0,
            );
            UnoptimizedCompileFlags::set_compile_hints_magic_enabled(
                &raw mut flags,
                V8_FLAGS.compile_hints_magic.to_bool()
                    || (compile_options & ScriptCompiler::FOLLOW_COMPILE_HINTS_MAGIC_COMMENT) as i32 != 0,
            );
            UnoptimizedCompileFlags::set_compile_hints_per_function_magic_enabled(
                &raw mut flags,
                V8_FLAGS.compile_hints_magic.to_bool()
                    || (compile_options & ScriptCompiler::FOLLOW_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT) as i32 != 0,
            );
            let mut script = DirectHandle::<Script>::new();
            if maybe_script.to_handle_direct_handle(&raw mut script) {
                UnoptimizedCompileFlags::set_script_id(&raw mut flags, Script::id(script.arrow().arrow().arrow()));
            }
            maybe_result = compile_script_on_main_thread(
                flags,
                DirectHandle::<String>::from_handle(source),
                script_details,
                natives,
                extension,
                isolate,
                maybe_script,
                &raw mut is_compiled_scope,
                compile_hint_callback,
                compile_hint_callback_data,
            );
        }
        // Add the result to the isolate cache.
        let mut result = DirectHandle::<SharedFunctionInfo>::new();
        if use_compilation_cache && maybe_result.to_handle(&raw mut result) {
            CompilationCache::put_script(compilation_cache, source, language_mode, result);
        } else if maybe_result.is_null() && !matches!(natives, NativesFlag::EXTENSION_CODE) {
            Isolate::report_pending_messages(isolate, true);
        }
    }
    let mut result = DirectHandle::<SharedFunctionInfo>::new();
    if (compile_options & ScriptCompiler::PRODUCE_COMPILE_HINTS) as i32 != 0 && maybe_result.to_handle(&raw mut result)
    {
        Script::set_produce_compile_hints(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                result.arrow().arrow().arrow(),
            ))
            .arrow(),
            true,
        );
    }
    maybe_result
}

impl Compiler {
    /// Create a shared function info object for a String source.
    pub unsafe fn get_shared_function_info_for_script(
        isolate: *mut Isolate,
        source: Handle<String>,
        script_details: *const ScriptDetails,
        compile_options: ScriptCompilerCompileOptions,
        no_cache_reason: NoCacheReason,
        natives: NativesFlag,
        compilation_details: *mut CompilationDetails,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        get_shared_function_info_for_script_impl(
            isolate,
            source,
            script_details,
            std::ptr::null_mut::<Extension>(),
            std::ptr::null_mut::<AlignedCachedData>(),
            std::ptr::null_mut::<BackgroundDeserializeTask>(),
            None,
            std::ptr::null_mut::<rt::c_void>(),
            compile_options,
            no_cache_reason,
            natives,
            compilation_details,
        )
    }

    /// Create a shared function info object for a String source.
    pub unsafe fn get_shared_function_info_for_script_with_extension(
        isolate: *mut Isolate,
        source: Handle<String>,
        script_details: *const ScriptDetails,
        extension: *mut Extension,
        compile_options: ScriptCompilerCompileOptions,
        natives: NativesFlag,
        compilation_details: *mut CompilationDetails,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        get_shared_function_info_for_script_impl(
            isolate,
            source,
            script_details,
            extension,
            std::ptr::null_mut::<AlignedCachedData>(),
            std::ptr::null_mut::<BackgroundDeserializeTask>(),
            None,
            std::ptr::null_mut::<rt::c_void>(),
            compile_options,
            NoCacheReason::NoCacheBecauseV8Extension,
            natives,
            compilation_details,
        )
    }

    /// Create a shared function info object for a String source and serialized
    /// cached data. The cached data may be rejected, in which case this function
    /// will set cached_data->rejected() to true.
    pub unsafe fn get_shared_function_info_for_script_with_cached_data(
        isolate: *mut Isolate,
        source: Handle<String>,
        script_details: *const ScriptDetails,
        cached_data: *mut AlignedCachedData,
        compile_options: ScriptCompilerCompileOptions,
        no_cache_reason: NoCacheReason,
        natives: NativesFlag,
        compilation_details: *mut CompilationDetails,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        get_shared_function_info_for_script_impl(
            isolate,
            source,
            script_details,
            std::ptr::null_mut::<Extension>(),
            cached_data,
            std::ptr::null_mut::<BackgroundDeserializeTask>(),
            None,
            std::ptr::null_mut::<rt::c_void>(),
            compile_options,
            no_cache_reason,
            natives,
            compilation_details,
        )
    }

    /// Create a shared function info object for a String source and a task that
    /// has deserialized cached data on a background thread. The cached data from
    /// the task may be rejected, in which case this function will set
    /// deserialize_task->rejected() to true.
    pub unsafe fn get_shared_function_info_for_script_with_deserialize_task(
        isolate: *mut Isolate,
        source: Handle<String>,
        script_details: *const ScriptDetails,
        deserialize_task: *mut BackgroundDeserializeTask,
        compile_options: ScriptCompilerCompileOptions,
        no_cache_reason: NoCacheReason,
        natives: NativesFlag,
        compilation_details: *mut CompilationDetails,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        get_shared_function_info_for_script_impl(
            isolate,
            source,
            script_details,
            std::ptr::null_mut::<Extension>(),
            std::ptr::null_mut::<AlignedCachedData>(),
            deserialize_task,
            None,
            std::ptr::null_mut::<rt::c_void>(),
            compile_options,
            no_cache_reason,
            natives,
            compilation_details,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_shared_function_info_for_script_with_compile_hints(
        isolate: *mut Isolate,
        source: Handle<String>,
        script_details: *const ScriptDetails,
        compile_hint_callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
        compile_hint_callback_data: *mut rt::c_void,
        compile_options: ScriptCompilerCompileOptions,
        no_cache_reason: NoCacheReason,
        natives: NativesFlag,
        compilation_details: *mut CompilationDetails,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        get_shared_function_info_for_script_impl(
            isolate,
            source,
            script_details,
            std::ptr::null_mut::<Extension>(),
            std::ptr::null_mut::<AlignedCachedData>(),
            std::ptr::null_mut::<BackgroundDeserializeTask>(),
            compile_hint_callback,
            compile_hint_callback_data,
            compile_options,
            no_cache_reason,
            natives,
            compilation_details,
        )
    }

    /// Create a function that results from wrapping |source| in a function,
    /// with |arguments| being a list of parameters for that function.
    pub unsafe fn get_wrapped_function(
        isolate: *mut Isolate,
        source: Handle<String>,
        context: DirectHandle<Context>,
        script_details: *const ScriptDetails,
        cached_data: *mut AlignedCachedData,
        compile_options: ScriptCompilerCompileOptions,
        no_cache_reason: NoCacheReason,
    ) -> MaybeDirectHandle<JSFunction> {
        let mut compilation_details = CompilationDetails::new();
        rt::object!(
            compile_timer = ScriptCompileTimerScope::construct(
                isolate,
                no_cache_reason,
                ScriptType::Classic,
                &raw mut compilation_details
            )
        );
        let language_mode = construct_language_mode(V8_FLAGS.use_strict.to_bool());
        let mut result = DirectHandle::<SharedFunctionInfo>::new();
        let mut script = Handle::<Script>::new();
        let mut is_compiled_scope = shared_function_info::IsCompiledScope::new();
        let can_consume_code_cache = (compile_options & ScriptCompiler::CONSUME_CODE_CACHE) as i32 != 0
            && !Isolate::requires_bytecode_for_code_coverage(isolate);
        let compilation_cache = Isolate::compilation_cache(isolate);
        // First check per-isolate compilation cache.
        let lookup_result = CompilationCache::lookup_script(compilation_cache, source, script_details, language_mode);
        let mut maybe_result = MaybeDirectHandle::<SharedFunctionInfo>::from_maybe_handle(
            CompilationCacheScriptLookupResult::toplevel_sfi(&raw const lookup_result),
        );
        if maybe_result.to_handle(&raw mut result) {
            is_compiled_scope = SharedFunctionInfo::is_compiled_scope_isolate(result.arrow().arrow().arrow(), isolate);
            ScriptCompileTimerScope::set_hit_isolate_cache(compile_timer);
        } else if can_consume_code_cache {
            ScriptCompileTimerScope::set_consuming_code_cache(compile_timer);
            // Then check cached code provided by embedder.
            rt::object!(
                timer = NestedTimedHistogramScope::construct(
                    Counters::compile_deserialize(Isolate::counters(isolate)),
                    std::ptr::null_mut::<Isolate>()
                )
            );
            rt::object!(
                script_type_timer = NestedTimedHistogramScope::construct(
                    Counters::compile_deserialize_classic(Isolate::counters(isolate)),
                    std::ptr::null_mut::<Isolate>()
                )
            );
            rt::object!(
                main_thread_timer = NestedTimedHistogramScope::construct(
                    Counters::compile_deserialize_main_thread(Isolate::counters(isolate)),
                    std::ptr::null_mut::<Isolate>()
                )
            );
            rt::object!(
                main_thread_script_type_timer = NestedTimedHistogramScope::construct(
                    Counters::compile_deserialize_main_thread_classic(Isolate::counters(isolate)),
                    std::ptr::null_mut::<Isolate>()
                )
            );
            maybe_result = CodeSerializer::deserialize(
                isolate,
                cached_data,
                DirectHandle::<String>::from_handle(source),
                script_details,
                MaybeDirectHandle::<Script>::new(),
            );
            let mut consuming_code_cache_succeeded = false;
            if maybe_result.to_handle(&raw mut result) {
                is_compiled_scope =
                    SharedFunctionInfo::is_compiled_scope_isolate(result.arrow().arrow().arrow(), isolate);
                if is_compiled_scope.is_compiled() {
                    consuming_code_cache_succeeded = true;
                    // Promote to per-isolate compilation cache.
                    CompilationCache::put_script(compilation_cache, source, language_mode, result);
                }
            }
            if !consuming_code_cache_succeeded {
                // Deserializer failed. Fall through to compile.
                ScriptCompileTimerScope::set_consuming_code_cache_failed(compile_timer);
            }
        }
        if maybe_result.is_null() {
            rt::object!(
                main_thread_timer = NestedTimedHistogramScope::construct(
                    Counters::compile_script_main_thread(Isolate::counters(isolate)),
                    std::ptr::null_mut::<Isolate>()
                )
            );
            rt::object!(
                main_thread_script_type_timer = NestedTimedHistogramScope::construct(
                    Counters::compile_script_main_thread_classic(Isolate::counters(isolate)),
                    std::ptr::null_mut::<Isolate>()
                )
            );
            let mut flags = UnoptimizedCompileFlags::for_toplevel_compile(
                isolate,
                true,
                language_mode,
                (*script_details).repl_mode,
                ScriptType::Classic,
                V8_FLAGS.lazy.to_bool(),
            );
            UnoptimizedCompileFlags::set_is_eval(&raw mut flags, true); // Use an eval scope as declaration scope.
            UnoptimizedCompileFlags::set_function_syntax_kind(&raw mut flags, FunctionSyntaxKind::Wrapped);
            // TODO(delphick): Remove this and instead make the wrapped and wrapper
            // functions fully non-lazy instead thus preventing source positions from
            // being omitted.
            UnoptimizedCompileFlags::set_collect_source_positions(&raw mut flags, true);
            UnoptimizedCompileFlags::set_is_eager(
                &raw mut flags,
                (compile_options & ScriptCompiler::EAGER_COMPILE) as i32 != 0,
            );
            rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
            rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
            rt::object!(parse_info = ParseInfo::construct(isolate, flags, &raw mut compile_state, reusable_state));
            let mut maybe_outer_scope_info = MaybeDirectHandle::<ScopeInfo>::new();
            if !is_native_context_heap_object(context.deref().base) {
                maybe_outer_scope_info = MaybeDirectHandle::<ScopeInfo>::from_direct_handle(direct_handle_tagged::<
                    Tagged<ScopeInfo>,
                    ScopeInfo,
                >(
                    Context::scope_info(context.arrow().arrow().arrow()),
                    isolate,
                ));
            }
            script = new_script(
                isolate,
                parse_info,
                DirectHandle::<String>::from_handle(source),
                *script_details,
                NativesFlag::NOT_NATIVES_CODE,
            );
            let mut top_level = DirectHandle::<SharedFunctionInfo>::new();
            maybe_result = MaybeDirectHandle::<SharedFunctionInfo>::from_maybe_handle(compile_toplevel(
                parse_info,
                script,
                maybe_outer_scope_info,
                isolate,
                &raw mut is_compiled_scope,
            ));
            if maybe_result.is_null() {
                Isolate::report_pending_messages(isolate, true);
            }
            if !maybe_result.to(&raw mut top_level) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            rt::local!(infos = SharedFunctionInfoScriptIterator::construct_with_isolate(isolate, script.deref()));
            let mut info = SharedFunctionInfoScriptIterator::next(infos);
            while !info.base.is_null() {
                if SharedFunctionInfo::is_wrapped(info.arrow()) {
                    result = direct_handle_tagged::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(info, isolate);
                    break;
                }
                info = SharedFunctionInfoScriptIterator::next(infos);
            }
            is_compiled_scope = SharedFunctionInfo::is_compiled_scope_isolate(result.arrow().arrow().arrow(), isolate);
            script = Handle::<Script>::with_object(
                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                    result.arrow().arrow().arrow(),
                )),
                isolate,
            );
            // Add the result to the isolate cache if there's no context extension.
            if maybe_outer_scope_info.is_null() {
                CompilationCache::put_script(compilation_cache, source, language_mode, result);
            }
        }
        {
            rt::local!(t = JSFunctionBuilder::construct(isolate, result, context));
            MaybeDirectHandle::<JSFunction>::from_handle::<JSFunction>(JSFunctionBuilder::build(
                JSFunctionBuilder::set_allocation_type(t, AllocationType::Young),
            ))
        }
    }

    /// Create a shared function info object for a Script source that has already
    /// been parsed and possibly compiled on a background thread while being loaded
    /// from a streamed source. On return, the data held by |streaming_data| will
    /// have been released, however the object itself isn't freed and is still
    /// owned by the caller.
    /// namespace internal
    pub unsafe fn get_shared_function_info_for_streamed_script(
        isolate: *mut Isolate,
        source: Handle<String>,
        script_details: *const ScriptDetails,
        streaming_data: *mut ScriptStreamingData,
        is_compiled_scope: *mut shared_function_info::IsCompiledScope,
        compilation_details: *mut CompilationDetails,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        rt::object!(
            compile_timer = ScriptCompileTimerScope::construct(
                isolate,
                NoCacheReason::NoCacheBecauseStreamingSource,
                if (*script_details).origin_options.is_module() { ScriptType::Module } else { ScriptType::Classic },
                compilation_details
            )
        );
        rt::object!(postpone = PostponeInterruptsScope::construct(isolate, StackGuard::ALL_INTERRUPTS));
        let task = (*streaming_data).task.get();
        let mut maybe_result = MaybeDirectHandle::<SharedFunctionInfo>::new();
        let mut maybe_cached_script = MaybeDirectHandle::<Script>::new();
        // Check if compile cache already holds the SFI, if so no need to finalize
        // the code compiled on the background thread.
        let compilation_cache = Isolate::compilation_cache(isolate);
        let lookup_result = CompilationCache::lookup_script(
            compilation_cache,
            source,
            script_details,
            BackgroundCompileTask::flags(task).outer_language_mode(),
        );
        (*compilation_details).in_memory_cache_result = categorize_lookup_result(&raw const lookup_result);
        shared_function_info::IsCompiledScope::assign_move(
            is_compiled_scope,
            &mut CompilationCacheScriptLookupResult::is_compiled_scope(&raw const lookup_result),
        );
        if !CompilationCacheScriptLookupResult::toplevel_sfi(&raw const lookup_result).base.is_null() {
            maybe_result = MaybeDirectHandle::<SharedFunctionInfo>::from_maybe_handle(
                CompilationCacheScriptLookupResult::toplevel_sfi(&raw const lookup_result),
            );
        }
        if !maybe_result.is_null() {
            ScriptCompileTimerScope::set_hit_isolate_cache(compile_timer);
        } else {
            maybe_cached_script = MaybeDirectHandle::<Script>::from_maybe_handle(
                CompilationCacheScriptLookupResult::script(&raw const lookup_result),
            );
        }
        if maybe_result.is_null() {
            maybe_result =
                MaybeDirectHandle::<SharedFunctionInfo>::from_maybe_handle(BackgroundCompileTask::finalize_script(
                    task,
                    isolate,
                    DirectHandle::<String>::from_handle(source),
                    script_details,
                    maybe_cached_script,
                ));
            let mut result = DirectHandle::<SharedFunctionInfo>::new();
            if maybe_result.to_handle(&raw mut result) {
                // Get a new is_compiled_scope off the result before the task's data
                // (including the persistent handles owned by its IsCompiledScope) are
                // released.
                shared_function_info::IsCompiledScope::assign_move(
                    is_compiled_scope,
                    &mut SharedFunctionInfo::is_compiled_scope_isolate(result.arrow().arrow().arrow(), isolate),
                );
                if BackgroundCompileTask::flags(task).produce_compile_hints() {
                    Script::set_produce_compile_hints(
                        cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                            result.arrow().arrow().arrow(),
                        ))
                        .arrow(),
                        true,
                    );
                }
                // Add compiled code to the isolate cache.
                CompilationCache::put_script(
                    compilation_cache,
                    source,
                    BackgroundCompileTask::flags(task).outer_language_mode(),
                    result,
                );
            }
        }
        ScriptStreamingData::release(streaming_data);
        maybe_result
    }

    /// Create a shared function info object for the given function literal
    /// node (the code may be lazily compiled).
    pub unsafe fn get_shared_function_info<IsolateT: Copy, T: Copy>(
        literal: *mut FunctionLiteral,
        script: DirectHandle<Script>,
        isolate: *mut IsolateT,
    ) -> DirectHandle<SharedFunctionInfo>
    where
        Handle<SharedFunctionInfo>: handles::New<Tagged<SharedFunctionInfo>, *mut IsolateT>,
        IsolateT: ForSandbox + ast_value_factory::Factory<T> + GetAndIncNextUniqueSfiId,
        DirectHandle<UncompiledData>: New<Tagged<UncompiledData>, IsolateT>,
        Tagged<String>: modules::Handle<IsolateT, String>,
        ProducedPreparseData: Serialize<IsolateT>,
        FactoryBase<T>: factory_base::ReadOnlyRoots
            + AllocateRawWithImmortalMap
            + factory_base::Isolate<IsolateT>
            + EmptyString
            + NewRawStringWithMap<SeqOneByteString>
            + NewRawStringWithMap<SeqTwoByteString>,
        ExposedTrustedObject: InitAndPublish<IsolateT>,
        Tagged<UncompiledDataWithPreparseData>: ast::DirectHandle<IsolateT, UncompiledDataWithPreparseData>,
        DirectHandle<SharedFunctionInfo>: IndirectHandle<IsolateT, SharedFunctionInfo>,
        T: AllocateRaw + AllocationTypeForInPlaceInternalizableString,
        *const SharedFunctionInfo: factory_base::DirectHandle<IsolateT, SharedFunctionInfo>,
        SharedFunctionInfo: CreateAndSetUncompiledData<IsolateT>,
    {
        // If we're parallel compiling functions, we might already have attached a SFI
        // to this literal.
        if !FunctionLiteral::shared_function_info(literal).base.is_null() {
            return DirectHandle::from_handle(FunctionLiteral::shared_function_info(literal));
        }
        // Precondition: code has been parsed and scopes have been analyzed.
        // Find any previously allocated shared function info for the given literal.
        let maybe_existing = MaybeDirectHandle::<SharedFunctionInfo>::from_maybe_handle(
            Script::find_shared_function_info::<IsolateT>(script, isolate, literal),
        );
        // If we found an existing shared function info, return it.
        let mut existing = DirectHandle::<SharedFunctionInfo>::new();
        if maybe_existing.to_handle(&raw mut existing) {
            // If the function has been uncompiled (bytecode flushed) it will have lost
            // any preparsed data. If we produced preparsed data during this compile for
            // this function, replace the uncompiled data with one that includes it.
            if !FunctionLiteral::produced_preparse_data(literal).is_null()
                && SharedFunctionInfo::has_uncompiled_data_without_preparse_data(
                    existing.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<IsolateT>(isolate),
                )
            {
                let existing_uncompiled_data =
                    <DirectHandle<UncompiledData> as New<Tagged<UncompiledData>, IsolateT>>::new(
                        SharedFunctionInfo::uncompiled_data(
                            existing.arrow().arrow().arrow(),
                            IsolateForSandbox::new::<IsolateT>(isolate),
                        ),
                        isolate,
                    );
                // Use existing uncompiled data's inferred name as it may be more
                // accurate than the literal we preparsed.
                let inferred_name = <Tagged<String> as modules::Handle<IsolateT, String>>::handle(
                    UncompiledData::inferred_name(existing_uncompiled_data.arrow().arrow().arrow()),
                    isolate,
                );
                let preparse_data = <ProducedPreparseData as Serialize<IsolateT>>::serialize(
                    FunctionLiteral::produced_preparse_data(literal),
                    isolate,
                );
                let new_uncompiled_data =
                    DirectHandle::<UncompiledData>::from_direct_handle_uncompiled_data_with_preparse_data(
                        FactoryBase::<T>::new_uncompiled_data_with_preparse_data::<IsolateT>(
                            <IsolateT as ast_value_factory::Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                            DirectHandle::<String>::from_handle(inferred_name),
                            UncompiledData::start_position(existing_uncompiled_data.arrow().arrow().arrow()),
                            UncompiledData::end_position(existing_uncompiled_data.arrow().arrow().arrow()),
                            DirectHandle::<PreparseData>::from_handle(preparse_data),
                        ),
                    );
                SharedFunctionInfo::set_uncompiled_data(
                    existing.arrow().arrow().arrow(),
                    new_uncompiled_data.deref(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            return existing;
        }
        // Allocate a shared function info object which will be compiled lazily.
        let result =
            DirectHandle::<SharedFunctionInfo>::from_handle(FactoryBase::<T>::new_shared_function_info_for_literal::<
                IsolateT,
            >(
                <IsolateT as ast_value_factory::Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                literal,
                script,
                false,
            ));
        result
    }
}

pub trait New<T, U>: Sized {
    unsafe fn new(object: T, isolate: *mut U) -> Self;
}

pub trait Serialize<T>: Sized {
    unsafe fn serialize(this: *mut ProducedPreparseData, isolate: *mut T) -> Handle<PreparseData>;
}

impl Compiler {
    /// Generate and return optimized code for OSR. The empty handle is returned
    /// either on failure, or after spawning a concurrent OSR task (in which case
    /// a future OSR request will pick up the resulting code object).
    pub unsafe fn compile_optimized_osr(
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
        osr_offset: BytecodeOffset,
        mode: ConcurrencyMode,
        code_kind: CodeKind,
    ) -> MaybeHandle<Code> {
        if Isolate::serializer_enabled(isolate) {
            return MaybeHandle::new();
        }
        if SharedFunctionInfo::optimization_disabled(
            JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
            code_kind,
        ) {
            return MaybeHandle::new();
        }
        // TODO(chromium:1031479): Currently, OSR triggering mechanism is tied to the
        // bytecode array. So, it might be possible to mark closure in one native
        // context and optimize a closure from a different native context. So check if
        // there is a feedback vector before OSRing. We don't expect this to happen
        // often.
        if !JSFunction::has_feedback_vector(function.arrow().arrow().arrow()) {
            return MaybeHandle::new();
        }
        CompilerTracer::trace_optimize_osr_started(isolate, function, osr_offset, mode);
        let result =
            get_or_compile_optimized(isolate, function, mode, code_kind, osr_offset, CompileResultBehavior::Default);
        if result.base.is_null() {
            CompilerTracer::trace_optimize_osr_unavailable(isolate, function, osr_offset, mode);
        } else {
            CompilerTracer::trace_optimize_osr_available(isolate, function, osr_offset, mode);
        }
        result
    }

    /// Dispose a job without finalization.
    pub unsafe fn dispose_turbofan_compilation_job(isolate: *mut Isolate, job: *mut TurbofanCompilationJob) {
        let function = DirectHandle::<JSFunction>::from_handle(OptimizedCompilationInfo::closure(
            TurbofanCompilationJob::compilation_info(job),
        ));
        JSFunction::set_tiering_in_progress(
            function.arrow().arrow().arrow(),
            isolate,
            false,
            OptimizedCompilationInfo::osr_offset(TurbofanCompilationJob::compilation_info(job)),
        );
        CompilerTracer::trace_flushed_turbofan_compile(
            isolate,
            function,
            OptimizedCompilationInfo::is_osr(TurbofanCompilationJob::compilation_info(job)),
        );
    }

    /// Finalize and install Turbofan code from a previously run job.
    pub unsafe fn finalize_turbofan_compilation_job(job: *mut TurbofanCompilationJob, isolate: *mut Isolate) {
        let _state = rt::scoped(VMState::<{ StateTag::COMPILER as u16 }>::new(isolate));
        let compilation_info = TurbofanCompilationJob::compilation_info(job);
        let _timer = rt::scoped(TimerEventScope::<TimerEventRecompileSynchronous>::new(isolate));
        let function = DirectHandle::<JSFunction>::from_handle(OptimizedCompilationInfo::closure(compilation_info));
        let shared =
            DirectHandle::<SharedFunctionInfo>::from_handle(OptimizedCompilationInfo::shared_info(compilation_info));
        let use_result = !OptimizedCompilationInfo::discard_result_for_testing(compilation_info);
        let osr_offset = OptimizedCompilationInfo::osr_offset(compilation_info);
        if SharedFunctionInfo::has_break_info(shared.arrow().arrow().arrow(), isolate) {
            Self::dispose_turbofan_compilation_job(isolate, job);
            return;
        }
        // 1) Optimization on the concurrent thread may have failed.
        // 2) The function may have already been optimized by OSR.  Simply continue.
        //    Except when OSR already disabled optimization for some reason.
        // 3) The code may have already been invalidated due to dependency change.
        // 4) InstructionStream generation may have failed.
        if matches!(CompilationJob::state(job as *const CompilationJob), CompilationJobState::ReadyToFinalize) {
            if SharedFunctionInfo::optimization_disabled(shared.arrow().arrow().arrow(), CodeKind::TURBOFAN_JS) {
                TurbofanCompilationJob::retry_optimization(
                    job,
                    SharedFunctionInfo::disabled_optimization_reason(shared.arrow().arrow().arrow()),
                );
            } else if matches!(
                OptimizedCompilationJob::finalize_job(job as *mut OptimizedCompilationJob, isolate),
                CompilationJobStatus::SUCCEEDED
            ) {
                TurbofanCompilationJob::record_compilation_stats(job, ConcurrencyMode::Concurrent, isolate);
                TurbofanCompilationJob::record_function_compilation(job, CodeTag::Function, isolate);
                if use_result {
                    JSFunction::set_tiering_in_progress(
                        function.arrow().arrow().arrow(),
                        isolate,
                        false,
                        OptimizedCompilationInfo::osr_offset(TurbofanCompilationJob::compilation_info(job)),
                    );
                    if is_osr(osr_offset) {
                        OptimizedOSRCodeCache::insert(
                            isolate,
                            OptimizedCompilationInfo::closure(compilation_info).deref(),
                            OptimizedCompilationInfo::osr_offset(compilation_info),
                            OptimizedCompilationInfo::code(compilation_info).deref(),
                            OptimizedCompilationInfo::function_context_specializing(compilation_info),
                        );
                    } else if !OptimizedCompilationInfo::function_context_specializing(compilation_info) {
                        SharedFunctionInfo::set_function_context_independent_compiled(
                            shared.arrow().arrow().arrow(),
                            true,
                        );
                    }
                    CompilerTracer::trace_completed_job(isolate, compilation_info);
                    if is_osr(osr_offset) {
                        CompilerTracer::trace_optimize_osr_finished(isolate, function, osr_offset);
                    } else {
                        JSFunction::update_optimized_code(
                            function.arrow().arrow().arrow(),
                            isolate,
                            OptimizedCompilationInfo::code(compilation_info).deref(),
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                    }
                }
                return;
            }
        }
        CompilerTracer::trace_aborted_job(
            isolate,
            compilation_info,
            OptimizedCompilationJob::prepare_in_ms(job as *const OptimizedCompilationJob),
            OptimizedCompilationJob::execute_in_ms(job as *const OptimizedCompilationJob),
            OptimizedCompilationJob::finalize_in_ms(job as *const OptimizedCompilationJob),
        );
        if use_result {
            JSFunction::set_tiering_in_progress(
                function.arrow().arrow().arrow(),
                isolate,
                false,
                OptimizedCompilationInfo::osr_offset(TurbofanCompilationJob::compilation_info(job)),
            );
        }
    }

    /// Dispose a Maglev compile job.
    pub unsafe fn dispose_maglev_compilation_job(job: *mut MaglevCompilationJob, isolate: *mut Isolate) {
        let function = DirectHandle::<JSFunction>::from_handle(MaglevCompilationJob::function(job));
        CompilerTracer::trace_flushed_maglev_compile(isolate, function, MaglevCompilationJob::is_osr(job));
        JSFunction::set_tiering_in_progress(
            function.arrow().arrow().arrow(),
            isolate,
            false,
            MaglevCompilationJob::osr_offset(job),
        );
    }

    /// Finalize and install Maglev code from a previously run job.
    pub unsafe fn finalize_maglev_compilation_job(job: *mut MaglevCompilationJob, isolate: *mut Isolate) {
        let _state = rt::scoped(VMState::<{ StateTag::COMPILER as u16 }>::new(isolate));
        let function = DirectHandle::<JSFunction>::from_handle(MaglevCompilationJob::function(job));
        let osr_offset = MaglevCompilationJob::osr_offset(job);
        if matches!(CompilationJob::state(job as *const CompilationJob), CompilationJobState::Failed) {
            abort_maglev_compilation_job(isolate, function, osr_offset, (*job).bailout_reason);
            return;
        }
        if JSFunction::active_tier_is_turbofan(
            function.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(isolate),
        ) && !MaglevCompilationJob::is_osr(job)
        {
            abort_maglev_compilation_job(isolate, function, osr_offset, BailoutReason::Cancelled);
            return;
        }
        // Discard code compiled for a discarded native context without finalization.
        if NativeContext::is_detached(JSFunction::native_context(function.arrow().arrow().arrow()).arrow()) {
            abort_maglev_compilation_job(isolate, function, osr_offset, BailoutReason::DetachedNativeContext);
            return;
        }
        let status = OptimizedCompilationJob::finalize_job(job as *mut OptimizedCompilationJob, isolate);
        if matches!(status, CompilationJobStatus::SUCCEEDED) {
            let shared = DirectHandle::<SharedFunctionInfo>::with_object(
                JSFunction::shared(function.arrow().arrow().arrow()),
                isolate,
            );
            if SharedFunctionInfo::has_break_info(shared.arrow().arrow().arrow(), isolate) {
                Self::dispose_maglev_compilation_job(job, isolate);
                return;
            }
            // Note the finalized InstructionStream object has already been installed on
            // the function by MaglevCompilationJob::finalize_job_impl.

            let code = DirectHandle::<Code>::from_handle(MaglevCompilationJob::code(job).to_handle_checked());
            if !MaglevCompilationJob::is_osr(job) {
                JSFunction::update_optimized_code(
                    MaglevCompilationJob::function(job).arrow().arrow(),
                    isolate,
                    code.deref(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            if is_osr(osr_offset) {
                OptimizedOSRCodeCache::insert(
                    isolate,
                    function.deref(),
                    osr_offset,
                    code.deref(),
                    MaglevCompilationJob::specialize_to_function_context(job),
                );
            } else if !MaglevCompilationJob::specialize_to_function_context(job) {
                SharedFunctionInfo::set_function_context_independent_compiled(shared.arrow().arrow().arrow(), true);
            }
            record_maglev_function_compilation(
                isolate,
                function,
                cast::<DirectHandle<Code>, DirectHandle<AbstractCode>, AbstractCode, Code>(code),
            );
            MaglevCompilationJob::record_compilation_stats(job, isolate);
            if V8_FLAGS.profile_guided_optimization.to_bool()
                && SharedFunctionInfo::cached_tiering_decision(shared.arrow().arrow().arrow()) as i32
                    <= CachedTieringDecision::EarlySparkplug as i32
            {
                SharedFunctionInfo::set_cached_tiering_decision(
                    shared.arrow().arrow().arrow(),
                    CachedTieringDecision::EarlyMaglev,
                );
            }
            CompilerTracer::trace_finish_maglev_compile(
                isolate,
                function,
                MaglevCompilationJob::is_osr(job),
                OptimizedCompilationJob::prepare_in_ms(job as *const OptimizedCompilationJob),
                OptimizedCompilationJob::execute_in_ms(job as *const OptimizedCompilationJob),
                OptimizedCompilationJob::finalize_in_ms(job as *const OptimizedCompilationJob),
            );
            JSFunction::set_tiering_in_progress(function.arrow().arrow().arrow(), isolate, false, osr_offset);
        } else {
            abort_maglev_compilation_job(isolate, function, osr_offset, (*job).bailout_reason);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Give the compiler a chance to perform low-latency initialization tasks of
    /// the given {function} on its instantiation. Note that only the runtime will
    /// offer this chance, optimized closure instantiation will not call this.
    pub unsafe fn post_instantiation(
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
        is_compiled_scope: *mut shared_function_info::IsCompiledScope,
    ) {
        let shared = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(function.arrow().arrow().arrow()),
            isolate,
        );
        // If code is compiled to bytecode, then allocate a
        // feedback and check for optimized code.
        if (*is_compiled_scope).is_compiled() && SharedFunctionInfo::has_bytecode_array(shared.arrow().arrow().arrow())
        {
            // Don't reset budget if there is a closure feedback cell array already. We
            // are just creating a new closure that shares the same feedback cell.
            JSFunction::initialize_feedback_cell(isolate, function, is_compiled_scope, false);
        }
        if SharedFunctionInfo::is_toplevel(shared.arrow().arrow().arrow())
            || SharedFunctionInfo::is_wrapped(shared.arrow().arrow().arrow())
        {
            // If it's a top-level script, report compilation to the debugger.
            let script = DirectHandle::<Script>::with_object(
                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                    shared.arrow().arrow().arrow(),
                )),
                isolate,
            );
            Debug::on_after_compile(Isolate::debug(isolate), script);
            let mut trace_event_unique_category_group_enabled =
                acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC4797.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled.is_null() {
                trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
                    TraceEventHelper::get_tracing_controller(),
                    c"disabled-by-default-devtools.v8-source-rundown".as_ptr(),
                );
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC4797.p(),
                    trace_event_unique_category_group_enabled as usize as isize,
                );
            }
            let source_rundown_enabled = (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8)
                as i32
                & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                    | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                != 0;
            if source_rundown_enabled {
                Script::trace_script_rundown(script.arrow().arrow().arrow());
            }
            let mut trace_event_unique_category_group_enabled_2 =
                acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC4802.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled_2.is_null() {
                trace_event_unique_category_group_enabled_2 = TracingController::dyn_get_category_group_enabled(
                    TraceEventHelper::get_tracing_controller(),
                    c"disabled-by-default-devtools.v8-source-rundown-sources".as_ptr(),
                );
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC4802.p(),
                    trace_event_unique_category_group_enabled_2 as usize as isize,
                );
            }
            let source_rundown_sources_enabled =
                (relaxed_load_i8(trace_event_unique_category_group_enabled_2 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0;
            if source_rundown_sources_enabled {
                Script::trace_script_rundown_sources(script.arrow().arrow().arrow());
            }
        }
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC4797: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC4802: rt::Global<isize> = rt::Global::new(0);

impl ScriptStreamingData {
    // ----------------------------------------------------------------------------
    // Implementation of ScriptStreamingData

    pub unsafe fn construct(
        this: *mut Self,
        mut source_stream: unique_ptr<ExternalSourceStreamBase, default_delete<ExternalSourceStreamBase>>,
        encoding: StreamedSourceEncoding,
    ) {
        let _source_stream = rt::guard(&raw mut source_stream);
        (*this).source_stream =
            unique_ptr::<ExternalSourceStreamBase, default_delete<ExternalSourceStreamBase>>::new_move(
                &raw mut source_stream,
            );
        (*this).encoding = encoding;
        (*this).task = unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::new();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::destroy_2::<()>(
            &raw mut (*this).task,
        );
        unique_ptr::<ExternalSourceStreamBase, default_delete<ExternalSourceStreamBase>>::destroy::<(), (), ()>(
            &raw mut (*this).source_stream,
        );
    }
}

rt::forward!(ScriptStreamingData as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl ScriptStreamingData {
    pub unsafe fn release(this: *mut Self) {
        unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::reset::<()>(
            &raw mut (*this).task,
            std::ptr::null_mut::<BackgroundCompileTask>(),
        );
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/codegen/compiler.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
