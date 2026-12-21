// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/compiler.cc, src/codegen/compiler.h

use std::marker::PhantomData;
use std::ptr;
use crate::builtin_definitions::builtin;
use crate::imports::stdout;
use crate::include::v8_callbacks::ModifyCodeGenerationFromStringsResult;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_extension::Extension;
use crate::include::v8_internal::{KB, MB};
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_script::{
    BufferPolicy, CachedData, CompilationDetails, ExternalSourceStream, ExternalSourceStreamBase, InMemoryCacheResult,
    NoCacheReason, ScriptCompiler, ScriptCompilerCompileOptions, ScriptType, StreamedSource, StreamedSourceEncoding,
};
use crate::include::v8_unwinder::StateTag;
use crate::include::v8_value::Value;
use crate::lib::atomic::{AtomicBaseFalse, __atomic_base, __cxx_atomic_base_impl, __cxx_atomic_impl, atomic};
use crate::lib::iterator::{eq_wrap_iter, ne_ptr___wrap_iter};
use crate::lib::memory::{
    DefaultDeleteArray, NewWithEntryIndex, UniquePtrArray, allocator, default_delete, make_unique, make_unique_with_n,
    unique_ptr,
};
use crate::lib::optional::{NULLOPT, OptionalFnFunction_4, OptionalTimedHistogramScope, optional_2};
use crate::lib::string::string;
use crate::lib::unordered_map::{UnorderedMapScopeInfoHandle, UnorderedMapScopeInfoTagged, eq};
use crate::lib::utility::{exchange, pair};
use crate::lib::vector::{
    DeferredFinalizationJobDataList, FinalizeUnoptimizedCompilationDataList, VectorBytecodeArray, vector,
};
use crate::src::api::api::Utils;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::ast_value_factory::{AstRawString, Internalize};
use crate::src::ast::scopes::{DeclarationScope, DeserializationMode};
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::logging::{check, check_eq, check_eq_4, check_eq_5, check_implies, unreachable, v8_fatal};
use crate::src::base::macros::{Use, use_};
use crate::src::base::platform::elapsed_timer::{ElapsedTimer, ScopedTimer};
use crate::src::base::platform::platform::{
    PreventNonDefaultParameters, Stack, Thread, ThreadOptions, default_current_frame_address,
};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{AllowAllocation, CreateSourcePositions, ReportStatisticsMode};
use crate::src::base::vector::Vector;
use crate::src::baseline::baseline::{can_compile_with_baseline, generate_baseline_code};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::background_merge_task::{
    BackgroundMergeTask, BackgroundMergeTaskState, NewCompiledDataForCachedSfi,
};
use crate::src::codegen::bailout_reason::{BailoutReason, get_bailout_reason};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::pending_optimization_table::ManualOptimizationTable;
use crate::src::codegen::reloc_info::{RelocInfo, RelocIterator};
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::codegen::unoptimized_compilation_info::UnoptimizedCompilationInfo;
use crate::src::common::assert_scope::{DisallowGarbageCollection, DisallowJavascriptExecution};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationType, CachedTieringDecision, ConcurrencyMode, FUNCTION_LITERAL_ID_TOP_LEVEL,
    GarbageCollectionReason, HeapObjectReferenceType, LanguageMode, NO_SOURCE_POSITION, NativesFlag, ParseRestriction,
    ParsingWhileDebugging, RELAXED_LOAD, RELAXED_STORE, RELEASE_STORE, REPLMode, STACK_SPACE_REQUIRED_FOR_COMPILATION,
    ScopeType, ThreadKind, construct_language_mode, is_concurrent, is_synchronous, to_string_concurrency_mode,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::turbofan::IsScriptAvailable;
use crate::src::compiler::turbofan_enabled::new_compilation_job;
use crate::src::copies::base::logging::{cmp_eq_impl_lhs_heap_object, cmp_eq_impl_lhs_shared_function_info};
use crate::src::copies::lib::memory::{make_unique_background_compile_task, make_unique_persistent_handles};
use crate::src::diagnostics::code_tracer::CodeTracerScope;
use crate::src::execution::frames::{DebuggableStackFrameIterator, FrameSummary};
use crate::src::execution::interrupts_scope::PostponeInterruptsScope;
use crate::src::execution::isolate::{
    Isolate, NullContextScope, StackLimitCheck, assign_return_on_exception, throw_new_error,
};
use crate::src::execution::local_isolate::{LocalIsolate, MutexGuardIfOffThread};
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged, direct_handle_tagged_local_isolate, handle,
    handle_local_heap, handle_local_isolate, indirect_handle_with_isolate,
};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::handles::persistent_handles::{PersistentHandles, PersistentHandlesScope};
use crate::src::heap::factory::JSFunctionBuilder;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::{ParkingThread, UnparkedScope};
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::interpreter::{Interpreter, InterpreterCompilationJob};
use crate::src::interpreter::prototype_assignment_sequence_builder::GetSharedFunctionInfo;
use crate::src::logging::code_events::CodeTag;
use crate::src::logging::counters::{AggregatedHistogramTimerScope, NestedTimedHistogram, TimedHistogram};
use crate::src::logging::counters_scopes::{LazyTimedHistogramScope, NestedTimedHistogramScope, TimedHistogramScope};
use crate::src::logging::log::{
    TimerEventCompileCode, TimerEventOptimizeCode, TimerEventRecompileSynchronous, TimerEventScope, V8FileLogger, log,
};
use crate::src::logging::runtime_call_stats::{RuntimeCallStats, WorkerThreadRuntimeCallStats};
use crate::src::maglev::maglev_concurrent_dispatcher::MaglevCompilationJob;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{CastTraitsImpl, cast, is, try_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, code_kind_is_stored_in_optimized_code_cache, code_kind_to_string};
use crate::src::objects::compilation_cache_table::{CompilationCacheScriptLookupResult, InfoCellPair};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::debug_objects::CoverageInfo;
use crate::src::objects::feedback_cell::{ClosureCountTransition, FeedbackCell};
use crate::src::objects::feedback_vector::{FeedbackMetadata, FeedbackVector, FeedbackVectorSpec};
use crate::src::objects::fixed_array::{
    ArrayList, DEFAULT_MODE, FixedArray, TaggedArrayBase, TrustedFixedArray, WeakArrayList, WeakFixedArray,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::heap_object::{
    CastTraitsMap, CastTraitsScopeInfo, HeapObject, is_bytecode_array, is_bytecode_array_heap_object, is_fixed_array,
    is_fixed_array_heap_object, is_js_error, is_native_context_heap_object,
    is_object_boilerplate_description_heap_object, is_scope_info_heap_object, is_script, is_script_heap_object,
    is_shared_function_info_heap_object, is_string,
};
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
    IsCompiledScope, SharedFunctionInfo, SharedFunctionInfoScriptIterator, UncompiledData,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SharedStringAccessGuardIfNeeded, String};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion, make_weak};
use crate::src::objects::tagged_impl::{TaggedImpl, print, short_print};
use crate::src::objects::union::{MaybeObject, Union};
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parser::Parser;
use crate::src::parsing::parsing::{parse_any, parse_program_scope_info};
use crate::src::parsing::pending_compilation_error_handler::{MessageDetails, PendingCompilationErrorHandler, SetString};
use crate::src::parsing::preparse_data::ConsumedPreparseData;
use crate::src::parsing::scanner::{DebugMagicCommentLocations, Utf16CharacterStream};
use crate::src::parsing::scanner_character_streams::ScannerStream;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::snapshot::code_serializer::{AlignedCachedData, CodeSerializer, OffThreadDeserializeData};
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS,
    TraceEventHelper,
};
use crate::src::utils::identity_map::CanonicalHandlesMap;
use crate::src::utils::utils::{BytecodeOffset, get_current_stack_position, printf, printf_io_file};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::base::thread_id::ThreadId, src::common::assert_scope::AllowCompilation, src::common::globals::MAX_INT,
    src::objects::code_kind::code_kind_is_optimized_js_function,
};

#[inline]
pub unsafe fn is_maglev_enabled() -> bool { V8_FLAGS.maglev.to_value() }

#[inline]
pub unsafe fn is_maglev_osr_enabled() -> bool { is_maglev_enabled() && V8_FLAGS.maglev_osr.to_value() }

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
    pub vptr: Ptr<rt::Table>,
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
        Self { vptr: Ptr::new(rt::table!(COMPILATION_JOB_VTABLE)), state: initial_state }
    }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn state(&self) -> CompilationJobState { self.state }

    #[inline]
    pub unsafe fn update_state(
        &self,
        status: CompilationJobStatus,
        next_state: CompilationJobState,
    ) -> CompilationJobStatus {
        match status {
            CompilationJobStatus::SUCCEEDED => {
                self.m().state = next_state;
            }
            CompilationJobStatus::FAILED => {
                self.m().state = CompilationJobState::Failed;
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
    type_info: ptr::null(),
    slots: CompilationJobVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub parse_info: Ptr<ParseInfo>,
    pub compilation_info: Ptr<UnoptimizedCompilationInfo>,
    pub time_taken_to_execute: TimeDelta,
    pub time_taken_to_finalize: TimeDelta,
}

rt::derives!(UnoptimizedCompilationJob, base: CompilationJob);

impl UnoptimizedCompilationJob {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<UnoptimizedCompilationJobVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CompilationJob::destroy(self); }

    #[inline]
    pub unsafe fn new(
        stack_limit: usize,
        parse_info: Ptr<ParseInfo>,
        compilation_info: Ptr<UnoptimizedCompilationInfo>,
    ) -> Self {
        let mut this = Self {
            base: CompilationJob::new(CompilationJobState::ReadyToExecute),
            stack_limit,
            parse_info,
            compilation_info,
            time_taken_to_execute: TimeDelta::new(),
            time_taken_to_finalize: TimeDelta::new(),
        };
        this.vptr = Ptr::new(rt::table!(UNOPTIMIZED_COMPILATION_JOB_VTABLE));
        this
    }

    #[inline]
    // DCHECK_NOT_NULL(parse_info);
    pub unsafe fn parse_info(&self) -> Ptr<ParseInfo> { self.parse_info }

    #[inline]
    pub unsafe fn compilation_info(&self) -> Ptr<UnoptimizedCompilationInfo> { self.compilation_info }

    #[inline]
    pub unsafe fn stack_limit(&self) -> usize { self.stack_limit }

    #[inline]
    pub unsafe fn time_taken_to_execute(&self) -> TimeDelta { self.time_taken_to_execute }

    #[inline]
    pub unsafe fn time_taken_to_finalize(&self) -> TimeDelta { self.time_taken_to_finalize }

    #[inline]
    pub unsafe fn clear_parse_info(&self) { self.m().parse_info = Ptr::null(); }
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
        type_info: ptr::null(),
        slots: UnoptimizedCompilationJobVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub compiler_name: Ptr<i8>,
}

rt::derives!(OptimizedCompilationJob, base: CompilationJob);

impl OptimizedCompilationJob {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<OptimizedCompilationJobVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CompilationJob::destroy(self); }

    #[inline]
    pub unsafe fn new(compiler_name: Ptr<i8>, initial_state: CompilationJobState) -> Self {
        let mut this = Self {
            base: CompilationJob::new(initial_state),
            time_taken_to_prepare: TimeDelta::new(),
            time_taken_to_execute: TimeDelta::new(),
            time_taken_to_finalize: TimeDelta::new(),
            timer: ElapsedTimer::new(),
            compiler_name,
        };
        this.vptr = Ptr::new(rt::table!(OPTIMIZED_COMPILATION_JOB_VTABLE));
        this.timer.start();
        this
    }

    #[inline]
    pub unsafe fn prepare_in_ms(&self) -> f64 { self.time_taken_to_prepare.in_milliseconds_f() }

    #[inline]
    pub unsafe fn execute_in_ms(&self) -> f64 { self.time_taken_to_execute.in_milliseconds_f() }

    #[inline]
    pub unsafe fn finalize_in_ms(&self) -> f64 { self.time_taken_to_finalize.in_milliseconds_f() }

    #[inline]
    pub unsafe fn elapsed_time(&self) -> TimeDelta { self.timer.elapsed() }

    /// Overridden by the actual implementation.
    #[inline(always)]
    pub unsafe fn prepare_job_impl(&self, isolate: Ptr<Isolate>) -> CompilationJobStatus {
        CompilationJobStatus::from_raw(((*self.p().cast::<Ptr<OptimizedCompilationJobVtable>>()).prepare_job_impl)(
            self.p().raw(),
            isolate.raw(),
        ))
    }

    #[inline(always)]
    pub unsafe fn execute_job_impl(
        &self,
        stats: Ptr<RuntimeCallStats>,
        local_heap: Ptr<LocalIsolate>,
    ) -> CompilationJobStatus {
        CompilationJobStatus::from_raw(((*self.p().cast::<Ptr<OptimizedCompilationJobVtable>>()).execute_job_impl)(
            self.p().raw(),
            stats.raw(),
            local_heap.raw(),
        ))
    }

    #[inline(always)]
    pub unsafe fn finalize_job_impl(&self, isolate: Ptr<Isolate>) -> CompilationJobStatus {
        CompilationJobStatus::from_raw(((*self.p().cast::<Ptr<OptimizedCompilationJobVtable>>()).finalize_job_impl)(
            self.p().raw(),
            isolate.raw(),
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
        type_info: ptr::null(),
        slots: OptimizedCompilationJobVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub isolate: Ptr<Isolate>,
    pub compilation_info: Ptr<OptimizedCompilationInfo>,
    pub trace_id: usize,
}

rt::derives!(TurbofanCompilationJob, base: OptimizedCompilationJob);

impl TurbofanCompilationJob {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TurbofanCompilationJobVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { OptimizedCompilationJob::destroy(self); }

    #[inline]
    pub unsafe fn compilation_info(&self) -> Ptr<OptimizedCompilationInfo> { self.compilation_info }

    #[inline(always)]
    pub unsafe fn dyn_finalize_order(&self) -> i32 {
        ((*self.p().cast::<Ptr<TurbofanCompilationJobVtable>>()).finalize_order)(self.p().raw())
    }

    /// Only used for concurrent builtin generation, which needs to be
    /// deterministic and reproducible.
    #[inline]
    pub unsafe fn finalize_order(&self) -> i32 { unreachable!() }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline(always)]
    pub unsafe fn dyn_dispose_on_main_thread(&self) {
        ((*self.p().cast::<Ptr<TurbofanCompilationJobVtable>>()).dispose_on_main_thread)(self.p().raw())
    }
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
    pub dispose_on_main_thread: unsafe fn(*mut TurbofanCompilationJob),
}

pub static TURBOFAN_COMPILATION_JOB_VTABLE: rt::Const<(rt::VTable<TurbofanCompilationJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurbofanCompilationJobVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            prepare_job_impl: |p0, p1| rt::pure_virtual(),
            execute_job_impl: |p0, p1, p2| rt::pure_virtual(),
            finalize_job_impl: |p0, p1| rt::pure_virtual(),
            finalize_order: |p0| unsafe { (*p0).finalize_order() },
            dispose_on_main_thread: |p0| unsafe { (*p0).dispose_on_main_thread() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizeUnoptimizedCompilationData {
    pub time_taken_to_execute: TimeDelta,
    pub time_taken_to_finalize: TimeDelta,
    pub function_handle: Handle_2<SharedFunctionInfo>,
    pub coverage_info: MaybeHandle<CoverageInfo>,
}

impl FinalizeUnoptimizedCompilationData {
    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
        function_handle: Handle_2<SharedFunctionInfo>,
        coverage_info: MaybeHandle<CoverageInfo>,
        time_taken_to_execute: TimeDelta,
        time_taken_to_finalize: TimeDelta,
    ) -> Self {
        Self { time_taken_to_execute, time_taken_to_finalize, function_handle, coverage_info }
    }

    #[inline]
    pub unsafe fn function_handle(&self) -> Handle_2<SharedFunctionInfo> { self.function_handle }

    #[inline]
    pub unsafe fn coverage_info(&self) -> MaybeDirectHandle<CoverageInfo> {
        MaybeDirectHandle::from_maybe_handle(self.coverage_info)
    }

    #[inline]
    pub unsafe fn time_taken_to_execute(&self) -> TimeDelta { self.time_taken_to_execute }

    #[inline]
    pub unsafe fn time_taken_to_finalize(&self) -> TimeDelta { self.time_taken_to_finalize }
}

rt::forward!(FinalizeUnoptimizedCompilationData as NewWithEntryIndex<Ptr<Isolate>, Handle_2<SharedFunctionInfo>, MaybeHandle<CoverageInfo>, TimeDelta, TimeDelta>: new(isolate: Ptr<Isolate>, function_handle: Handle_2<SharedFunctionInfo>, coverage_info: MaybeHandle<CoverageInfo>, time_taken_to_execute: TimeDelta, time_taken_to_finalize: TimeDelta) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredFinalizationJobData {
    pub function_handle: Handle_2<SharedFunctionInfo>,
    pub job: unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>,
}

impl DeferredFinalizationJobData {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { function_handle: other.function_handle, job: unique_ptr::new_move(other.job.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.job.destroy::<(), (), (), ()>(); }
}

rt::forward!(DeferredFinalizationJobData as NewWithZone<Ptr<DeferredFinalizationJobData>, false, (), (), (), false>: new(other: Ptr<DeferredFinalizationJobData>) -> Self = Self::new_move);

impl DeferredFinalizationJobData {
    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
        function_handle: DirectHandle<SharedFunctionInfo>,
        mut job: unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>,
    ) -> Self {
        let _job = rt::guard(job.p());
        let this = Self { function_handle: Handle_2::new(), job: unique_ptr::new() };
        unreachable!()
    }

    #[inline]
    pub unsafe fn function_handle(self) -> Handle_2<SharedFunctionInfo> { self.function_handle }

    #[inline]
    pub unsafe fn job(self) -> Ptr<UnoptimizedCompilationJob> { self.job.get() }
}

/// A wrapper around a OptimizedCompilationInfo that detaches the Handles from
/// the underlying PersistentHandlesScope and stores them in info on
/// destruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationHandleScope {
    pub persistent: PersistentHandlesScope,
    pub info: Ptr<OptimizedCompilationInfo>,
}

impl CompilationHandleScope {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, info: Ptr<OptimizedCompilationInfo>) {
        self.persistent.construct(isolate);
        self.m().info = info;
    }
}

impl rt::Destroy for CompilationHandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompilationHandleScope) { CompilationHandleScope::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTask {
    /// Data needed for parsing and compilation. These need to be initialized
    /// before the compilation starts.
    pub isolate_for_local_isolate: Ptr<Isolate>,
    pub flags: UnoptimizedCompileFlags,
    pub compile_state: UnoptimizedCompileState,
    pub character_stream: unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    pub stack_size: i32,
    pub worker_thread_runtime_call_stats: Ptr<WorkerThreadRuntimeCallStats>,
    pub timer: Ptr<TimedHistogram>,
    pub compilation_details: Ptr<CompilationDetails>,
    /// Data needed for merging onto the main thread after background finalization.
    pub persistent_handles: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    pub outer_function_sfi: MaybeHandle<SharedFunctionInfo>,
    pub script: Handle_2<Script>,
    pub is_compiled_scope: IsCompiledScope,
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
    pub compile_hint_callback_data: Ptr<rt::c_void>,
}

impl BackgroundCompileTask {
    #[inline]
    // DCHECK_NOT_NULL(persistent_handles.get());
    pub unsafe fn new_persistent_handle<T: Copy>(&self, obj: Tagged<T>) -> Handle_2<T> {
        self.persistent_handles.new_handle(obj)
    }

    #[inline]
    pub unsafe fn flags(&self) -> UnoptimizedCompileFlags { self.flags }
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
    unsafe fn destroy(this: *mut ScriptStreamingData) { ScriptStreamingData::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundDeserializeTask {
    pub isolate_for_local_isolate: Ptr<Isolate>,
    pub cached_data: AlignedCachedData,
    pub off_thread_data: OffThreadDeserializeData,
    pub background_merge_task: BackgroundMergeTask,
    pub timer: Ptr<TimedHistogram>,
    pub background_time_in_microseconds: isize,
}

impl BackgroundDeserializeTask {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.background_merge_task.destroy();
        self.off_thread_data.destroy();
        self.cached_data.destroy();
    }

    #[inline]
    pub unsafe fn rejected(&self) -> bool { self.cached_data.rejected() }

    #[inline]
    pub unsafe fn background_time_in_microseconds(&self) -> isize { self.background_time_in_microseconds }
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
    pub unsafe fn trace_start_baseline_compile(isolate: Ptr<Isolate>, shared: DirectHandle<SharedFunctionInfo>) {
        if !V8_FLAGS.trace_baseline.to_value() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
        Self::print_trace_prefix_shared_function_info(scope.p(), c"compiling method".p(), shared, CodeKind::BASELINE);
        Self::print_trace_suffix(scope.p());
    }

    #[inline]
    pub unsafe fn trace_start_maglev_compile(
        isolate: Ptr<Isolate>,
        function: DirectHandle<JSFunction>,
        osr: bool,
        mode: ConcurrencyMode,
    ) {
        if !V8_FLAGS.trace_opt.to_value() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
        Self::print_trace_prefix_js_function(scope.p(), c"compiling method".p(), function, CodeKind::MAGLEV);
        if osr {
            printf_io_file(scope.file(), c" OSR".p(), rt::va!());
        }
        printf_io_file(scope.file(), c", mode: %s".p(), rt::va!(to_string_concurrency_mode(mode)));
        Self::print_trace_suffix(scope.p());
    }

    #[inline]
    pub unsafe fn trace_prepare_job(isolate: Ptr<Isolate>, info: Ptr<OptimizedCompilationInfo>, mode: ConcurrencyMode) {
        if !V8_FLAGS.trace_opt.to_value() || !info.is_optimizing() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
        Self::print_trace_prefix(scope.p(), c"compiling method".p(), info);
        if info.is_osr() {
            printf_io_file(scope.file(), c" OSR".p(), rt::va!());
        }
        printf_io_file(scope.file(), c", mode: %s".p(), rt::va!(to_string_concurrency_mode(mode)));
        Self::print_trace_suffix(scope.p());
    }

    #[inline]
    pub unsafe fn trace_optimize_osr_started(
        isolate: Ptr<Isolate>,
        function: DirectHandle<JSFunction>,
        osr_offset: BytecodeOffset,
        mode: ConcurrencyMode,
    ) {
        if !V8_FLAGS.trace_osr.to_value() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
        printf_io_file(
            scope.file(),
            c"[OSR - compilation started. function: %s, osr offset: %d, mode: %s]\n".p(),
            rt::va!(
                rt::scoped(function.debug_name_c_str()).0.get(),
                osr_offset.to_int(),
                to_string_concurrency_mode(mode)
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_optimize_osr_finished(
        isolate: Ptr<Isolate>,
        function: DirectHandle<JSFunction>,
        osr_offset: BytecodeOffset,
    ) {
        if !V8_FLAGS.trace_osr.to_value() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
        printf_io_file(
            scope.file(),
            c"[OSR - compilation finished. function: %s, osr offset: %d]\n".p(),
            rt::va!(rt::scoped(function.debug_name_c_str()).0.get(), osr_offset.to_int()),
        );
    }

    #[inline]
    pub unsafe fn trace_optimize_osr_available(
        isolate: Ptr<Isolate>,
        function: DirectHandle<JSFunction>,
        osr_offset: BytecodeOffset,
        mode: ConcurrencyMode,
    ) {
        if !V8_FLAGS.trace_osr.to_value() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
        printf_io_file(
            scope.file(),
            c"[OSR - available (compilation completed or cache hit). function: %s, osr offset: %d, mode: %s]\n".p(),
            rt::va!(
                rt::scoped(function.debug_name_c_str()).0.get(),
                osr_offset.to_int(),
                to_string_concurrency_mode(mode)
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_optimize_osr_unavailable(
        isolate: Ptr<Isolate>,
        function: DirectHandle<JSFunction>,
        osr_offset: BytecodeOffset,
        mode: ConcurrencyMode,
    ) {
        if !V8_FLAGS.trace_osr.to_value() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
        printf_io_file(
            scope.file(),
            c"[OSR - unavailable (failed or in progress). function: %s, osr offset: %d, mode: %s]\n".p(),
            rt::va!(
                rt::scoped(function.debug_name_c_str()).0.get(),
                osr_offset.to_int(),
                to_string_concurrency_mode(mode)
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_finish_turbofan_compile(
        isolate: Ptr<Isolate>,
        info: Ptr<OptimizedCompilationInfo>,
        ms_creategraph: f64,
        ms_optimize: f64,
        ms_codegen: f64,
    ) {
        // DCHECK(v8_flags.trace_opt);
        rt::dcheck!(info.is_optimizing());
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
        Self::print_trace_prefix(scope.p(), c"completed compiling".p(), info);
        if info.is_osr() {
            printf_io_file(scope.file(), c" OSR".p(), rt::va!());
        }
        printf_io_file(
            scope.file(),
            c" - took %0.3f, %0.3f, %0.3f ms".p(),
            rt::va!(ms_creategraph, ms_optimize, ms_codegen),
        );
        Self::print_trace_suffix(scope.p());
    }

    #[inline]
    pub unsafe fn trace_finish_baseline_compile(
        isolate: Ptr<Isolate>,
        shared: DirectHandle<SharedFunctionInfo>,
        ms_timetaken: f64,
    ) {
        if !V8_FLAGS.trace_baseline.to_value() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
        Self::print_trace_prefix_shared_function_info(
            scope.p(),
            c"completed compiling".p(),
            shared,
            CodeKind::BASELINE,
        );
        printf_io_file(scope.file(), c" - took %0.3f ms".p(), rt::va!(ms_timetaken));
        Self::print_trace_suffix(scope.p());
    }

    #[inline]
    pub unsafe fn trace_finish_maglev_compile(
        isolate: Ptr<Isolate>,
        function: DirectHandle<JSFunction>,
        osr: bool,
        ms_prepare: f64,
        ms_execute: f64,
        ms_finalize: f64,
    ) {
        if !V8_FLAGS.trace_opt.to_value() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
        Self::print_trace_prefix_js_function(scope.p(), c"completed compiling".p(), function, CodeKind::MAGLEV);
        if osr {
            printf_io_file(scope.file(), c" OSR".p(), rt::va!());
        }
        printf_io_file(
            scope.file(),
            c" - took %0.3f, %0.3f, %0.3f ms".p(),
            rt::va!(ms_prepare, ms_execute, ms_finalize),
        );
        Self::print_trace_suffix(scope.p());
    }

    #[inline]
    pub unsafe fn trace_aborted_maglev_compile(
        isolate: Ptr<Isolate>,
        function: DirectHandle<JSFunction>,
        bailout_reason: BailoutReason,
    ) {
        if !V8_FLAGS.trace_opt.to_value() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
        Self::print_trace_prefix_js_function(scope.p(), c"aborted compiling".p(), function, CodeKind::MAGLEV);
        printf_io_file(scope.file(), c" because: %s".p(), rt::va!(get_bailout_reason(bailout_reason)));
        Self::print_trace_suffix(scope.p());
    }

    #[inline]
    pub unsafe fn trace_flushed_maglev_compile(isolate: Ptr<Isolate>, function: DirectHandle<JSFunction>, osr: bool) {
        if !V8_FLAGS.trace_opt.to_value() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
        Self::print_trace_prefix_js_function(scope.p(), c"flushed compiling".p(), function, CodeKind::MAGLEV);
        if osr {
            printf_io_file(scope.file(), c" OSR".p(), rt::va!());
        }
        Self::print_trace_suffix(scope.p());
    }

    #[inline]
    pub unsafe fn trace_flushed_turbofan_compile(isolate: Ptr<Isolate>, function: DirectHandle<JSFunction>, osr: bool) {
        if !V8_FLAGS.trace_opt.to_value() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
        Self::print_trace_prefix_js_function(scope.p(), c"flushed compiling".p(), function, CodeKind::TURBOFAN_JS);
        if osr {
            printf_io_file(scope.file(), c" OSR".p(), rt::va!());
        }
        Self::print_trace_suffix(scope.p());
    }

    #[inline]
    pub unsafe fn trace_completed_job(isolate: Ptr<Isolate>, info: Ptr<OptimizedCompilationInfo>) {
        if !V8_FLAGS.trace_opt.to_value() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
        Self::print_trace_prefix(scope.p(), c"completed optimizing".p(), info);
        if info.is_osr() {
            printf_io_file(scope.file(), c" OSR".p(), rt::va!());
        }
        Self::print_trace_suffix(scope.p());
    }

    #[inline]
    pub unsafe fn trace_aborted_job(
        isolate: Ptr<Isolate>,
        info: Ptr<OptimizedCompilationInfo>,
        ms_prepare: f64,
        ms_execute: f64,
        ms_finalize: f64,
    ) {
        if !V8_FLAGS.trace_opt.to_value() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
        Self::print_trace_prefix(scope.p(), c"aborted optimizing".p(), info);
        if info.is_osr() {
            printf_io_file(scope.file(), c" OSR".p(), rt::va!());
        }
        printf_io_file(scope.file(), c" because: %s".p(), rt::va!(get_bailout_reason(info.bailout_reason())));
        printf_io_file(
            scope.file(),
            c" - took %0.3f, %0.3f, %0.3f ms".p(),
            rt::va!(ms_prepare, ms_execute, ms_finalize),
        );
        Self::print_trace_suffix(scope.p());
    }

    #[inline]
    pub unsafe fn trace_optimized_code_cache_hit(
        isolate: Ptr<Isolate>,
        function: DirectHandle<JSFunction>,
        osr_offset: BytecodeOffset,
        code_kind: CodeKind,
    ) {
        if !V8_FLAGS.trace_opt.to_value() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
        Self::print_trace_prefix_js_function(scope.p(), c"found optimized code for".p(), function, code_kind);
        if is_osr(osr_offset) {
            printf_io_file(scope.file(), c" at OSR bytecode offset %d".p(), rt::va!(osr_offset.to_int()));
        }
        Self::print_trace_suffix(scope.p());
    }

    #[inline]
    pub unsafe fn print_trace_prefix(
        scope: Ptr<CodeTracerScope>,
        header: Ptr<i8>,
        info: Ptr<OptimizedCompilationInfo>,
    ) {
        Self::print_trace_prefix_js_function(
            scope,
            header,
            DirectHandle::from_handle(info.closure()),
            info.code_kind(),
        );
    }

    #[inline]
    pub unsafe fn print_trace_prefix_js_function(
        scope: Ptr<CodeTracerScope>,
        header: Ptr<i8>,
        function: DirectHandle<JSFunction>,
        code_kind: CodeKind,
    ) {
        printf_io_file(scope.file(), c"[%s ".p(), rt::va!(header));
        short_print(function.deref().base.base, scope.file());
        printf_io_file(scope.file(), c" (target %s)".p(), rt::va!(code_kind_to_string(code_kind)));
    }

    #[inline]
    pub unsafe fn print_trace_prefix_shared_function_info(
        scope: Ptr<CodeTracerScope>,
        header: Ptr<i8>,
        shared: DirectHandle<SharedFunctionInfo>,
        code_kind: CodeKind,
    ) {
        printf_io_file(scope.file(), c"[%s ".p(), rt::va!(header));
        short_print(shared.deref().base.base, scope.file());
        printf_io_file(scope.file(), c" (target %s)".p(), rt::va!(code_kind_to_string(code_kind)));
    }

    #[inline]
    pub unsafe fn print_trace_suffix(scope: Ptr<CodeTracerScope>) {
        printf_io_file(scope.file(), c"]\n".p(), rt::va!());
    }
}

impl Compiler {
    pub unsafe fn log_function_compilation(
        isolate: Ptr<Isolate>,
        code_type: CodeTag,
        script: DirectHandle<Script>,
        shared: DirectHandle<SharedFunctionInfo>,
        vector: DirectHandle<FeedbackVector>,
        abstract_code: DirectHandle<AbstractCode>,
        kind: CodeKind,
        time_taken_ms: f64,
    ) {
        // DCHECK_NE(*abstract_code, Cast<AbstractCode>(*BUILTIN_CODE(isolate, compile_lazy)));
        // Log the code generation. If source information is available include
        // script name and line number. Check explicitly whether logging is
        // enabled as finding the line number is not free.
        if !isolate.is_logging_code_creation() {
            return;
        }
        let mut info = ScriptPositionInfo::new();
        Script::get_position_info_script(script, shared.start_position(), info.p(), OffsetFlag::WithOffset);
        let line_num = info.line.wrapping_add(1);
        let column_num = info.column.wrapping_add(1);
        let script_name = <DirectHandle<String>>::with_object(
            if is_string(script.name()) {
                cast::<String, Object, _, Tagged<String>>(script.name())
            } else {
                <Tagged<String>>::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).empty_string())
            },
            isolate,
        );
        let log_tag = V8FileLogger::to_native_by_script(code_type, script.deref());
        isolate.logger().code_create_event_shared_function_info_with_line(
            log_tag,
            abstract_code,
            shared,
            <DirectHandle<Name>>::from_direct_handle(script_name),
            line_num,
            column_num,
        );
        if !vector.is_null() {
            log!(isolate, feedback_vector_event(vector.deref(), abstract_code.deref()));
        }
        if !V8_FLAGS.log_function_events.to_value() {
            return;
        }
        rt::scoped!(string, name = string::new());
        match kind {
            CodeKind::INTERPRETED_FUNCTION => {
                name.assign_str_2(c"interpreter".p());
            }
            CodeKind::BASELINE => {
                name.assign_str_2(c"baseline".p());
            }
            CodeKind::MAGLEV => {
                name.assign_str_2(c"maglev".p());
            }
            CodeKind::TURBOFAN_JS => {
                name.assign_str_2(c"turbofan".p());
            }
            _ => {
                unreachable!();
            }
        }
        match code_type {
            CodeTag::Eval => {
                name.add_assign_2(c"-eval".p());
            }
            CodeTag::Script | CodeTag::Function => {}
            _ => {
                unreachable!();
            }
        }
        let debug_name = <DirectHandle<String>>::from_handle(SharedFunctionInfo::debug_name(
            isolate,
            shared,
            AllowAllocation::new(true),
        ));
        if V8_FLAGS.log.to_value() {
            isolate.v8_file_logger().function_event(
                name.c_str(),
                script.id(),
                time_taken_ms,
                shared.start_position(),
                shared.end_position(),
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
        let script_origin_options = cast::<Script, Object, _, Tagged<Script>>(script).origin_options();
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
    pub unsafe fn execute_job(&self) -> CompilationJobStatus {
        // Delegate to the underlying implementation.
        rt::dcheck!(matches!(CompilationJob::state(self), CompilationJobState::ReadyToExecute));
        let _t = rt::scoped(ScopedTimer::new(if V8_FLAGS.log_function_events.to_value() {
            self.time_taken_to_execute.p()
        } else {
            Ptr::null()
        }));
        self.update_state(
            self.p().cast::<InterpreterCompilationJob>().execute_job_impl(),
            CompilationJobState::ReadyToFinalize,
        )
    }

    /// Finalizes the compile job. Must be called on the main thread.
    pub unsafe fn finalize_job(
        &self,
        shared_info: DirectHandle<SharedFunctionInfo>,
        isolate: Ptr<Isolate>,
    ) -> CompilationJobStatus {
        rt::dcheck!(ThreadId::current().eq(isolate.thread_id()));
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        // Delegate to the underlying implementation.
        rt::dcheck!(matches!(CompilationJob::state(self), CompilationJobState::ReadyToFinalize));
        let _t = rt::scoped(ScopedTimer::new(if V8_FLAGS.log_function_events.to_value() {
            self.time_taken_to_finalize.p()
        } else {
            Ptr::null()
        }));
        self.update_state(
            self.p().cast::<InterpreterCompilationJob>().finalize_job_impl(shared_info, isolate),
            CompilationJobState::Succeeded,
        )
    }

    /// Finalizes the compile job. Can be called on a background thread, and might
    /// return RETRY_ON_MAIN_THREAD if the finalization can't be run on the
    /// background thread, and should instead be retried on the foreground thread.
    pub unsafe fn finalize_job_local_isolate(
        &self,
        shared_info: DirectHandle<SharedFunctionInfo>,
        isolate: Ptr<LocalIsolate>,
    ) -> CompilationJobStatus {
        // Delegate to the underlying implementation.
        rt::dcheck!(matches!(CompilationJob::state(self), CompilationJobState::ReadyToFinalize));
        let _t = rt::scoped(ScopedTimer::new(if V8_FLAGS.log_function_events.to_value() {
            self.time_taken_to_finalize.p()
        } else {
            Ptr::null()
        }));
        self.update_state(
            self.p().cast::<InterpreterCompilationJob>().finalize_job_impl_local_isolate(shared_info, isolate),
            CompilationJobState::Succeeded,
        )
    }
}

pub unsafe fn log_unoptimized_compilation(
    isolate: Ptr<Isolate>,
    shared: DirectHandle<SharedFunctionInfo>,
    code_type: CodeTag,
    time_taken_to_execute: TimeDelta,
    time_taken_to_finalize: TimeDelta,
) {
    // DCHECK(shared->has_bytecode_array());
    let abstract_code = <DirectHandle<AbstractCode>>::with_object(
        cast::<AbstractCode, BytecodeArray, _, Tagged<AbstractCode>>(shared.get_bytecode_array_isolate(isolate)),
        isolate,
    );
    let time_taken_ms = time_taken_to_execute.in_milliseconds_f() + time_taken_to_finalize.in_milliseconds_f();
    let script =
        <DirectHandle<Script>>::with_object(cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()), isolate);
    Compiler::log_function_compilation(
        isolate,
        code_type,
        script,
        shared,
        DirectHandle::new(),
        abstract_code,
        CodeKind::INTERPRETED_FUNCTION,
        time_taken_ms,
    );
}

impl OptimizedCompilationJob {
    // ----------------------------------------------------------------------------
    // Implementation of OptimizedCompilationJob

    pub unsafe fn prepare_job(&self, isolate: Ptr<Isolate>) -> CompilationJobStatus {
        rt::dcheck!(ThreadId::current().eq(isolate.thread_id()));
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        // Delegate to the underlying implementation.
        rt::dcheck!(matches!(CompilationJob::state(self), CompilationJobState::ReadyToPrepare));
        let _t = rt::scoped(ScopedTimer::new(self.time_taken_to_prepare.p()));
        self.update_state(self.prepare_job_impl(isolate), CompilationJobState::ReadyToExecute)
    }

    pub unsafe fn execute_job(
        &self,
        stats: Ptr<RuntimeCallStats>,
        local_isolate: Ptr<LocalIsolate>,
    ) -> CompilationJobStatus {
        rt::dcheck!(
            !(!local_isolate.is_null() && !local_isolate.is_main_thread()) || local_isolate.heap_mut().is_parked()
        );
        // Delegate to the underlying implementation.
        rt::dcheck!(matches!(CompilationJob::state(self), CompilationJobState::ReadyToExecute));
        let _t = rt::scoped(ScopedTimer::new(self.time_taken_to_execute.p()));
        self.update_state(self.execute_job_impl(stats, local_isolate), CompilationJobState::ReadyToFinalize)
    }

    pub unsafe fn finalize_job(&self, isolate: Ptr<Isolate>) -> CompilationJobStatus {
        rt::dcheck!(ThreadId::current().eq(isolate.thread_id()));
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        // Delegate to the underlying implementation.
        rt::dcheck!(matches!(CompilationJob::state(self), CompilationJobState::ReadyToFinalize));
        let _t = rt::scoped(ScopedTimer::new(self.time_taken_to_finalize.p()));
        self.update_state(self.finalize_job_impl(isolate), CompilationJobState::Succeeded)
    }

    pub unsafe fn collect_retained_maps(
        ret: Ptr<SmallVector<Handle_2<Map>, 8>>,
        code: DirectHandle<Code>,
        mut canonical_handles: unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>,
    ) {
        let _canonical_handles = rt::guard(canonical_handles.p());
        // DCHECK(code->is_optimized_code());
        // DCHECK_NOT_NULL(canonical_handles);
        ret.construct();
        let _maps = rt::guard(ret);
        let mode_mask = RelocInfo::embedded_object_mode_mask();
        {
            rt::local!(it = RelocIterator::construct_with_code(code.deref(), mode_mask));
            while !it.done() {
                // DCHECK(RelocInfo::is_embedded_object_mode(it.rinfo()->rmode()));
                let target_object = it.rinfo().target_object();
                if Code::is_weak_object_in_optimized_code(target_object) {
                    let mut map = <Tagged<Map>>::new();
                    if try_cast::<
                        Map,
                        HeapObject,
                        _,
                        _,
                        CastTraitsImpl<Map>,
                        CastTraitsMap,
                        (),
                        _,
                        CastTraitsMap,
                        (),
                        _,
                        _,
                        _,
                        _,
                    >(target_object, map.p())
                    {
                        // Every weak map embedded in optimized code was canonicalized into
                        // `canonical_handles` during compilation. Reuse its existing canonical
                        // PersistentHandle location and clear the map entry (`*entry =
                        // nullptr`) to deduplicate subsequent RelocInfo occurrences;
                        // `canonical_handles` is consumed and cleared at the end of this pass.
                        let entry = canonical_handles.find_tagged(TaggedObject::from_tagged_impl(map.base.base));
                        rt::dcheck!(!entry.is_null());
                        let location = exchange::<_, _, Ptr<Ptr<rt::c_void>>>(entry, Ptr::to(&mut Ptr::null()));
                        if !location.is_null() {
                            ret.push_back(Handle_2::<Map>::with_location(location));
                        }
                    }
                }
                it.next();
            }
        }
        canonical_handles.clear();
        core::mem::forget(_maps);
    }

    /// Register weak object to optimized code dependencies.
    pub unsafe fn register_weak_objects_in_optimized_code(
        &self,
        isolate: Ptr<Isolate>,
        context: DirectHandle<NativeContext>,
        code: DirectHandle<Code>,
        maps: Vector<Handle_2<Map>>,
    ) {
        isolate.heap_mut().add_retained_maps(context, maps);
        code.set_can_have_weak_objects(true);
    }
}

pub unsafe fn get_next_trace_id() -> usize {
    // Define a global counter for optimized compile trace ids, which
    // counts in the top 32 bits of a uint64_t. This will be mixed into
    // the TurbofanCompilationJob `this` pointer, which hopefully will
    // make the ids unique enough even when the job memory is reused
    // for future jobs.
    (NEXT_TRACE_ID.p().post_inc(0) as usize) << 32
}

/// Define a global counter for optimized compile trace ids, which
/// counts in the top 32 bits of a uint64_t. This will be mixed into
/// the TurbofanCompilationJob `this` pointer, which hopefully will
/// make the ids unique enough even when the job memory is reused
/// for future jobs.
pub static NEXT_TRACE_ID: rt::Global<atomic<u32, __atomic_base<u32>>> =
    rt::Global::new(atomic::<u32, __atomic_base<u32>> {
        base: __atomic_base::<u32> {
            base: AtomicBaseFalse::<u32, __cxx_atomic_base_impl<u32>> {
                __a: __cxx_atomic_impl::<u32, __cxx_atomic_base_impl<u32>> {
                    base: __cxx_atomic_base_impl::<u32> { __a_value: 4200006096 },
                    _of: PhantomData,
                },
                _of: PhantomData,
            },
        },
        _of: PhantomData,
    });

impl TurbofanCompilationJob {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        compilation_info: Ptr<OptimizedCompilationInfo>,
        initial_state: CompilationJobState,
    ) {
        *self.p().cast::<OptimizedCompilationJob>().m() = OptimizedCompilationJob::new(c"Turbofan".p(), initial_state);
        self.m().vptr = Ptr::new(rt::table!(TURBOFAN_COMPILATION_JOB_VTABLE));
        self.m().isolate = isolate;
        self.m().compilation_info = compilation_info;
        self.m().trace_id = get_next_trace_id() ^ self.p().raw() as usize;
    }

    /// Report a transient failure, try again next time. Should only be called on
    /// optimization compilation jobs.
    pub unsafe fn retry_optimization(&self, reason: BailoutReason) -> CompilationJobStatus {
        rt::dcheck!(self.compilation_info.is_optimizing());
        self.compilation_info.retry_optimization(reason);
        self.update_state(CompilationJobStatus::FAILED, CompilationJobState::Failed)
    }

    /// Report a persistent failure, disable future optimization on the function.
    /// Should only be called on optimization compilation jobs.
    pub unsafe fn abort_optimization(&self, reason: BailoutReason) -> CompilationJobStatus {
        rt::dcheck!(self.compilation_info.is_optimizing());
        self.compilation_info.abort_optimization(reason);
        self.update_state(CompilationJobStatus::FAILED, CompilationJobState::Failed)
    }

    pub unsafe fn cancel(&self) { self.compilation_info.mark_cancelled(); }

    /// Does what the destructor could only do on the main thread. Afterwards it
    /// can run on any thread.
    pub unsafe fn dispose_on_main_thread(&self) { self.compilation_info.dispose_on_main_thread(self.isolate); }

    pub unsafe fn record_compilation_stats(&self, mode: ConcurrencyMode, isolate: Ptr<Isolate>) {
        rt::dcheck!(self.compilation_info().is_optimizing());
        let shared = <DirectHandle<SharedFunctionInfo>>::from_handle(self.compilation_info().shared_info());
        if V8_FLAGS.trace_opt.to_value() || V8_FLAGS.trace_opt_stats.to_value() {
            let ms_creategraph = self.time_taken_to_prepare.in_milliseconds_f();
            let ms_optimize = self.time_taken_to_execute.in_milliseconds_f();
            let ms_codegen = self.time_taken_to_finalize.in_milliseconds_f();
            if V8_FLAGS.trace_opt.to_value() {
                CompilerTracer::trace_finish_turbofan_compile(
                    isolate,
                    self.compilation_info(),
                    ms_creategraph,
                    ms_optimize,
                    ms_codegen,
                );
            }
            if V8_FLAGS.trace_opt_stats.to_value() {
                *COMPILATION_TIME.p().m() += ms_creategraph + ms_optimize + ms_codegen;
                *COMPILED_FUNCTIONS.p().m() = (*COMPILED_FUNCTIONS.p()).wrapping_add(1);
                let v = shared.source_size();
                *CODE_SIZE.p().m() = (*CODE_SIZE.p()).wrapping_add(v);
                printf(
                    c"[turbofan] Compiled: %d functions with %d byte source size in %fms.\n".p(),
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
        let elapsed_microseconds = self.elapsed_time().in_microseconds() as i32;
        let counters = isolate.counters();
        counters.turbofan_ticks().add_sample((self.compilation_info().tick_counter().current_ticks() / 1000) as i32);
        if self.compilation_info().is_osr() {
            counters.turbofan_osr_prepare().add_sample(self.time_taken_to_prepare.in_microseconds() as i32);
            counters.turbofan_osr_execute().add_sample(self.time_taken_to_execute.in_microseconds() as i32);
            counters.turbofan_osr_finalize().add_sample(self.time_taken_to_finalize.in_microseconds() as i32);
            counters.turbofan_osr_total_time().add_sample(elapsed_microseconds);
            return;
        }
        rt::dcheck!(!self.compilation_info().is_osr());
        counters.turbofan_optimize_prepare().add_sample(self.time_taken_to_prepare.in_microseconds() as i32);
        counters.turbofan_optimize_execute().add_sample(self.time_taken_to_execute.in_microseconds() as i32);
        counters.turbofan_optimize_finalize().add_sample(self.time_taken_to_finalize.in_microseconds() as i32);
        counters.turbofan_optimize_total_time().add_sample(elapsed_microseconds);
        // Compute foreground / background time.
        let time_background = TimeDelta::new();
        let time_foreground = self.time_taken_to_prepare.add(self.time_taken_to_finalize);
        match mode {
            ConcurrencyMode::Concurrent => {
                time_background.add_assign(self.time_taken_to_execute);
                counters.turbofan_optimize_concurrent_total_time().add_sample(elapsed_microseconds);
            }
            ConcurrencyMode::Synchronous => {
                counters.turbofan_optimize_non_concurrent_total_time().add_sample(elapsed_microseconds);
                time_foreground.add_assign(self.time_taken_to_execute);
            }
        }
        counters.turbofan_optimize_total_background().add_sample(time_background.in_microseconds() as i32);
        counters.turbofan_optimize_total_foreground().add_sample(time_foreground.in_microseconds() as i32);
        if V8_FLAGS.profile_guided_optimization.to_value()
            && matches!(shared.cached_tiering_decision(), CachedTieringDecision::EarlyMaglev)
        {
            shared.set_cached_tiering_decision(CachedTieringDecision::EarlyTurbofan);
        }
    }
}

pub static COMPILATION_TIME: rt::Global<f64> = rt::Global::new(0.0);

pub static COMPILED_FUNCTIONS: rt::Global<i32> = rt::Global::new(0);

pub static CODE_SIZE: rt::Global<i32> = rt::Global::new(0);

impl TurbofanCompilationJob {
    pub unsafe fn record_function_compilation(&self, code_type: CodeTag, isolate: Ptr<Isolate>) {
        let abstract_code =
            <DirectHandle<AbstractCode>>::from_handle(cast::<AbstractCode, Code, _, Handle_2<AbstractCode>>(
                self.compilation_info().code(),
            ));
        let time_taken_ms = self.time_taken_to_prepare.in_milliseconds_f()
            + self.time_taken_to_execute.in_milliseconds_f()
            + self.time_taken_to_finalize.in_milliseconds_f();
        let script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(self.compilation_info().shared_info().script()),
            isolate,
        );
        let feedback_vector =
            <DirectHandle<FeedbackVector>>::with_object(self.compilation_info().closure().feedback_vector(), isolate);
        Compiler::log_function_compilation(
            isolate,
            code_type,
            script,
            DirectHandle::from_handle(self.compilation_info().shared_info()),
            feedback_vector,
            abstract_code,
            self.compilation_info().code_kind(),
            time_taken_ms,
        );
    }

    /// Intended for use as a globally unique id in trace events.
    pub unsafe fn trace_id(&self) -> usize {
        // Xor together the this pointer and the optimization id, to try to make the
        // id more unique on platforms where just the `this` pointer is likely to be
        // reused.
        self.trace_id
    }
}

impl Compiler {
    pub unsafe fn install_interpreter_trampoline_copy(
        isolate: Ptr<Isolate>,
        shared_info: DirectHandle<SharedFunctionInfo>,
        log_tag: CodeTag,
    ) {
        rt::dcheck!(isolate.interpreted_frames_native_stack());
        if !is_bytecode_array(shared_info.get_trusted_data(IsolateForSandbox::from_isolate(isolate)).base) {
            // DCHECK(!shared_info->has_interpreter_data(isolate));
            return;
        }
        let bytecode_array =
            <DirectHandle<BytecodeArray>>::with_object(shared_info.get_bytecode_array_isolate(isolate), isolate);
        let code = Builtins::CreateInterpreterEntryTrampolineForProfiling(isolate);
        let interpreter_data = isolate.factory().new_interpreter_data(bytecode_array, code);
        if shared_info.has_baseline_code() {
            shared_info.baseline_code(ACQUIRE_LOAD).set_bytecode_or_interpreter_data(
                TaggedUnion::from_tagged(interpreter_data.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            // is_bytecode_array
            shared_info.set_interpreter_data(isolate, interpreter_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        let script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(shared_info.script()),
            isolate,
        );
        let abstract_code = cast::<AbstractCode, Code, _, DirectHandle<AbstractCode>>(code);
        let mut info = ScriptPositionInfo::new();
        Script::get_position_info_script(script, shared_info.start_position(), info.p(), OffsetFlag::WithOffset);
        let line_num = info.line.wrapping_add(1);
        let column_num = info.column.wrapping_add(1);
        let script_name = <DirectHandle<String>>::with_object(
            if is_string(script.name()) {
                cast::<String, Object, _, Tagged<String>>(script.name())
            } else {
                <Tagged<String>>::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).empty_string())
            },
            isolate,
        );
        isolate.logger().code_create_event_shared_function_info_with_line(
            log_tag,
            abstract_code,
            shared_info,
            <DirectHandle<Name>>::from_direct_handle(script_name),
            line_num,
            column_num,
        );
    }
}

pub unsafe fn install_unoptimized_code<IsolateT: Copy>(
    compilation_info: Ptr<UnoptimizedCompilationInfo>,
    shared_info: DirectHandle<SharedFunctionInfo>,
    isolate: Ptr<IsolateT>,
) where
    FeedbackMetadata: Make<IsolateT>,
{
    // DCHECK(compilation_info->has_bytecode_array());
    // DCHECK(!shared_info->has_bytecode_array());  // Only compiled once.
    // DCHECK(!shared_info->has_feedback_metadata());
    let feedback_metadata = <DirectHandle<FeedbackMetadata>>::from_handle(<FeedbackMetadata as Make<IsolateT>>::make(
        isolate,
        compilation_info.feedback_vector_spec(),
    ));
    shared_info.set_feedback_metadata(feedback_metadata.deref(), RELEASE_STORE, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    shared_info.set_age(0);
    shared_info.set_bytecode_array(compilation_info.bytecode_array().deref());
}

pub trait Make<IsolateT>: Sized {
    unsafe fn make(isolate: Ptr<IsolateT>, spec_: Ptr<FeedbackVectorSpec>) -> Handle_2<FeedbackMetadata>;
}

pub unsafe fn ensure_infos_array_on_script_isolate(
    script: DirectHandle<Script>,
    parse_info: Ptr<ParseInfo>,
    isolate: Ptr<Isolate>,
) {
    // DCHECK(parse_info->flags().is_toplevel());
    let script_infos_len = *Ptr::to(&mut script.infos().ulength()).value_move();
    if script_infos_len > 0 {
        // DCHECK_EQ(script_infos_len, static_cast<uint32_t>(parse_info->max_info_id() + 1));
        return;
    }
    let infos = <DirectHandle<WeakFixedArray>>::from_handle(
        isolate.factory().new_weak_fixed_array(parse_info.max_info_id().wrapping_add(1) as u32, AllocationType::Old),
    );
    script.set_infos(infos.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
}

pub unsafe fn ensure_infos_array_on_script_local_isolate(
    script: DirectHandle<Script>,
    parse_info: Ptr<ParseInfo>,
    isolate: Ptr<LocalIsolate>,
) {
    // DCHECK(parse_info->flags().is_toplevel());
    let script_infos_len = *Ptr::to(&mut script.infos().ulength()).value_move();
    if script_infos_len > 0 {
        // DCHECK_EQ(script_infos_len, static_cast<uint32_t>(parse_info->max_info_id() + 1));
        return;
    }
    let infos = <DirectHandle<WeakFixedArray>>::from_handle(
        isolate.factory().new_weak_fixed_array(parse_info.max_info_id().wrapping_add(1) as u32, AllocationType::Old),
    );
    script.set_infos(infos.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
}

pub unsafe fn update_shared_function_flags_after_compilation(literal: Ptr<FunctionLiteral>) {
    let shared_info = literal.shared_function_info().deref();
    // DCHECK_EQ(shared_info->language_mode(), literal->language_mode());
    // DCHECK_EQ(shared_info->syntax_kind(), literal->syntax_kind());
    // DCHECK_EQ(shared_info->kind(), literal->kind());
    // These fields are all initialised in ParseInfo from the SharedFunctionInfo,
    // and then set back on the literal after parse. Hence, they should already
    // match.
    // DCHECK_EQ(shared_info->requires_instance_members_initializer(),
    //     literal->requires_instance_members_initializer());
    // DCHECK_EQ(shared_info->class_scope_has_private_brand(), literal->class_scope_has_private_brand());
    // DCHECK_EQ(shared_info->has_static_private_methods_or_accessors(),
    //     literal->has_static_private_methods_or_accessors());
    shared_info.set_has_duplicate_parameters(literal.has_duplicate_parameters());
    shared_info.update_and_finalize_expected_nof_properties_from_estimate(literal);
    shared_info.set_scope_info(literal.scope().scope_info().deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
}

/// Finalize a single compilation job. This function can return
/// RETRY_ON_MAIN_THREAD if the job cannot be finalized off-thread, in which case
/// it should be safe to call it again on the main thread with the same job.
pub unsafe fn finalize_single_unoptimized_compilation_job_isolate(
    job: Ptr<UnoptimizedCompilationJob>,
    shared_info: Handle_2<SharedFunctionInfo>,
    isolate: Ptr<Isolate>,
    finalize_unoptimized_compilation_data_list: Ptr<FinalizeUnoptimizedCompilationDataList>,
) -> CompilationJobStatus {
    let compilation_info = job.compilation_info();
    let status = job.finalize_job(DirectHandle::from_handle(shared_info), isolate);
    if matches!(status, CompilationJobStatus::SUCCEEDED) {
        install_unoptimized_code(compilation_info, DirectHandle::from_handle(shared_info), isolate);
        let mut coverage_info = MaybeHandle::<CoverageInfo>::new();
        if compilation_info.has_coverage_info() {
            if !shared_info.has_coverage_info(isolate.get_main_thread_isolate_unsafe()) {
                coverage_info = MaybeHandle::<CoverageInfo>::from_handle(compilation_info.coverage_info());
            }
        }
        finalize_unoptimized_compilation_data_list.emplace_back_ref_2::<Ptr<Ptr<Isolate>>, Ptr<Handle_2<SharedFunctionInfo>>, TimeDelta, TimeDelta, Ptr<Isolate>, Handle_2<SharedFunctionInfo>, MaybeHandle<CoverageInfo>, TimeDelta, TimeDelta, MaybeHandle<CoverageInfo>>(isolate, shared_info, coverage_info, job.time_taken_to_execute(), job.time_taken_to_finalize());
    }
    // DCHECK_IMPLIES(status == CompilationJob::RETRY_ON_MAIN_THREAD, (std::is_same_v<IsolateT, LocalIsolate>));
    status
}

pub unsafe fn finalize_single_unoptimized_compilation_job_local_isolate(
    job: Ptr<UnoptimizedCompilationJob>,
    shared_info: Handle_2<SharedFunctionInfo>,
    isolate: Ptr<LocalIsolate>,
    finalize_unoptimized_compilation_data_list: Ptr<FinalizeUnoptimizedCompilationDataList>,
) -> CompilationJobStatus {
    let compilation_info = job.compilation_info();
    let status = job.finalize_job_local_isolate(DirectHandle::from_handle(shared_info), isolate);
    if matches!(status, CompilationJobStatus::SUCCEEDED) {
        install_unoptimized_code(compilation_info, DirectHandle::from_handle(shared_info), isolate);
        let mut coverage_info = MaybeHandle::<CoverageInfo>::new();
        if compilation_info.has_coverage_info() {
            rt::object!(mutex_guard = MutexGuardIfOffThread::construct(isolate.shared_function_info_access(), isolate));
            if !shared_info.has_coverage_info(isolate.get_main_thread_isolate_unsafe()) {
                coverage_info = MaybeHandle::<CoverageInfo>::from_handle(compilation_info.coverage_info());
            }
        }
        finalize_unoptimized_compilation_data_list.emplace_back_ref_2::<Ptr<Ptr<LocalIsolate>>, Ptr<Handle_2<SharedFunctionInfo>>, TimeDelta, TimeDelta, Ptr<LocalIsolate>, Handle_2<SharedFunctionInfo>, MaybeHandle<CoverageInfo>, TimeDelta, TimeDelta, MaybeHandle<CoverageInfo>>(isolate, shared_info, coverage_info, job.time_taken_to_execute(), job.time_taken_to_finalize());
    }
    // DCHECK_IMPLIES(status == CompilationJob::RETRY_ON_MAIN_THREAD, (std::is_same_v<IsolateT, LocalIsolate>));
    status
}

pub unsafe fn execute_single_unoptimized_compilation_job(
    parse_info: Ptr<ParseInfo>,
    literal: Ptr<FunctionLiteral>,
    script: Handle_2<Script>,
    allocator: Ptr<AccountingAllocator>,
    eager_inner_literals: Ptr<vector<Ptr<FunctionLiteral>, allocator<Ptr<FunctionLiteral>>>>,
    local_isolate: Ptr<LocalIsolate>,
) -> unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>> {
    rt::scoped!(unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>, job = Interpreter::new_compilation_job(parse_info, literal, script, allocator, eager_inner_literals, local_isolate));
    if !matches!(job.execute_job(), CompilationJobStatus::SUCCEEDED) {
        // Compilation failed, return null.
        return unique_ptr::new();
    }
    unique_ptr::new_move(job.p())
}

pub unsafe fn iteratively_execute_and_finalize_unoptimized_compilation_jobs_isolate(
    mut isolate: Ptr<Isolate>,
    script: Handle_2<Script>,
    parse_info: Ptr<ParseInfo>,
    allocator: Ptr<AccountingAllocator>,
    is_compiled_scope: Ptr<IsCompiledScope>,
    finalize_unoptimized_compilation_data_list: Ptr<FinalizeUnoptimizedCompilationDataList>,
    jobs_to_retry_finalization_on_main_thread: Ptr<DeferredFinalizationJobDataList>,
) -> bool {
    DeclarationScope::allocate_scope_infos_isolate(parse_info, DirectHandle::from_handle(script), isolate);
    rt::scoped!(
        vector<Ptr<FunctionLiteral>, allocator<Ptr<FunctionLiteral>>>,
        functions_to_compile = vector::<Ptr<FunctionLiteral>, allocator<Ptr<FunctionLiteral>>>::new()
    );
    functions_to_compile.push_back_move(parse_info.literal());
    let mut compilation_succeeded = true;
    while !functions_to_compile.empty() {
        let literal = *functions_to_compile.back_mut();
        functions_to_compile.pop_back();
        let mut shared_info = literal.shared_function_info();
        // It's possible that compilation of an outer function overflowed the stack,
        // so a literal we'd like to compile won't have its SFI yet. Skip compiling
        // the inner function in that case.
        if shared_info.base.is_null() {
            continue;
        }
        if shared_info.is_compiled() {
            continue;
        }
        rt::scoped!(unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>, job = execute_single_unoptimized_compilation_job(parse_info, literal, script, allocator, functions_to_compile.p(), isolate.as_local_isolate()));
        if !job.to_bool() {
            // Compilation failed presumably because of stack overflow, make sure
            // the shared function info contains uncompiled data for the next
            // compilation attempts.
            if !shared_info.has_uncompiled_data(IsolateForSandbox::from_isolate(isolate)) {
                SharedFunctionInfo::create_and_set_uncompiled_data_isolate(isolate, literal);
            }
            compilation_succeeded = false;
            // Proceed finalizing other functions in case they don't have uncompiled
            // data.
            continue;
        }
        update_shared_function_flags_after_compilation(literal);
        let finalization_status = finalize_single_unoptimized_compilation_job_isolate(
            job.get(),
            shared_info,
            isolate,
            finalize_unoptimized_compilation_data_list,
        );
        match finalization_status {
            CompilationJobStatus::SUCCEEDED => {
                if literal == parse_info.literal() {
                    // Ensure that the top level function is retained.
                    is_compiled_scope.assign_move(Ptr::to(&mut shared_info.is_compiled_scope_isolate(isolate)));
                    // DCHECK(is_compiled_scope->is_compiled());
                }
            }
            CompilationJobStatus::FAILED => {
                compilation_succeeded = false;
                // Proceed finalizing other functions in case they don't have uncompiled
                // data.
            }
            CompilationJobStatus::RETRY_ON_MAIN_THREAD => {
                // This should not happen on the main thread.
                // DCHECK((!std::is_same_v<IsolateT, Isolate>));
                // DCHECK_NOT_NULL(jobs_to_retry_finalization_on_main_thread);
                // Clear the literal and ParseInfo to prevent further attempts to
                // access them.
                job.compilation_info().clear_literal();
                job.clear_parse_info();
                jobs_to_retry_finalization_on_main_thread.emplace_back_ref::<Ptr<Handle_2<SharedFunctionInfo>>, unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>, Ptr<Isolate>, Handle_2<SharedFunctionInfo>>(isolate.p(), shared_info.p(), job.p());
            }
        }
    }
    // Report any warnings generated during compilation.
    if parse_info.pending_error_handler().has_pending_warnings() {
        parse_info.pending_error_handler().prepare_warnings(isolate);
    }
    compilation_succeeded
}

pub unsafe fn iteratively_execute_and_finalize_unoptimized_compilation_jobs_local_isolate(
    mut isolate: Ptr<LocalIsolate>,
    script: Handle_2<Script>,
    parse_info: Ptr<ParseInfo>,
    allocator: Ptr<AccountingAllocator>,
    is_compiled_scope: Ptr<IsCompiledScope>,
    finalize_unoptimized_compilation_data_list: Ptr<FinalizeUnoptimizedCompilationDataList>,
    jobs_to_retry_finalization_on_main_thread: Ptr<DeferredFinalizationJobDataList>,
) -> bool {
    DeclarationScope::allocate_scope_infos_local_isolate(parse_info, DirectHandle::from_handle(script), isolate);
    rt::scoped!(
        vector<Ptr<FunctionLiteral>, allocator<Ptr<FunctionLiteral>>>,
        functions_to_compile = vector::<Ptr<FunctionLiteral>, allocator<Ptr<FunctionLiteral>>>::new()
    );
    functions_to_compile.push_back_move(parse_info.literal());
    let mut compilation_succeeded = true;
    while !functions_to_compile.empty() {
        let literal = *functions_to_compile.back_mut();
        functions_to_compile.pop_back();
        let mut shared_info = literal.shared_function_info();
        // It's possible that compilation of an outer function overflowed the stack,
        // so a literal we'd like to compile won't have its SFI yet. Skip compiling
        // the inner function in that case.
        if shared_info.base.is_null() {
            continue;
        }
        if shared_info.is_compiled() {
            continue;
        }
        rt::scoped!(unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>, job = execute_single_unoptimized_compilation_job(parse_info, literal, script, allocator, functions_to_compile.p(), isolate.as_local_isolate()));
        if !job.to_bool() {
            // Compilation failed presumably because of stack overflow, make sure
            // the shared function info contains uncompiled data for the next
            // compilation attempts.
            if !shared_info.has_uncompiled_data(IsolateForSandbox::from_local_isolate(isolate)) {
                SharedFunctionInfo::create_and_set_uncompiled_data_local_isolate(isolate, literal);
            }
            compilation_succeeded = false;
            // Proceed finalizing other functions in case they don't have uncompiled
            // data.
            continue;
        }
        update_shared_function_flags_after_compilation(literal);
        let finalization_status = finalize_single_unoptimized_compilation_job_local_isolate(
            job.get(),
            shared_info,
            isolate,
            finalize_unoptimized_compilation_data_list,
        );
        match finalization_status {
            CompilationJobStatus::SUCCEEDED => {
                if literal == parse_info.literal() {
                    // Ensure that the top level function is retained.
                    is_compiled_scope.assign_move(Ptr::to(&mut shared_info.is_compiled_scope_local_isolate(isolate)));
                    // DCHECK(is_compiled_scope->is_compiled());
                }
            }
            CompilationJobStatus::FAILED => {
                compilation_succeeded = false;
                // Proceed finalizing other functions in case they don't have uncompiled
                // data.
            }
            CompilationJobStatus::RETRY_ON_MAIN_THREAD => {
                // This should not happen on the main thread.
                // DCHECK((!std::is_same_v<IsolateT, Isolate>));
                // DCHECK_NOT_NULL(jobs_to_retry_finalization_on_main_thread);
                // Clear the literal and ParseInfo to prevent further attempts to
                // access them.
                job.compilation_info().clear_literal();
                job.clear_parse_info();
                jobs_to_retry_finalization_on_main_thread.emplace_back_ref::<Ptr<Handle_2<SharedFunctionInfo>>, unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>, Ptr<LocalIsolate>, Handle_2<SharedFunctionInfo>>(isolate.p(), shared_info.p(), job.p());
            }
        }
    }
    // Report any warnings generated during compilation.
    if parse_info.pending_error_handler().has_pending_warnings() {
        parse_info.pending_error_handler().prepare_warnings(isolate);
    }
    compilation_succeeded
}

pub unsafe fn finalize_deferred_unoptimized_compilation_jobs(
    isolate: Ptr<Isolate>,
    script: DirectHandle<Script>,
    deferred_jobs: Ptr<DeferredFinalizationJobDataList>,
    pending_error_handler: Ptr<PendingCompilationErrorHandler>,
    finalize_unoptimized_compilation_data_list: Ptr<FinalizeUnoptimizedCompilationDataList>,
) -> bool {
    rt::dcheck!(AllowCompilation::is_allowed(isolate));
    if deferred_jobs.empty() {
        return true;
    }
    // TODO(rmcilroy): Clear native context in debug once AsmJS generates doesn't
    // rely on accessing native context during finalization.

    // Finalize the deferred compilation jobs.
    for job in rt::each(deferred_jobs.begin_mut().__i, deferred_jobs.end_mut().__i) {
        let shared_info = job.function_handle();
        if !matches!(
            finalize_single_unoptimized_compilation_job_isolate(
                job.job(),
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
    if pending_error_handler.has_pending_warnings() {
        pending_error_handler.prepare_warnings(isolate);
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
        isolate: Ptr<Isolate>,
        function: DirectHandle<JSFunction>,
        osr_offset: BytecodeOffset,
        code_kind: CodeKind,
    ) -> MaybeHandle<Code> {
        check!(is_osr(osr_offset), c"IsOSR(osr_offset)");
        if !code_kind_is_stored_in_optimized_code_cache(code_kind) {
            return MaybeHandle::new();
        }
        if !function.has_feedback_vector() {
            return MaybeHandle::new();
        }
        let shared = function.shared();
        let mut code = <Tagged<Code>>::new();
        let feedback_vector = function.feedback_vector();
        let bytecode = Handle_2::with_object(shared.get_bytecode_array_isolate(isolate), isolate);
        rt::object!(it = BytecodeArrayIterator::construct(bytecode, osr_offset.to_int()));
        // Bytecode may be different, so make sure we're at a valid OSR entry.
        sbxcheck!(it.current_bytecode_is_valid_osr_entry(), c"it.CurrentBytecodeIsValidOSREntry()");
        let maybe_code = feedback_vector.get_optimized_osr_code(isolate, bytecode, it.get_slot_operand(2));
        if maybe_code.base.base.base.base.base.has_value() {
            code = *maybe_code.value_mut();
        }
        if code.base.is_null() || (code.kind() as u8) < code_kind as u8 {
            return MaybeHandle::new();
        }
        // DCHECK(!code->marked_for_deoptimization());
        // DCHECK(shared->is_compiled());
        // DCHECK(code_kind_is_stored_in_optimized_code_cache(code->kind()));
        // DCHECK(CodeKindCanOSR(code->kind()));
        CompilerTracer::trace_optimized_code_cache_hit(isolate, function, osr_offset, code_kind);
        MaybeHandle::from_handle(handle::<_, Handle_2<Code>>(code, isolate))
    }

    #[inline]
    pub unsafe fn insert(
        isolate: Ptr<Isolate>,
        function: Tagged<JSFunction>,
        osr_offset: BytecodeOffset,
        code: Tagged<Code>,
        is_function_context_specializing: bool,
    ) {
        check!(is_osr(osr_offset), c"IsOSR(osr_offset)");
        let kind = code.kind();
        if !code_kind_is_stored_in_optimized_code_cache(kind) {
            return;
        }
        let feedback_vector = function.feedback_vector();
        // DCHECK(CodeKindCanOSR(kind));
        rt::dcheck!(!is_function_context_specializing);
        let shared = function.shared();
        let bytecode = Handle_2::with_object(shared.get_bytecode_array_isolate(isolate), isolate);
        rt::object!(it = BytecodeArrayIterator::construct(bytecode, osr_offset.to_int()));
        // Bytecode may be different, so make sure we're at a valid OSR entry.
        sbxcheck!(it.current_bytecode_is_valid_osr_entry(), c"it.CurrentBytecodeIsValidOSREntry()");
        feedback_vector.set_optimized_osr_code(isolate, it.get_slot_operand(2), code);
    }
}

/// Runs prepare_job in the proper compilation scopes. Handles will be allocated
/// in a persistent handle scope that is detached and handed off to the
/// {compilation_info} after prepare_job.
pub unsafe fn prepare_job_with_handle_scope(
    job: Ptr<OptimizedCompilationJob>,
    isolate: Ptr<Isolate>,
    compilation_info: Ptr<OptimizedCompilationInfo>,
    mode: ConcurrencyMode,
) -> bool {
    rt::object!(compilation = CompilationHandleScope::construct(isolate, compilation_info));
    CompilerTracer::trace_prepare_job(isolate, compilation_info, mode);
    compilation_info.reopen_and_canonicalize_handles_in_new_scope(isolate);
    matches!(job.prepare_job(isolate), CompilationJobStatus::SUCCEEDED)
}

pub unsafe fn compile_turbofan_not_concurrent(isolate: Ptr<Isolate>, job: Ptr<TurbofanCompilationJob>) -> bool {
    let compilation_info = job.compilation_info();
    rt::dcheck!(matches!(compilation_info.code_kind(), CodeKind::TURBOFAN_JS));
    let _timer = rt::scoped(TimerEventScope::<TimerEventRecompileSynchronous>::new(isolate));
    if !prepare_job_with_handle_scope(job.cast(), isolate, compilation_info, ConcurrencyMode::Synchronous) {
        CompilerTracer::trace_aborted_job(
            isolate,
            compilation_info,
            job.prepare_in_ms(),
            job.execute_in_ms(),
            job.finalize_in_ms(),
        );
        return false;
    }
    if !matches!(
        job.execute_job(isolate.counters().runtime_call_stats(), isolate.main_thread_local_isolate()),
        CompilationJobStatus::SUCCEEDED
    ) {
        CompilerTracer::trace_aborted_job(
            isolate,
            compilation_info,
            job.prepare_in_ms(),
            job.execute_in_ms(),
            job.finalize_in_ms(),
        );
        return false;
    }
    if !matches!(job.finalize_job(isolate), CompilationJobStatus::SUCCEEDED) {
        CompilerTracer::trace_aborted_job(
            isolate,
            compilation_info,
            job.prepare_in_ms(),
            job.execute_in_ms(),
            job.finalize_in_ms(),
        );
        return false;
    }
    // Success!
    job.record_compilation_stats(ConcurrencyMode::Synchronous, isolate);
    rt::dcheck!(!isolate.has_exception());
    if !compilation_info.discard_result_for_testing() {
        if job.compilation_info().is_osr() {
            OptimizedOSRCodeCache::insert(
                isolate,
                compilation_info.closure().deref(),
                compilation_info.osr_offset(),
                compilation_info.code().deref(),
                compilation_info.function_context_specializing(),
            );
        } else {
            if !compilation_info.function_context_specializing() {
                compilation_info.shared_info().set_function_context_independent_compiled(true);
            }
            compilation_info.closure().update_optimized_code(
                isolate,
                compilation_info.code().deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }
    job.record_function_compilation(CodeTag::Function, isolate);
    true
}

pub unsafe fn compile_turbofan_concurrent(
    isolate: Ptr<Isolate>,
    mut job: unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
) -> bool {
    let _job = rt::guard(job.p());
    let compilation_info = job.compilation_info();
    rt::dcheck!(matches!(compilation_info.code_kind(), CodeKind::TURBOFAN_JS));
    let function = <DirectHandle<JSFunction>>::from_handle(compilation_info.closure());
    if !isolate.optimizing_compile_dispatcher().is_queue_available() {
        if V8_FLAGS.trace_concurrent_recompilation.to_value() {
            printf(c"  ** Compilation queue full, will retry optimizing ".p(), rt::va!());
            short_print(function.deref().base.base, *stdout.p());
            printf(c" later.\n".p(), rt::va!());
        }
        return false;
    }
    if isolate.heap_mut().high_memory_pressure() {
        if V8_FLAGS.trace_concurrent_recompilation.to_value() {
            printf(c"  ** High memory pressure, will retry optimizing ".p(), rt::va!());
            short_print(function.deref().base.base, *stdout.p());
            printf(c" later.\n".p(), rt::va!());
        }
        return false;
    }
    let _timer = rt::scoped(TimerEventScope::<TimerEventRecompileSynchronous>::new(isolate));
    if !prepare_job_with_handle_scope(job.get().cast(), isolate, compilation_info, ConcurrencyMode::Concurrent) {
        return false;
    }
    if !compilation_info.discard_result_for_testing() {
        function.set_tiering_in_progress(isolate, true, compilation_info.osr_offset());
    }
    // The background recompile will own this job.
    if !isolate.optimizing_compile_dispatcher().try_queue_for_optimization(job.p()) {
        function.set_tiering_in_progress(isolate, false, compilation_info.osr_offset());
        if V8_FLAGS.trace_concurrent_recompilation.to_value() {
            printf(c"  ** Compilation queue full, will retry optimizing ".p(), rt::va!());
            short_print(function.deref().base.base, *stdout.p());
            printf(c" later.\n".p(), rt::va!());
        }
        return false;
    }
    if V8_FLAGS.trace_concurrent_recompilation.to_value() {
        printf(c"  ** Queued ".p(), rt::va!());
        short_print(function.deref().base.base, *stdout.p());
        printf(c" for concurrent optimization.\n".p(), rt::va!());
    }
    // DCHECK(compilation_info->shared_info()->has_bytecode_array());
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
    rt::dcheck!(code_kind_is_optimized_js_function(code_kind));
    match code_kind {
        CodeKind::TURBOFAN_JS => V8_FLAGS.turbofan.to_value() && shared.passes_filter(V8_FLAGS.turbo_filter.to_value()),
        CodeKind::MAGLEV => is_maglev_enabled() && shared.passes_filter(V8_FLAGS.maglev_filter.to_value()),
        _ => unreachable!(),
    }
}

pub unsafe fn compile_turbofan(
    isolate: Ptr<Isolate>,
    function: Handle_2<JSFunction>,
    shared: DirectHandle<SharedFunctionInfo>,
    mode: ConcurrencyMode,
    osr_offset: BytecodeOffset,
    result_behavior: CompileResultBehavior,
) -> MaybeHandle<Code> {
    let _state = rt::scoped(VMState::<{ StateTag::COMPILER as u16 }>::new(isolate));
    let _optimize_code_timer = rt::scoped(TimerEventScope::<TimerEventOptimizeCode>::new(isolate));
    rt::dcheck!(!isolate.has_exception());
    rt::object!(postpone = PostponeInterruptsScope::construct(isolate, StackGuard::ALL_INTERRUPTS));
    let has_script: IsScriptAvailable =
        if is_script_heap_object(shared.script()) { IsScriptAvailable::Yes } else { IsScriptAvailable::No };
    // BUG(5946): This DCHECK is necessary to make certain that we won't
    // tolerate the lack of a script without bytecode.
    // DCHECK_IMPLIES(has_script == compiler::IsScriptAvailable::No, shared->has_bytecode_array());
    rt::scoped!(unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>, job = new_compilation_job(isolate, function, has_script, osr_offset));
    if matches!(result_behavior, CompileResultBehavior::DiscardForTesting) {
        job.compilation_info().set_discard_result_for_testing();
    }
    if is_osr(osr_offset) {
        isolate.count_usage(UseCounterFeature::TurboFanOsrCompileStarted);
    }
    // Prepare the job and launch concurrent compilation, or compile now.
    if is_concurrent(mode) {
        if compile_turbofan_concurrent(isolate, unique_ptr::new_move(job.p())) {
            return MaybeHandle::new();
        }
    } else if compile_turbofan_not_concurrent(isolate, job.get()) {
        return MaybeHandle::from_handle(job.compilation_info().code());
    }
    if isolate.has_exception() {
        isolate.clear_exception();
    }
    MaybeHandle::new()
}

/// TODO(v8:7700): Record maglev compilations better.
pub unsafe fn record_maglev_function_compilation(
    isolate: Ptr<Isolate>,
    function: DirectHandle<JSFunction>,
    code: DirectHandle<AbstractCode>,
) {
    let shared = <DirectHandle<SharedFunctionInfo>>::with_object(function.shared(), isolate);
    let script =
        <DirectHandle<Script>>::with_object(cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()), isolate);
    let feedback_vector = <DirectHandle<FeedbackVector>>::with_object(function.feedback_vector(), isolate);
    // Optimistic estimate.
    let time_taken_ms: f64 = 0.0;
    Compiler::log_function_compilation(
        isolate,
        CodeTag::Function,
        script,
        shared,
        feedback_vector,
        code,
        code.kind(),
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
            function.shared().set_maglev_compilation_failed(true);
        }
        _ => {}
    }
}

pub unsafe fn abort_maglev_compilation_job(
    isolate: Ptr<Isolate>,
    function: DirectHandle<JSFunction>,
    osr_offset: BytecodeOffset,
    reason: BailoutReason,
) {
    CompilerTracer::trace_aborted_maglev_compile(isolate, function, reason);
    maybe_mark_maglev_compilation_failed(function, osr_offset, reason);
    function.set_tiering_in_progress(isolate, false, osr_offset);
    function.shared().set_cached_tiering_decision(CachedTieringDecision::DelayMaglev);
}

pub unsafe fn compile_maglev(
    isolate: Ptr<Isolate>,
    function: Handle_2<JSFunction>,
    mut mode: ConcurrencyMode,
    osr_offset: BytecodeOffset,
    result_behavior: CompileResultBehavior,
) -> MaybeHandle<Code> {
    rt::dcheck!(is_maglev_enabled());
    check!(
        matches!(result_behavior, CompileResultBehavior::Default),
        c"result_behavior == CompileResultBehavior::kDefault"
    );
    // TODO(v8:7700): Tracing, see compile_turbofan.

    rt::dcheck!(!isolate.has_exception());
    rt::object!(postpone = PostponeInterruptsScope::construct(isolate, StackGuard::ALL_INTERRUPTS));
    // TODO(v8:7700): See everything in compile_turbofan_concurrent.
    // - Tracing,
    // - timers,
    // - aborts on memory pressure,
    // ...

    let is_compiled_scope = function.shared().is_compiled_scope_isolate(isolate);
    if !is_compiled_scope.is_compiled() {
        return MaybeHandle::new();
    }
    // Prepare the job.
    rt::scoped!(unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>, job = MaglevCompilationJob::make(isolate, function, osr_offset));
    if is_concurrent(mode) && !isolate.maglev_concurrent_dispatcher().is_enabled() {
        mode = ConcurrencyMode::Synchronous;
    }
    CompilerTracer::trace_start_maglev_compile(isolate, DirectHandle::from_handle(function), job.is_osr(), mode);
    let status = job.prepare_job(isolate);
    if !matches!(status, CompilationJobStatus::SUCCEEDED) {
        return MaybeHandle::new();
    }
    if is_synchronous(mode) {
        let status = job.execute_job(isolate.counters().runtime_call_stats(), isolate.main_thread_local_isolate());
        if matches!(status, CompilationJobStatus::FAILED) {
            // Synchronous compilation never sets tiering_in_progress, so unlike
            // finalize_maglev_compilation_job this must not reset it.
            CompilerTracer::trace_aborted_maglev_compile(
                isolate,
                DirectHandle::from_handle(function),
                job.bailout_reason,
            );
            maybe_mark_maglev_compilation_failed(DirectHandle::from_handle(function), osr_offset, job.bailout_reason);
            return MaybeHandle::new();
        }
        let _cmp = matches!(status, CompilationJobStatus::SUCCEEDED);
        rt::check!(_cmp, v8_fatal, c"status == CompilationJob::SUCCEEDED");
        Compiler::finalize_maglev_compilation_job(job.get(), isolate);
        return job.code();
    }
    rt::dcheck!(is_concurrent(mode));
    // Enqueue it.
    isolate.maglev_concurrent_dispatcher().enqueue_job(job.p());
    // Remember that the function is currently being processed.
    function.set_tiering_in_progress(isolate, true, osr_offset);
    function.set_interrupt_budget(isolate, BudgetModification::Raise, optional_2::from_value(CodeKind::MAGLEV));
    MaybeHandle::new()
}

pub unsafe fn get_or_compile_optimized(
    isolate: Ptr<Isolate>,
    function: DirectHandle<JSFunction>,
    mode: ConcurrencyMode,
    code_kind: CodeKind,
    osr_offset: BytecodeOffset,
    result_behavior: CompileResultBehavior,
) -> MaybeHandle<Code> {
    if is_osr(osr_offset) {
        function.trace_optimization_status(
            c"^%s (osr %i)".p(),
            rt::va!(code_kind_to_string(code_kind), osr_offset.to_int()),
        );
    } else {
        function.trace_optimization_status(c"^%s".p(), rt::va!(code_kind_to_string(code_kind)));
    }
    rt::dcheck!(code_kind_is_optimized_js_function(code_kind));
    let shared = <DirectHandle<SharedFunctionInfo>>::with_object(function.shared(), isolate);
    // Reset the OSR urgency. If we enter a function OSR should not be triggered.
    // If we are in fact in a loop we should avoid triggering this compilation
    // request on every iteration and thereby skipping other interrupts.
    function.feedback_vector().reset_osr_urgency();
    // Clear the optimization marker on the function so that we don't try to
    // re-optimize.
    if !is_osr(osr_offset) {
        function.reset_tiering_requests(isolate);
        // Always reset the OSR urgency to ensure we reset it on function entry.
        let invocation_count = function.feedback_vector().invocation_count_with_relaxed_load_tag(RELAXED_LOAD);
        if !(V8_FLAGS.allow_natives_syntax.to_value()
            && ManualOptimizationTable::is_marked_for_manual_optimization(isolate, function.deref()))
            && invocation_count < V8_FLAGS.minimum_invocations_before_optimization.to_value()
        {
            function.feedback_vector().set_invocation_count(invocation_count + 1, RELAXED_STORE);
            return MaybeHandle::new();
        }
    }
    if shared.optimization_disabled(CodeKind::MAGLEV) {
        return MaybeHandle::new();
    }
    // Do not optimize when debugger needs to hook into every call.
    if isolate.debug().needs_check_on_function_call() {
        return MaybeHandle::new();
    }
    // Do not optimize if we need to be able to set break points.
    if shared.has_break_info(isolate) {
        return MaybeHandle::new();
    }
    // Do not optimize if optimization is disabled or function doesn't pass
    // turbo_filter.
    if !should_optimize(code_kind, shared) {
        return MaybeHandle::new();
    }
    if is_osr(osr_offset) {
        let mut cached_code = Handle_2::<Code>::new();
        if OptimizedOSRCodeCache::get(isolate, function, osr_offset, code_kind).to_handle(cached_code.p()) {
            return MaybeHandle::from_handle(cached_code);
        }
        if is_osr(osr_offset) {
            // One OSR job per function at a time.
            if function.osr_tiering_in_progress() {
                return MaybeHandle::new();
            }
        }
    }
    // DCHECK(shared->is_compiled());
    if matches!(code_kind, CodeKind::TURBOFAN_JS) {
        compile_turbofan(
            isolate,
            indirect_handle_with_isolate(function, isolate),
            shared,
            mode,
            osr_offset,
            result_behavior,
        )
    } else {
        compile_maglev(isolate, indirect_handle_with_isolate(function, isolate), mode, osr_offset, result_behavior)
    }
}

/// When --stress-concurrent-inlining is enabled, spawn concurrent jobs in
/// addition to non-concurrent compiles to increase coverage in mjsunit tests
/// (where most interesting compiles are non-concurrent). The result of the
/// compilation is thrown out.
pub unsafe fn spawn_duplicate_concurrent_job_for_stress_testing(
    isolate: Ptr<Isolate>,
    function: DirectHandle<JSFunction>,
    mode: ConcurrencyMode,
    code_kind: CodeKind,
) {
    // TODO(v8:7700): Support Maglev (--maglev-as-top-tier currently explicitly
    // disables --stress-concurrent-inlining).
    if matches!(code_kind, CodeKind::MAGLEV) {
        return;
    }
    if function.active_tier_is_turbofan(IsolateForSandbox::from_isolate(isolate)) {
        return;
    }
    // DCHECK(v8_flags.stress_concurrent_inlining && isolate->concurrent_recompilation_enabled() &&
    //     is_synchronous(mode) && isolate->node_observer() == nullptr);
    let result_behavior: CompileResultBehavior = if V8_FLAGS.stress_concurrent_inlining_attach_code.to_value() {
        CompileResultBehavior::Default
    } else {
        CompileResultBehavior::DiscardForTesting
    };
    use_!(Use::new(Ptr::to(&mut get_or_compile_optimized(
        isolate,
        function,
        ConcurrencyMode::Concurrent,
        code_kind,
        BytecodeOffset::none(),
        result_behavior
    ))));
}

pub unsafe fn fail_and_clear_exception(isolate: Ptr<Isolate>) -> bool {
    isolate.clear_internal_exception();
    false
}

pub unsafe fn prepare_exception<IsolateT: Copy>(isolate: Ptr<IsolateT>, parse_info: Ptr<ParseInfo>) -> bool
where
    AstRawString: Internalize<IsolateT>,
    MessageDetails: SetString<IsolateT>,
{
    if parse_info.pending_error_handler().has_pending_error() {
        parse_info.pending_error_handler().prepare_errors(isolate, parse_info.ast_value_factory());
    }
    false
}

pub unsafe fn fail_with_prepared_exception(
    isolate: Ptr<Isolate>,
    script: Handle_2<Script>,
    pending_error_handler: Ptr<PendingCompilationErrorHandler>,
    flag: ClearExceptionFlag,
) -> bool {
    if matches!(flag, ClearExceptionFlag::CLEAR_EXCEPTION) {
        return fail_and_clear_exception(isolate);
    }
    if !isolate.has_exception() {
        if pending_error_handler.has_pending_error() {
            pending_error_handler.report_errors(isolate, script);
        } else {
            isolate.stack_overflow();
        }
    }
    false
}

pub unsafe fn fail_with_exception(
    isolate: Ptr<Isolate>,
    script: Handle_2<Script>,
    parse_info: Ptr<ParseInfo>,
    flag: ClearExceptionFlag,
) -> bool {
    prepare_exception(isolate, parse_info);
    fail_with_prepared_exception(isolate, script, parse_info.pending_error_handler(), flag)
}

pub unsafe fn finalize_unoptimized_compilation(
    isolate: Ptr<Isolate>,
    script: Handle_2<Script>,
    flags: Ptr<UnoptimizedCompileFlags>,
    compile_state: Ptr<UnoptimizedCompileState>,
    finalize_unoptimized_compilation_data_list: Ptr<FinalizeUnoptimizedCompilationDataList>,
) {
    if compile_state.pending_error_handler().has_pending_warnings() {
        compile_state.pending_error_handler().report_warnings(isolate, script);
    }
    let need_source_positions = V8_FLAGS.stress_lazy_source_positions.to_value()
        || (!flags.collect_source_positions() && isolate.needs_source_positions());
    for finalize_data in rt::each(
        finalize_unoptimized_compilation_data_list.begin().__i,
        finalize_unoptimized_compilation_data_list.end().__i,
    ) {
        let mut shared_info = <DirectHandle<SharedFunctionInfo>>::from_handle(finalize_data.function_handle());
        // If the compilation was merged into a cached script, skip any newly
        // compiled SFI that was discarded in favor of an already-compiled cached
        // SFI, and otherwise resolve the surviving SFI from the script's SFI list.
        if shared_info.script().base.ne(script.deref().base.base) {
            continue;
        }
        if flags.is_toplevel() {
            let mut heap_object = TaggedHeapObject::new();
            if !script
                .infos()
                .get(shared_info.function_literal_id(RELAXED_LOAD) as u32)
                .get_heap_object_if_weak_weak(heap_object.p())
            {
                continue;
            }
            shared_info = direct_handle_tagged::<SharedFunctionInfo, _, Handle_2<SharedFunctionInfo>>(
                cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(heap_object),
                isolate,
            );
        }
        // It's unlikely, but possible, that the bytecode was flushed between being
        // allocated and now, so guard against that case, and against it being
        // flushed in the middle of this loop.
        let is_compiled_scope = IsCompiledScope::with_shared(shared_info.deref(), isolate);
        if !is_compiled_scope.is_compiled() {
            continue;
        }
        if need_source_positions {
            SharedFunctionInfo::ensure_source_positions_available(isolate, shared_info);
        }
        let mut log_tag = CodeTag::Builtin;
        if shared_info.is_toplevel() {
            log_tag = if flags.is_eval() { CodeTag::Eval } else { CodeTag::Script };
        } else {
            log_tag = CodeTag::Function;
        }
        log_tag = V8FileLogger::to_native_by_script(log_tag, script.deref());
        if isolate.interpreted_frames_native_stack() && isolate.logger().is_listening_to_code_events() {
            Compiler::install_interpreter_trampoline_copy(isolate, shared_info, log_tag);
        }
        let mut coverage_info = <DirectHandle<CoverageInfo>>::new();
        if finalize_data.coverage_info().to_handle(coverage_info.p()) {
            isolate.debug().install_coverage_info(shared_info, coverage_info);
        }
        log_unoptimized_compilation(
            isolate,
            shared_info,
            log_tag,
            finalize_data.time_taken_to_execute(),
            finalize_data.time_taken_to_finalize(),
        );
    }
}

pub unsafe fn stress_lazy(isolate: Ptr<Isolate>, script: Handle_2<Script>) {
    if !V8_FLAGS.stress_lazy.to_value() {
        return;
    }
    let _scope = rt::scoped(HandleScope::new(isolate));
    let infos = <DirectHandle<WeakFixedArray>>::with_object(script.infos(), isolate);
    let infos_len = *Ptr::to(&mut infos.length()).value_move();
    for i in 0..infos_len {
        let _loop_scope = rt::scoped(HandleScope::new(isolate));
        let maybe_obj = infos.get(i);
        let mut obj = TaggedHeapObject::new();
        if maybe_obj.get_heap_object_with_result_weak(obj.p()) && is_shared_function_info_heap_object(obj) {
            let shared = Handle_2::with_object(
                cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(obj),
                isolate,
            );
            if !shared.is_compiled() {
                let mut is_compiled_scope = IsCompiledScope::with_shared(shared.deref(), isolate);
                Compiler::compile_shared_function_info(
                    isolate,
                    shared,
                    ClearExceptionFlag::CLEAR_EXCEPTION,
                    is_compiled_scope.p(),
                    CreateSourcePositions::new(false),
                );
            }
        }
    }
}

pub unsafe fn finalize_unoptimized_script_compilation(
    isolate: Ptr<Isolate>,
    script: Handle_2<Script>,
    flags: Ptr<UnoptimizedCompileFlags>,
    compile_state: Ptr<UnoptimizedCompileState>,
    finalize_unoptimized_compilation_data_list: Ptr<FinalizeUnoptimizedCompilationDataList>,
) {
    finalize_unoptimized_compilation(isolate, script, flags, compile_state, finalize_unoptimized_compilation_data_list);
    stress_lazy(isolate, script);
    script.set_compilation_state(ScriptCompilationState::Compiled);
    // DCHECK_IMPLIES(isolate->needs_source_positions(), script->has_line_ends());
}

pub unsafe fn compile_all_with_baseline(
    isolate: Ptr<Isolate>,
    finalize_unoptimized_compilation_data_list: Ptr<FinalizeUnoptimizedCompilationDataList>,
) {
    for finalize_data in rt::each(
        finalize_unoptimized_compilation_data_list.begin().__i,
        finalize_unoptimized_compilation_data_list.end().__i,
    ) {
        let shared_info = finalize_data.function_handle();
        let mut is_compiled_scope = IsCompiledScope::with_shared(shared_info.deref(), isolate);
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
            is_compiled_scope.p(),
        );
    }
}

/// Create shared function info for top level and shared function infos array for
/// inner functions.
pub unsafe fn create_top_level_shared_function_info_isolate(
    parse_info: Ptr<ParseInfo>,
    script: DirectHandle<Script>,
    isolate: Ptr<Isolate>,
) -> Handle_2<SharedFunctionInfo> {
    ensure_infos_array_on_script_isolate(script, parse_info, isolate);
    // DCHECK_EQ(NO_SOURCE_POSITION, parse_info->literal()->function_token_position());
    isolate.factory().new_shared_function_info_for_literal::<Isolate>(parse_info.literal(), script, true)
}

pub unsafe fn create_top_level_shared_function_info_local_isolate(
    parse_info: Ptr<ParseInfo>,
    script: DirectHandle<Script>,
    isolate: Ptr<LocalIsolate>,
) -> Handle_2<SharedFunctionInfo> {
    ensure_infos_array_on_script_local_isolate(script, parse_info, isolate);
    // DCHECK_EQ(NO_SOURCE_POSITION, parse_info->literal()->function_token_position());
    isolate.factory().new_shared_function_info_for_literal::<LocalIsolate>(parse_info.literal(), script, true)
}

pub unsafe fn get_or_create_top_level_shared_function_info(
    parse_info: Ptr<ParseInfo>,
    script: DirectHandle<Script>,
    isolate: Ptr<Isolate>,
    is_compiled_scope: Ptr<IsCompiledScope>,
) -> Handle_2<SharedFunctionInfo> {
    ensure_infos_array_on_script_isolate(script, parse_info, isolate);
    let maybe_shared = Script::find_shared_function_info(script, isolate, parse_info.literal());
    let mut shared = Handle_2::<SharedFunctionInfo>::new();
    if maybe_shared.to_handle(shared.p()) {
        // DCHECK_EQ(shared->function_literal_id(RELAXED_LOAD), parse_info->literal()->function_literal_id());
        is_compiled_scope.assign_move(Ptr::to(&mut shared.is_compiled_scope_isolate(isolate)));
        return shared;
    }
    create_top_level_shared_function_info_isolate(parse_info, script, isolate)
}

pub unsafe fn compile_toplevel(
    parse_info: Ptr<ParseInfo>,
    script: Handle_2<Script>,
    maybe_outer_scope_info: MaybeDirectHandle<ScopeInfo>,
    isolate: Ptr<Isolate>,
    is_compiled_scope: Ptr<IsCompiledScope>,
) -> MaybeHandle<SharedFunctionInfo> {
    let _top_level_timer = rt::scoped(TimerEventScope::<TimerEventCompileCode>::new(isolate));
    rt::dcheck!(ThreadId::current().eq(isolate.thread_id()));
    rt::object!(postpone = PostponeInterruptsScope::construct(isolate, StackGuard::ALL_INTERRUPTS));
    rt::dcheck!(!isolate.native_context().base.is_null());
    let _state = rt::scoped(VMState::<{ StateTag::BYTECODE_COMPILER as u16 }>::new(isolate));
    if parse_info.literal().is_null()
        && !parse_program_scope_info(
            parse_info,
            DirectHandle::from_handle(script),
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
    let rate: Ptr<NestedTimedHistogram> =
        if parse_info.flags().is_eval() { isolate.counters().compile_eval() } else { isolate.counters().compile() };
    rt::object!(timer = NestedTimedHistogramScope::construct(rate, Ptr::null()));
    // Create the SharedFunctionInfo and add it to the script's list.
    let shared_info = get_or_create_top_level_shared_function_info(
        parse_info,
        DirectHandle::from_handle(script),
        isolate,
        is_compiled_scope,
    );
    rt::scoped!(
        FinalizeUnoptimizedCompilationDataList,
        finalize_unoptimized_compilation_data_list = FinalizeUnoptimizedCompilationDataList::new()
    );
    // Prepare and execute compilation of the outer-most function.
    if !iteratively_execute_and_finalize_unoptimized_compilation_jobs_isolate(
        isolate,
        script,
        parse_info,
        isolate.allocator(),
        is_compiled_scope,
        finalize_unoptimized_compilation_data_list.p(),
        Ptr::null(),
    ) {
        fail_with_exception(isolate, script, parse_info, ClearExceptionFlag::KEEP_EXCEPTION);
        return MaybeHandle::new();
    }
    // Character stream shouldn't be used again.
    parse_info.reset_character_stream();
    finalize_unoptimized_script_compilation(
        isolate,
        script,
        parse_info.flags(),
        parse_info.state(),
        finalize_unoptimized_compilation_data_list.p(),
    );
    if V8_FLAGS.always_sparkplug.to_value() {
        compile_all_with_baseline(isolate, finalize_unoptimized_compilation_data_list.p());
    }
    MaybeHandle::from_handle(shared_info)
}

impl CompilationHandleScope {
    pub unsafe fn destroy(&self) {
        self.info.set_persistent_handles(self.persistent.detach());
        self.persistent.destroy();
    }
}

impl FinalizeUnoptimizedCompilationData {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<LocalIsolate>,
        function_handle: Handle_2<SharedFunctionInfo>,
        coverage_info: MaybeHandle<CoverageInfo>,
        time_taken_to_execute: TimeDelta,
        time_taken_to_finalize: TimeDelta,
    ) {
        self.m().time_taken_to_execute = time_taken_to_execute;
        self.m().time_taken_to_finalize = time_taken_to_finalize;
        self.m().function_handle = isolate.heap_mut().new_persistent_handle_object(function_handle);
        self.m().coverage_info = isolate.heap_mut().new_persistent_maybe_handle(coverage_info);
    }
}

impl DeferredFinalizationJobData {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<LocalIsolate>,
        function_handle: Handle_2<SharedFunctionInfo>,
        mut job: unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>,
    ) {
        let _job = rt::guard(job.p());
        self.m().function_handle = isolate.heap_mut().new_persistent_handle_object(function_handle);
        self.m().job = unique_ptr::new_move(job.p());
    }
}

impl BackgroundCompileTask {
    #[cfg(not(feature = "libv8.so"))]
    /// Creates a new task that when run will parse and compile the streamed
    /// script associated with |data| and can be finalized with finalize_script.
    /// Note: does not take ownership of |data|.
    pub unsafe fn construct_with_streamed_data(
        &self,
        streamed_data: Ptr<ScriptStreamingData>,
        isolate: Ptr<Isolate>,
        type_: ScriptType,
        options: ScriptCompilerCompileOptions,
        compilation_details: Ptr<CompilationDetails>,
        compile_hint_callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
        compile_hint_callback_data: Ptr<rt::c_void>,
    ) {
        self.m().isolate_for_local_isolate = isolate;
        self.m().flags = UnoptimizedCompileFlags::for_toplevel_compile(
            isolate,
            true,
            construct_language_mode(V8_FLAGS.use_strict.to_value()),
            REPLMode::No,
            type_,
            (options & ScriptCompiler::EAGER_COMPILE) == 0 && V8_FLAGS.lazy_streaming.to_value(),
        );
        self.m().compile_state = UnoptimizedCompileState::new();
        self.m().character_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(
            ScannerStream::for_external_source_stream_base(streamed_data.source_stream.get(), streamed_data.encoding),
        );
        self.m().stack_size = V8_FLAGS.stack_size.to_value();
        self.m().worker_thread_runtime_call_stats = isolate.counters().worker_thread_runtime_call_stats();
        self.m().timer = isolate.counters().compile_script_on_background();
        self.m().compilation_details = compilation_details;
        self.m().persistent_handles = unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new();
        self.m().outer_function_sfi = MaybeHandle::<SharedFunctionInfo>::new();
        self.m().script = Handle_2::<Script>::new();
        self.m().is_compiled_scope = IsCompiledScope::new();
        self.m().finalize_unoptimized_compilation_data = FinalizeUnoptimizedCompilationDataList::new();
        self.m().jobs_to_retry_finalization_on_main_thread = DeferredFinalizationJobDataList::new();
        self.use_counts.construct();
        self.m().total_preparse_skipped = 0;
        self.m().debug_magic_comment_locations = DebugMagicCommentLocations::new();
        self.m().input_shared_info = MaybeHandle::<SharedFunctionInfo>::new();
        self.m().start_position = 0;
        self.m().end_position = 0;
        self.m().function_literal_id = FUNCTION_LITERAL_ID_TOP_LEVEL;
        self.m().compile_hint_callback = compile_hint_callback;
        self.m().compile_hint_callback_data = compile_hint_callback_data;
        if (options & ScriptCompiler::PRODUCE_COMPILE_HINTS) as i32 != 0 {
            self.flags.set_produce_compile_hints(true);
        }
        self.flags.set_compile_hints_magic_enabled(
            V8_FLAGS.compile_hints_magic.to_value()
                || (options & ScriptCompiler::FOLLOW_COMPILE_HINTS_MAGIC_COMMENT) as i32 != 0,
        );
        self.flags.set_compile_hints_per_function_magic_enabled(
            V8_FLAGS.compile_hints_magic.to_value()
                || (options & ScriptCompiler::FOLLOW_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT) as i32 != 0,
        );
    }

    /// Creates a new task that when run will parse and compile the non-top-level
    /// |shared_info| and can be finalized with finalize_function in
    /// Compiler::finalize_background_compile_task.
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        shared_info: Handle_2<SharedFunctionInfo>,
        mut character_stream: unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
        worker_thread_runtime_stats: Ptr<WorkerThreadRuntimeCallStats>,
        timer: Ptr<TimedHistogram>,
        max_stack_size: i32,
    ) {
        let _character_stream = rt::guard(character_stream.p());
        self.m().isolate_for_local_isolate = isolate;
        self.m().flags = UnoptimizedCompileFlags::for_function_compile(isolate, shared_info.deref());
        self.m().compile_state = UnoptimizedCompileState::new();
        self.m().character_stream = unique_ptr::new_move(character_stream.p());
        self.m().stack_size = max_stack_size;
        self.m().worker_thread_runtime_call_stats = worker_thread_runtime_stats;
        self.m().timer = timer;
        self.m().compilation_details = Ptr::null();
        self.m().persistent_handles = unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new();
        self.m().outer_function_sfi = MaybeHandle::<SharedFunctionInfo>::new();
        self.m().script = Handle_2::<Script>::new();
        self.m().is_compiled_scope = IsCompiledScope::new();
        self.m().finalize_unoptimized_compilation_data = FinalizeUnoptimizedCompilationDataList::new();
        self.m().jobs_to_retry_finalization_on_main_thread = DeferredFinalizationJobDataList::new();
        self.use_counts.construct();
        self.m().total_preparse_skipped = 0;
        self.m().debug_magic_comment_locations = DebugMagicCommentLocations::new();
        self.m().input_shared_info = MaybeHandle::<SharedFunctionInfo>::new();
        self.m().start_position = shared_info.start_position();
        self.m().end_position = shared_info.end_position();
        self.m().function_literal_id = shared_info.function_literal_id(RELAXED_LOAD);
        self.m().compile_hint_callback = None;
        self.m().compile_hint_callback_data = Ptr::null();
        // DCHECK(!shared_info->is_toplevel());
        rt::dcheck!(!self.is_streaming_compilation());
        self.character_stream.seek(self.start_position as usize);
        // Get the script out of the outer ParseInfo and turn it into a persistent
        // handle we can transfer to the background thread.
        self.persistent_handles
            .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_persistent_handles(isolate)).0));
        self.m().input_shared_info =
            MaybeHandle::<SharedFunctionInfo>::from_handle(self.persistent_handles.new_handle_handle(shared_info));
    }

    pub unsafe fn destroy(&self) {
        self.use_counts.destroy();
        self.jobs_to_retry_finalization_on_main_thread.destroy_2();
        self.finalize_unoptimized_compilation_data.destroy();
        self.persistent_handles.destroy::<(), (), (), ()>();
        self.character_stream.destroy::<(), (), (), ()>();
        self.compile_state.destroy();
    }
}

pub unsafe fn set_script_fields_from_details(
    isolate: Ptr<Isolate>,
    script: Tagged<Script>,
    script_details: Ptr<ScriptDetails>,
    no_gc: Ptr<DisallowGarbageCollection>,
) {
    let mut script_name = Handle::<Object>::new();
    if script_details.name_obj.to_handle_2(script_name.p()) {
        script.set_name(script_name.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        script.set_line_offset(script_details.line_offset);
        script.set_column_offset(script_details.column_offset);
    }
    // The API can provide a source map URL, but a source map URL could also have
    // been inferred by the parser from a magic comment. The API source map URL
    // takes precedence (as long as it is a non-empty string).
    let mut source_map_url = Handle::<Object>::new();
    if script_details.source_map_url.to_handle_2(source_map_url.p())
        && is_string(source_map_url.deref_object())
        && cast::<String, Object, _, Tagged<String>>(source_map_url.deref_object()).length() > 0
    {
        script.set_source_mapping_url(source_map_url.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
    let mut host_defined_options = Handle::<Object>::new();
    if script_details.host_defined_options.to_handle_2(host_defined_options.p()) {
        // TODO(cbruni, chromium:1244145): Remove once migrated to the context.
        if is_fixed_array(host_defined_options.deref_object()) {
            script.set_host_defined_options(
                cast::<FixedArray, Object, _, _>(host_defined_options.deref_object()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }
}

impl BackgroundCompileTask {
    pub unsafe fn is_streaming_compilation(&self) -> bool { self.function_literal_id == FUNCTION_LITERAL_ID_TOP_LEVEL }

    pub unsafe fn run(&self) {
        rt::dcheck!(ThreadId::current().ne(self.isolate_for_local_isolate.thread_id()));
        rt::object!(
            isolate = LocalIsolate::construct(
                self.isolate_for_local_isolate,
                ThreadKind::Background,
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::new(isolate));
        rt::object!(handle_scope = LocalHandleScope::construct(isolate));
        rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct_from_local_isolate(isolate));
        self.run_with_isolate(isolate, reusable_state);
    }

    pub unsafe fn run_on_main_thread(&self, isolate: Ptr<Isolate>) {
        rt::object!(handle_scope = LocalHandleScope::construct(isolate.main_thread_local_isolate()));
        rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
        self.run_with_isolate(isolate.main_thread_local_isolate(), reusable_state);
    }

    pub unsafe fn run_with_isolate(
        &self,
        isolate: Ptr<LocalIsolate>,
        reusable_state: Ptr<ReusableUnoptimizedCompileState>,
    ) {
        let _timer = rt::scoped(TimedHistogramScope::new(
            self.timer,
            Ptr::null(),
            if !self.compilation_details.is_null() {
                self.compilation_details.background_time_in_microseconds.p()
            } else {
                Ptr::null()
            },
        ));
        rt::scoped!(OptionalTimedHistogramScope, script_type_timer = OptionalTimedHistogramScope::new());
        if self.flags.is_toplevel() {
            script_type_timer.emplace_with_arg_2::<Ptr<TimedHistogram>, Ptr<TimedHistogram>>(Ptr::to(&mut if self
                .flags
                .is_module()
            {
                self.isolate_for_local_isolate.counters().compile_script_on_background_module()
            } else {
                self.isolate_for_local_isolate.counters().compile_script_on_background_classic()
            }));
        }
        let toplevel_script_compilation = self.flags.is_toplevel();
        rt::object!(
            info = ParseInfo::construct_local_isolate(
                isolate,
                self.flags,
                self.compile_state.p(),
                reusable_state,
                get_current_stack_position().wrapping_sub(self.stack_size.wrapping_mul(KB) as usize)
            )
        );
        info.set_character_stream(unique_ptr::new_move(self.character_stream.p()));
        info.set_compile_hint_callback_and_data(self.compile_hint_callback, self.compile_hint_callback_data);
        if self.is_streaming_compilation() {
            info.set_is_streaming_compilation();
        }
        if toplevel_script_compilation {
            // DCHECK_NULL(persistent_handles);
            rt::dcheck!(self.input_shared_info.base.is_null());
            // We don't have the script source, origin, or details yet, so use default
            // values for them. These will be fixed up during the main-thread merge.
            let script = info.create_script_local_isolate(
                isolate,
                DirectHandle::from_handle_internalized_string(isolate.factory().empty_string()),
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                ScriptOriginOptions::with_is_shared_cross_origin(false, false, false, info.flags().is_module()),
                NativesFlag::NOT_NATIVES_CODE,
            );
            self.m().script = isolate.heap_mut().new_persistent_handle_object(script);
        } else {
            // DCHECK_NOT_NULL(persistent_handles);
            isolate.heap_mut().attach_persistent_handles(unique_ptr::new_move(self.persistent_handles.p()));
            let shared_info =
                <DirectHandle<SharedFunctionInfo>>::from_handle(self.input_shared_info.to_handle_checked());
            self.m().script = isolate.heap_mut().new_persistent_handle::<Script, _, Handle_2<Script>>(cast::<
                Script,
                HeapObject,
                _,
                Tagged<Script>,
            >(
                shared_info.script(),
            ));
            info.check_flags_for_function_from_script(self.script.deref());
            {
                rt::object!(access_guard = SharedStringAccessGuardIfNeeded::construct(isolate));
                info.set_function_name(info.ast_value_factory().get_string(shared_info.name(), access_guard));
            }
            // Get preparsed scope data from the function literal.
            if shared_info.has_uncompiled_data_with_preparse_data(IsolateForSandbox::from_local_isolate(isolate)) {
                info.set_consumed_preparse_data(ConsumedPreparseData::for_local_isolate(
                    isolate,
                    handle_local_isolate(
                        shared_info
                            .uncompiled_data_with_preparse_data(IsolateForSandbox::from_local_isolate(isolate))
                            .preparse_data(),
                        isolate,
                    ),
                ));
            }
        }
        // Update the character stream's runtime call stats.
        info.character_stream().set_runtime_call_stats(info.runtime_call_stats());
        rt::object!(parser = Parser::construct(isolate, info));
        if self.flags().is_toplevel() {
            parser.initialize_empty_scope_chain(info);
        } else {
            // TODO(leszeks): Consider keeping Scope zones alive between compile tasks
            // and passing the Scope for the FunctionLiteral through here directly
            // without copying/deserializing.
            let shared_info =
                <DirectHandle<SharedFunctionInfo>>::from_handle(self.input_shared_info.to_handle_checked());
            let mut maybe_outer_scope_info = MaybeDirectHandle::<ScopeInfo>::new();
            if shared_info.has_outer_scope_info() {
                maybe_outer_scope_info = MaybeDirectHandle::from_direct_handle(direct_handle_tagged_local_isolate::<
                    ScopeInfo,
                    _,
                    Handle_2<ScopeInfo>,
                >(
                    shared_info.get_outer_scope_info(),
                    isolate,
                ));
            }
            parser.deserialize_scope_chain(
                isolate,
                info,
                maybe_outer_scope_info,
                DeserializationMode::IncludingVariables,
                DirectHandle::from_handle(self.script),
            );
        }
        parser.parse_on_background(
            isolate,
            info,
            DirectHandle::from_handle(self.script),
            self.start_position,
            self.end_position,
            self.function_literal_id,
        );
        parser.update_statistics_script(
            DirectHandle::from_handle(self.script),
            self.use_counts.p(),
            self.total_preparse_skipped.p(),
        );
        if toplevel_script_compilation {
            self.m().debug_magic_comment_locations = *parser.debug_magic_comment_locations();
        }
        let mut maybe_result = MaybeHandle::<SharedFunctionInfo>::new();
        if !info.literal().is_null() {
            if toplevel_script_compilation {
                create_top_level_shared_function_info_local_isolate(
                    info,
                    DirectHandle::from_handle(self.script),
                    isolate,
                );
            } else {
                // Clone into a placeholder SFI for storing the results.
                info.literal().set_shared_function_info(
                    isolate.factory().clone_shared_function_info(DirectHandle::from_handle(
                        self.input_shared_info.to_handle_checked(),
                    )),
                );
            }
            if iteratively_execute_and_finalize_unoptimized_compilation_jobs_local_isolate(
                isolate,
                self.script,
                info,
                reusable_state.allocator(),
                self.is_compiled_scope.p(),
                self.finalize_unoptimized_compilation_data.p(),
                self.jobs_to_retry_finalization_on_main_thread.p(),
            ) {
                maybe_result = MaybeHandle::<SharedFunctionInfo>::from_handle(info.literal().shared_function_info());
            }
        }
        if maybe_result.is_null() {
            prepare_exception(isolate, info);
        } else {
            FlagValues::ENABLE_SLOW_ASSERTS.to_value();
        }
        self.m().outer_function_sfi = isolate.heap_mut().new_persistent_maybe_handle(maybe_result);
        // DCHECK(isolate->heap()->ContainsPersistentHandle(script.location()));
        self.persistent_handles
            .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(isolate.heap_mut().detach_persistent_handles()).0));
    }
}

/// A class which traverses the constant pools of newly compiled
/// SharedFunctionInfos and updates any pointers which need updating.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantPoolPointerForwarder {
    pub local_heap: Ptr<LocalHeap>,
    pub old_script: DirectHandle<Script>,
    pub bytecode_arrays_to_update: VectorBytecodeArray,
    /// Indicates whether we have any shared function info to forward.
    pub has_shared_function_info_to_forward: bool,
    pub scope_infos_to_update: UnorderedMapScopeInfoHandle,
}

impl ConstantPoolPointerForwarder {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.scope_infos_to_update.destroy_2();
        self.bytecode_arrays_to_update.destroy();
    }

    #[inline]
    pub unsafe fn new(local_heap: Ptr<LocalHeap>, old_script: DirectHandle<Script>) -> Self {
        Self {
            local_heap,
            old_script,
            bytecode_arrays_to_update: VectorBytecodeArray::new(),
            has_shared_function_info_to_forward: false,
            scope_infos_to_update: UnorderedMapScopeInfoHandle::new(),
        }
    }

    #[inline]
    pub unsafe fn add_bytecode_array(&self, bytecode_array: Tagged<BytecodeArray>) {
        check!(is_bytecode_array_heap_object(bytecode_array.base), c"IsBytecodeArray(bytecode_array)");
        self.bytecode_arrays_to_update.emplace_back_with_2_args_3(bytecode_array, self.local_heap);
    }

    #[inline]
    pub unsafe fn record_scope_infos(
        &self,
        maybe_old_info: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        self.record_scope_infos_heap_object(maybe_old_info.get_heap_object_assume_weak_weak());
    }

    /// Record all scope infos relevant for a shared function info or scope info
    /// (recorded for eval).
    #[inline]
    pub unsafe fn record_scope_infos_heap_object(&self, info: TaggedHeapObject) {
        let mut scope_info: Tagged<ScopeInfo>;
        if is::<
            HeapObject,
            _,
            CastTraitsImpl<SharedFunctionInfo>,
            CastTraitsSharedFunctionInfo,
            (),
            _,
            CastTraitsSharedFunctionInfo,
            (),
            _,
            _,
            _,
            _,
        >(info)
        {
            // We can get an empty scope info here for a function that is racily
            // getting compiled, which is ok because we will revisit it during
            // foreground merging.
            scope_info = cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(info)
                .try_get_scope_info_for_merge();
            if scope_info.is_empty() {
                return;
            }
        } else {
            scope_info = cast::<ScopeInfo, HeapObject, _, Tagged<ScopeInfo>>(info);
        }
        loop {
            let it = self.scope_infos_to_update.find_mut_2(Ptr::to(&mut scope_info.unique_id_in_script()));
            if !eq(it, self.scope_infos_to_update.end_mut()) {
                // Once we find an already recorded scope info, it need to match the one
                // on the chain.
                if it.second.deref().base.base.ne(scope_info.base.base) {
                    print(info.base);
                    print(it.second.deref().base.base);
                    print(scope_info.base.base);
                    unreachable!();
                }
                return;
            }
            *self.scope_infos_to_update.index_move_2(Ptr::to(&mut scope_info.unique_id_in_script())).m() =
                handle_local_heap(scope_info, self.local_heap);
            if !scope_info.has_outer_scope_info() {
                break;
            }
            scope_info = scope_info.outer_scope_info_2();
        }
    }

    /// Runs the update after the setup functions above specified the work to do.
    #[inline]
    pub unsafe fn iterate_and_forward_pointers(&self) {
        rt::dcheck!(self.has_anything_to_forward());
        let begin = self.bytecode_arrays_to_update.begin_mut();
        let end = self.bytecode_arrays_to_update.end_mut();
        while !eq_wrap_iter(begin, end) {
            let entry = <DirectHandle<BytecodeArray>>::from_handle(*begin.deref());
            self.local_heap.safepoint();
            self.iterate_constant_pool(entry.constant_pool());
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn set_has_shared_function_info_to_forward(&self) {
        self.m().has_shared_function_info_to_forward = true;
    }

    #[inline]
    pub unsafe fn has_anything_to_forward(&self) -> bool {
        self.has_shared_function_info_to_forward || !self.scope_infos_to_update.empty()
    }

    /// Find an own scope info for the sfi based on the unique_id_in_script that the
    /// own scope info would have. This works even if the SFI doesn't yet have a
    /// scope info attached by computing unique_id_in_script from the SFI position.
    ///
    /// This should only directly be used for SFIs that already existed on the
    /// script. Their outer scope info will already be correct.
    #[inline]
    pub unsafe fn install_own_scope_info(&self, sfi: Tagged<SharedFunctionInfo>) -> bool {
        let it = self.scope_infos_to_update.find_mut_2(Ptr::to(&mut sfi.unique_id_in_script()));
        if eq(it, self.scope_infos_to_update.end_mut()) {
            return false;
        }
        sfi.set_scope_info(it.second.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        true
    }

    /// Either replace the own scope info of the sfi, or the first outer scope info
    /// that was recorded.
    ///
    /// This has to be used for all newly created SFIs since their outer scope info
    /// also may need to be reattached.
    #[inline]
    pub unsafe fn update_scope_info(&self, sfi: Tagged<SharedFunctionInfo>) {
        if self.install_own_scope_info(sfi) {
            return;
        }
        if !sfi.has_outer_scope_info() {
            return;
        }
        let mut parent: Tagged<ScopeInfo> =
            if sfi.has_scope_info() { sfi.scope_info() } else { <Tagged<ScopeInfo>>::new() };
        let mut outer_info = sfi.get_outer_scope_info();
        let mut it = self.scope_infos_to_update.find_mut_2(Ptr::to(&mut outer_info.unique_id_in_script()));
        while eq(it, self.scope_infos_to_update.end_mut()) {
            if !outer_info.has_outer_scope_info() {
                return;
            }
            parent = outer_info;
            outer_info = outer_info.outer_scope_info_2();
            it = self.scope_infos_to_update.find_mut_2(Ptr::to(&mut outer_info.unique_id_in_script()));
        }
        if outer_info.base.base.eq(it.second.deref().base.base) {
            return;
        }
        self.verify_scope_info(outer_info, it.second.deref());
        if parent.base.is_null() {
            sfi.set_raw_outer_scope_info_or_feedback_metadata(
                TaggedUnion::from_tagged(it.second.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            parent.set_outer_scope_info(it.second.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
    }

    #[inline]
    pub unsafe fn update_standalone_scope_info(&self, scope_info: Tagged<ScopeInfo>) {
        if !scope_info.has_outer_scope_info() {
            return;
        }
        let mut parent = scope_info;
        let mut outer_info = scope_info.outer_scope_info_2();
        let mut it = self.scope_infos_to_update.find_mut_2(Ptr::to(&mut outer_info.unique_id_in_script()));
        while eq(it, self.scope_infos_to_update.end_mut()) {
            if !outer_info.has_outer_scope_info() {
                return;
            }
            parent = outer_info;
            outer_info = outer_info.outer_scope_info_2();
            it = self.scope_infos_to_update.find_mut_2(Ptr::to(&mut outer_info.unique_id_in_script()));
        }
        if outer_info.base.base.eq(it.second.deref().base.base) {
            return;
        }
        self.verify_scope_info(outer_info, it.second.deref());
        parent.set_outer_scope_info(it.second.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn verify_scope_info(&self, scope_info: Tagged<ScopeInfo>, replacement: Tagged<ScopeInfo>) {
        if matches!(replacement.scope_type(), ScopeType::SCRIPT_SCOPE)
            || matches!(replacement.scope_type(), ScopeType::MODULE_SCOPE)
        {
            // During streaming compilation we might not know whether we want to parse
            // this script as a classic script or module, and do the wrong thing. In
            // case compilation succeeded, we'll only reject the result later.
            check!(
                matches!(scope_info.scope_type(), ScopeType::SCRIPT_SCOPE)
                    || matches!(scope_info.scope_type(), ScopeType::MODULE_SCOPE),
                c"scope_info->scope_type() == SCRIPT_SCOPE || scope_info->scope_type() == MODULE_SCOPE"
            );
        } else {
            check_eq!(
                replacement.end_position(),
                scope_info.end_position(),
                c"replacement->EndPosition() == scope_info->EndPosition()"
            );
            check_eq!(
                replacement.scope_type(),
                scope_info.scope_type(),
                c"replacement->scope_type() == scope_info->scope_type()"
            );
            check_eq!(
                replacement.context_length(),
                scope_info.context_length(),
                c"replacement->ContextLength() == scope_info->ContextLength()"
            );
        }
    }

    #[inline]
    pub unsafe fn iterate_constant_pool_entry<TArray: Copy, T: Copy>(&self, constant_pool: Tagged<TArray>, i: u32)
    where
        TaggedArrayBase<TArray, Object, T>: Get + Set,
    {
        let obj = <TaggedArrayBase<TArray, Object, T> as Get>::get(
            &constant_pool.arrow().cast::<TaggedArrayBase<TArray, Object, T>>(),
            i,
        );
        if is_smi_object(obj) {
            return;
        }
        let heap_obj = cast::<HeapObject, Object, _, TaggedHeapObject>(obj);
        if is_fixed_array_heap_object(heap_obj) {
            // Constant pools can have nested fixed arrays, but such relationships
            // are acyclic and never more than a few layers deep, so recursion is
            // fine here.
            self.iterate_constant_pool_nested_array(cast::<FixedArray, HeapObject, _, _>(heap_obj));
        } else if self.has_shared_function_info_to_forward && is_shared_function_info_heap_object(heap_obj) {
            self.visit_shared_function_info::<_, T>(
                constant_pool,
                i,
                cast::<SharedFunctionInfo, HeapObject, _, _>(heap_obj),
            );
        } else if !self.scope_infos_to_update.empty() && is_scope_info_heap_object(heap_obj) {
            self.visit_scope_info::<_, T>(constant_pool, i, cast::<ScopeInfo, HeapObject, _, _>(heap_obj));
        } else if is_object_boilerplate_description_heap_object(heap_obj) {
            self.visit_object_boilerplate_description(cast::<ObjectBoilerplateDescription, HeapObject, _, _>(heap_obj));
        }
    }

    #[inline]
    pub unsafe fn visit_shared_function_info<TArray: Copy, T: Copy>(
        &self,
        constant_pool: Tagged<TArray>,
        i: u32,
        sfi: Tagged<SharedFunctionInfo>,
    ) where
        TaggedArrayBase<TArray, Object, T>: Set,
    {
        let maybe_old_sfi = self.old_script.infos().get(sfi.function_literal_id(RELAXED_LOAD) as u32);
        if maybe_old_sfi.is_weak_weak() {
            <TaggedArrayBase<TArray, Object, T> as Set>::set(
                &constant_pool.arrow().cast::<TaggedArrayBase<TArray, Object, T>>(),
                i,
                TaggedObject::from_tagged_impl(
                    cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(
                        maybe_old_sfi.get_heap_object_assume_weak_weak(),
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
        &self,
        constant_pool: Tagged<TArray>,
        i: u32,
        scope_info: Tagged<ScopeInfo>,
    ) where
        TaggedArrayBase<TArray, Object, T>: Set,
    {
        let mut it = self.scope_infos_to_update.find_mut_2(Ptr::to(&mut scope_info.unique_id_in_script()));
        // Try to replace the scope info itself with an already existing version.
        if !eq(it, self.scope_infos_to_update.end_mut()) {
            if scope_info.base.base.ne(it.second.deref().base.base) {
                self.verify_scope_info(scope_info, it.second.deref());
                <TaggedArrayBase<TArray, Object, T> as Set>::set(
                    &constant_pool.arrow().cast::<TaggedArrayBase<TArray, Object, T>>(),
                    i,
                    TaggedObject::from_tagged_impl(it.second.deref().base.base),
                    DEFAULT_MODE,
                );
            }
        } else if scope_info.has_outer_scope_info() {
            // If we didn't find a match, but we have an outer scope info, try to
            // replace the outer scope info with an already existing outer scope
            // info. We only need to look at the direct outer scope info since we'll
            // process all scope infos that are created by this compilation task.
            let outer = scope_info.outer_scope_info_2();
            it = self.scope_infos_to_update.find_mut_2(Ptr::to(&mut outer.unique_id_in_script()));
            if !eq(it, self.scope_infos_to_update.end_mut()) && outer.base.base.ne(it.second.deref().base.base) {
                self.verify_scope_info(outer, it.second.deref());
                scope_info.set_outer_scope_info(it.second.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            }
        }
    }

    #[inline]
    pub unsafe fn visit_object_boilerplate_description(&self, boilerplate: Tagged<ObjectBoilerplateDescription>) {
        let mut idx: i32 = 0;
        while idx < boilerplate.boilerplate_properties_count() {
            'next: {
                // there is an SFI at entry "idx"
                let maybe_sfi = boilerplate.value(idx);
                if is_uninitialized_hole_object(maybe_sfi) {
                    break 'next;
                }
                let mut new_sfi = <Tagged<SharedFunctionInfo>>::new();
                if try_cast::<
                    SharedFunctionInfo,
                    Object,
                    _,
                    _,
                    CastTraitsImpl<SharedFunctionInfo>,
                    CastTraitsSharedFunctionInfo,
                    (),
                    _,
                    CastTraitsSharedFunctionInfo,
                    (),
                    _,
                    _,
                    _,
                    _,
                >(maybe_sfi, new_sfi.p())
                {
                    // The same SFI on the old script by function_literal_id
                    let maybe_old_sfi = self.old_script.infos().get(new_sfi.function_literal_id(RELAXED_LOAD) as u32);
                    if maybe_old_sfi.is_weak_weak() {
                        boilerplate.set_value_(
                            idx,
                            TaggedObject::from_tagged_impl(
                                cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(
                                    maybe_old_sfi.get_heap_object_assume_weak_weak(),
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
    pub unsafe fn iterate_constant_pool(&self, constant_pool: Tagged<TrustedFixedArray>) {
        let length = *Ptr::to(&mut constant_pool.ulength()).value_move();
        for i in 0..length {
            self.iterate_constant_pool_entry::<_, TrustedFixedArrayBase>(constant_pool, i);
        }
    }

    #[inline]
    pub unsafe fn iterate_constant_pool_nested_array(&self, nested_array: Tagged<FixedArray>) {
        let length = *Ptr::to(&mut nested_array.ulength()).value_move();
        for i in 0..length {
            self.iterate_constant_pool_entry::<_, FixedArrayBase>(nested_array, i);
        }
    }
}

impl rt::Destroy for ConstantPoolPointerForwarder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstantPoolPointerForwarder) { ConstantPoolPointerForwarder::destroy(&*this) }
}

pub trait Get: Sized {
    unsafe fn get(&self, index: u32) -> TaggedObject;
}

pub trait Set: Sized {
    unsafe fn set(&self, index: u32, value: TaggedObject, mode: WriteBarrierMode);
}

impl BackgroundMergeTask {
    /// Step 1: on the main thread, check whether the Isolate compilation cache
    /// contains the script.
    pub unsafe fn set_up_on_main_thread_string(
        &self,
        isolate: Ptr<Isolate>,
        source_text: Handle_2<String>,
        script_details: Ptr<ScriptDetails>,
        language_mode: LanguageMode,
    ) {
        rt::dcheck!(matches!(self.state, BackgroundMergeTaskState::NotStarted));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let lookup_result = isolate.compilation_cache().lookup_script(source_text, script_details, language_mode);
        let mut script = <DirectHandle<Script>>::new();
        if !lookup_result.script().to_handle_direct_handle(script.p()) {
            self.m().state = BackgroundMergeTaskState::Done;
            return;
        }
        if lookup_result.is_compiled_scope().is_compiled() {
            // There already exists a compiled top-level SFI, so the main thread will
            // discard the background serialization results and use the top-level SFI
            // from the cache, assuming the top-level SFI is still compiled by then.
            // Thus, there is no need to keep the Script pointer for background merging.
            // Do nothing in this case.
            self.m().state = BackgroundMergeTaskState::Done;
        } else {
            rt::dcheck!(lookup_result.toplevel_sfi().base.is_null());
            // A background merge is required.
            self.set_up_on_main_thread(isolate, script);
        }
    }
}

pub unsafe fn verify_code_merge(isolate: Ptr<Isolate>, script: DirectHandle<Script>) {
    // Check that:
    //   * There aren't any duplicate scope info. Every scope/context should
    //     correspond to at most one scope info.
    //   * All published SFIs refer to the old script (i.e. we chose new vs old
    //     correctly, and updated new SFIs where needed).
    //   * All constant pool SFI entries point to an SFI referring to the old
    //     script (i.e. references were updated correctly).
    rt::scoped!(UnorderedMapScopeInfoTagged, scope_infos = UnorderedMapScopeInfoTagged::new());
    let scope_infos = scope_infos.p();
    let verify_scope_info = move |mut scope_info: Tagged<ScopeInfo>| {
        loop {
            let it = scope_infos.find_mut_2(Ptr::to(&mut scope_info.unique_id_in_script()));
            if !eq(it, scope_infos.end_mut()) {
                if it.second.base.base.ne(scope_info.base.base) {
                    isolate.push_params_and_die(
                        c"duplicate scope info unique id".p(),
                        Ptr::new(it.second.base.base.ptr() as *mut rt::c_void),
                        Ptr::new(scope_info.base.base.ptr() as *mut rt::c_void),
                        Ptr::null(),
                        Ptr::null(),
                        Ptr::null(),
                        Ptr::null(),
                    );
                }
                break;
            }
            *scope_infos.index_move_2(Ptr::to(&mut scope_info.unique_id_in_script())).m() = scope_info;
            if !scope_info.has_outer_scope_info() {
                break;
            }
            scope_info = scope_info.outer_scope_info_2();
        }
    };
    let script_infos_len = *Ptr::to(&mut script.infos().ulength()).value_move();
    for info_idx in 0..script_infos_len {
        if !script.infos().get(info_idx).is_weak_weak() {
            continue;
        }
        let info = script.infos().get(info_idx).get_heap_object_assume_weak_weak();
        let mut scope_info: Tagged<ScopeInfo> = if is::<
            HeapObject,
            _,
            CastTraitsImpl<SharedFunctionInfo>,
            CastTraitsSharedFunctionInfo,
            (),
            _,
            CastTraitsSharedFunctionInfo,
            (),
            _,
            _,
            _,
            _,
        >(info)
        {
            let sfi = cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(info);
            let _cmp = cmp_eq_impl_lhs_heap_object(sfi.script(), script.deref());
            rt::check!(_cmp, v8_fatal, c"sfi->script() == *script");
            if sfi.has_bytecode_array() {
                let bytecode = sfi.get_bytecode_array_isolate(isolate);
                let constant_pool = bytecode.constant_pool();
                let constant_pool_len = *Ptr::to(&mut constant_pool.ulength()).value_move();
                for constant_idx in 0..constant_pool_len {
                    let entry = constant_pool.get(constant_idx);
                    if is::<
                        Object,
                        _,
                        CastTraitsImpl<SharedFunctionInfo>,
                        CastTraitsSharedFunctionInfo,
                        (),
                        _,
                        CastTraitsSharedFunctionInfo,
                        (),
                        _,
                        _,
                        _,
                        _,
                    >(entry)
                    {
                        let inner_sfi = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(entry);
                        let id = inner_sfi.function_literal_id(RELAXED_LOAD);
                        let _cmp =
                            cmp_eq_impl_lhs_shared_function_info(make_weak(inner_sfi), script.infos().get(id as u32));
                        rt::check!(_cmp, v8_fatal, c"MakeWeak(inner_sfi) == script->infos()->get(id)");
                        let _cmp = cmp_eq_impl_lhs_heap_object(inner_sfi.script(), script.deref());
                        rt::check!(_cmp, v8_fatal, c"inner_sfi->script() == *script");
                    } else if is::<
                        Object,
                        _,
                        CastTraitsImpl<ScopeInfo>,
                        CastTraitsScopeInfo,
                        (),
                        _,
                        CastTraitsScopeInfo,
                        (),
                        _,
                        _,
                        _,
                        _,
                    >(entry)
                    {
                        verify_scope_info(cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(entry));
                    }
                }
            }
            if sfi.has_scope_info() {
                sfi.scope_info()
            } else if sfi.has_outer_scope_info() {
                sfi.get_outer_scope_info()
            } else {
                continue;
            }
        } else {
            cast::<ScopeInfo, HeapObject, _, Tagged<ScopeInfo>>(info)
        };
        verify_scope_info(scope_info);
    }
}

impl BackgroundMergeTask {
    /// Alternative step 1: on the main thread, if the caller has already looked up
    /// the script in the Isolate compilation cache, set up the necessary
    /// persistent data for the background merge.
    pub unsafe fn set_up_on_main_thread(&self, isolate: Ptr<Isolate>, cached_script: DirectHandle<Script>) {
        if V8_FLAGS.verify_code_merge.to_value() {
            verify_code_merge(isolate, cached_script);
        }
        self.persistent_handles
            .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_persistent_handles(isolate)).0));
        self.m().state = BackgroundMergeTaskState::PendingBackgroundWork;
        self.m().cached_script =
            MaybeHandle::<Script>::from_handle(self.persistent_handles.new_handle(cached_script.deref()));
    }
}

pub static FORCE_GC_DURING_NEXT_MERGE_FOR_TESTING: rt::Global<bool> = rt::Global::new(false);

impl BackgroundMergeTask {
    pub unsafe fn force_gc_during_next_merge_for_testing() { *FORCE_GC_DURING_NEXT_MERGE_FOR_TESTING.p().m() = true; }

    /// Step 2: on the background thread, update pointers in the new Script's
    /// object graph to point to corresponding objects from the cached Script where
    /// appropriate. May only be called if has_pending_background_work returned true.
    pub unsafe fn begin_merge_in_background(&self, isolate: Ptr<LocalIsolate>, new_script: DirectHandle<Script>) {
        rt::dcheck!(matches!(self.state, BackgroundMergeTaskState::PendingBackgroundWork));
        let local_heap = isolate.heap_mut();
        local_heap.attach_persistent_handles(unique_ptr::new_move(self.persistent_handles.p()));
        rt::object!(handle_scope = LocalHandleScope::construct_from_local_heap(local_heap));
        let old_script = <DirectHandle<Script>>::from_handle(self.cached_script.to_handle_checked());
        rt::scoped!(
            ConstantPoolPointerForwarder,
            forwarder = ConstantPoolPointerForwarder::new(local_heap, old_script)
        );
        let maybe_old_toplevel_sfi = old_script.infos().get(FUNCTION_LITERAL_ID_TOP_LEVEL as u32);
        if maybe_old_toplevel_sfi.is_weak_weak() {
            let old_toplevel_sfi = cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(
                maybe_old_toplevel_sfi.get_heap_object_assume_weak_weak(),
            );
            self.m().toplevel_sfi_from_cached_script = MaybeHandle::<SharedFunctionInfo>::from_handle(
                local_heap
                    .new_persistent_handle::<SharedFunctionInfo, _, Handle_2<SharedFunctionInfo>>(old_toplevel_sfi),
            );
        }
        // Iterate the SFI lists on both Scripts to set up the forwarding table and
        // follow-up worklists for the main thread.
        let old_script_infos_len = *Ptr::to(&mut old_script.infos().ulength()).value_move();
        let new_script_infos_len = *Ptr::to(&mut new_script.infos().ulength()).value_move();
        check_eq!(old_script_infos_len, new_script_infos_len, c"old_script_infos_len == new_script_infos_len");
        for i in 0..old_script_infos_len {
            let maybe_new_sfi = new_script.infos().get(i);
            // Acquire-load: pairs with the release-store in
            // SharedFunctionInfo::set_script so that a freshly-published SFI's field
            // initialisation is visible before we dereference it below.
            let maybe_old_info = old_script.infos().get_with_acquire_load_tag(i, ACQUIRE_LOAD);
            // We might have scope infos in the table if it's deserialized from a code
            // cache.
            if maybe_new_sfi.is_weak_weak()
                && is::<
                    HeapObject,
                    _,
                    CastTraitsImpl<SharedFunctionInfo>,
                    CastTraitsSharedFunctionInfo,
                    (),
                    _,
                    CastTraitsSharedFunctionInfo,
                    (),
                    _,
                    _,
                    _,
                    _,
                >(maybe_new_sfi.get_heap_object_assume_weak_weak())
            {
                let new_sfi = cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(
                    maybe_new_sfi.get_heap_object_assume_weak_weak(),
                );
                if maybe_old_info.is_weak_weak() {
                    forwarder.set_has_shared_function_info_to_forward();
                    // The old script and the new script both have SharedFunctionInfos for
                    // this function literal.
                    let old_sfi = cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(
                        maybe_old_info.get_heap_object_assume_weak_weak(),
                    );
                    // Make sure to allocate a persistent handle to the old sfi whether or
                    // not it or the new sfi have bytecode -- this is necessary to keep the
                    // old sfi reference in the old script list alive, so that pointers to
                    // the new sfi are redirected to the old sfi.
                    let old_sfi_handle = local_heap
                        .new_persistent_handle::<SharedFunctionInfo, _, Handle_2<SharedFunctionInfo>>(old_sfi);
                    if old_sfi.has_bytecode_array() {
                        // Reset the old SFI's bytecode age so that it won't likely get
                        // flushed right away. This operation might be racing against
                        // concurrent modification by another thread, but such a race is not
                        // catastrophic.
                        old_sfi.set_age(0);
                    } else if new_sfi.has_bytecode_array() {
                        // Also push the old_sfi to make sure it stays alive / isn't replaced.
                        self.new_compiled_data_for_cached_sfis.push_back_move(NewCompiledDataForCachedSfi {
                            cached_sfi: old_sfi_handle,
                            new_sfi: local_heap
                                .new_persistent_handle::<SharedFunctionInfo, _, Handle_2<SharedFunctionInfo>>(new_sfi),
                        });
                        if old_sfi.has_scope_info() {
                            new_sfi.set_scope_info(old_sfi.scope_info(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                        } else {
                            let outer_info = old_sfi.try_get_outer_scope_info();
                            if !outer_info.is_empty() {
                                new_sfi
                                    .scope_info()
                                    .set_outer_scope_info(outer_info, WriteBarrierMode::UPDATE_WRITE_BARRIER);
                            }
                        }
                        forwarder.add_bytecode_array(new_sfi.get_bytecode_array_local_isolate(isolate));
                    }
                } else {
                    // The old script didn't have a SharedFunctionInfo for this function
                    // literal, so it can use the new SharedFunctionInfo.
                    new_sfi.set_script(old_script.deref().base, RELEASE_STORE, WriteBarrierMode::UPDATE_WRITE_BARRIER);
                    self.used_new_sfis.push_back_move(
                        local_heap
                            .new_persistent_handle::<SharedFunctionInfo, _, Handle_2<SharedFunctionInfo>>(new_sfi),
                    );
                    if new_sfi.has_bytecode_array() {
                        forwarder.add_bytecode_array(new_sfi.get_bytecode_array_local_isolate(isolate));
                    }
                }
            } else if maybe_new_sfi.is_weak_weak()
                && is::<
                    HeapObject,
                    _,
                    CastTraitsImpl<ScopeInfo>,
                    CastTraitsScopeInfo,
                    (),
                    _,
                    CastTraitsScopeInfo,
                    (),
                    _,
                    _,
                    _,
                    _,
                >(maybe_new_sfi.get_heap_object_assume_weak_weak())
            {
                if !maybe_old_info.is_weak_weak() {
                    self.used_new_scope_infos.push_back_move(
                        local_heap.new_persistent_handle::<ScopeInfo, _, Handle_2<ScopeInfo>>(cast::<
                            ScopeInfo,
                            HeapObject,
                            _,
                            Tagged<ScopeInfo>,
                        >(
                            maybe_new_sfi.get_heap_object_assume_weak_weak(),
                        )),
                    );
                }
            }
            if maybe_old_info.is_weak_weak() {
                let mut sfi = <Tagged<SharedFunctionInfo>>::new();
                if try_cast::<
                    SharedFunctionInfo,
                    HeapObject,
                    _,
                    _,
                    CastTraitsImpl<SharedFunctionInfo>,
                    CastTraitsSharedFunctionInfo,
                    (),
                    _,
                    CastTraitsSharedFunctionInfo,
                    (),
                    _,
                    _,
                    _,
                    _,
                >(maybe_old_info.get_heap_object_assume_weak_weak(), sfi.p())
                {
                    if !sfi.has_scope_info() {
                        self.sfis_without_scope_info.insert(Ptr::to(&mut (i as i32)));
                    }
                }
                forwarder.record_scope_infos(maybe_old_info);
                // If the old script has a SFI, point to it from the new script to
                // indicate we've already seen it and we'll reuse it if necessary (if
                // newly compiled bytecode points to it).
                new_script.infos().set_value(i, maybe_old_info, DEFAULT_MODE);
            }
        }
        // Since we are walking the script infos weak list both when figuring out
        // which SFIs to merge above, and actually merging them below, make sure that
        // a GC here which clears any dead weak refs or flushes any bytecode doesn't
        // break anything.
        if *FORCE_GC_DURING_NEXT_MERGE_FOR_TESTING.p() {
            // This GC is only synchronous on the main thread at the moment.
            rt::dcheck!(isolate.is_main_thread());
            local_heap.as_heap().collect_all_available_garbage(GarbageCollectionReason::Testing);
        }
        if forwarder.has_anything_to_forward() {
            let begin = self.used_new_sfis.begin_mut();
            let end = self.used_new_sfis.end_mut();
            while !eq_wrap_iter(begin, end) {
                let new_sfi = <DirectHandle<SharedFunctionInfo>>::from_handle(*begin.deref());
                forwarder.update_scope_info(new_sfi.deref());
                begin.inc();
            }
            let begin_2 = self.used_new_scope_infos.begin_mut();
            let end_2 = self.used_new_scope_infos.end_mut();
            while !eq_wrap_iter(begin_2, end_2) {
                let new_scope = <DirectHandle<ScopeInfo>>::from_handle(*begin_2.deref());
                forwarder.update_standalone_scope_info(new_scope.deref());
                begin_2.inc();
            }
            for new_compiled_data in rt::each(
                self.new_compiled_data_for_cached_sfis.begin_mut().__i,
                self.new_compiled_data_for_cached_sfis.end_mut().__i,
            ) {
                // It's possible that new_compiled_data.cached_sfi had
                // scope_info()->is_empty() while an inner function has scope info if the
                // cached_sfi was recreated when an outer function was recompiled. If so,
                // new_compiled_data.new_sfi does not have a reused scope info yet, and
                // we'll have found it when we visited the inner function. Try to pick it
                // up here.
                forwarder.install_own_scope_info(new_compiled_data.new_sfi.deref());
            }
            forwarder.iterate_and_forward_pointers();
        }
        self.persistent_handles
            .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(local_heap.detach_persistent_handles()).0));
        self.m().state = BackgroundMergeTaskState::PendingForegroundWork;
    }

    /// Step 3: on the main thread again, complete the merge so that all relevant
    /// objects are reachable from the cached Script. May only be called if
    /// has_pending_foreground_work returned true. Returns the top-level
    /// SharedFunctionInfo that should be used.
    pub unsafe fn complete_merge_in_foreground(
        &self,
        isolate: Ptr<Isolate>,
        new_script: DirectHandle<Script>,
    ) -> Handle_2<SharedFunctionInfo> {
        rt::dcheck!(matches!(self.state, BackgroundMergeTaskState::PendingForegroundWork));
        rt::scoped!(HandleScope, handle_scope = HandleScope::new(isolate));
        let old_script = <DirectHandle<Script>>::from_handle(self.cached_script.to_handle_checked());
        rt::scoped!(
            ConstantPoolPointerForwarder,
            forwarder = ConstantPoolPointerForwarder::new(isolate.main_thread_local_heap(), old_script)
        );
        // Find infos that didn't exist during the background work, but do now. This
        // means a re-merge is necessary. Potential references to the new script's SFI
        // need to be updated to point to the cached script's SFI instead. The cached
        // script's SFI's outer scope infos need to be used by the new script's outer
        // SFIs.
        let old_script_infos_len = *Ptr::to(&mut old_script.infos().ulength()).value_move();
        for i in 0..old_script_infos_len {
            let maybe_old_info = old_script.infos().get(i);
            let maybe_new_info = new_script.infos().get(i);
            if maybe_old_info.is_weak_weak() {
                if maybe_new_info.ne(maybe_old_info.base)
                    && is::<
                        HeapObject,
                        _,
                        CastTraitsImpl<SharedFunctionInfo>,
                        CastTraitsSharedFunctionInfo,
                        (),
                        _,
                        CastTraitsSharedFunctionInfo,
                        (),
                        _,
                        _,
                        _,
                        _,
                    >(maybe_old_info.get_heap_object_assume_weak_weak())
                {
                    forwarder.set_has_shared_function_info_to_forward();
                }
                forwarder.record_scope_infos(maybe_old_info);
            }
        }
        // If we found anything in the pass before, update the new data that we'll
        // merge in before actually merging it in.
        if forwarder.has_anything_to_forward() {
            let begin = self.used_new_sfis.begin_mut();
            let end = self.used_new_sfis.end_mut();
            while !eq_wrap_iter(begin, end) {
                let new_sfi = <DirectHandle<SharedFunctionInfo>>::from_handle(*begin.deref());
                forwarder.update_scope_info(new_sfi.deref());
                if new_sfi.has_bytecode_array() {
                    forwarder.add_bytecode_array(new_sfi.get_bytecode_array_isolate(isolate));
                }
                begin.inc();
            }
            let begin_2 = self.used_new_scope_infos.begin_mut();
            let end_2 = self.used_new_scope_infos.end_mut();
            while !eq_wrap_iter(begin_2, end_2) {
                let new_scope = <DirectHandle<ScopeInfo>>::from_handle(*begin_2.deref());
                forwarder.update_standalone_scope_info(new_scope.deref());
                begin_2.inc();
            }
            for new_compiled_data in rt::each(
                self.new_compiled_data_for_cached_sfis.begin_mut().__i,
                self.new_compiled_data_for_cached_sfis.end_mut().__i,
            ) {
                // Unconditionally track the new_compiled_data for updating, even if we
                // might not use it because old_sfi is already compiled. It's possible
                // that the old_sfi bytecode is dropped before we decide whether to
                // actually copy it.
                let sfi = new_compiled_data.new_sfi.deref();
                forwarder.update_scope_info(sfi);
                if new_compiled_data.new_sfi.has_bytecode_array() {
                    forwarder.add_bytecode_array(new_compiled_data.new_sfi.get_bytecode_array_isolate(isolate));
                }
            }
            forwarder.iterate_and_forward_pointers();
        }
        let compiled_data_it = self.new_compiled_data_for_cached_sfis.rbegin_mut();
        // Release the compiled data backwards to make sure that subtrees are always
        // consistent. Infos in the table are ordered by nesting, so this ensures that
        // e.g. by the time we release bytecode, its scope infos and sfis are already
        // in the table as well.
        // This is important because other background merge tasks as well as
        // concurrently running optimizing compile jobs might be looking at what we
        // release here.
        for index in 0..old_script_infos_len {
            let i = (old_script_infos_len - 1).wrapping_sub(index);
            let maybe_old_info = old_script.infos().get(i);
            let maybe_new_info = new_script.infos().get(i);
            if maybe_new_info.eq(maybe_old_info.base) {
                rt::dcheck!(i <= MAX_INT as u32);
                if ne_ptr___wrap_iter(compiled_data_it, self.new_compiled_data_for_cached_sfis.rend_mut())
                    && compiled_data_it.arrow().cached_sfi.function_literal_id(RELAXED_LOAD) >= i as i32
                {
                    check_eq_4!(
                        compiled_data_it.arrow().cached_sfi.function_literal_id(RELAXED_LOAD),
                        i,
                        c"compiled_data_it->cached_sfi->function_literal_id(kRelaxedLoad) == i"
                    );
                    let sfi = compiled_data_it.arrow().cached_sfi.deref();
                    if !sfi.is_compiled() && compiled_data_it.arrow().new_sfi.is_compiled() {
                        // Updating existing DebugInfos is not supported, but we don't expect
                        // uncompiled SharedFunctionInfos to contain DebugInfos.
                        // DCHECK(!compiled_data_it->cached_sfi->has_debug_info(isolate));
                        // The goal here is to copy every field except script from
                        // new_sfi to cached_sfi. The safest way to do so (including a DCHECK
                        // that no fields were skipped) is to first copy the script from
                        // cached_sfi to new_sfi, and then copy every field using copy_from.
                        compiled_data_it.arrow().new_sfi.set_script(
                            sfi.script_with_acquire_load_tag(ACQUIRE_LOAD),
                            RELEASE_STORE,
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                        sfi.copy_from(
                            compiled_data_it.arrow().new_sfi.deref(),
                            IsolateForSandbox::from_isolate(isolate),
                        );
                    }
                    compiled_data_it.post_inc(0);
                }
            } else if !maybe_old_info.is_weak_weak() {
                // Standalone eval ScopeInfos are only recorded for scopes within their
                // owning closure, so if the slot in old_script was cleared, the ScopeInfo
                // itself cannot still be alive in old_script.
                // DCHECK_IMPLIES(maybe_new_info.IsWeak() && Is<ScopeInfo>(maybe_new_info.GetHeapObjectAssumeWeak()),
                //     !forwarder.HasScopeInfoToUpdate(Cast<ScopeInfo>(maybe_new_info.GetHeapObjectAssumeWeak())));
                old_script.infos().set_value_release_store_tag(i, maybe_new_info, RELEASE_STORE, DEFAULT_MODE);
            }
        }
        let maybe_toplevel_sfi = old_script.infos().get(FUNCTION_LITERAL_ID_TOP_LEVEL as u32);
        check!(maybe_toplevel_sfi.is_weak_weak(), c"maybe_toplevel_sfi.IsWeak()");
        let result = handle::<_, Handle_2<SharedFunctionInfo>>(
            cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(
                maybe_toplevel_sfi.get_heap_object_assume_weak_weak(),
            ),
            isolate,
        );
        self.m().state = BackgroundMergeTaskState::Done;
        if isolate.needs_source_positions() {
            Script::init_line_ends(isolate, old_script);
            SharedFunctionInfo::ensure_source_positions_available(isolate, DirectHandle::from_handle(result));
        }
        if V8_FLAGS.verify_code_merge.to_value() {
            verify_code_merge(isolate, old_script);
        }
        handle_scope.close_and_escape(result)
    }
}

impl BackgroundCompileTask {
    pub unsafe fn finalize_script(
        &self,
        isolate: Ptr<Isolate>,
        source: DirectHandle<String>,
        script_details: Ptr<ScriptDetails>,
        maybe_cached_script: MaybeDirectHandle<Script>,
    ) -> MaybeHandle<SharedFunctionInfo> {
        let origin_options = script_details.origin_options;
        rt::dcheck!(self.flags.is_toplevel());
        rt::dcheck!(self.flags.is_module() == origin_options.is_module());
        let mut maybe_result = MaybeDirectHandle::<SharedFunctionInfo>::new();
        let mut script = self.script;
        // We might not have been able to finalize all jobs on the background
        // thread, so finalize those deferred jobs now.
        if finalize_deferred_unoptimized_compilation_jobs(
            isolate,
            DirectHandle::from_handle(script),
            self.jobs_to_retry_finalization_on_main_thread.p(),
            self.compile_state.pending_error_handler_mut(),
            self.finalize_unoptimized_compilation_data.p(),
        ) {
            maybe_result = MaybeDirectHandle::from_maybe_handle(self.outer_function_sfi);
        }
        let mut cached_script = <DirectHandle<Script>>::new();
        if maybe_cached_script.to_handle(cached_script.p()) && !maybe_result.is_null() {
            rt::object!(merge = BackgroundMergeTask::construct());
            merge.set_up_on_main_thread(isolate, cached_script);
            check!(merge.has_pending_background_work(), c"merge.HasPendingBackgroundWork()");
            merge.begin_merge_in_background(isolate.as_local_isolate(), DirectHandle::from_handle(script));
            check!(merge.has_pending_foreground_work(), c"merge.HasPendingForegroundWork()");
            let mut result = <DirectHandle<SharedFunctionInfo>>::from_handle(
                merge.complete_merge_in_foreground(isolate, DirectHandle::from_handle(script)),
            );
            maybe_result = MaybeDirectHandle::from_direct_handle(result);
            script =
                handle::<_, Handle_2<Script>>(cast::<Script, HeapObject, _, Tagged<Script>>(result.script()), isolate);
        // DCHECK_EQ(*script, *cached_script);
        // DCHECK(Object::strict_equals(script->source(), *source));
        // DCHECK(isolate->factory()->script_list()->Contains(MakeWeak(*script)));
        } else {
            Script::set_source_isolate(isolate, DirectHandle::from_handle(script), source);
            script.set_origin_options(origin_options);
            // The one post-hoc fix-up: Add the script to the script list.
            let mut scripts = <DirectHandle<WeakArrayList>>::from_handle(isolate.factory().script_list());
            scripts = WeakArrayList::append(
                isolate,
                scripts,
                MaybeObjectDirectHandle::weak(DirectHandle::from_handle_script(script)),
                AllocationType::Young,
            );
            isolate.heap_mut().set_root_script_list(TaggedObject::from_tagged_impl(scripts.deref().base.base));
            // Set the script fields after finalization, to keep this path the same
            // between main-thread and off-thread finalization.
            let mut no_gc = DisallowGarbageCollection::new();
            set_script_fields_from_details(isolate, script.deref(), script_details, no_gc.p());
            // After set_script_fields_from_details, so that a source map URL provided
            // through the API takes precedence. The locations come from the streamed
            // source; the embedder is expected to pass the same source here, but an
            // out-of-bounds location is ignored.
            Parser::set_debug_magic_comment_fields(
                isolate,
                DirectHandle::from_handle(script),
                source,
                self.debug_magic_comment_locations.p(),
            );
            log!(isolate, script_details(script.deref()));
        }
        self.report_statistics(isolate);
        let mut result = <DirectHandle<SharedFunctionInfo>>::new();
        if !maybe_result.to_handle(result.p()) {
            fail_with_prepared_exception(
                isolate,
                script,
                self.compile_state.pending_error_handler_mut(),
                ClearExceptionFlag::KEEP_EXCEPTION,
            );
            return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
        }
        finalize_unoptimized_script_compilation(
            isolate,
            script,
            self.flags.p(),
            self.compile_state.p(),
            self.finalize_unoptimized_compilation_data.p(),
        );
        MaybeHandle::from_handle(handle::<_, Handle_2<SharedFunctionInfo>>(result.deref(), isolate))
    }

    pub unsafe fn finalize_function(&self, isolate: Ptr<Isolate>, flag: ClearExceptionFlag) -> bool {
        rt::dcheck!(!self.flags.is_toplevel());
        let mut maybe_result = MaybeDirectHandle::<SharedFunctionInfo>::new();
        let input_shared_info =
            <DirectHandle<SharedFunctionInfo>>::from_handle(self.input_shared_info.to_handle_checked());
        // We might not have been able to finalize all jobs on the background
        // thread, so finalize those deferred jobs now.
        if finalize_deferred_unoptimized_compilation_jobs(
            isolate,
            DirectHandle::from_handle(self.script),
            self.jobs_to_retry_finalization_on_main_thread.p(),
            self.compile_state.pending_error_handler_mut(),
            self.finalize_unoptimized_compilation_data.p(),
        ) {
            maybe_result = MaybeDirectHandle::from_maybe_handle(self.outer_function_sfi);
        }
        self.report_statistics(isolate);
        let mut result = <DirectHandle<SharedFunctionInfo>>::new();
        if !maybe_result.to_handle(result.p()) {
            fail_with_prepared_exception(isolate, self.script, self.compile_state.pending_error_handler_mut(), flag);
            return false;
        }
        finalize_unoptimized_compilation(
            isolate,
            self.script,
            self.flags.p(),
            self.compile_state.p(),
            self.finalize_unoptimized_compilation_data.p(),
        );
        // Move the compiled data from the placeholder SFI back to the real SFI.
        input_shared_info.copy_from(result.deref(), IsolateForSandbox::from_isolate(isolate));
        true
    }

    pub unsafe fn report_statistics(&self, isolate: Ptr<Isolate>) {
        // Update use-counts.
        for feature in rt::values(self.use_counts.begin_mut(), self.use_counts.end_mut()) {
            isolate.count_usage(feature);
        }
    }
}

impl BackgroundDeserializeTask {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        mut cached_data: unique_ptr<CachedData, default_delete<CachedData>>,
    ) {
        let _cached_data = rt::guard(cached_data.p());
        self.m().isolate_for_local_isolate = isolate;
        self.cached_data.construct(cached_data.data, cached_data.length);
        self.m().off_thread_data = OffThreadDeserializeData::new();
        self.background_merge_task.construct();
        self.m().timer = isolate.counters().deserialize_script_on_background();
        self.m().background_time_in_microseconds = 0;
        // If the passed in cached data has ownership of the buffer, move it to the
        // task.
        if matches!(cached_data.buffer_policy, BufferPolicy::BufferOwned) && !self.cached_data.has_data_ownership() {
            cached_data.m().buffer_policy = BufferPolicy::BufferNotOwned;
            self.cached_data.acquire_data_ownership();
        }
    }

    pub unsafe fn run(&self) {
        let _timer =
            rt::scoped(TimedHistogramScope::new(self.timer, Ptr::null(), self.background_time_in_microseconds.p()));
        rt::scoped!(LazyTimedHistogramScope, script_type_timer = LazyTimedHistogramScope::new(Ptr::null()));
        rt::object!(
            isolate = LocalIsolate::construct(
                self.isolate_for_local_isolate,
                ThreadKind::Background,
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::new(isolate));
        rt::object!(handle_scope = LocalHandleScope::construct(isolate));
        CodeSerializer::start_deserialize_off_thread(isolate, self.cached_data.p(), self.off_thread_data.p());
        if self.off_thread_data.has_result() {
            let script = self.off_thread_data.get_only_script(isolate.heap_mut()).deref();
            script_type_timer.set_histogram(if script.origin_options().is_module() {
                self.isolate_for_local_isolate.counters().deserialize_script_on_background_module()
            } else {
                self.isolate_for_local_isolate.counters().deserialize_script_on_background_classic()
            });
            FlagValues::ENABLE_SLOW_ASSERTS.to_value();
        }
    }

    /// Checks the Isolate compilation cache to see whether it will be necessary to
    /// merge the newly deserialized objects into an existing Script. This can
    /// change the value of should_merge_with_existing_script, and embedders should
    /// check the latter after calling this. May only be called on a thread where
    /// the Isolate is currently entered.
    pub unsafe fn source_text_available(
        &self,
        isolate: Ptr<Isolate>,
        source_text: Handle_2<String>,
        script_details: Ptr<ScriptDetails>,
    ) {
        rt::dcheck!(isolate == self.isolate_for_local_isolate);
        if !CodeSerializer::notify_source_text_available(
            isolate,
            self.off_thread_data.p(),
            self.cached_data.p(),
            DirectHandle::from_handle(source_text),
            script_details,
        ) {
            return;
        }
        let language_mode = construct_language_mode(V8_FLAGS.use_strict.to_value());
        self.background_merge_task.set_up_on_main_thread_string(isolate, source_text, script_details, language_mode);
    }

    /// Returns whether the embedder should call merge_with_existing_script. This
    /// function may be called from any thread, any number of times, but its return
    /// value is only meaningful after source_text_available has completed.
    // DCHECK(v8_flags.merge_background_deserialized_script_with_compilation_cache);
    pub unsafe fn should_merge_with_existing_script(&self) -> bool {
        self.background_merge_task.has_pending_background_work() && self.off_thread_data.has_result()
    }

    /// Partially merges newly deserialized objects into an existing Script with
    /// the same source, as provided by source_text_available, and generates a list
    /// of follow-up work for the main thread. May be called from any thread, only
    /// once.
    pub unsafe fn merge_with_existing_script(&self) {
        rt::dcheck!(self.should_merge_with_existing_script());
        rt::object!(
            isolate = LocalIsolate::construct(
                self.isolate_for_local_isolate,
                ThreadKind::Background,
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::new(isolate));
        rt::object!(handle_scope = LocalHandleScope::construct_from_local_heap(isolate.heap_mut()));
        self.background_merge_task
            .begin_merge_in_background(isolate, self.off_thread_data.get_only_script(isolate.heap_mut()));
    }

    pub unsafe fn finish(
        &self,
        isolate: Ptr<Isolate>,
        source: DirectHandle<String>,
        script_details: Ptr<ScriptDetails>,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        CodeSerializer::finish_off_thread_deserialize(
            isolate,
            self.off_thread_data.p(),
            self.cached_data.p(),
            source,
            script_details,
            self.background_merge_task.p(),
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
        isolate: Ptr<Isolate>,
        shared_info: DirectHandle<SharedFunctionInfo>,
    ) -> bool {
        // DCHECK(shared_info->is_compiled());
        // DCHECK(shared_info->has_bytecode_array());
        // DCHECK(!shared_info->GetBytecodeArray(isolate)->has_source_position_table());
        // Source position collection should be context independent.
        rt::object!(null_context_scope = NullContextScope::construct(isolate));
        // Collecting source positions requires allocating a new source position
        // table.
        // DCHECK(AllowHeapAllocation::is_allowed());
        let bytecode = handle::<_, Handle_2<BytecodeArray>>(shared_info.get_bytecode_array_isolate(isolate), isolate);
        // TODO(v8:8510): Push the CLEAR_EXCEPTION flag or something like it down into
        // the parser so it aborts without setting an exception, which then
        // gets thrown. This would avoid the situation where potentially we'd reparse
        // several times (running out of stack each time) before hitting this limit.
        if get_current_stack_position() < isolate.stack_guard().real_climit() {
            // Stack is already exhausted.
            return false;
        }
        // Unfinalized scripts don't yet have the proper source string attached and
        // thus can't be reparsed.
        if cast::<Script, HeapObject, _, Tagged<Script>>(shared_info.script()).is_maybe_unfinalized(isolate) {
            return false;
        }
        rt::dcheck!(AllowCompilation::is_allowed(isolate));
        rt::dcheck!(ThreadId::current().eq(isolate.thread_id()));
        rt::dcheck!(!isolate.has_exception());
        let _state = rt::scoped(VMState::<{ StateTag::BYTECODE_COMPILER as u16 }>::new(isolate));
        rt::object!(postpone = PostponeInterruptsScope::construct(isolate, StackGuard::ALL_INTERRUPTS));
        rt::object!(
            timer = NestedTimedHistogramScope::construct(isolate.counters().collect_source_positions(), Ptr::null())
        );
        // Set up parse info.
        let flags = UnoptimizedCompileFlags::for_function_compile(isolate, shared_info.deref());
        flags.set_collect_source_positions(true);
        flags.set_is_reparse(true);
        // Prevent parallel tasks from being spawned by this job.
        flags.set_post_parallel_compile_tasks_for_eager_toplevel(false);
        flags.set_post_parallel_compile_tasks_for_lazy(false);
        rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
        rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
        rt::object!(parse_info = ParseInfo::construct(isolate, flags, compile_state.p(), reusable_state));
        // Parse and update ParseInfo with the results. Don't update parsing
        // statistics since we've already parsed the code before.
        if !parse_any(parse_info, shared_info, isolate, ReportStatisticsMode::new(false)) {
            // Parsing failed probably as a result of stack exhaustion.
            return fail_and_clear_exception(isolate);
        }
        // Character stream shouldn't be used again.
        parse_info.reset_character_stream();
        // Generate the unoptimized bytecode.
        // TODO(v8:8510): Consider forcing preparsing of inner functions to avoid
        // wasting time fully parsing them when they won't ever be used.
        rt::scoped!(unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>, job = unique_ptr::<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>::new());
        job.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(Interpreter::new_source_position_collection_job(
                parse_info,
                parse_info.literal(),
                bytecode,
                isolate.allocator(),
                isolate.main_thread_local_isolate(),
            ))
            .0,
        ));
        if !job.to_bool()
            || !matches!(job.execute_job(), CompilationJobStatus::SUCCEEDED)
            || !matches!(job.finalize_job(shared_info, isolate), CompilationJobStatus::SUCCEEDED)
        {
            // Recompiling failed probably as a result of stack exhaustion.
            return fail_and_clear_exception(isolate);
        }
        // DCHECK(job->compilation_info()->flags().collect_source_positions());
        // If debugging, make sure that instrumented bytecode has the source position
        // table set on it as well.
        let debug_info = shared_info.try_get_debug_info(isolate);
        if debug_info.to_bool() {
            if debug_info.value_mut().has_instrumented_bytecode_array() {
                let source_position_table = job.compilation_info().bytecode_array().source_position_table();
                debug_info.value_mut().debug_bytecode_array_with_isolate(isolate).set_source_position_table(
                    source_position_table,
                    RELEASE_STORE,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        rt::dcheck!(!isolate.has_exception());
        // DCHECK(shared_info->is_compiled_scope(isolate).is_compiled());
        true
    }

    // ===========================================================================
    // The following family of methods ensures a given function is compiled. The
    // general contract is that failures will be reported by returning {false},
    // whereas successful compilation ensures the {is_compiled} predicate on the
    // given function holds (except for live-edit, which compiles the world).

    pub unsafe fn compile_shared_function_info(
        isolate: Ptr<Isolate>,
        shared_info: Handle_2<SharedFunctionInfo>,
        flag: ClearExceptionFlag,
        is_compiled_scope: Ptr<IsCompiledScope>,
        create_source_positions_flag: CreateSourcePositions,
    ) -> bool {
        // We should never reach here if the function is already compiled.
        // DCHECK(!shared_info->is_compiled());
        rt::dcheck!(!is_compiled_scope.is_compiled());
        rt::dcheck!(AllowCompilation::is_allowed(isolate));
        rt::dcheck!(ThreadId::current().eq(isolate.thread_id()));
        rt::dcheck!(!isolate.has_exception());
        // DCHECK(!shared_info->has_bytecode_array());
        let _state = rt::scoped(VMState::<{ StateTag::BYTECODE_COMPILER as u16 }>::new(isolate));
        rt::object!(postpone = PostponeInterruptsScope::construct(isolate, StackGuard::ALL_INTERRUPTS));
        let _compile_timer = rt::scoped(TimerEventScope::<TimerEventCompileCode>::new(isolate));
        let _timer = rt::scoped(AggregatedHistogramTimerScope::new(isolate.counters().compile_lazy()));
        let script =
            Handle_2::with_object(cast::<Script, HeapObject, _, Tagged<Script>>(shared_info.script()), isolate);
        // Set up parse info.
        let flags = UnoptimizedCompileFlags::for_function_compile(isolate, shared_info.deref());
        if *create_source_positions_flag.to_ref() {
            flags.set_collect_source_positions(true);
        }
        rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
        rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
        rt::object!(parse_info = ParseInfo::construct(isolate, flags, compile_state.p(), reusable_state));
        // Check if the compiler dispatcher has shared_info enqueued for compile.
        let dispatcher = isolate.lazy_compile_dispatcher();
        if !dispatcher.is_null() && dispatcher.is_enqueued(DirectHandle::from_handle(shared_info)) {
            if !dispatcher.finish_now(DirectHandle::from_handle(shared_info)) {
                return fail_with_exception(isolate, script, parse_info, flag);
            }
            is_compiled_scope.assign_move(Ptr::to(&mut shared_info.is_compiled_scope_isolate(isolate)));
            rt::dcheck!(is_compiled_scope.is_compiled());
            return true;
        }
        if shared_info.has_uncompiled_data_with_preparse_data(IsolateForSandbox::from_isolate(isolate)) {
            parse_info.set_consumed_preparse_data(ConsumedPreparseData::for_(
                isolate,
                handle(
                    shared_info
                        .uncompiled_data_with_preparse_data(IsolateForSandbox::from_isolate(isolate))
                        .preparse_data(),
                    isolate,
                ),
            ));
        }
        // Parse and update ParseInfo with the results.
        if !parse_any(parse_info, DirectHandle::from_handle(shared_info), isolate, ReportStatisticsMode::new(true)) {
            return fail_with_exception(isolate, script, parse_info, flag);
        }
        parse_info.literal().set_shared_function_info(shared_info);
        // Generate the unoptimized bytecode.
        rt::scoped!(
            FinalizeUnoptimizedCompilationDataList,
            finalize_unoptimized_compilation_data_list = FinalizeUnoptimizedCompilationDataList::new()
        );
        if !iteratively_execute_and_finalize_unoptimized_compilation_jobs_isolate(
            isolate,
            script,
            parse_info,
            isolate.allocator(),
            is_compiled_scope,
            finalize_unoptimized_compilation_data_list.p(),
            Ptr::null(),
        ) {
            return fail_with_exception(isolate, script, parse_info, flag);
        }
        finalize_unoptimized_compilation(
            isolate,
            script,
            flags.p(),
            compile_state.p(),
            finalize_unoptimized_compilation_data_list.p(),
        );
        if V8_FLAGS.always_sparkplug.to_value() {
            compile_all_with_baseline(isolate, finalize_unoptimized_compilation_data_list.p());
        }
        if script.produce_compile_hints() {
            // Log lazy function compilation.
            let mut list: DirectHandle<ArrayList> = if is_undefined(script.compiled_lazy_function_positions().base) {
                let initial_lazy_function_position_list_size: u32 = 100;
                ArrayList::make_isolate(isolate, initial_lazy_function_position_list_size, AllocationType::Young)
            } else {
                direct_handle_tagged::<ArrayList, _, Handle_2<ArrayList>>(
                    cast::<ArrayList, Union<ArrayList, Undefined>, _, Tagged<ArrayList>>(
                        script.compiled_lazy_function_positions(),
                    ),
                    isolate,
                )
            };
            list = ArrayList::add(isolate, list, Smi::from_int(shared_info.start_position()), AllocationType::Young);
            script.set_compiled_lazy_function_positions(
                TaggedUnion::from_tagged(list.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        rt::dcheck!(!isolate.has_exception());
        rt::dcheck!(is_compiled_scope.is_compiled());
        true
    }

    pub unsafe fn compile(
        isolate: Ptr<Isolate>,
        function: DirectHandle<JSFunction>,
        flag: ClearExceptionFlag,
        is_compiled_scope: Ptr<IsCompiledScope>,
    ) -> bool {
        // We should never reach here if the function is already compiled or
        // optimized.
        // DCHECK(!function->is_compiled(isolate));
        // DCHECK_IMPLIES(function->has_feedback_vector() && function->is_tiering_requested_or_in_progress(isolate),
        //     function->shared()->is_compiled());
        // DCHECK_IMPLIES(function->has_available_optimized_code(isolate), function->shared()->is_compiled());
        // Reset the JSFunction if we are recompiling due to the bytecode having been
        // flushed.
        function
            .reset_if_code_flushed(isolate, Ptr::to(&mut rt::scoped(OptionalFnFunction_4::from_nullopt_t(NULLOPT)).0));
        let shared_info = Handle_2::with_object(function.shared(), isolate);
        // Ensure shared function info is compiled.
        is_compiled_scope.assign_move(Ptr::to(&mut shared_info.is_compiled_scope_isolate(isolate)));
        if !is_compiled_scope.is_compiled()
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
        rt::dcheck!(is_compiled_scope.is_compiled());
        let code = <DirectHandle<Code>>::with_object(shared_info.get_code(isolate), isolate);
        // Initialize the feedback cell for this JSFunction and reset the interrupt
        // budget for feedback vector allocation even if there is a closure feedback
        // cell array. We are re-compiling when we have a closure feedback cell array
        // which means we are compiling after a bytecode flush.
        // TODO(verwaest/mythria): Investigate if allocating feedback vector
        // immediately after a flush would be better.
        JSFunction::initialize_feedback_cell(isolate, function, is_compiled_scope, true);
        function.reset_tiering_requests(isolate);
        function.update_code(isolate, code.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // Install a feedback vector if necessary.
        if matches!(code.kind(), CodeKind::BASELINE) {
            JSFunction::ensure_feedback_vector(isolate, function, is_compiled_scope);
        }
        // Check postconditions on success.
        rt::dcheck!(!isolate.has_exception());
        // DCHECK(function->shared()->is_compiled());
        // DCHECK(function->is_compiled(isolate));
        true
    }

    pub unsafe fn compile_shared_with_baseline(
        isolate: Ptr<Isolate>,
        shared: Handle_2<SharedFunctionInfo>,
        flag: ClearExceptionFlag,
        is_compiled_scope: Ptr<IsCompiledScope>,
    ) -> bool {
        // We shouldn't be passing uncompiled functions into this function.
        rt::dcheck!(is_compiled_scope.is_compiled());
        // Early return for already baseline-compiled functions.
        if shared.has_baseline_code() {
            return true;
        }
        // Check if we actually can compile with baseline.
        if !can_compile_with_baseline(isolate, shared.deref()) {
            return false;
        }
        let check = StackLimitCheck::new(isolate);
        if check.js_has_overflowed((STACK_SPACE_REQUIRED_FOR_COMPILATION * KB) as usize) {
            if matches!(flag, ClearExceptionFlag::KEEP_EXCEPTION) {
                isolate.stack_overflow();
            }
            return false;
        }
        CompilerTracer::trace_start_baseline_compile(isolate, DirectHandle::from_handle(shared));
        let mut code = <DirectHandle<Code>>::new();
        let mut time_taken = TimeDelta::new();
        {
            let _timer = rt::scoped(ScopedTimer::new(
                if V8_FLAGS.trace_baseline.to_value() || V8_FLAGS.log_function_events.to_value() {
                    time_taken.p()
                } else {
                    Ptr::null()
                },
            ));
            if !generate_baseline_code(isolate, shared).to_handle(code.p()) {
                // TODO(leszeks): This can only fail because of an OOM. Do we want to
                // report these somehow, or silently ignore them?
                return false;
            }
            shared.set_baseline_code(code.deref(), RELEASE_STORE, WriteBarrierMode::UPDATE_WRITE_BARRIER);
            shared.set_age(0);
        }
        let time_taken_ms = time_taken.in_milliseconds_f();
        CompilerTracer::trace_finish_baseline_compile(isolate, DirectHandle::from_handle(shared), time_taken_ms);
        if is_script_heap_object(shared.script()) {
            Self::log_function_compilation(
                isolate,
                CodeTag::Function,
                direct_handle_tagged(cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()), isolate),
                DirectHandle::from_handle(shared),
                DirectHandle::new(),
                cast::<AbstractCode, Code, _, _>(code),
                CodeKind::BASELINE,
                time_taken_ms,
            );
        }
        true
    }

    pub unsafe fn compile_baseline(
        isolate: Ptr<Isolate>,
        function: DirectHandle<JSFunction>,
        flag: ClearExceptionFlag,
        is_compiled_scope: Ptr<IsCompiledScope>,
    ) -> bool {
        let shared = Handle_2::with_object(function.shared(), isolate);
        if !Self::compile_shared_with_baseline(isolate, shared, flag, is_compiled_scope) {
            return false;
        }
        // Baseline code needs a feedback vector.
        JSFunction::ensure_feedback_vector(isolate, function, is_compiled_scope);
        let baseline_code = shared.baseline_code(ACQUIRE_LOAD);
        // DCHECK_EQ(baseline_code->kind(), CodeKind::BASELINE);
        function.update_code_keep_tiering_requests(isolate, baseline_code, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        true
    }

    pub unsafe fn compile_toplevel(
        parse_info: Ptr<ParseInfo>,
        script: Handle_2<Script>,
        isolate: Ptr<Isolate>,
        is_compiled_scope: Ptr<IsCompiledScope>,
    ) -> MaybeHandle<SharedFunctionInfo> {
        compile_toplevel(
            parse_info,
            script,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            isolate,
            is_compiled_scope,
        )
    }

    /// Finalize and install code from previously run background compile task.
    pub unsafe fn finalize_background_compile_task(
        task: Ptr<BackgroundCompileTask>,
        isolate: Ptr<Isolate>,
        flag: ClearExceptionFlag,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new(isolate));
        if !task.finalize_function(isolate, flag) {
            return false;
        }
        rt::dcheck!(!isolate.has_exception());
        true
    }

    pub unsafe fn compile_optimized(
        isolate: Ptr<Isolate>,
        function: DirectHandle<JSFunction>,
        mode: ConcurrencyMode,
        code_kind: CodeKind,
    ) {
        function.trace_optimization_status(c"^%s".p(), rt::va!(code_kind_to_string(code_kind)));
        rt::dcheck!(code_kind_is_optimized_js_function(code_kind));
        rt::dcheck!(AllowCompilation::is_allowed(isolate));
        if V8_FLAGS.stress_concurrent_inlining.to_value()
            && isolate.concurrent_recompilation_enabled()
            && is_synchronous(mode)
            && isolate.node_observer().is_null()
        {
            spawn_duplicate_concurrent_job_for_stress_testing(isolate, function, mode, code_kind);
        }
        let mut code = <DirectHandle<Code>>::new();
        // DCHECK_IMPLIES(v8_flags.log_function_events, function->IsLoggingRequested(isolate));
        if !get_or_compile_optimized(
            isolate,
            function,
            mode,
            code_kind,
            BytecodeOffset::none(),
            CompileResultBehavior::Default,
        )
        .to_handle_direct_handle(code.p())
        {
            // We can get here from compile_lazy when we have requested optimized code
            // which isn't yet ready. Without Leaptiering, we'll already have set the
            // function's code to the bytecode/baseline code on the SFI. However, in the
            // leaptiering case, we potentially need to do this now.
            if !function.is_compiled(IsolateForSandbox::from_isolate(isolate)) {
                function.update_code_keep_tiering_requests(
                    isolate,
                    function.shared().get_code(isolate),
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
        isolate: Ptr<Isolate>,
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
            rt::dcheck!(eval_position == NO_SOURCE_POSITION);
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
            if !it.done() && it.is_javascript() {
                rt::object!(FrameSummary, summary = it.get_top_valid_frame());
                outer_info = direct_handle_tagged::<SharedFunctionInfo, _, Handle_2<SharedFunctionInfo>>(
                    summary.as_java_script().function().shared(),
                    isolate,
                );
                eval_position = summary.code_offset().wrapping_neg();
            } else {
                eval_position = 0;
                allow_eval_cache = false;
            }
        } else {
            compilation_kind = CompilationKind::DirectEval;
        }
        let compilation_cache = isolate.compilation_cache();
        let mut eval_result = InfoCellPair::new();
        if allow_eval_cache {
            eval_result =
                compilation_cache.lookup_eval(source, outer_info, context, language_mode, eval_cache_position);
        }
        if eval_result.has_js_function() {
            let mut result =
                direct_handle_tagged::<JSFunction, _, Handle_2<JSFunction>>(eval_result.js_function(), isolate);
            check_eq_5!(
                result.context().scope_info(),
                context.scope_info(),
                c"result->context()->scope_info() == context->scope_info()"
            );
            let feedback_cell = result.raw_feedback_cell();
            let cell_transition = feedback_cell.increment_closure_count(isolate);
            if matches!(cell_transition, ClosureCountTransition::OneToMany)
                && result.code(IsolateForSandbox::from_isolate(isolate)).is_context_specialized()
            {
                result.update_code(
                    isolate,
                    isolate.builtins().code_handle(builtin::CompileLazy).deref(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            result.set_context_release_store_tag(
                context.deref(),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return MaybeDirectHandle::from_direct_handle(result);
        }
        let mut shared_info = <DirectHandle<SharedFunctionInfo>>::new();
        let mut is_compiled_scope = IsCompiledScope::new();
        let script: Handle_2<Script>;
        if eval_result.has_shared() {
            // Make sure that the scope_info of the context we're eval-ing in matches
            // the scope_info we compiled the code for.
            check_implies!(!is_native_context_heap_object(context.deref().base), eval_result.shared().get_outer_scope_info().base.base.eq(context.scope_info().base.base), c"!IsNativeContext(*context) implies eval_result.shared()->GetOuterScopeInfo() == context->scope_info()");
            shared_info = <DirectHandle<SharedFunctionInfo>>::with_object(eval_result.shared(), isolate);
            script =
                Handle_2::with_object(cast::<Script, HeapObject, _, Tagged<Script>>(shared_info.script()), isolate);
            is_compiled_scope = shared_info.is_compiled_scope_isolate(isolate);
        } else {
            let flags = UnoptimizedCompileFlags::for_toplevel_compile(
                isolate,
                true,
                language_mode,
                REPLMode::No,
                ScriptType::Classic,
                V8_FLAGS.lazy_eval.to_value(),
            );
            flags.set_is_eval(true);
            flags.set_parsing_while_debugging(parsing_while_debugging);
            flags.set_private_name_lookup_skips_outer_class(private_name_lookup_skips_outer_class);
            rt::dcheck!(!flags.is_module());
            flags.set_parse_restriction(restriction);
            rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
            rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
            rt::object!(parse_info = ParseInfo::construct(isolate, flags, compile_state.p(), reusable_state));
            parse_info.set_parameters_end_pos(parameters_end_pos);
            let mut maybe_outer_scope_info = MaybeDirectHandle::<ScopeInfo>::new();
            if !is_native_context_heap_object(context.deref().base) {
                maybe_outer_scope_info =
                    MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<ScopeInfo, _, Handle_2<ScopeInfo>>(
                        context.scope_info(),
                        isolate,
                    ));
            }
            script = parse_info.create_script_isolate(
                isolate,
                source,
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                origin_options_for_eval(
                    TaggedObject::from_tagged_impl(outer_info.script().base),
                    parsing_while_debugging,
                ),
                NativesFlag::NOT_NATIVES_CODE,
            );
            script.set_outer_language_mode(language_mode);
            script.set_compilation_kind(compilation_kind);
            script.set_eval_from_shared(outer_info.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            script.set_eval_from_position(eval_position);
            if !maybe_outer_scope_info.is_null() {
                script.set_eval_from_scope_info(
                    TaggedObject::from_tagged_impl(maybe_outer_scope_info.to_handle_checked().deref().base.base),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            if !compile_toplevel(parse_info, script, maybe_outer_scope_info, isolate, is_compiled_scope.p())
                .to_handle_direct_handle(shared_info.p())
            {
                return MaybeDirectHandle::new();
            }
            if !parse_info.allow_eval_cache() {
                allow_eval_cache = false;
            }
        }
        // If caller is strict mode, the result must be in strict mode as well.
        // DCHECK(is_sloppy(language_mode) || is_strict(shared_info->language_mode()));
        let result: DirectHandle<JSFunction>;
        if eval_result.has_shared() {
            {
                rt::local!(t = JSFunctionBuilder::construct(isolate, shared_info, context));
                result = <DirectHandle<JSFunction>>::from_handle(t.set_allocation_type(AllocationType::Young).build());
            }
            // TODO(mythria): I don't think we need this here. post_instantiation
            // already initializes feedback cell.
            JSFunction::initialize_feedback_cell(isolate, result, is_compiled_scope.p(), true);
            if allow_eval_cache {
                // Make sure to cache this result.
                <DirectHandle<FeedbackCell>>::with_object(result.raw_feedback_cell(), isolate);
                compilation_cache.update_eval(source, outer_info, result, language_mode, eval_cache_position);
            }
        } else {
            {
                rt::local!(t = JSFunctionBuilder::construct(isolate, shared_info, context));
                result = <DirectHandle<JSFunction>>::from_handle(t.set_allocation_type(AllocationType::Young).build());
            }
            // TODO(mythria): I don't think we need this here. post_instantiation
            // already initializes feedback cell.
            JSFunction::initialize_feedback_cell(isolate, result, is_compiled_scope.p(), true);
            if allow_eval_cache {
                compilation_cache.put_eval(source, outer_info, result, eval_cache_position);
            }
            if isolate.dynamic_script_callback().is_some() && !script.eval_from_shared().is_user_java_script() {
                let _state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new(isolate));
                let native_context = <DirectHandle<NativeContext>>::with_object(context.native_context(), isolate);
                rt::known(isolate.dynamic_script_callback())(
                    rt::same_bytes(Utils::to_local_native_context(native_context)),
                    script.id(),
                );
            }
        }
        check!(is_compiled_scope.is_compiled(), c"is_compiled_scope.is_compiled()");
        MaybeDirectHandle::from_direct_handle(result)
    }
}

#[cfg(not(feature = "libv8.so"))]
/// Check whether embedder allows code generation in this context.
/// (via v8::Isolate::set_modify_code_generation_from_strings_callback)
pub unsafe fn modify_code_generation_from_strings(
    isolate: Ptr<Isolate>,
    context: DirectHandle<NativeContext>,
    source: Ptr<Handle<Object>>,
    is_code_like: bool,
) -> bool {
    rt::dcheck!(isolate.modify_code_gen_callback().is_some());
    rt::dcheck!(!source.is_null());
    // Callback set. Run it, and use the return value as source, or block
    // execution if it's not set.
    let _state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new(isolate));
    let result: ModifyCodeGenerationFromStringsResult = rt::known(isolate.modify_code_gen_callback())(
        rt::same_bytes(Utils::to_local_native_context(context)),
        rt::same_bytes(Utils::to_local::<Object, _, Value>(*source)),
        is_code_like,
    );
    if result.codegen_allowed && !result.modified_source.is_empty() {
        // Use the new source (which might be the same as the old source).
        *source.m() = Handle::from_handle(Utils::open_handle_ptr(result.modified_source.to_local_checked().deref()));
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
        isolate: Ptr<Isolate>,
        context: DirectHandle<NativeContext>,
        original_source: Handle<Object>,
        is_code_like: bool,
    ) -> pair<MaybeDirectHandle<String>, bool> {
        // Check if the context unconditionally allows code gen from strings.
        // allow_code_gen_from_strings can be many things, so we'll always check
        // against the 'false' literal, so that e.g. undefined and 'true' are treated
        // the same.
        if !is_false_object(context.allow_code_gen_from_strings()) && is_string(original_source.deref_object()) {
            return pair::<MaybeDirectHandle<String>, bool>::with_u1_string_maybe_direct_handle(
                cast::<String, Object, _, _>(original_source),
                false,
            );
        }
        // Check if the context wants to block or modify this source object.
        // Double-check that we really have a string now.
        // (Let modify_code_gen_callback decide, if it's been set.)
        if isolate.modify_code_gen_callback().is_some() {
            let mut modified_source = original_source;
            if !modify_code_generation_from_strings(isolate, context, modified_source.p(), is_code_like) {
                return pair::with_u1_move::<_, String>(MaybeHandle::<String>::new(), false);
            }
            if !is_string(modified_source.deref_object()) {
                return pair::with_u1_move::<_, String>(MaybeHandle::<String>::new(), true);
            }
            return pair::<MaybeDirectHandle<String>, bool>::with_u1_string_maybe_direct_handle(
                cast::<String, Object, _, _>(modified_source),
                false,
            );
        }
        if !is_false_object(context.allow_code_gen_from_strings())
            && Object::is_code_like(original_source.deref_object(), isolate)
        {
            // Codegen is unconditionally allowed, and we're been given a CodeLike
            // object. Stringify.
            let stringified_source = Object::to_string_object_handle(isolate, original_source);
            return pair::with_u1_move::<_, String>(stringified_source, stringified_source.is_null());
        }
        // If unconditional codegen was disabled, and no callback defined, we block
        // strings and allow all other objects.
        pair::with_u1_move::<_, String>(MaybeHandle::<String>::new(), !is_string(original_source.deref_object()))
    }

    pub unsafe fn get_function_from_validated_string(
        isolate: Ptr<Isolate>,
        native_context: DirectHandle<NativeContext>,
        source: MaybeDirectHandle<String>,
        restriction: ParseRestriction,
        parameters_end_pos: i32,
    ) -> MaybeDirectHandle<JSFunction> {
        // Raise an EvalError if we did not receive a string.
        if source.is_null() {
            let error_message = native_context.error_message_for_code_generation_from_strings();
            throw_new_error!(
                isolate,
                new_eval_error_with_args_object(MessageTemplate::CodeGenFromStrings, error_message)
            );
        }
        // Compile source string in the native context.
        let eval_position = NO_SOURCE_POSITION;
        let outer_info =
            <DirectHandle<SharedFunctionInfo>>::with_object(native_context.empty_function().shared(), isolate);
        Self::get_function_from_eval(
            isolate,
            source.to_handle_checked(),
            outer_info,
            DirectHandle::from_direct_handle_native_context(native_context),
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
        isolate: Ptr<Isolate>,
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
    pub isolate: Ptr<Isolate>,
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
        &self,
        isolate: Ptr<Isolate>,
        no_cache_reason: NoCacheReason,
        script_type: ScriptType,
        compilation_details: Ptr<CompilationDetails>,
    ) {
        self.m().isolate = isolate;
        self.m().histogram_scope =
            LazyTimedHistogramScope::new(compilation_details.foreground_time_in_microseconds.p());
        self.all_scripts_histogram_scope.construct(isolate.counters().compile_script(), Ptr::null());
        self.script_type_histogram_scope.construct(
            if matches!(script_type, ScriptType::Module) {
                isolate.counters().compile_script_module()
            } else {
                isolate.counters().compile_script_classic()
            },
            Ptr::null(),
        );
        self.m().no_cache_reason = no_cache_reason;
        self.m().hit_isolate_cache = false;
        self.m().consuming_code_cache = false;
        self.m().consuming_code_cache_failed = false;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        let cache_behaviour = self.get_cache_behaviour();
        let cache_behaviour_histogram = self.isolate.counters().compile_script_cache_behaviour();
        // Sanity check that the histogram has exactly one bin per enum entry.
        // DCHECK_EQ(0, cache_behaviour_histogram->min());
        // DCHECK_EQ(static_cast<int>(CacheBehaviour::kCount), cache_behaviour_histogram->max() + 1);
        // DCHECK_EQ(static_cast<int>(CacheBehaviour::kCount), cache_behaviour_histogram->num_buckets());
        cache_behaviour_histogram.add_sample(cache_behaviour as i32);
        self.histogram_scope.set_histogram(self.get_cache_behaviour_timed_histogram(cache_behaviour));
        self.script_type_histogram_scope.destroy();
        self.all_scripts_histogram_scope.destroy();
        self.histogram_scope.destroy();
    }

    #[inline]
    pub unsafe fn set_hit_isolate_cache(&self) { self.m().hit_isolate_cache = true; }

    #[inline]
    pub unsafe fn set_consuming_code_cache(&self) { self.m().consuming_code_cache = true; }

    #[inline]
    pub unsafe fn set_consuming_code_cache_failed(&self) { self.m().consuming_code_cache_failed = true; }

    #[inline]
    pub unsafe fn get_cache_behaviour(&self) -> CacheBehaviour {
        if self.consuming_code_cache {
            if self.hit_isolate_cache {
                return CacheBehaviour::HitIsolateCacheWhenConsumeCodeCache;
            } else if self.consuming_code_cache_failed {
                return CacheBehaviour::ConsumeCodeCacheFailed;
            }
            return CacheBehaviour::ConsumeCodeCache;
        }
        if self.hit_isolate_cache {
            // A roundabout way of knowing the embedder is going to produce a code
            // cache (which is done by a separate API call later) is to check whether
            // no_cache_reason is
            // ScriptCompiler::NoCacheBecauseDeferredProduceCodeCache.
            if matches!(self.no_cache_reason, NoCacheReason::NoCacheBecauseDeferredProduceCodeCache) {
                return CacheBehaviour::HitIsolateCacheWhenProduceCodeCache;
            } else if matches!(self.no_cache_reason, NoCacheReason::NoCacheBecauseStreamingSource) {
                return CacheBehaviour::HitIsolateCacheWhenStreamingSource;
            }
            return CacheBehaviour::HitIsolateCacheWhenNoCache;
        }
        match self.no_cache_reason {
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
    pub unsafe fn get_cache_behaviour_timed_histogram(&self, cache_behaviour: CacheBehaviour) -> Ptr<TimedHistogram> {
        match cache_behaviour {
            // Even if we hit the isolate's compilation cache, we currently recompile
            // when we want to produce the code cache.
            CacheBehaviour::ProduceCodeCache | CacheBehaviour::HitIsolateCacheWhenProduceCodeCache => {
                self.isolate.counters().compile_script_with_produce_cache()
            }
            CacheBehaviour::HitIsolateCacheWhenNoCache
            | CacheBehaviour::HitIsolateCacheWhenConsumeCodeCache
            | CacheBehaviour::HitIsolateCacheWhenStreamingSource => {
                self.isolate.counters().compile_script_with_isolate_cache_hit()
            }
            CacheBehaviour::ConsumeCodeCacheFailed => self.isolate.counters().compile_script_consume_failed(),
            CacheBehaviour::ConsumeCodeCache => self.isolate.counters().compile_script_with_consume_cache(),
            // Note that this only counts the finalization part of streaming, the
            // actual streaming compile is counted by BackgroundCompileTask into
            // "compile_script_on_background".
            CacheBehaviour::NoCacheBecauseStreamingSource => {
                self.isolate.counters().compile_script_streaming_finalization()
            }
            CacheBehaviour::NoCacheBecauseInlineScript => {
                self.isolate.counters().compile_script_no_cache_because_inline_script()
            }
            CacheBehaviour::NoCacheBecauseScriptTooSmall => {
                self.isolate.counters().compile_script_no_cache_because_script_too_small()
            }
            CacheBehaviour::NoCacheBecauseCacheTooCold | CacheBehaviour::NoCacheBecauseInlineScriptCacheTooCold => {
                self.isolate.counters().compile_script_no_cache_because_cache_too_cold()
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
            | CacheBehaviour::NoCacheBecauseStaticCodeCache => self.isolate.counters().compile_script_no_cache_other(),
            CacheBehaviour::Count => unreachable!(),
        }
    }
}

impl rt::Destroy for ScriptCompileTimerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScriptCompileTimerScope) { ScriptCompileTimerScope::destroy(&*this) }
}

pub unsafe fn new_script(
    isolate: Ptr<Isolate>,
    parse_info: Ptr<ParseInfo>,
    source: DirectHandle<String>,
    script_details: ScriptDetails,
    natives: NativesFlag,
) -> Handle_2<Script> {
    // Create a script object describing the script to be compiled.
    let script = parse_info.create_script_isolate(
        isolate,
        source,
        MaybeDirectHandle::from_maybe_handle(script_details.wrapped_arguments),
        script_details.origin_options,
        natives,
    );
    let mut no_gc = DisallowGarbageCollection::new();
    set_script_fields_from_details(isolate, script.deref(), script_details.p(), no_gc.p());
    log!(isolate, script_details(script.deref()));
    script
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn compile_script_on_main_thread(
    flags: UnoptimizedCompileFlags,
    source: DirectHandle<String>,
    script_details: Ptr<ScriptDetails>,
    natives: NativesFlag,
    extension: Ptr<Extension>,
    isolate: Ptr<Isolate>,
    maybe_script: MaybeHandle<Script>,
    is_compiled_scope: Ptr<IsCompiledScope>,
    compile_hint_callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
    compile_hint_callback_data: Ptr<rt::c_void>,
) -> MaybeDirectHandle<SharedFunctionInfo> {
    rt::object!(
        main_thread_timer =
            NestedTimedHistogramScope::construct(isolate.counters().compile_script_main_thread(), Ptr::null())
    );
    rt::object!(
        main_thread_script_type_timer = NestedTimedHistogramScope::construct(
            if flags.is_module() {
                isolate.counters().compile_script_main_thread_module()
            } else {
                isolate.counters().compile_script_main_thread_classic()
            },
            Ptr::null()
        )
    );
    rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
    rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
    rt::object!(parse_info = ParseInfo::construct(isolate, flags, compile_state.p(), reusable_state));
    parse_info.set_extension(extension);
    parse_info.set_compile_hint_callback_and_data(compile_hint_callback, compile_hint_callback_data);
    let mut script = Handle_2::<Script>::new();
    if !maybe_script.to_handle(script.p()) {
        script = new_script(isolate, parse_info, source, *script_details, natives);
    }
    // DCHECK_EQ(parse_info.flags().is_repl_mode(), script->is_repl_mode());
    MaybeDirectHandle::from_maybe_handle(Compiler::compile_toplevel(parse_info, script, isolate, is_compiled_scope))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressBackgroundCompileThread {
    pub base: ParkingThread,
    pub source: Handle_2<String>,
    pub streamed_source: StreamedSource,
}

rt::derives!(StressBackgroundCompileThread, base: ParkingThread);

impl StressBackgroundCompileThread {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRESS_BACKGROUND_COMPILE_THREAD_VTABLE));
        self.streamed_source.destroy();
        ParkingThread::destroy(self);
    }
}

/// Dummy external source stream which returns the whole source in one go.
/// TODO(leszeks): Also test chunking the data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceStream {
    pub base: ExternalSourceStream,
    pub source_length: u32,
    pub source_buffer: UniquePtrArray<DefaultDeleteArray<[u16; 0]>, u16>,
    pub done: bool,
}

rt::derives!(SourceStream, base: ExternalSourceStream);

impl SourceStream {
    #[inline]
    pub unsafe fn new(source: DirectHandle<String>, isolate: Ptr<Isolate>) -> Self {
        let mut this = Self {
            base: ExternalSourceStream::new(),
            source_length: 0,
            source_buffer: UniquePtrArray::new(),
            done: false,
        };
        this.vptr = Ptr::new(rt::table!(SOURCE_STREAM_VTABLE));
        this.source_length = source.length();
        this.source_buffer
            .assign_move(Ptr::to(&mut rt::scoped(make_unique_with_n::<u16>(this.source_length as usize)).0));
        String::write_to_flat(source.deref(), this.source_buffer.get(), 0, this.source_length);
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
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceStreamVtable {
    pub destroy: unsafe fn(*mut SourceStream),
    pub delete: unsafe fn(*mut SourceStream),
    pub get_more_data: unsafe fn(*mut SourceStream, *mut Ptr<u8>) -> usize,
}

impl StressBackgroundCompileThread {
    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        source: Handle_2<String>,
        script_details: Ptr<ScriptDetails>,
    ) {
        ParkingThread::construct(
            self,
            Ptr::to(&mut ThreadOptions::with_name(c"StressBackgroundCompileThread".p(), 2 * MB)),
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRESS_BACKGROUND_COMPILE_THREAD_VTABLE));
        self.m().source = source;
        self.streamed_source.construct_external_source_stream(
            unique_ptr::<ExternalSourceStream, default_delete<ExternalSourceStream>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<SourceStream, default_delete<SourceStream>>>(
                    SourceStream::new(DirectHandle::from_handle(source), isolate),
                ))
                .0,
            )),
            StreamedSourceEncoding::TWO_BYTE,
        );
        let type_: ScriptType =
            if script_details.origin_options.is_module() { ScriptType::Module } else { ScriptType::Classic };
        rt::scoped!(unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>, t = make_unique_background_compile_task(self.data(), isolate, type_, ScriptCompiler::NO_COMPILE_OPTIONS, self.streamed_source.compilation_details(), None, Ptr::null()));
        self.data().task.assign_move::<(), (), ()>(t.p());
    }

    #[inline]
    pub unsafe fn run(&self) { self.data().task.run(); }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<ScriptStreamingData> { self.streamed_source.impl_() }
}

impl SourceStream {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SourceStreamVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SOURCE_STREAM_VTABLE));
        self.source_buffer.destroy();
        ExternalSourceStream::destroy(self);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub static SOURCE_STREAM_VTABLE: rt::Const<(rt::VTable<SourceStreamVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SourceStreamVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_more_data: |p0, p1| unsafe { (*p0).get_more_data(Ptr::new(p1)) },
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
    unsafe fn destroy(this: *mut StressBackgroundCompileThread) { StressBackgroundCompileThread::destroy(&*this) }
}

pub static STRESS_BACKGROUND_COMPILE_THREAD_VTABLE: rt::Const<(rt::VTable<StressBackgroundCompileThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StressBackgroundCompileThreadVtable {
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

pub unsafe fn can_background_compile(
    script_details: Ptr<ScriptDetails>,
    extension: Ptr<Extension>,
    compile_options: ScriptCompilerCompileOptions,
    natives: NativesFlag,
) -> bool {
    // TODO(leszeks): Remove the module check once background compilation of
    // modules is supported.
    !script_details.origin_options.is_module()
        && extension.is_null()
        && matches!(script_details.repl_mode, REPLMode::No)
        && compile_options == ScriptCompiler::NO_COMPILE_OPTIONS
        && matches!(natives, NativesFlag::NOT_NATIVES_CODE)
}

pub unsafe fn compilation_exception_is_range_error(
    isolate: Ptr<Isolate>,
    obj: DirectHandle<Object, Handle<Object>>,
) -> bool {
    if !is_js_error(obj.deref_object()) {
        return false;
    }
    let js_obj = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(obj);
    let mut constructor = <DirectHandle<JSReceiver>>::new();
    if !JSReceiver::get_constructor(isolate, js_obj).to_handle_js_function(constructor.p()) {
        return false;
    }
    constructor.deref().base.base.eq(isolate.range_error_function().deref().base.base)
}

pub unsafe fn compile_script_on_both_background_and_main_thread(
    source: Handle_2<String>,
    script_details: Ptr<ScriptDetails>,
    isolate: Ptr<Isolate>,
    is_compiled_scope: Ptr<IsCompiledScope>,
) -> MaybeDirectHandle<SharedFunctionInfo> {
    // Start a background thread compiling the script.
    rt::object!(background_compile_thread = StressBackgroundCompileThread::construct(isolate, source, script_details));
    let flags_copy = background_compile_thread.data().task.flags();
    check!(background_compile_thread.start(), c"background_compile_thread.Start()");
    let mut main_thread_had_stack_overflow = false;
    // In parallel, compile on the main thread to flush out any data races.
    let main_thread_maybe_result: MaybeDirectHandle<SharedFunctionInfo>;
    {
        let mut inner_is_compiled_scope = IsCompiledScope::new();
        // The background thread should also create any relevant exceptions, so we
        // can ignore the main-thread created ones.
        // TODO(leszeks): Maybe verify that any thrown (or unthrown) exceptions are
        // equivalent.
        rt::object!(ignore_try_catch = TryCatch::construct(isolate.cast()));
        flags_copy.set_script_id(Script::TEMPORARY_SCRIPT_ID);
        main_thread_maybe_result = compile_script_on_main_thread(
            flags_copy,
            DirectHandle::from_handle(source),
            script_details,
            NativesFlag::NOT_NATIVES_CODE,
            Ptr::null(),
            isolate,
            MaybeHandle::new(),
            inner_is_compiled_scope.p(),
            None,
            Ptr::null(),
        );
        if main_thread_maybe_result.is_null() {
            // Assume all range errors are stack overflows.
            main_thread_had_stack_overflow =
                compilation_exception_is_range_error(isolate, direct_handle_tagged(isolate.exception(), isolate));
            isolate.clear_exception();
        }
    }
    // Join with background thread and finalize compilation.
    background_compile_thread.parked_join_local_isolate(isolate.main_thread_local_isolate());
    let mut compilation_details = CompilationDetails::new();
    let maybe_result = Compiler::get_shared_function_info_for_streamed_script(
        isolate,
        source,
        script_details,
        background_compile_thread.data(),
        is_compiled_scope,
        compilation_details.p(),
    );
    // Either both compiles should succeed, or both should fail. The one exception
    // to this is that the main-thread compilation might stack overflow while the
    // background compilation doesn't, so relax the check to include this case.
    // TODO(leszeks): Compare the contents of the results of the two compiles.
    if main_thread_had_stack_overflow {
        check!(main_thread_maybe_result.is_null(), c"main_thread_maybe_result.is_null()");
    } else {
        check_eq!(
            maybe_result.is_null(),
            main_thread_maybe_result.is_null(),
            c"maybe_result.is_null() == main_thread_maybe_result.is_null()"
        );
    }
    maybe_result
}

pub unsafe fn categorize_lookup_result(lookup_result: Ptr<CompilationCacheScriptLookupResult>) -> InMemoryCacheResult {
    if !lookup_result.toplevel_sfi().is_null() {
        InMemoryCacheResult::Hit
    } else if !lookup_result.script().is_null() {
        InMemoryCacheResult::Partial
    } else {
        InMemoryCacheResult::Miss
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn get_shared_function_info_for_script_impl(
    isolate: Ptr<Isolate>,
    source: Handle_2<String>,
    script_details: Ptr<ScriptDetails>,
    extension: Ptr<Extension>,
    cached_data: Ptr<AlignedCachedData>,
    deserialize_task: Ptr<BackgroundDeserializeTask>,
    compile_hint_callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
    compile_hint_callback_data: Ptr<rt::c_void>,
    compile_options: ScriptCompilerCompileOptions,
    no_cache_reason: NoCacheReason,
    natives: NativesFlag,
    compilation_details: Ptr<CompilationDetails>,
) -> MaybeDirectHandle<SharedFunctionInfo> {
    let script_type: ScriptType =
        if script_details.origin_options.is_module() { ScriptType::Module } else { ScriptType::Classic };
    rt::object!(
        compile_timer = ScriptCompileTimerScope::construct(isolate, no_cache_reason, script_type, compilation_details)
    );
    if (compile_options & ScriptCompiler::CONSUME_CODE_CACHE) as i32 != 0 {
        // Have to have exactly one of cached_data or deserialize_task.
        rt::dcheck!(!cached_data.is_null() || !deserialize_task.is_null());
        rt::dcheck!(!(!cached_data.is_null() && !deserialize_task.is_null()));
        rt::dcheck!(extension.is_null());
        // DCHECK_NULL(compile_hint_callback);
        // DCHECK_NULL(compile_hint_callback_data);
    }
    compilation_details.m().background_time_in_microseconds =
        if !deserialize_task.is_null() { deserialize_task.background_time_in_microseconds() } else { 0 };
    let language_mode = construct_language_mode(V8_FLAGS.use_strict.to_value());
    let compilation_cache = isolate.compilation_cache();
    // For extensions or REPL mode scripts neither do a compilation cache lookup,
    // nor put the compilation result back into the cache.
    let use_compilation_cache = extension.is_null() && matches!(script_details.repl_mode, REPLMode::No);
    let mut maybe_result = MaybeDirectHandle::<SharedFunctionInfo>::new();
    let mut maybe_script = MaybeHandle::<Script>::new();
    let mut is_compiled_scope = IsCompiledScope::new();
    if use_compilation_cache {
        let can_consume_code_cache = (compile_options & ScriptCompiler::CONSUME_CODE_CACHE) as i32 != 0
            && !isolate.requires_bytecode_for_code_coverage();
        if can_consume_code_cache {
            compile_timer.set_consuming_code_cache();
        }
        // First check per-isolate compilation cache.
        let lookup_result = compilation_cache.lookup_script(source, script_details, language_mode);
        compilation_details.m().in_memory_cache_result = categorize_lookup_result(lookup_result.p());
        maybe_script = lookup_result.script();
        maybe_result = MaybeDirectHandle::from_maybe_handle(lookup_result.toplevel_sfi());
        is_compiled_scope = lookup_result.is_compiled_scope();
        if !maybe_result.is_null() {
            compile_timer.set_hit_isolate_cache();
        } else if can_consume_code_cache {
            compile_timer.set_consuming_code_cache();
            // Then check cached code provided by embedder.
            rt::object!(
                timer = NestedTimedHistogramScope::construct(isolate.counters().compile_deserialize(), Ptr::null())
            );
            rt::object!(
                script_type_timer = NestedTimedHistogramScope::construct(
                    if matches!(script_type, ScriptType::Module) {
                        isolate.counters().compile_deserialize_module()
                    } else {
                        isolate.counters().compile_deserialize_classic()
                    },
                    Ptr::null()
                )
            );
            if !deserialize_task.is_null() {
                // If there's a cache consume task, finish it.
                maybe_result = deserialize_task.finish(isolate, DirectHandle::from_handle(source), script_details);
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
                        isolate.counters().compile_deserialize_main_thread(),
                        Ptr::null()
                    )
                );
                rt::object!(
                    main_thread_script_type_timer = NestedTimedHistogramScope::construct(
                        if matches!(script_type, ScriptType::Module) {
                            isolate.counters().compile_deserialize_main_thread_module()
                        } else {
                            isolate.counters().compile_deserialize_main_thread_classic()
                        },
                        Ptr::null()
                    )
                );
                maybe_result = CodeSerializer::deserialize(
                    isolate,
                    cached_data,
                    DirectHandle::from_handle(source),
                    script_details,
                    MaybeDirectHandle::from_maybe_handle(maybe_script),
                );
            }
            let mut consuming_code_cache_succeeded = false;
            let mut result = <DirectHandle<SharedFunctionInfo>>::new();
            if maybe_result.to_handle(result.p()) {
                is_compiled_scope = result.is_compiled_scope_isolate(isolate);
                if is_compiled_scope.is_compiled() {
                    consuming_code_cache_succeeded = true;
                    // Promote to per-isolate compilation cache.
                    compilation_cache.put_script(source, language_mode, result);
                }
            }
            if !consuming_code_cache_succeeded {
                // Deserializer failed. Fall through to compile.
                compile_timer.set_consuming_code_cache_failed();
            }
        }
    }
    if maybe_result.is_null() {
        // No cache entry found compile the script.
        if V8_FLAGS.stress_background_compile.to_value()
            && can_background_compile(script_details, extension, compile_options, natives)
        {
            // If the --stress-background-compile flag is set, do the actual
            // compilation on a background thread, and wait for its result.
            maybe_result = compile_script_on_both_background_and_main_thread(
                source,
                script_details,
                isolate,
                is_compiled_scope.p(),
            );
        } else {
            let flags = UnoptimizedCompileFlags::for_toplevel_compile(
                isolate,
                matches!(natives, NativesFlag::NOT_NATIVES_CODE),
                language_mode,
                script_details.repl_mode,
                script_type,
                V8_FLAGS.lazy.to_value(),
            );
            flags.set_is_eager((compile_options & ScriptCompiler::EAGER_COMPILE) as i32 != 0);
            flags.set_compile_hints_magic_enabled(
                V8_FLAGS.compile_hints_magic.to_value()
                    || (compile_options & ScriptCompiler::FOLLOW_COMPILE_HINTS_MAGIC_COMMENT) as i32 != 0,
            );
            flags.set_compile_hints_per_function_magic_enabled(
                V8_FLAGS.compile_hints_magic.to_value()
                    || (compile_options & ScriptCompiler::FOLLOW_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT) as i32 != 0,
            );
            let mut script = <DirectHandle<Script>>::new();
            if maybe_script.to_handle_direct_handle(script.p()) {
                flags.set_script_id(script.id());
            }
            maybe_result = compile_script_on_main_thread(
                flags,
                DirectHandle::from_handle(source),
                script_details,
                natives,
                extension,
                isolate,
                maybe_script,
                is_compiled_scope.p(),
                compile_hint_callback,
                compile_hint_callback_data,
            );
        }
        // Add the result to the isolate cache.
        let mut result = <DirectHandle<SharedFunctionInfo>>::new();
        if use_compilation_cache && maybe_result.to_handle(result.p()) {
            rt::dcheck!(is_compiled_scope.is_compiled());
            compilation_cache.put_script(source, language_mode, result);
        } else if maybe_result.is_null() && !matches!(natives, NativesFlag::EXTENSION_CODE) {
            isolate.report_pending_messages(true);
        }
    }
    let mut result = <DirectHandle<SharedFunctionInfo>>::new();
    if (compile_options & ScriptCompiler::PRODUCE_COMPILE_HINTS) as i32 != 0 && maybe_result.to_handle(result.p()) {
        cast::<Script, HeapObject, _, Tagged<Script>>(result.script()).set_produce_compile_hints(true);
    }
    maybe_result
}

impl Compiler {
    /// Create a shared function info object for a String source.
    pub unsafe fn get_shared_function_info_for_script(
        isolate: Ptr<Isolate>,
        source: Handle_2<String>,
        script_details: Ptr<ScriptDetails>,
        compile_options: ScriptCompilerCompileOptions,
        no_cache_reason: NoCacheReason,
        natives: NativesFlag,
        compilation_details: Ptr<CompilationDetails>,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        get_shared_function_info_for_script_impl(
            isolate,
            source,
            script_details,
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            None,
            Ptr::null(),
            compile_options,
            no_cache_reason,
            natives,
            compilation_details,
        )
    }

    /// Create a shared function info object for a String source.
    pub unsafe fn get_shared_function_info_for_script_with_extension(
        isolate: Ptr<Isolate>,
        source: Handle_2<String>,
        script_details: Ptr<ScriptDetails>,
        extension: Ptr<Extension>,
        compile_options: ScriptCompilerCompileOptions,
        natives: NativesFlag,
        compilation_details: Ptr<CompilationDetails>,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        get_shared_function_info_for_script_impl(
            isolate,
            source,
            script_details,
            extension,
            Ptr::null(),
            Ptr::null(),
            None,
            Ptr::null(),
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
        isolate: Ptr<Isolate>,
        source: Handle_2<String>,
        script_details: Ptr<ScriptDetails>,
        cached_data: Ptr<AlignedCachedData>,
        compile_options: ScriptCompilerCompileOptions,
        no_cache_reason: NoCacheReason,
        natives: NativesFlag,
        compilation_details: Ptr<CompilationDetails>,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        get_shared_function_info_for_script_impl(
            isolate,
            source,
            script_details,
            Ptr::null(),
            cached_data,
            Ptr::null(),
            None,
            Ptr::null(),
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
        isolate: Ptr<Isolate>,
        source: Handle_2<String>,
        script_details: Ptr<ScriptDetails>,
        deserialize_task: Ptr<BackgroundDeserializeTask>,
        compile_options: ScriptCompilerCompileOptions,
        no_cache_reason: NoCacheReason,
        natives: NativesFlag,
        compilation_details: Ptr<CompilationDetails>,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        get_shared_function_info_for_script_impl(
            isolate,
            source,
            script_details,
            Ptr::null(),
            Ptr::null(),
            deserialize_task,
            None,
            Ptr::null(),
            compile_options,
            no_cache_reason,
            natives,
            compilation_details,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_shared_function_info_for_script_with_compile_hints(
        isolate: Ptr<Isolate>,
        source: Handle_2<String>,
        script_details: Ptr<ScriptDetails>,
        compile_hint_callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
        compile_hint_callback_data: Ptr<rt::c_void>,
        compile_options: ScriptCompilerCompileOptions,
        no_cache_reason: NoCacheReason,
        natives: NativesFlag,
        compilation_details: Ptr<CompilationDetails>,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        get_shared_function_info_for_script_impl(
            isolate,
            source,
            script_details,
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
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
        isolate: Ptr<Isolate>,
        source: Handle_2<String>,
        context: DirectHandle<Context>,
        script_details: Ptr<ScriptDetails>,
        cached_data: Ptr<AlignedCachedData>,
        compile_options: ScriptCompilerCompileOptions,
        no_cache_reason: NoCacheReason,
    ) -> MaybeDirectHandle<JSFunction> {
        let mut compilation_details = CompilationDetails::new();
        rt::object!(
            compile_timer = ScriptCompileTimerScope::construct(
                isolate,
                no_cache_reason,
                ScriptType::Classic,
                compilation_details.p()
            )
        );
        let language_mode = construct_language_mode(V8_FLAGS.use_strict.to_value());
        rt::dcheck!(!script_details.wrapped_arguments.base.is_null());
        let mut result = <DirectHandle<SharedFunctionInfo>>::new();
        let mut script = Handle_2::<Script>::new();
        let mut is_compiled_scope = IsCompiledScope::new();
        let can_consume_code_cache = (compile_options & ScriptCompiler::CONSUME_CODE_CACHE) as i32 != 0
            && !isolate.requires_bytecode_for_code_coverage();
        let compilation_cache = isolate.compilation_cache();
        // First check per-isolate compilation cache.
        let lookup_result = compilation_cache.lookup_script(source, script_details, language_mode);
        let mut maybe_result = MaybeDirectHandle::from_maybe_handle(lookup_result.toplevel_sfi());
        if maybe_result.to_handle(result.p()) {
            is_compiled_scope = result.is_compiled_scope_isolate(isolate);
            compile_timer.set_hit_isolate_cache();
        } else if can_consume_code_cache {
            compile_timer.set_consuming_code_cache();
            // Then check cached code provided by embedder.
            rt::object!(
                timer = NestedTimedHistogramScope::construct(isolate.counters().compile_deserialize(), Ptr::null())
            );
            rt::object!(
                script_type_timer =
                    NestedTimedHistogramScope::construct(isolate.counters().compile_deserialize_classic(), Ptr::null())
            );
            rt::object!(
                main_thread_timer = NestedTimedHistogramScope::construct(
                    isolate.counters().compile_deserialize_main_thread(),
                    Ptr::null()
                )
            );
            rt::object!(
                main_thread_script_type_timer = NestedTimedHistogramScope::construct(
                    isolate.counters().compile_deserialize_main_thread_classic(),
                    Ptr::null()
                )
            );
            maybe_result = CodeSerializer::deserialize(
                isolate,
                cached_data,
                DirectHandle::from_handle(source),
                script_details,
                MaybeDirectHandle::new(),
            );
            let mut consuming_code_cache_succeeded = false;
            if maybe_result.to_handle(result.p()) {
                is_compiled_scope = result.is_compiled_scope_isolate(isolate);
                if is_compiled_scope.is_compiled() {
                    consuming_code_cache_succeeded = true;
                    // Promote to per-isolate compilation cache.
                    compilation_cache.put_script(source, language_mode, result);
                }
            }
            if !consuming_code_cache_succeeded {
                // Deserializer failed. Fall through to compile.
                compile_timer.set_consuming_code_cache_failed();
            }
        }
        if maybe_result.is_null() {
            rt::object!(
                main_thread_timer =
                    NestedTimedHistogramScope::construct(isolate.counters().compile_script_main_thread(), Ptr::null())
            );
            rt::object!(
                main_thread_script_type_timer = NestedTimedHistogramScope::construct(
                    isolate.counters().compile_script_main_thread_classic(),
                    Ptr::null()
                )
            );
            let flags = UnoptimizedCompileFlags::for_toplevel_compile(
                isolate,
                true,
                language_mode,
                script_details.repl_mode,
                ScriptType::Classic,
                V8_FLAGS.lazy.to_value(),
            );
            flags.set_is_eval(true); // Use an eval scope as declaration scope.
            flags.set_function_syntax_kind(FunctionSyntaxKind::Wrapped);
            // TODO(delphick): Remove this and instead make the wrapped and wrapper
            // functions fully non-lazy instead thus preventing source positions from
            // being omitted.
            flags.set_collect_source_positions(true);
            flags.set_is_eager((compile_options & ScriptCompiler::EAGER_COMPILE) as i32 != 0);
            rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
            rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
            rt::object!(parse_info = ParseInfo::construct(isolate, flags, compile_state.p(), reusable_state));
            let mut maybe_outer_scope_info = MaybeDirectHandle::<ScopeInfo>::new();
            if !is_native_context_heap_object(context.deref().base) {
                maybe_outer_scope_info =
                    MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<ScopeInfo, _, Handle_2<ScopeInfo>>(
                        context.scope_info(),
                        isolate,
                    ));
            }
            script = new_script(
                isolate,
                parse_info,
                DirectHandle::from_handle(source),
                *script_details,
                NativesFlag::NOT_NATIVES_CODE,
            );
            let mut top_level = <DirectHandle<SharedFunctionInfo>>::new();
            maybe_result = MaybeDirectHandle::from_maybe_handle(compile_toplevel(
                parse_info,
                script,
                maybe_outer_scope_info,
                isolate,
                is_compiled_scope.p(),
            ));
            if maybe_result.is_null() {
                isolate.report_pending_messages(true);
            }
            assign_return_on_exception!(top_level.p(), maybe_result);
            rt::local!(infos = SharedFunctionInfoScriptIterator::construct_with_isolate(isolate, script.deref()));
            let mut info = infos.next();
            while !info.base.is_null() {
                if info.is_wrapped() {
                    result = direct_handle_tagged::<SharedFunctionInfo, _, Handle_2<SharedFunctionInfo>>(info, isolate);
                    break;
                }
                info = infos.next();
            }
            // DCHECK(!result.is_null());
            is_compiled_scope = result.is_compiled_scope_isolate(isolate);
            script = Handle_2::with_object(cast::<Script, HeapObject, _, Tagged<Script>>(result.script()), isolate);
            // Add the result to the isolate cache if there's no context extension.
            if maybe_outer_scope_info.is_null() {
                compilation_cache.put_script(source, language_mode, result);
            }
        }
        rt::dcheck!(is_compiled_scope.is_compiled());
        rt::local!(t = JSFunctionBuilder::construct(isolate, result, context));
        MaybeDirectHandle::from_handle::<JSFunction, _>(t.set_allocation_type(AllocationType::Young).build())
    }

    /// Create a shared function info object for a Script source that has already
    /// been parsed and possibly compiled on a background thread while being loaded
    /// from a streamed source. On return, the data held by |streaming_data| will
    /// have been released, however the object itself isn't freed and is still
    /// owned by the caller.
    /// namespace internal
    pub unsafe fn get_shared_function_info_for_streamed_script(
        isolate: Ptr<Isolate>,
        source: Handle_2<String>,
        script_details: Ptr<ScriptDetails>,
        streaming_data: Ptr<ScriptStreamingData>,
        is_compiled_scope: Ptr<IsCompiledScope>,
        compilation_details: Ptr<CompilationDetails>,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        rt::dcheck!(!script_details.origin_options.is_wasm());
        rt::object!(
            compile_timer = ScriptCompileTimerScope::construct(
                isolate,
                NoCacheReason::NoCacheBecauseStreamingSource,
                if script_details.origin_options.is_module() { ScriptType::Module } else { ScriptType::Classic },
                compilation_details
            )
        );
        rt::object!(postpone = PostponeInterruptsScope::construct(isolate, StackGuard::ALL_INTERRUPTS));
        let task = streaming_data.task.get();
        let mut maybe_result = MaybeDirectHandle::<SharedFunctionInfo>::new();
        let mut maybe_cached_script = MaybeDirectHandle::<Script>::new();
        // Check if compile cache already holds the SFI, if so no need to finalize
        // the code compiled on the background thread.
        let compilation_cache = isolate.compilation_cache();
        let lookup_result = compilation_cache.lookup_script(source, script_details, task.flags().outer_language_mode());
        compilation_details.m().in_memory_cache_result = categorize_lookup_result(lookup_result.p());
        is_compiled_scope.assign_move(Ptr::to(&mut lookup_result.is_compiled_scope()));
        if !lookup_result.toplevel_sfi().is_null() {
            maybe_result = MaybeDirectHandle::from_maybe_handle(lookup_result.toplevel_sfi());
        }
        if !maybe_result.is_null() {
            compile_timer.set_hit_isolate_cache();
        } else {
            maybe_cached_script = MaybeDirectHandle::from_maybe_handle(lookup_result.script());
        }
        if maybe_result.is_null() {
            maybe_result = MaybeDirectHandle::from_maybe_handle(task.finalize_script(
                isolate,
                DirectHandle::from_handle(source),
                script_details,
                maybe_cached_script,
            ));
            let mut result = <DirectHandle<SharedFunctionInfo>>::new();
            if maybe_result.to_handle(result.p()) {
                // Get a new is_compiled_scope off the result before the task's data
                // (including the persistent handles owned by its IsCompiledScope) are
                // released.
                is_compiled_scope.assign_move(Ptr::to(&mut result.is_compiled_scope_isolate(isolate)));
                if task.flags().produce_compile_hints() {
                    cast::<Script, HeapObject, _, Tagged<Script>>(result.script()).set_produce_compile_hints(true);
                }
                // Add compiled code to the isolate cache.
                compilation_cache.put_script(source, task.flags().outer_language_mode(), result);
            }
        }
        streaming_data.release();
        maybe_result
    }

    /// Create a shared function info object for the given function literal
    /// node (the code may be lazily compiled).
    pub unsafe fn get_shared_function_info_isolate(
        literal: Ptr<FunctionLiteral>,
        script: DirectHandle<Script>,
        isolate: Ptr<Isolate>,
    ) -> DirectHandle<SharedFunctionInfo> {
        // If we're parallel compiling functions, we might already have attached a SFI
        // to this literal.
        if !literal.shared_function_info().base.is_null() {
            return DirectHandle::from_handle(literal.shared_function_info());
        }
        // Precondition: code has been parsed and scopes have been analyzed.
        // Find any previously allocated shared function info for the given literal.
        let maybe_existing =
            MaybeDirectHandle::from_maybe_handle(Script::find_shared_function_info(script, isolate, literal));
        // If we found an existing shared function info, return it.
        let mut existing = <DirectHandle<SharedFunctionInfo>>::new();
        if maybe_existing.to_handle(existing.p()) {
            // If the function has been uncompiled (bytecode flushed) it will have lost
            // any preparsed data. If we produced preparsed data during this compile for
            // this function, replace the uncompiled data with one that includes it.
            if !literal.produced_preparse_data().is_null()
                && existing.has_uncompiled_data_without_preparse_data(IsolateForSandbox::from_isolate(isolate))
            {
                let existing_uncompiled_data = <DirectHandle<UncompiledData>>::with_object(
                    existing.uncompiled_data(IsolateForSandbox::from_isolate(isolate)),
                    isolate,
                );
                // DCHECK_EQ(literal->start_position(), existing_uncompiled_data->start_position());
                // DCHECK_EQ(literal->end_position(), existing_uncompiled_data->end_position());
                // Use existing uncompiled data's inferred name as it may be more
                // accurate than the literal we preparsed.
                let inferred_name = handle::<_, Handle_2<String>>(existing_uncompiled_data.inferred_name(), isolate);
                let preparse_data = literal.produced_preparse_data().serialize(isolate);
                let new_uncompiled_data =
                    <DirectHandle<UncompiledData>>::from_direct_handle_uncompiled_data_with_preparse_data(
                        isolate.factory().new_uncompiled_data_with_preparse_data::<Isolate>(
                            DirectHandle::from_handle(inferred_name),
                            existing_uncompiled_data.start_position(),
                            existing_uncompiled_data.end_position(),
                            DirectHandle::from_handle(preparse_data),
                        ),
                    );
                existing.set_uncompiled_data(new_uncompiled_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            }
            return existing;
        }
        // Allocate a shared function info object which will be compiled lazily.
        let result = <DirectHandle<SharedFunctionInfo>>::from_handle(
            isolate.factory().new_shared_function_info_for_literal::<Isolate>(literal, script, false),
        );
        result
    }

    pub unsafe fn get_shared_function_info_local_isolate(
        literal: Ptr<FunctionLiteral>,
        script: DirectHandle<Script>,
        isolate: Ptr<LocalIsolate>,
    ) -> DirectHandle<SharedFunctionInfo> {
        // If we're parallel compiling functions, we might already have attached a SFI
        // to this literal.
        if !literal.shared_function_info().base.is_null() {
            return DirectHandle::from_handle(literal.shared_function_info());
        }
        // Precondition: code has been parsed and scopes have been analyzed.
        // Find any previously allocated shared function info for the given literal.
        let maybe_existing =
            MaybeDirectHandle::from_maybe_handle(Script::find_shared_function_info(script, isolate, literal));
        // If we found an existing shared function info, return it.
        let mut existing = <DirectHandle<SharedFunctionInfo>>::new();
        if maybe_existing.to_handle(existing.p()) {
            // If the function has been uncompiled (bytecode flushed) it will have lost
            // any preparsed data. If we produced preparsed data during this compile for
            // this function, replace the uncompiled data with one that includes it.
            if !literal.produced_preparse_data().is_null()
                && existing.has_uncompiled_data_without_preparse_data(IsolateForSandbox::from_local_isolate(isolate))
            {
                let existing_uncompiled_data = <DirectHandle<UncompiledData>>::with_object_local_isolate(
                    existing.uncompiled_data(IsolateForSandbox::from_local_isolate(isolate)),
                    isolate,
                );
                // DCHECK_EQ(literal->start_position(), existing_uncompiled_data->start_position());
                // DCHECK_EQ(literal->end_position(), existing_uncompiled_data->end_position());
                // Use existing uncompiled data's inferred name as it may be more
                // accurate than the literal we preparsed.
                let inferred_name =
                    handle_local_isolate::<_, Handle_2<String>>(existing_uncompiled_data.inferred_name(), isolate);
                let preparse_data = literal.produced_preparse_data().serialize_local_isolate(isolate);
                let new_uncompiled_data =
                    <DirectHandle<UncompiledData>>::from_direct_handle_uncompiled_data_with_preparse_data(
                        isolate.factory().new_uncompiled_data_with_preparse_data::<LocalIsolate>(
                            DirectHandle::from_handle(inferred_name),
                            existing_uncompiled_data.start_position(),
                            existing_uncompiled_data.end_position(),
                            DirectHandle::from_handle(preparse_data),
                        ),
                    );
                existing.set_uncompiled_data(new_uncompiled_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            }
            return existing;
        }
        // Allocate a shared function info object which will be compiled lazily.
        let result = <DirectHandle<SharedFunctionInfo>>::from_handle(
            isolate.factory().new_shared_function_info_for_literal::<LocalIsolate>(literal, script, false),
        );
        result
    }
}

rt::forward!(Compiler as GetSharedFunctionInfo<Isolate>: get_shared_function_info(literal: Ptr<FunctionLiteral>, script: DirectHandle<Script>, isolate: Ptr<Isolate>) -> DirectHandle<SharedFunctionInfo> = Self::get_shared_function_info_isolate);
rt::forward!(Compiler as GetSharedFunctionInfo<LocalIsolate>: get_shared_function_info(literal: Ptr<FunctionLiteral>, script: DirectHandle<Script>, isolate: Ptr<LocalIsolate>) -> DirectHandle<SharedFunctionInfo> = Self::get_shared_function_info_local_isolate);

impl Compiler {
    /// Generate and return optimized code for OSR. The empty handle is returned
    /// either on failure, or after spawning a concurrent OSR task (in which case
    /// a future OSR request will pick up the resulting code object).
    pub unsafe fn compile_optimized_osr(
        isolate: Ptr<Isolate>,
        function: DirectHandle<JSFunction>,
        osr_offset: BytecodeOffset,
        mode: ConcurrencyMode,
        code_kind: CodeKind,
    ) -> MaybeHandle<Code> {
        rt::dcheck!(is_osr(osr_offset));
        if isolate.serializer_enabled() {
            return MaybeHandle::new();
        }
        if function.shared().optimization_disabled(code_kind) {
            return MaybeHandle::new();
        }
        // TODO(chromium:1031479): Currently, OSR triggering mechanism is tied to the
        // bytecode array. So, it might be possible to mark closure in one native
        // context and optimize a closure from a different native context. So check if
        // there is a feedback vector before OSRing. We don't expect this to happen
        // often.
        if !function.has_feedback_vector() {
            return MaybeHandle::new();
        }
        CompilerTracer::trace_optimize_osr_started(isolate, function, osr_offset, mode);
        let result =
            get_or_compile_optimized(isolate, function, mode, code_kind, osr_offset, CompileResultBehavior::Default);
        if result.is_null() {
            CompilerTracer::trace_optimize_osr_unavailable(isolate, function, osr_offset, mode);
        } else {
            // DCHECK_GE(result.to_handle_checked()->kind(), CodeKind::MAGLEV);
            CompilerTracer::trace_optimize_osr_available(isolate, function, osr_offset, mode);
        }
        result
    }

    /// Dispose a job without finalization.
    pub unsafe fn dispose_turbofan_compilation_job(isolate: Ptr<Isolate>, job: Ptr<TurbofanCompilationJob>) {
        let function = <DirectHandle<JSFunction>>::from_handle(job.compilation_info().closure());
        function.set_tiering_in_progress(isolate, false, job.compilation_info().osr_offset());
        CompilerTracer::trace_flushed_turbofan_compile(isolate, function, job.compilation_info().is_osr());
    }

    /// Finalize and install Turbofan code from a previously run job.
    pub unsafe fn finalize_turbofan_compilation_job(job: Ptr<TurbofanCompilationJob>, isolate: Ptr<Isolate>) {
        let _state = rt::scoped(VMState::<{ StateTag::COMPILER as u16 }>::new(isolate));
        let compilation_info = job.compilation_info();
        let _timer = rt::scoped(TimerEventScope::<TimerEventRecompileSynchronous>::new(isolate));
        let function = <DirectHandle<JSFunction>>::from_handle(compilation_info.closure());
        let shared = <DirectHandle<SharedFunctionInfo>>::from_handle(compilation_info.shared_info());
        let use_result = !compilation_info.discard_result_for_testing();
        let osr_offset = compilation_info.osr_offset();
        if shared.has_break_info(isolate) {
            Self::dispose_turbofan_compilation_job(isolate, job);
            return;
        }
        // 1) Optimization on the concurrent thread may have failed.
        // 2) The function may have already been optimized by OSR.  Simply continue.
        //    Except when OSR already disabled optimization for some reason.
        // 3) The code may have already been invalidated due to dependency change.
        // 4) InstructionStream generation may have failed.
        if matches!(job.state(), CompilationJobState::ReadyToFinalize) {
            if shared.optimization_disabled(CodeKind::TURBOFAN_JS) {
                job.retry_optimization(shared.disabled_optimization_reason());
            } else if matches!(job.finalize_job(isolate), CompilationJobStatus::SUCCEEDED) {
                job.record_compilation_stats(ConcurrencyMode::Concurrent, isolate);
                job.record_function_compilation(CodeTag::Function, isolate);
                if use_result {
                    function.set_tiering_in_progress(isolate, false, job.compilation_info().osr_offset());
                    if is_osr(osr_offset) {
                        OptimizedOSRCodeCache::insert(
                            isolate,
                            compilation_info.closure().deref(),
                            compilation_info.osr_offset(),
                            compilation_info.code().deref(),
                            compilation_info.function_context_specializing(),
                        );
                    } else if !compilation_info.function_context_specializing() {
                        shared.set_function_context_independent_compiled(true);
                    }
                    CompilerTracer::trace_completed_job(isolate, compilation_info);
                    if is_osr(osr_offset) {
                        CompilerTracer::trace_optimize_osr_finished(isolate, function, osr_offset);
                    } else {
                        function.update_optimized_code(
                            isolate,
                            compilation_info.code().deref(),
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                    }
                }
                return;
            }
        }
        rt::dcheck!(matches!(CompilationJob::state(&*job), CompilationJobState::Failed));
        CompilerTracer::trace_aborted_job(
            isolate,
            compilation_info,
            job.prepare_in_ms(),
            job.execute_in_ms(),
            job.finalize_in_ms(),
        );
        if use_result {
            function.set_tiering_in_progress(isolate, false, job.compilation_info().osr_offset());
        }
    }

    /// Dispose a Maglev compile job.
    pub unsafe fn dispose_maglev_compilation_job(job: Ptr<MaglevCompilationJob>, isolate: Ptr<Isolate>) {
        let function = <DirectHandle<JSFunction>>::from_handle(job.function());
        CompilerTracer::trace_flushed_maglev_compile(isolate, function, job.is_osr());
        function.set_tiering_in_progress(isolate, false, job.osr_offset());
    }

    /// Finalize and install Maglev code from a previously run job.
    pub unsafe fn finalize_maglev_compilation_job(job: Ptr<MaglevCompilationJob>, isolate: Ptr<Isolate>) {
        let _state = rt::scoped(VMState::<{ StateTag::COMPILER as u16 }>::new(isolate));
        let function = <DirectHandle<JSFunction>>::from_handle(job.function());
        let osr_offset = job.osr_offset();
        if matches!(job.state(), CompilationJobState::Failed) {
            abort_maglev_compilation_job(isolate, function, osr_offset, job.bailout_reason);
            return;
        }
        rt::dcheck!(matches!(CompilationJob::state(&*job), CompilationJobState::ReadyToFinalize));
        if function.active_tier_is_turbofan(IsolateForSandbox::from_isolate(isolate)) && !job.is_osr() {
            abort_maglev_compilation_job(isolate, function, osr_offset, BailoutReason::Cancelled);
            return;
        }
        // Discard code compiled for a discarded native context without finalization.
        if function.native_context().is_detached() {
            abort_maglev_compilation_job(isolate, function, osr_offset, BailoutReason::DetachedNativeContext);
            return;
        }
        let status = job.finalize_job(isolate);
        if matches!(status, CompilationJobStatus::SUCCEEDED) {
            let shared = <DirectHandle<SharedFunctionInfo>>::with_object(function.shared(), isolate);
            if shared.has_break_info(isolate) {
                Self::dispose_maglev_compilation_job(job, isolate);
                return;
            }
            // Note the finalized InstructionStream object has already been installed on
            // the function by MaglevCompilationJob::finalize_job_impl.

            let code = <DirectHandle<Code>>::from_handle(job.code().to_handle_checked());
            if !job.is_osr() {
                job.function().update_optimized_code(isolate, code.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            }
            // DCHECK(code->is_maglevved());
            if is_osr(osr_offset) {
                OptimizedOSRCodeCache::insert(
                    isolate,
                    function.deref(),
                    osr_offset,
                    code.deref(),
                    job.specialize_to_function_context(),
                );
            } else if !job.specialize_to_function_context() {
                shared.set_function_context_independent_compiled(true);
            }
            record_maglev_function_compilation(isolate, function, cast::<AbstractCode, Code, _, _>(code));
            job.record_compilation_stats(isolate);
            if V8_FLAGS.profile_guided_optimization.to_value()
                && shared.cached_tiering_decision() as i32 <= CachedTieringDecision::EarlySparkplug as i32
            {
                shared.set_cached_tiering_decision(CachedTieringDecision::EarlyMaglev);
            }
            CompilerTracer::trace_finish_maglev_compile(
                isolate,
                function,
                job.is_osr(),
                job.prepare_in_ms(),
                job.execute_in_ms(),
                job.finalize_in_ms(),
            );
            function.set_tiering_in_progress(isolate, false, osr_offset);
        } else {
            abort_maglev_compilation_job(isolate, function, osr_offset, job.bailout_reason);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Give the compiler a chance to perform low-latency initialization tasks of
    /// the given {function} on its instantiation. Note that only the runtime will
    /// offer this chance, optimized closure instantiation will not call this.
    pub unsafe fn post_instantiation(
        isolate: Ptr<Isolate>,
        function: DirectHandle<JSFunction>,
        is_compiled_scope: Ptr<IsCompiledScope>,
    ) {
        let shared = <DirectHandle<SharedFunctionInfo>>::with_object(function.shared(), isolate);
        // If code is compiled to bytecode, then allocate a
        // feedback and check for optimized code.
        if is_compiled_scope.is_compiled() && shared.has_bytecode_array() {
            // Don't reset budget if there is a closure feedback cell array already. We
            // are just creating a new closure that shares the same feedback cell.
            JSFunction::initialize_feedback_cell(isolate, function, is_compiled_scope, false);
        }
        if shared.is_toplevel() || shared.is_wrapped() {
            // If it's a top-level script, report compilation to the debugger.
            let script = <DirectHandle<Script>>::with_object(
                cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()),
                isolate,
            );
            isolate.debug().on_after_compile(script);
            let mut trace_event_unique_category_group_enabled =
                Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC4801.p().raw()) as usize as *mut u8);
            if trace_event_unique_category_group_enabled.is_null() {
                trace_event_unique_category_group_enabled = TraceEventHelper::get_tracing_controller()
                    .dyn_get_category_group_enabled(c"disabled-by-default-devtools.v8-source-rundown".p());
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC4801.p().raw(),
                    trace_event_unique_category_group_enabled.raw() as usize as isize,
                );
            }
            let source_rundown_enabled = (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8)
                as i32
                & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                    | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                != 0;
            if source_rundown_enabled {
                script.trace_script_rundown();
            }
            let mut trace_event_unique_category_group_enabled_2 =
                Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC4806.p().raw()) as usize as *mut u8);
            if trace_event_unique_category_group_enabled_2.is_null() {
                trace_event_unique_category_group_enabled_2 = TraceEventHelper::get_tracing_controller()
                    .dyn_get_category_group_enabled(c"disabled-by-default-devtools.v8-source-rundown-sources".p());
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC4806.p().raw(),
                    trace_event_unique_category_group_enabled_2.raw() as usize as isize,
                );
            }
            let source_rundown_sources_enabled =
                (relaxed_load_i8(trace_event_unique_category_group_enabled_2.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0;
            if source_rundown_sources_enabled {
                script.trace_script_rundown_sources();
            }
        }
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC4801: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC4806: rt::Global<isize> = rt::Global::new(0);

impl ScriptStreamingData {
    // ----------------------------------------------------------------------------
    // Implementation of ScriptStreamingData

    pub unsafe fn construct(
        &self,
        mut source_stream: unique_ptr<ExternalSourceStreamBase, default_delete<ExternalSourceStreamBase>>,
        encoding: StreamedSourceEncoding,
    ) {
        let _source_stream = rt::guard(source_stream.p());
        self.m().source_stream = unique_ptr::new_move(source_stream.p());
        self.m().encoding = encoding;
        self.m().task = unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::new();
    }

    pub unsafe fn destroy(&self) {
        self.task.destroy::<(), (), (), ()>();
        self.source_stream.destroy::<(), (), (), ()>();
    }

    pub unsafe fn release(&self) { self.task.reset::<(), (), (), ()>(Ptr::null()); }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/codegen/compiler.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
