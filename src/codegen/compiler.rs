// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/compiler.cc, src/codegen/compiler.h

use crate::builtin_definitions::builtin;
use crate::imports::stdout;
use crate::include::v8_callbacks::ModifyCodeGenerationFromStringsResult;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_extension::Extension;
use crate::include::v8_internal::{KB, MB};
use crate::include::v8_local_handle::{Local_String_, MaybeLocal_String_};
use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_platform::TracingController_vtable;
use crate::include::v8_script::{
    ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_CompilationDetails, ScriptCompiler_CompileOptions,
    ScriptCompiler_ExternalSourceStream, ScriptCompiler_InMemoryCacheResult, ScriptCompiler_NoCacheReason,
    ScriptCompiler_StreamedSource, ScriptCompiler_StreamedSource_Encoding, ScriptType,
    script_compiler_in_memory_cache_result, script_type,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__atomic_base_u32_0, __atomic_base_u32_1, atomic_u32};
use crate::lib::__atomic::support::__cxx_atomic_impl_u32;
use crate::lib::__atomic::support::c11::__cxx_atomic_base_impl_u32;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::ast::scopes::{DeclarationScope, Scope, scope_deserialization_mode};
use crate::src::base::atomicops::{Acquire_Load_isize, Relaxed_Load_i8, Release_Store_isize};
use crate::src::base::logging::{CmpEQImpl_bool_bool, CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::macros::Use;
use crate::src::base::platform::elapsed_timer::{ElapsedTimer, ScopedTimer};
use crate::src::base::platform::platform::{Stack, Stack_PreventNonDefaultParameters, Thread, Thread_Options};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::small_vector::{SmallVector_Handle_Map_8, SmallVector_UseCounterFeature_8};
use crate::src::base::strong_alias::{AllowAllocation, CreateSourcePositions, ReportStatisticsMode, SafeHeapObjectSize};
use crate::src::base::vector::Vector_const_Handle_Map;
use crate::src::baseline::baseline::{CanCompileWithBaseline, GenerateBaselineCode};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::background_merge_task::{BackgroundMergeTask, BackgroundMergeTask_NewCompiledDataForCachedSfi};
use crate::src::codegen::bailout_reason::{BailoutReason, GetBailoutReason, bailout_reason};
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::pending_optimization_table::ManualOptimizationTable;
use crate::src::codegen::reloc_info::{RelocInfo, RelocIterator, RelocIteratorBase_RelocInfo};
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::codegen::unoptimized_compilation_info::UnoptimizedCompilationInfo;
use crate::src::common::assert_scope::{DisallowGarbageCollection, DisallowJavascriptExecution};
use crate::src::common::globals::{
    ConcurrencyMode, EXTENSION_CODE, IsConcurrent, IsSynchronous, LanguageMode, MODULE_SCOPE, NOT_NATIVES_CODE,
    NativesFlag, ONLY_SINGLE_FUNCTION_LITERAL, ParseRestriction, ParsingWhileDebugging, SCRIPT_SCOPE,
    ToString_ConcurrencyMode, allocation_type, cached_tiering_decision, concurrency_mode, construct_language_mode,
    garbage_collection_reason, kAcquireLoad, kFunctionLiteralIdTopLevel, kNoSourcePosition, kRelaxedLoad,
    kRelaxedStore, kReleaseStore, kStackSpaceRequiredForCompilation, language_mode, parsing_while_debugging, repl_mode,
    thread_kind,
};
use crate::src::common::message_template::message_template;
use crate::src::compiler::turbofan::{IsScriptAvailable, is_script_available};
use crate::src::compiler::turbofan_enabled::NewCompilationJob;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher;
use crate::src::copies::base::logging::{
    CmpEQImpl_50af, CmpEQImpl_62a1, CmpEQImpl_ScopeType_ScopeType, CmpEQImpl_Status_Status, CmpEQImpl_deaa,
    CmpEQImpl_i32_u32, CmpEQImpl_u32_u32,
};
use crate::src::copies::lib::__iterator::reverse_iterator::{op_ne_11bb, reverse_iterator_4e78};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Handle_BytecodeArray_ptr, __wrap_iter_Handle_ScopeInfo_ptr, __wrap_iter_Handle_SharedFunctionInfo_ptr,
    op_eq___wrap_iter_Handle_BytecodeArray_ptr_ref, op_eq___wrap_iter_Handle_ScopeInfo_ptr_ref,
    op_eq___wrap_iter_Handle_SharedFunctionInfo_ptr_ref,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_u16_array_96984, make_unique_316b, make_unique_SourceStream_c1a8, make_unique_c6ee,
    make_unique_u16_array_0, unique_ptr_BackgroundCompileTask, unique_ptr_CachedData, unique_ptr_CanonicalHandlesMap,
    unique_ptr_ExternalSourceStream, unique_ptr_ExternalSourceStreamBase, unique_ptr_PersistentHandles,
    unique_ptr_TurbofanCompilationJob, unique_ptr_UnoptimizedCompilationJob, unique_ptr_Utf16CharacterStream,
};
use crate::src::copies::lib::__optional::optional::{
    __Cr_optional_function_fn_d5052, optional_CodeKind, optional_DisallowSandboxAccess, optional_Tagged_Code,
    optional_Tagged_DebugInfo, optional_TimedHistogramScope,
};
use crate::src::copies::lib::__utility::exchange::exchange_usize_ptr_mutrtcvoid;
use crate::src::copies::lib::__utility::pair::pair_MaybeDirectHandle_String__bool;
use crate::src::copies::lib::__vector::vector::{
    DeferredFinalizationJobDataList, FinalizeUnoptimizedCompilationDataList, vector_FunctionLiteral_ptr,
    vector_Handle_BytecodeArray, vector_Handle_ScopeInfo, vector_Handle_SharedFunctionInfo,
    vector_NewCompiledDataForCachedSfi,
};
use crate::src::copies::lib::unordered_map::{
    op_eq___hash_map_iterator_3599_ref, op_eq___hash_map_iterator_ba50_ref, unordered_map_i32_Handle_ScopeInfo,
    unordered_map_i32_Tagged_ScopeInfo,
};
use crate::src::copies::lib::unordered_set::unordered_set_i32;
use crate::src::debug::debug::Debug;
use crate::src::diagnostics::code_tracer::CodeTracer_Scope;
use crate::src::execution::frames::{DebuggableStackFrameIterator, FrameSummary, FrameSummary_JavaScriptFrameSummary};
use crate::src::execution::interrupts_scope::PostponeInterruptsScope;
use crate::src::execution::isolate::{Isolate, MutexGuardIfOffThread_Isolate, NullContextScope, StackLimitCheck};
use crate::src::execution::local_isolate::{LocalIsolate, MutexGuardIfOffThread_LocalIsolate};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::vm_state::{VMState_3, VMState_4, VMState_6};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_AbstractCode, DirectHandle_ArrayList, DirectHandle_BytecodeArray, DirectHandle_Code,
    DirectHandle_Context, DirectHandle_CoverageInfo, DirectHandle_FeedbackCell, DirectHandle_FeedbackMetadata,
    DirectHandle_FeedbackVector, DirectHandle_JSFunction, DirectHandle_JSReceiver, DirectHandle_Name,
    DirectHandle_NativeContext, DirectHandle_Object, DirectHandle_PreparseData, DirectHandle_ScopeInfo,
    DirectHandle_Script, DirectHandle_SharedFunctionInfo, DirectHandle_String_, DirectHandle_UncompiledData,
    DirectHandle_WeakArrayList, DirectHandle_WeakFixedArray, HandleScope, Handle_4195, Handle_82b7,
    Handle_BytecodeArray, Handle_Code, Handle_JSFunction, Handle_Map, Handle_Object, Handle_PreparseData,
    Handle_Script, Handle_SharedFunctionInfo, Handle_String_, direct_handle_ArrayList, direct_handle_JSFunction,
    direct_handle_Object, direct_handle_ScopeInfo, direct_handle_ScopeInfo_LocalIsolate_ptr,
    direct_handle_Script_Tagged_Script_Isolate_ptr_140,
    direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140, handle_BytecodeArray, handle_Code,
    handle_PreparseData_Tagged_PreparseData_Isolate_ptr_72,
    handle_PreparseData_Tagged_PreparseData_LocalIsolate_ptr_77, handle_ScopeInfo_LocalHeap_ptr, handle_Script,
    handle_SharedFunctionInfo, handle_String_, handle_String__LocalIsolate_ptr, indirect_handle_JSFunction_Isolate_ptr,
};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_CoverageInfo, MaybeDirectHandle_FixedArray, MaybeDirectHandle_JSFunction,
    MaybeDirectHandle_ScopeInfo, MaybeDirectHandle_Script, MaybeDirectHandle_SharedFunctionInfo,
    MaybeDirectHandle_String_, MaybeHandle_Code, MaybeHandle_CoverageInfo, MaybeHandle_Script,
    MaybeHandle_SharedFunctionInfo, MaybeHandle_String_, MaybeObjectDirectHandle, kNullMaybeHandle,
};
use crate::src::handles::persistent_handles::{PersistentHandles, PersistentHandlesScope};
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::{FactoryBase_Factory, FactoryBase_LocalFactory};
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::{ParkingThread, UnparkedScope};
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::interpreter::{Interpreter, InterpreterCompilationJob};
use crate::src::logging::code_events::{LogEventListener_CodeTag, Logger, log_event_listener_code_tag};
use crate::src::logging::counters::{
    AggregatedHistogramTimerScope, Counters, Histogram, NestedTimedHistogram, TimedHistogram,
};
use crate::src::logging::counters_scopes::{LazyTimedHistogramScope, NestedTimedHistogramScope, TimedHistogramScope};
use crate::src::logging::log::{
    TimerEventScope_TimerEventCompileCode, TimerEventScope_TimerEventOptimizeCode,
    TimerEventScope_TimerEventRecompileSynchronous, V8FileLogger,
};
use crate::src::logging::runtime_call_stats::{RuntimeCallStats, WorkerThreadRuntimeCallStats};
use crate::src::maglev::maglev_concurrent_dispatcher::{MaglevCompilationJob, MaglevConcurrentDispatcher};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Cast_4329, Cast_AbstractCode_Code_DirectHandle, Cast_AbstractCode_Code_Handle, Cast_AbstractCode_c297,
    Cast_ArrayList_607a, Cast_FixedArray_HeapObject_Tagged, Cast_FixedArray_Object_Tagged,
    Cast_HeapObject_Object_Tagged, Cast_JSReceiver_Object_DirectHandle, Cast_ScopeInfo_HeapObject_Tagged,
    Cast_ScopeInfo_Object_Tagged, Cast_Script_HeapObject_Tagged, Cast_Script_Object_Tagged,
    Cast_SharedFunctionInfo_Object_Tagged, Cast_String__Object_Handle, Cast_String__Object_Tagged, Cast_d483,
    Is_ScopeInfo_HeapObject, Is_ScopeInfo_Object, Is_SharedFunctionInfo_HeapObject, Is_SharedFunctionInfo_Object,
    TryCast_5d64, TryCast_Map_HeapObject_Tagged, TryCast_SharedFunctionInfo_Object_Tagged,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, CodeKindIsStoredInOptimizedCodeCache, CodeKindToString, code_kind};
use crate::src::objects::compilation_cache_table::{CompilationCacheScriptLookupResult, InfoCellPair};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{FeedbackMetadata, FeedbackVector};
use crate::src::objects::fixed_array::{
    ArrayList, TaggedArrayBase_FixedArray_Object, TaggedArrayBase_WeakFixedArray_MaybeObject, TaggedArrayBase_bb52,
    WeakArrayList,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::function_syntax_kind::function_syntax_kind;
use crate::src::objects::heap_object::{
    IsBytecodeArray, IsBytecodeArray_Tagged_HeapObject, IsFixedArray, IsFixedArray_Tagged_HeapObject, IsJSError,
    IsNativeContext_Tagged_HeapObject, IsObjectBoilerplateDescription_Tagged_HeapObject, IsScopeInfo_Tagged_HeapObject,
    IsScript, IsScript_Tagged_HeapObject, IsSharedFunctionInfo_Tagged_HeapObject, IsString,
};
use crate::src::objects::js_function::{JSFunction, budget_modification};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{IsFalse, IsUndefined_Tagged_HeapObject, IsUninitializedHole};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::{
    Script, Script_CompilationKind, Script_PositionInfo, script_compilation_kind, script_compilation_state,
    script_offset_flag,
};
use crate::src::objects::shared_function_info::{
    IsCompiledScope, SharedFunctionInfo, SharedFunctionInfo_ScriptIterator, UncompiledData,
    UncompiledDataWithPreparseData,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SharedStringAccessGuardIfNeeded, String_};
use crate::src::objects::tagged::{
    MakeWeak_SharedFunctionInfo, Tagged_466b, Tagged_487e, Tagged_5761, Tagged_BytecodeArray, Tagged_Code,
    Tagged_FixedArray, Tagged_HeapObject, Tagged_JSFunction, Tagged_Map, Tagged_MaybeObject, Tagged_Object,
    Tagged_ObjectBoilerplateDescription, Tagged_ScopeInfo, Tagged_Script, Tagged_SharedFunctionInfo, Tagged_String_,
    Tagged_TrustedFixedArray, Tagged_Union_ArrayList_Undefined, Tagged_c912,
};
use crate::src::objects::tagged_impl::{Print_1_usize, ShortPrint_1_usize__IO_FILE_ptr};
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parser::Parser;
use crate::src::parsing::parsing::{ParseAny, ParseProgram_MaybeDirectHandle_ScopeInfo};
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::src::parsing::preparse_data::{ConsumedPreparseData, ProducedPreparseData_vtable};
use crate::src::parsing::scanner::{Scanner_DebugMagicCommentLocations, Utf16CharacterStream};
use crate::src::parsing::scanner_character_streams::ScannerStream;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::snapshot::code_serializer::{AlignedCachedData, CodeSerializer, OffThreadDeserializeData};
use crate::src::tracing::trace_event::{
    TraceEventHelper, kEnabledForEventCallback_CategoryGroupEnabledFlags,
    kEnabledForRecording_CategoryGroupEnabledFlags,
};
use crate::src::utils::identity_map::CanonicalHandlesMap;
use crate::src::utils::utils::{BytecodeOffset, GetCurrentStackPosition, PrintF, PrintF__IO_FILE_ptr};
use crate::src::zone::accounting_allocator::AccountingAllocator;

#[inline]
pub unsafe fn IsOSR(osr_offset: BytecodeOffset) -> bool { !osr_offset.IsNone() }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTracer {
    pub _empty: u8,
}

impl CompilerTracer {
    #[inline]
    pub unsafe fn TraceStartBaselineCompile(isolate: *mut Isolate, shared: DirectHandle_SharedFunctionInfo) {
        if !(*v8_flags.p()).trace_baseline.to_bool() {
            return;
        }
        let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
        let _scope = rt::guard(&raw mut scope);
        Self::PrintTracePrefix_DirectHandle_SharedFunctionInfo(
            &raw const scope,
            c"compiling method".as_ptr(),
            shared,
            code_kind::BASELINE,
        );
        Self::PrintTraceSuffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn TraceStartMaglevCompile(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        osr: bool,
        mode: ConcurrencyMode,
    ) {
        if !(*v8_flags.p()).trace_opt.to_bool() {
            return;
        }
        let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
        let _scope = rt::guard(&raw mut scope);
        Self::PrintTracePrefix_DirectHandle_JSFunction(
            &raw const scope,
            c"compiling method".as_ptr(),
            function,
            code_kind::MAGLEV,
        );
        if osr {
            PrintF__IO_FILE_ptr(CodeTracer_Scope::file(&raw const scope), c" OSR".as_ptr(), rt::va!());
        }
        PrintF__IO_FILE_ptr(
            CodeTracer_Scope::file(&raw const scope),
            c", mode: %s".as_ptr(),
            rt::va!(ToString_ConcurrencyMode(mode)),
        );
        Self::PrintTraceSuffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn TracePrepareJob(isolate: *mut Isolate, info: *mut OptimizedCompilationInfo, mode: ConcurrencyMode) {
        if !(*v8_flags.p()).trace_opt.to_bool() || !OptimizedCompilationInfo::IsOptimizing(info) {
            return;
        }
        let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
        let _scope = rt::guard(&raw mut scope);
        Self::PrintTracePrefix(&raw const scope, c"compiling method".as_ptr(), info);
        if OptimizedCompilationInfo::is_osr(info) {
            PrintF__IO_FILE_ptr(CodeTracer_Scope::file(&raw const scope), c" OSR".as_ptr(), rt::va!());
        }
        PrintF__IO_FILE_ptr(
            CodeTracer_Scope::file(&raw const scope),
            c", mode: %s".as_ptr(),
            rt::va!(ToString_ConcurrencyMode(mode)),
        );
        Self::PrintTraceSuffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn TraceOptimizeOSRStarted(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        osr_offset: BytecodeOffset,
        mode: ConcurrencyMode,
    ) {
        if !(*v8_flags.p()).trace_osr.to_bool() {
            return;
        }
        let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
        let _scope = rt::guard(&raw mut scope);
        PrintF__IO_FILE_ptr(
            CodeTracer_Scope::file(&raw const scope),
            c"[OSR - compilation started. function: %s, osr offset: %d, mode: %s]\n".as_ptr(),
            rt::va!(
                rt::scoped(JSFunction::DebugNameCStr(function.op_arrow().op_arrow().op_arrow())).0.get(),
                osr_offset.ToInt(),
                ToString_ConcurrencyMode(mode)
            ),
        );
    }

    #[inline]
    pub unsafe fn TraceOptimizeOSRFinished(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        osr_offset: BytecodeOffset,
    ) {
        if !(*v8_flags.p()).trace_osr.to_bool() {
            return;
        }
        let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
        let _scope = rt::guard(&raw mut scope);
        PrintF__IO_FILE_ptr(
            CodeTracer_Scope::file(&raw const scope),
            c"[OSR - compilation finished. function: %s, osr offset: %d]\n".as_ptr(),
            rt::va!(
                rt::scoped(JSFunction::DebugNameCStr(function.op_arrow().op_arrow().op_arrow())).0.get(),
                osr_offset.ToInt()
            ),
        );
    }

    #[inline]
    pub unsafe fn TraceOptimizeOSRAvailable(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        osr_offset: BytecodeOffset,
        mode: ConcurrencyMode,
    ) {
        if !(*v8_flags.p()).trace_osr.to_bool() {
            return;
        }
        let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
        let _scope = rt::guard(&raw mut scope);
        PrintF__IO_FILE_ptr(
            CodeTracer_Scope::file(&raw const scope),
            c"[OSR - available (compilation completed or cache hit). function: %s, osr offset: %d, mode: %s]\n"
                .as_ptr(),
            rt::va!(
                rt::scoped(JSFunction::DebugNameCStr(function.op_arrow().op_arrow().op_arrow())).0.get(),
                osr_offset.ToInt(),
                ToString_ConcurrencyMode(mode)
            ),
        );
    }

    #[inline]
    pub unsafe fn TraceOptimizeOSRUnavailable(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        osr_offset: BytecodeOffset,
        mode: ConcurrencyMode,
    ) {
        if !(*v8_flags.p()).trace_osr.to_bool() {
            return;
        }
        let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
        let _scope = rt::guard(&raw mut scope);
        PrintF__IO_FILE_ptr(
            CodeTracer_Scope::file(&raw const scope),
            c"[OSR - unavailable (failed or in progress). function: %s, osr offset: %d, mode: %s]\n".as_ptr(),
            rt::va!(
                rt::scoped(JSFunction::DebugNameCStr(function.op_arrow().op_arrow().op_arrow())).0.get(),
                osr_offset.ToInt(),
                ToString_ConcurrencyMode(mode)
            ),
        );
    }

    #[inline]
    pub unsafe fn TraceFinishTurbofanCompile(
        isolate: *mut Isolate,
        info: *mut OptimizedCompilationInfo,
        ms_creategraph: f64,
        ms_optimize: f64,
        ms_codegen: f64,
    ) {
        let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
        let _scope = rt::guard(&raw mut scope);
        Self::PrintTracePrefix(&raw const scope, c"completed compiling".as_ptr(), info);
        if OptimizedCompilationInfo::is_osr(info) {
            PrintF__IO_FILE_ptr(CodeTracer_Scope::file(&raw const scope), c" OSR".as_ptr(), rt::va!());
        }
        PrintF__IO_FILE_ptr(
            CodeTracer_Scope::file(&raw const scope),
            c" - took %0.3f, %0.3f, %0.3f ms".as_ptr(),
            rt::va!(ms_creategraph, ms_optimize, ms_codegen),
        );
        Self::PrintTraceSuffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn TraceFinishBaselineCompile(
        isolate: *mut Isolate,
        shared: DirectHandle_SharedFunctionInfo,
        ms_timetaken: f64,
    ) {
        if !(*v8_flags.p()).trace_baseline.to_bool() {
            return;
        }
        let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
        let _scope = rt::guard(&raw mut scope);
        Self::PrintTracePrefix_DirectHandle_SharedFunctionInfo(
            &raw const scope,
            c"completed compiling".as_ptr(),
            shared,
            code_kind::BASELINE,
        );
        PrintF__IO_FILE_ptr(
            CodeTracer_Scope::file(&raw const scope),
            c" - took %0.3f ms".as_ptr(),
            rt::va!(ms_timetaken),
        );
        Self::PrintTraceSuffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn TraceFinishMaglevCompile(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        osr: bool,
        ms_prepare: f64,
        ms_execute: f64,
        ms_finalize: f64,
    ) {
        if !(*v8_flags.p()).trace_opt.to_bool() {
            return;
        }
        let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
        let _scope = rt::guard(&raw mut scope);
        Self::PrintTracePrefix_DirectHandle_JSFunction(
            &raw const scope,
            c"completed compiling".as_ptr(),
            function,
            code_kind::MAGLEV,
        );
        if osr {
            PrintF__IO_FILE_ptr(CodeTracer_Scope::file(&raw const scope), c" OSR".as_ptr(), rt::va!());
        }
        PrintF__IO_FILE_ptr(
            CodeTracer_Scope::file(&raw const scope),
            c" - took %0.3f, %0.3f, %0.3f ms".as_ptr(),
            rt::va!(ms_prepare, ms_execute, ms_finalize),
        );
        Self::PrintTraceSuffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn TraceAbortedMaglevCompile(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        bailout_reason: BailoutReason,
    ) {
        if !(*v8_flags.p()).trace_opt.to_bool() {
            return;
        }
        let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
        let _scope = rt::guard(&raw mut scope);
        Self::PrintTracePrefix_DirectHandle_JSFunction(
            &raw const scope,
            c"aborted compiling".as_ptr(),
            function,
            code_kind::MAGLEV,
        );
        PrintF__IO_FILE_ptr(
            CodeTracer_Scope::file(&raw const scope),
            c" because: %s".as_ptr(),
            rt::va!(GetBailoutReason(bailout_reason)),
        );
        Self::PrintTraceSuffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn TraceFlushedMaglevCompile(isolate: *mut Isolate, function: DirectHandle_JSFunction, osr: bool) {
        if !(*v8_flags.p()).trace_opt.to_bool() {
            return;
        }
        let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
        let _scope = rt::guard(&raw mut scope);
        Self::PrintTracePrefix_DirectHandle_JSFunction(
            &raw const scope,
            c"flushed compiling".as_ptr(),
            function,
            code_kind::MAGLEV,
        );
        if osr {
            PrintF__IO_FILE_ptr(CodeTracer_Scope::file(&raw const scope), c" OSR".as_ptr(), rt::va!());
        }
        Self::PrintTraceSuffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn TraceFlushedTurbofanCompile(isolate: *mut Isolate, function: DirectHandle_JSFunction, osr: bool) {
        if !(*v8_flags.p()).trace_opt.to_bool() {
            return;
        }
        let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
        let _scope = rt::guard(&raw mut scope);
        Self::PrintTracePrefix_DirectHandle_JSFunction(
            &raw const scope,
            c"flushed compiling".as_ptr(),
            function,
            code_kind::TURBOFAN_JS,
        );
        if osr {
            PrintF__IO_FILE_ptr(CodeTracer_Scope::file(&raw const scope), c" OSR".as_ptr(), rt::va!());
        }
        Self::PrintTraceSuffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn TraceCompletedJob(isolate: *mut Isolate, info: *mut OptimizedCompilationInfo) {
        if !(*v8_flags.p()).trace_opt.to_bool() {
            return;
        }
        let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
        let _scope = rt::guard(&raw mut scope);
        Self::PrintTracePrefix(&raw const scope, c"completed optimizing".as_ptr(), info);
        if OptimizedCompilationInfo::is_osr(info) {
            PrintF__IO_FILE_ptr(CodeTracer_Scope::file(&raw const scope), c" OSR".as_ptr(), rt::va!());
        }
        Self::PrintTraceSuffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn TraceAbortedJob(
        isolate: *mut Isolate,
        info: *mut OptimizedCompilationInfo,
        ms_prepare: f64,
        ms_execute: f64,
        ms_finalize: f64,
    ) {
        if !(*v8_flags.p()).trace_opt.to_bool() {
            return;
        }
        let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
        let _scope = rt::guard(&raw mut scope);
        Self::PrintTracePrefix(&raw const scope, c"aborted optimizing".as_ptr(), info);
        if OptimizedCompilationInfo::is_osr(info) {
            PrintF__IO_FILE_ptr(CodeTracer_Scope::file(&raw const scope), c" OSR".as_ptr(), rt::va!());
        }
        PrintF__IO_FILE_ptr(
            CodeTracer_Scope::file(&raw const scope),
            c" because: %s".as_ptr(),
            rt::va!(GetBailoutReason(OptimizedCompilationInfo::bailout_reason(info))),
        );
        PrintF__IO_FILE_ptr(
            CodeTracer_Scope::file(&raw const scope),
            c" - took %0.3f, %0.3f, %0.3f ms".as_ptr(),
            rt::va!(ms_prepare, ms_execute, ms_finalize),
        );
        Self::PrintTraceSuffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn TraceOptimizedCodeCacheHit(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        osr_offset: BytecodeOffset,
        code_kind: CodeKind,
    ) {
        if !(*v8_flags.p()).trace_opt.to_bool() {
            return;
        }
        let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
        let _scope = rt::guard(&raw mut scope);
        Self::PrintTracePrefix_DirectHandle_JSFunction(
            &raw const scope,
            c"found optimized code for".as_ptr(),
            function,
            code_kind,
        );
        if IsOSR(osr_offset) {
            PrintF__IO_FILE_ptr(
                CodeTracer_Scope::file(&raw const scope),
                c" at OSR bytecode offset %d".as_ptr(),
                rt::va!(osr_offset.ToInt()),
            );
        }
        Self::PrintTraceSuffix(&raw const scope);
    }

    #[inline]
    pub unsafe fn PrintTracePrefix(
        scope: *const CodeTracer_Scope,
        header: *const i8,
        info: *mut OptimizedCompilationInfo,
    ) {
        Self::PrintTracePrefix_DirectHandle_JSFunction(
            scope,
            header,
            DirectHandle_JSFunction::new_JSFunction(OptimizedCompilationInfo::closure(info)),
            OptimizedCompilationInfo::code_kind(info),
        );
    }

    #[inline]
    pub unsafe fn PrintTracePrefix_DirectHandle_JSFunction(
        scope: *const CodeTracer_Scope,
        header: *const i8,
        function: DirectHandle_JSFunction,
        code_kind: CodeKind,
    ) {
        PrintF__IO_FILE_ptr(CodeTracer_Scope::file(scope), c"[%s ".as_ptr(), rt::va!(header));
        ShortPrint_1_usize__IO_FILE_ptr(function.op_deref().base.base, CodeTracer_Scope::file(scope));
        PrintF__IO_FILE_ptr(
            CodeTracer_Scope::file(scope),
            c" (target %s)".as_ptr(),
            rt::va!(CodeKindToString(code_kind)),
        );
    }

    #[inline]
    pub unsafe fn PrintTracePrefix_DirectHandle_SharedFunctionInfo(
        scope: *const CodeTracer_Scope,
        header: *const i8,
        shared: DirectHandle_SharedFunctionInfo,
        code_kind: CodeKind,
    ) {
        PrintF__IO_FILE_ptr(CodeTracer_Scope::file(scope), c"[%s ".as_ptr(), rt::va!(header));
        ShortPrint_1_usize__IO_FILE_ptr(shared.op_deref().base.base, CodeTracer_Scope::file(scope));
        PrintF__IO_FILE_ptr(
            CodeTracer_Scope::file(scope),
            c" (target %s)".as_ptr(),
            rt::va!(CodeKindToString(code_kind)),
        );
    }

    #[inline]
    pub unsafe fn PrintTraceSuffix(scope: *const CodeTracer_Scope) {
        PrintF__IO_FILE_ptr(CodeTracer_Scope::file(scope), c"]\n".as_ptr(), rt::va!());
    }
}

impl Compiler {
    // static
    pub unsafe fn LogFunctionCompilation(
        isolate: *mut Isolate,
        code_type: LogEventListener_CodeTag,
        script: DirectHandle_Script,
        shared: DirectHandle_SharedFunctionInfo,
        vector: DirectHandle_FeedbackVector,
        abstract_code: DirectHandle_AbstractCode,
        kind: CodeKind,
        time_taken_ms: f64,
    ) {
        // Log the code generation. If source information is available include
        // script name and line number. Check explicitly whether logging is
        // enabled as finding the line number is not free.
        if !Isolate::IsLoggingCodeCreation(isolate) {
            return;
        }
        let mut info = Script_PositionInfo::new();
        Script::GetPositionInfo_DirectHandle_Script(
            script,
            SharedFunctionInfo::StartPosition(shared.op_arrow().op_arrow().op_arrow()),
            &raw mut info,
            script_offset_flag::kWithOffset,
        );
        let line_num: i32 = info.line.wrapping_add(1);
        let column_num: i32 = info.column.wrapping_add(1);
        let script_name = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
            if IsString(Script::name(script.op_arrow().op_arrow().op_arrow())) {
                Cast_String__Object_Tagged(
                    Script::name(script.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
            } else {
                Tagged_String_::new_ReadOnly_InternalizedString(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string())
            },
            isolate,
        );
        let log_tag = V8FileLogger::ToNativeByScript(code_type, script.op_deref());
        Logger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__f2958(
            Isolate::logger(isolate),
            log_tag,
            abstract_code,
            shared,
            DirectHandle_Name::new_String__DirectHandle_String_(script_name),
            line_num,
            column_num,
        );
        if !vector.is_null() {
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::FeedbackVectorEvent(
                    Isolate::v8_file_logger(isolate),
                    vector.op_deref(),
                    abstract_code.op_deref(),
                );
            }
        }
        if !(*v8_flags.p()).log_function_events.to_bool() {
            return;
        }
        let mut name = rt::room!(string);
        string::ctor(&raw mut name);
        let _name = rt::guard(&raw mut name);
        match kind {
            code_kind::INTERPRETED_FUNCTION => {
                string::op_assign_i8_ptr(&raw mut name, c"interpreter".as_ptr());
            }
            code_kind::BASELINE => {
                string::op_assign_i8_ptr(&raw mut name, c"baseline".as_ptr());
            }
            code_kind::MAGLEV => {
                string::op_assign_i8_ptr(&raw mut name, c"maglev".as_ptr());
            }
            code_kind::TURBOFAN_JS => {
                string::op_assign_i8_ptr(&raw mut name, c"turbofan".as_ptr());
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        match code_type {
            log_event_listener_code_tag::kEval => {
                string::op_add_assign_i8_ptr(&raw mut name, c"-eval".as_ptr());
            }
            log_event_listener_code_tag::kScript | log_event_listener_code_tag::kFunction => {}
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        let debug_name = DirectHandle_String_::new_String_(SharedFunctionInfo::DebugName(
            isolate,
            shared,
            AllowAllocation::new(true),
        ));
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::FunctionEvent(
                Isolate::v8_file_logger(isolate),
                string::c_str(&raw const name),
                Script::id(script.op_arrow().op_arrow().op_arrow()),
                time_taken_ms,
                SharedFunctionInfo::StartPosition(shared.op_arrow().op_arrow().op_arrow()),
                SharedFunctionInfo::EndPosition(shared.op_arrow().op_arrow().op_arrow()),
                debug_name.op_deref(),
            );
        }
    }
}

pub unsafe fn OriginOptionsForEval(
    script: Tagged_Object,
    parsing_while_debugging: ParsingWhileDebugging,
) -> ScriptOriginOptions {
    let mut is_shared_cross_origin: bool = parsing_while_debugging == parsing_while_debugging::kYes;
    let mut is_opaque: bool = false;
    if IsScript(script) {
        let script_origin_options =
            Script::origin_options(Cast_Script_Object_Tagged(script, SourceLocation::CurrentIfDebug()).op_arrow());
        if script_origin_options.IsSharedCrossOrigin() {
            is_shared_cross_origin = true;
        }
        if script_origin_options.IsOpaque() {
            is_opaque = true;
        }
    }
    ScriptOriginOptions::new_bool(is_shared_cross_origin, is_opaque, false, false)
}

impl UnoptimizedCompilationJob {
    pub unsafe fn ExecuteJob(this: *mut Self) -> CompilationJob_Status {
        let _t = rt::scoped(ScopedTimer::new(if (*v8_flags.p()).log_function_events.to_bool() {
            &raw mut (*this).time_taken_to_execute_
        } else {
            std::ptr::null_mut::<TimeDelta>()
        }));
        CompilationJob::UpdateState(
            this as *mut CompilationJob,
            InterpreterCompilationJob::ExecuteJobImpl(this as *mut InterpreterCompilationJob),
            compilation_job_state::kReadyToFinalize,
        )
    }

    pub unsafe fn FinalizeJob(
        this: *mut Self,
        shared_info: DirectHandle_SharedFunctionInfo,
        isolate: *mut Isolate,
    ) -> CompilationJob_Status {
        let mut no_js = rt::room!(DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(&raw mut no_js, isolate);
        let _no_js = rt::guard(&raw mut no_js);
        let _t = rt::scoped(ScopedTimer::new(if (*v8_flags.p()).log_function_events.to_bool() {
            &raw mut (*this).time_taken_to_finalize_
        } else {
            std::ptr::null_mut::<TimeDelta>()
        }));
        CompilationJob::UpdateState(
            this as *mut CompilationJob,
            InterpreterCompilationJob::FinalizeJobImpl(this as *mut InterpreterCompilationJob, shared_info, isolate),
            compilation_job_state::kSucceeded,
        )
    }

    pub unsafe fn FinalizeJob_LocalIsolate_ptr(
        this: *mut Self,
        shared_info: DirectHandle_SharedFunctionInfo,
        isolate: *mut LocalIsolate,
    ) -> CompilationJob_Status {
        let _t = rt::scoped(ScopedTimer::new(if (*v8_flags.p()).log_function_events.to_bool() {
            &raw mut (*this).time_taken_to_finalize_
        } else {
            std::ptr::null_mut::<TimeDelta>()
        }));
        CompilationJob::UpdateState(
            this as *mut CompilationJob,
            InterpreterCompilationJob::FinalizeJobImpl_LocalIsolate_ptr(
                this as *mut InterpreterCompilationJob,
                shared_info,
                isolate,
            ),
            compilation_job_state::kSucceeded,
        )
    }
}

pub unsafe fn LogUnoptimizedCompilation(
    isolate: *mut Isolate,
    shared: DirectHandle_SharedFunctionInfo,
    code_type: LogEventListener_CodeTag,
    time_taken_to_execute: TimeDelta,
    time_taken_to_finalize: TimeDelta,
) {
    let abstract_code = DirectHandle_AbstractCode::new_Tagged_AbstractCode(
        Cast_AbstractCode_c297(
            SharedFunctionInfo::GetBytecodeArray_Isolate(shared.op_arrow().op_arrow().op_arrow(), isolate),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let time_taken_ms: f64 = TimeDelta::InMillisecondsF(&raw const time_taken_to_execute)
        + TimeDelta::InMillisecondsF(&raw const time_taken_to_finalize);
    let script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
        Cast_Script_HeapObject_Tagged(
            SharedFunctionInfo::script(shared.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    Compiler::LogFunctionCompilation(
        isolate,
        code_type,
        script,
        shared,
        DirectHandle_FeedbackVector::new(),
        abstract_code,
        code_kind::INTERPRETED_FUNCTION,
        time_taken_ms,
    );
}

impl OptimizedCompilationJob {
    pub unsafe fn PrepareJob(this: *mut Self, isolate: *mut Isolate) -> CompilationJob_Status {
        let mut no_js = rt::room!(DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(&raw mut no_js, isolate);
        let _no_js = rt::guard(&raw mut no_js);
        let _t = rt::scoped(ScopedTimer::new(&raw mut (*this).time_taken_to_prepare_));
        CompilationJob::UpdateState(
            this as *mut CompilationJob,
            ((**(this as *const *const OptimizedCompilationJob_vtable)).PrepareJobImpl)(this, isolate),
            compilation_job_state::kReadyToExecute,
        )
    }

    pub unsafe fn ExecuteJob(
        this: *mut Self,
        stats: *mut RuntimeCallStats,
        local_isolate: *mut LocalIsolate,
    ) -> CompilationJob_Status {
        let _t = rt::scoped(ScopedTimer::new(&raw mut (*this).time_taken_to_execute_));
        CompilationJob::UpdateState(
            this as *mut CompilationJob,
            ((**(this as *const *const OptimizedCompilationJob_vtable)).ExecuteJobImpl)(this, stats, local_isolate),
            compilation_job_state::kReadyToFinalize,
        )
    }

    pub unsafe fn FinalizeJob(this: *mut Self, isolate: *mut Isolate) -> CompilationJob_Status {
        let mut no_js = rt::room!(DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(&raw mut no_js, isolate);
        let _no_js = rt::guard(&raw mut no_js);
        let _t = rt::scoped(ScopedTimer::new(&raw mut (*this).time_taken_to_finalize_));
        CompilationJob::UpdateState(
            this as *mut CompilationJob,
            ((**(this as *const *const OptimizedCompilationJob_vtable)).FinalizeJobImpl)(this, isolate),
            compilation_job_state::kSucceeded,
        )
    }

    // static
    pub unsafe fn CollectRetainedMaps(
        ret: *mut SmallVector_Handle_Map_8,
        code: DirectHandle_Code,
        mut canonical_handles: unique_ptr_CanonicalHandlesMap,
    ) {
        let _canonical_handles = rt::guard(&raw mut canonical_handles);
        SmallVector_Handle_Map_8::ctor(ret);
        let _maps = rt::guard(ret);
        let mode_mask = RelocInfo::EmbeddedObjectModeMask();
        {
            let mut it = rt::room!(RelocIterator);
            RelocIterator::ctor_Tagged_Code(&raw mut it, code.op_deref(), mode_mask);
            while !RelocIteratorBase_RelocInfo::done(&raw const it.base) {
                let target_object = RelocInfo::target_object(RelocIteratorBase_RelocInfo::rinfo(&raw mut it.base));
                if Code::IsWeakObjectInOptimizedCode_Tagged_HeapObject(target_object) {
                    let mut map = Tagged_Map::new();
                    if TryCast_Map_HeapObject_Tagged(target_object, &raw mut map) {
                        // Every weak map embedded in optimized code was canonicalized into
                        // `canonical_handles` during compilation. Reuse its existing canonical
                        // PersistentHandle location and clear the map entry (`*entry =
                        // nullptr`) to deduplicate subsequent RelocInfo occurrences;
                        // `canonical_handles` is consumed and cleared at the end of this pass.
                        let entry = CanonicalHandlesMap::Find(
                            canonical_handles.op_arrow(),
                            Tagged_Object::new_TaggedImpl_1_usize(map.base.base),
                        );
                        let location = exchange_usize_ptr_mutrtcvoid(entry, &mut std::ptr::null_mut::<rt::c_void>());
                        if !location.is_null() {
                            SmallVector_Handle_Map_8::push_back(ret, Handle_Map::new_usize_ptr(location));
                        }
                    }
                }
                RelocIteratorBase_RelocInfo::next(&raw mut it.base);
            }
        }
        CanonicalHandlesMap::Clear(canonical_handles.op_arrow());
        _maps.forget();
    }

    pub unsafe fn RegisterWeakObjectsInOptimizedCode(
        this: *mut Self,
        isolate: *mut Isolate,
        context: DirectHandle_NativeContext,
        code: DirectHandle_Code,
        maps: Vector_const_Handle_Map,
    ) {
        Heap::AddRetainedMaps(Isolate::heap(isolate), context, maps);
        Code::set_can_have_weak_objects(code.op_arrow().op_arrow().op_arrow(), true);
    }
}

pub unsafe fn GetNextTraceId() -> usize {
    // Define a global counter for optimized compile trace ids, which
    // counts in the top 32 bits of a uint64_t. This will be mixed into
    // the TurbofanCompilationJob `this` pointer, which hopefully will
    // make the ids unique enough even when the job memory is reused
    // for future jobs.
    (__atomic_base_u32_1::op_post_inc(GetNextTraceId_next_trace_id.p() as *mut __atomic_base_u32_1, 0) as usize) << 32
}

// Define a global counter for optimized compile trace ids, which
// counts in the top 32 bits of a uint64_t. This will be mixed into
// the TurbofanCompilationJob `this` pointer, which hopefully will
// make the ids unique enough even when the job memory is reused
// for future jobs.
pub static GetNextTraceId_next_trace_id: rt::Global<atomic_u32> = rt::Global::new(atomic_u32 {
    base: __atomic_base_u32_1 {
        base: __atomic_base_u32_0 {
            __a_: __cxx_atomic_impl_u32 { base: __cxx_atomic_base_impl_u32 { __a_value: 4200006096 } },
        },
    },
});

impl TurbofanCompilationJob {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        compilation_info: *mut OptimizedCompilationInfo,
        initial_state: CompilationJob_State,
    ) {
        *(this as *mut OptimizedCompilationJob) = OptimizedCompilationJob::new(c"Turbofan".as_ptr(), initial_state);
        (*this).base.base.vptr = &raw const TurbofanCompilationJob_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).compilation_info_ = compilation_info;
        (*this).trace_id_ = GetNextTraceId() ^ this as usize;
    }

    pub unsafe fn RetryOptimization(this: *mut Self, reason: BailoutReason) -> CompilationJob_Status {
        OptimizedCompilationInfo::RetryOptimization((*this).compilation_info_, reason);
        CompilationJob::UpdateState(this as *mut CompilationJob, CompilationJob::FAILED, compilation_job_state::kFailed)
    }

    pub unsafe fn AbortOptimization(this: *mut Self, reason: BailoutReason) -> CompilationJob_Status {
        OptimizedCompilationInfo::AbortOptimization((*this).compilation_info_, reason);
        CompilationJob::UpdateState(this as *mut CompilationJob, CompilationJob::FAILED, compilation_job_state::kFailed)
    }

    pub unsafe fn Cancel(this: *mut Self) { OptimizedCompilationInfo::mark_cancelled((*this).compilation_info_); }

    pub unsafe fn RecordCompilationStats(this: *const Self, mode: ConcurrencyMode, isolate: *mut Isolate) {
        let shared = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(OptimizedCompilationInfo::shared_info(
            Self::compilation_info(this),
        ));
        if (*v8_flags.p()).trace_opt.to_bool() || (*v8_flags.p()).trace_opt_stats.to_bool() {
            let ms_creategraph = TimeDelta::InMillisecondsF(&raw const (*this).base.time_taken_to_prepare_);
            let ms_optimize = TimeDelta::InMillisecondsF(&raw const (*this).base.time_taken_to_execute_);
            let ms_codegen = TimeDelta::InMillisecondsF(&raw const (*this).base.time_taken_to_finalize_);
            if (*v8_flags.p()).trace_opt.to_bool() {
                CompilerTracer::TraceFinishTurbofanCompile(
                    isolate,
                    Self::compilation_info(this),
                    ms_creategraph,
                    ms_optimize,
                    ms_codegen,
                );
            }
            if (*v8_flags.p()).trace_opt_stats.to_bool() {
                *TurbofanCompilationJob_RecordCompilationStats_compilation_time.p() +=
                    ms_creategraph + ms_optimize + ms_codegen;
                *TurbofanCompilationJob_RecordCompilationStats_compiled_functions.p() =
                    (*TurbofanCompilationJob_RecordCompilationStats_compiled_functions.p()).wrapping_add(1);
                let v_2 = SharedFunctionInfo::SourceSize(shared.op_arrow().op_arrow().op_arrow());
                *TurbofanCompilationJob_RecordCompilationStats_code_size.p() =
                    (*TurbofanCompilationJob_RecordCompilationStats_code_size.p()).wrapping_add(v_2);
                PrintF(
                    c"[turbofan] Compiled: %d functions with %d byte source size in %fms.\n".as_ptr(),
                    rt::va!(
                        *TurbofanCompilationJob_RecordCompilationStats_compiled_functions.p(),
                        *TurbofanCompilationJob_RecordCompilationStats_code_size.p(),
                        *TurbofanCompilationJob_RecordCompilationStats_compilation_time.p()
                    ),
                );
            }
        }
        // Don't record samples from machines without high-resolution timers,
        // as that can cause serious reporting issues. See the thread at
        // http://g/chrome-metrics-team/NwwJEyL8odU/discussion for more details.
        if !TimeTicks::IsHighResolution() {
            return;
        }
        let elapsed_microseconds =
            TimeDelta::InMicroseconds(&OptimizedCompilationJob::ElapsedTime(this as *const OptimizedCompilationJob))
                as i32;
        let counters = Isolate::counters(isolate);
        Histogram::AddSample(
            Counters::turbofan_ticks(counters),
            ((*OptimizedCompilationInfo::tick_counter(Self::compilation_info(this))).CurrentTicks() / 1000) as i32,
        );
        if OptimizedCompilationInfo::is_osr(Self::compilation_info(this)) {
            Histogram::AddSample(
                Counters::turbofan_osr_prepare(counters) as *mut Histogram,
                TimeDelta::InMicroseconds(&raw const (*this).base.time_taken_to_prepare_) as i32,
            );
            Histogram::AddSample(
                Counters::turbofan_osr_execute(counters) as *mut Histogram,
                TimeDelta::InMicroseconds(&raw const (*this).base.time_taken_to_execute_) as i32,
            );
            Histogram::AddSample(
                Counters::turbofan_osr_finalize(counters) as *mut Histogram,
                TimeDelta::InMicroseconds(&raw const (*this).base.time_taken_to_finalize_) as i32,
            );
            Histogram::AddSample(Counters::turbofan_osr_total_time(counters) as *mut Histogram, elapsed_microseconds);
            return;
        }
        Histogram::AddSample(
            Counters::turbofan_optimize_prepare(counters) as *mut Histogram,
            TimeDelta::InMicroseconds(&raw const (*this).base.time_taken_to_prepare_) as i32,
        );
        Histogram::AddSample(
            Counters::turbofan_optimize_execute(counters) as *mut Histogram,
            TimeDelta::InMicroseconds(&raw const (*this).base.time_taken_to_execute_) as i32,
        );
        Histogram::AddSample(
            Counters::turbofan_optimize_finalize(counters) as *mut Histogram,
            TimeDelta::InMicroseconds(&raw const (*this).base.time_taken_to_finalize_) as i32,
        );
        Histogram::AddSample(Counters::turbofan_optimize_total_time(counters) as *mut Histogram, elapsed_microseconds);
        // Compute foreground / background time.
        let mut time_background = TimeDelta::new();
        let mut time_foreground: TimeDelta =
            (*this).base.time_taken_to_prepare_.op_add((*this).base.time_taken_to_finalize_);
        match mode {
            concurrency_mode::kConcurrent => {
                TimeDelta::op_add_assign(&raw mut time_background, (*this).base.time_taken_to_execute_);
                Histogram::AddSample(
                    Counters::turbofan_optimize_concurrent_total_time(counters) as *mut Histogram,
                    elapsed_microseconds,
                );
            }
            concurrency_mode::kSynchronous => {
                Histogram::AddSample(
                    Counters::turbofan_optimize_non_concurrent_total_time(counters) as *mut Histogram,
                    elapsed_microseconds,
                );
                TimeDelta::op_add_assign(&raw mut time_foreground, (*this).base.time_taken_to_execute_);
            }
            _ => {}
        }
        Histogram::AddSample(
            Counters::turbofan_optimize_total_background(counters) as *mut Histogram,
            TimeDelta::InMicroseconds(&raw const time_background) as i32,
        );
        Histogram::AddSample(
            Counters::turbofan_optimize_total_foreground(counters) as *mut Histogram,
            TimeDelta::InMicroseconds(&raw const time_foreground) as i32,
        );
        if (*v8_flags.p()).profile_guided_optimization.to_bool()
            && SharedFunctionInfo::cached_tiering_decision(shared.op_arrow().op_arrow().op_arrow())
                == cached_tiering_decision::kEarlyMaglev
        {
            SharedFunctionInfo::set_cached_tiering_decision(
                shared.op_arrow().op_arrow().op_arrow(),
                cached_tiering_decision::kEarlyTurbofan,
            );
        }
    }
}

pub static TurbofanCompilationJob_RecordCompilationStats_compilation_time: rt::Global<f64> = rt::Global::new(0.0);

pub static TurbofanCompilationJob_RecordCompilationStats_compiled_functions: rt::Global<i32> = rt::Global::new(0);

pub static TurbofanCompilationJob_RecordCompilationStats_code_size: rt::Global<i32> = rt::Global::new(0);

impl TurbofanCompilationJob {
    pub unsafe fn RecordFunctionCompilation(
        this: *const Self,
        code_type: LogEventListener_CodeTag,
        isolate: *mut Isolate,
    ) {
        let abstract_code = DirectHandle_AbstractCode::new_AbstractCode(Cast_AbstractCode_Code_Handle(
            OptimizedCompilationInfo::code(Self::compilation_info(this)),
            SourceLocation::CurrentIfDebug(),
        ));
        let time_taken_ms: f64 = TimeDelta::InMillisecondsF(&raw const (*this).base.time_taken_to_prepare_)
            + TimeDelta::InMillisecondsF(&raw const (*this).base.time_taken_to_execute_)
            + TimeDelta::InMillisecondsF(&raw const (*this).base.time_taken_to_finalize_);
        let script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
            Cast_Script_HeapObject_Tagged(
                SharedFunctionInfo::script(
                    OptimizedCompilationInfo::shared_info(Self::compilation_info(this)).op_arrow().op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let feedback_vector = DirectHandle_FeedbackVector::new_Tagged_FeedbackVector(
            JSFunction::feedback_vector(
                OptimizedCompilationInfo::closure(Self::compilation_info(this)).op_arrow().op_arrow(),
            ),
            isolate,
        );
        Compiler::LogFunctionCompilation(
            isolate,
            code_type,
            script,
            DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(OptimizedCompilationInfo::shared_info(
                Self::compilation_info(this),
            )),
            feedback_vector,
            abstract_code,
            OptimizedCompilationInfo::code_kind(Self::compilation_info(this)),
            time_taken_ms,
        );
    }

    pub unsafe fn trace_id(this: *const Self) -> usize {
        // Xor together the this pointer and the optimization id, to try to make the
        // id more unique on platforms where just the `this` pointer is likely to be
        // reused.
        (*this).trace_id_
    }
}

impl Compiler {
    pub unsafe fn InstallInterpreterTrampolineCopy(
        isolate: *mut Isolate,
        shared_info: DirectHandle_SharedFunctionInfo,
        log_tag: LogEventListener_CodeTag,
    ) {
        if !IsBytecodeArray(
            SharedFunctionInfo::GetTrustedData(
                shared_info.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            )
            .base,
        ) {
            return;
        }
        let bytecode_array = DirectHandle_BytecodeArray::new_Tagged_BytecodeArray(
            SharedFunctionInfo::GetBytecodeArray_Isolate(shared_info.op_arrow().op_arrow().op_arrow(), isolate),
            isolate,
        );
        let code = Builtins::CreateInterpreterEntryTrampolineForProfiling(isolate);
        let interpreter_data = Factory::NewInterpreterData(Isolate::factory(isolate), bytecode_array, code);
        if SharedFunctionInfo::HasBaselineCode(shared_info.op_arrow().op_arrow().op_arrow()) {
            Code::set_bytecode_or_interpreter_data(
                SharedFunctionInfo::baseline_code(shared_info.op_arrow().op_arrow().op_arrow(), kAcquireLoad)
                    .op_arrow(),
                Tagged_5761::new_InterpreterData(interpreter_data.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            // IsBytecodeArray
            SharedFunctionInfo::set_interpreter_data(
                shared_info.op_arrow().op_arrow().op_arrow(),
                isolate,
                interpreter_data.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
        let script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
            Cast_Script_HeapObject_Tagged(
                SharedFunctionInfo::script(shared_info.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let abstract_code = Cast_AbstractCode_Code_DirectHandle(code, SourceLocation::CurrentIfDebug());
        let mut info = Script_PositionInfo::new();
        Script::GetPositionInfo_DirectHandle_Script(
            script,
            SharedFunctionInfo::StartPosition(shared_info.op_arrow().op_arrow().op_arrow()),
            &raw mut info,
            script_offset_flag::kWithOffset,
        );
        let line_num: i32 = info.line.wrapping_add(1);
        let column_num: i32 = info.column.wrapping_add(1);
        let script_name = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
            if IsString(Script::name(script.op_arrow().op_arrow().op_arrow())) {
                Cast_String__Object_Tagged(
                    Script::name(script.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
            } else {
                Tagged_String_::new_ReadOnly_InternalizedString(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string())
            },
            isolate,
        );
        Logger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__f2958(
            Isolate::logger(isolate),
            log_tag,
            abstract_code,
            shared_info,
            DirectHandle_Name::new_String__DirectHandle_String_(script_name),
            line_num,
            column_num,
        );
    }
}

pub unsafe fn InstallUnoptimizedCode_Isolate(
    compilation_info: *mut UnoptimizedCompilationInfo,
    shared_info: DirectHandle_SharedFunctionInfo,
    isolate: *mut Isolate,
) {
    let feedback_metadata = DirectHandle_FeedbackMetadata::new_FeedbackMetadata(FeedbackMetadata::New_Isolate(
        isolate,
        UnoptimizedCompilationInfo::feedback_vector_spec(compilation_info),
    ));
    SharedFunctionInfo::set_feedback_metadata(
        shared_info.op_arrow().op_arrow().op_arrow(),
        feedback_metadata.op_deref(),
        kReleaseStore,
        UPDATE_WRITE_BARRIER,
    );
    SharedFunctionInfo::set_age(shared_info.op_arrow().op_arrow().op_arrow(), 0);
    SharedFunctionInfo::set_bytecode_array(
        shared_info.op_arrow().op_arrow().op_arrow(),
        UnoptimizedCompilationInfo::bytecode_array(compilation_info).op_deref(),
    );
}

pub unsafe fn InstallUnoptimizedCode_LocalIsolate(
    compilation_info: *mut UnoptimizedCompilationInfo,
    shared_info: DirectHandle_SharedFunctionInfo,
    isolate: *mut LocalIsolate,
) {
    let feedback_metadata = DirectHandle_FeedbackMetadata::new_FeedbackMetadata(FeedbackMetadata::New_LocalIsolate(
        isolate,
        UnoptimizedCompilationInfo::feedback_vector_spec(compilation_info),
    ));
    SharedFunctionInfo::set_feedback_metadata(
        shared_info.op_arrow().op_arrow().op_arrow(),
        feedback_metadata.op_deref(),
        kReleaseStore,
        UPDATE_WRITE_BARRIER,
    );
    SharedFunctionInfo::set_age(shared_info.op_arrow().op_arrow().op_arrow(), 0);
    SharedFunctionInfo::set_bytecode_array(
        shared_info.op_arrow().op_arrow().op_arrow(),
        UnoptimizedCompilationInfo::bytecode_array(compilation_info).op_deref(),
    );
}

pub unsafe fn EnsureInfosArrayOnScript_Isolate(
    script: DirectHandle_Script,
    parse_info: *mut ParseInfo,
    isolate: *mut Isolate,
) {
    let script_infos_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*Script::infos(script.op_arrow().op_arrow().op_arrow()).op_arrow()).base.base,
    ));
    if script_infos_len > 0 {
        return;
    }
    let infos = DirectHandle_WeakFixedArray::new_WeakFixedArray(FactoryBase_Factory::NewWeakFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ParseInfo::max_info_id(parse_info).wrapping_add(1) as u32,
        allocation_type::kOld,
    ));
    Script::set_infos(script.op_arrow().op_arrow().op_arrow(), infos.op_deref(), UPDATE_WRITE_BARRIER);
}

pub unsafe fn EnsureInfosArrayOnScript_LocalIsolate(
    script: DirectHandle_Script,
    parse_info: *mut ParseInfo,
    isolate: *mut LocalIsolate,
) {
    let script_infos_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*Script::infos(script.op_arrow().op_arrow().op_arrow()).op_arrow()).base.base,
    ));
    if script_infos_len > 0 {
        return;
    }
    let infos = DirectHandle_WeakFixedArray::new_WeakFixedArray(FactoryBase_LocalFactory::NewWeakFixedArray(
        LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
        ParseInfo::max_info_id(parse_info).wrapping_add(1) as u32,
        allocation_type::kOld,
    ));
    Script::set_infos(script.op_arrow().op_arrow().op_arrow(), infos.op_deref(), UPDATE_WRITE_BARRIER);
}

pub unsafe fn UpdateSharedFunctionFlagsAfterCompilation(literal: *mut FunctionLiteral) {
    let shared_info: Tagged_SharedFunctionInfo = FunctionLiteral::shared_function_info(literal).op_deref();
    SharedFunctionInfo::set_has_duplicate_parameters(
        shared_info.op_arrow(),
        FunctionLiteral::has_duplicate_parameters(literal),
    );
    SharedFunctionInfo::UpdateAndFinalizeExpectedNofPropertiesFromEstimate(shared_info.op_arrow(), literal);
    SharedFunctionInfo::SetScopeInfo(
        shared_info.op_arrow(),
        Scope::scope_info(FunctionLiteral::scope(literal) as *const Scope).op_deref(),
        UPDATE_WRITE_BARRIER,
    );
}

// Finalize a single compilation job. This function can return
// RETRY_ON_MAIN_THREAD if the job cannot be finalized off-thread, in which case
// it should be safe to call it again on the main thread with the same job.
pub unsafe fn FinalizeSingleUnoptimizedCompilationJob_Isolate(
    job: *mut UnoptimizedCompilationJob,
    mut shared_info: Handle_SharedFunctionInfo,
    mut isolate: *mut Isolate,
    finalize_unoptimized_compilation_data_list: *mut FinalizeUnoptimizedCompilationDataList,
) -> CompilationJob_Status {
    let compilation_info = UnoptimizedCompilationJob::compilation_info(job);
    let status = UnoptimizedCompilationJob::FinalizeJob(
        job,
        DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(shared_info),
        isolate,
    );
    if status as i32 == CompilationJob::SUCCEEDED as i32 {
        InstallUnoptimizedCode_Isolate(
            compilation_info,
            DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(shared_info),
            isolate,
        );
        let mut coverage_info = MaybeHandle_CoverageInfo::new();
        if UnoptimizedCompilationInfo::has_coverage_info(compilation_info) {
            let mutex_guard =
                MutexGuardIfOffThread_Isolate::new(Isolate::shared_function_info_access(isolate), isolate);
            if !SharedFunctionInfo::HasCoverageInfo(
                shared_info.op_arrow().op_arrow(),
                Isolate::GetMainThreadIsolateUnsafe(isolate),
            ) {
                coverage_info = MaybeHandle_CoverageInfo::new_CoverageInfo(UnoptimizedCompilationInfo::coverage_info(
                    compilation_info,
                ));
            }
        }
        FinalizeUnoptimizedCompilationDataList::emplace_back_Isolate_ptr_ref_4da4(
            finalize_unoptimized_compilation_data_list,
            &raw mut isolate,
            &raw mut shared_info,
            &raw mut coverage_info,
            &mut UnoptimizedCompilationJob::time_taken_to_execute(job),
            &mut UnoptimizedCompilationJob::time_taken_to_finalize(job),
        );
    }
    status
}

pub unsafe fn FinalizeSingleUnoptimizedCompilationJob_LocalIsolate(
    job: *mut UnoptimizedCompilationJob,
    mut shared_info: Handle_SharedFunctionInfo,
    mut isolate: *mut LocalIsolate,
    finalize_unoptimized_compilation_data_list: *mut FinalizeUnoptimizedCompilationDataList,
) -> CompilationJob_Status {
    let compilation_info = UnoptimizedCompilationJob::compilation_info(job);
    let status = UnoptimizedCompilationJob::FinalizeJob_LocalIsolate_ptr(
        job,
        DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(shared_info),
        isolate,
    );
    if status as i32 == CompilationJob::SUCCEEDED as i32 {
        InstallUnoptimizedCode_LocalIsolate(
            compilation_info,
            DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(shared_info),
            isolate,
        );
        let mut coverage_info = MaybeHandle_CoverageInfo::new();
        if UnoptimizedCompilationInfo::has_coverage_info(compilation_info) {
            let mut mutex_guard = rt::room!(MutexGuardIfOffThread_LocalIsolate);
            MutexGuardIfOffThread_LocalIsolate::ctor(
                &raw mut mutex_guard,
                LocalIsolate::shared_function_info_access(isolate),
                isolate,
            );
            let _mutex_guard = rt::guard(&raw mut mutex_guard);
            if !SharedFunctionInfo::HasCoverageInfo(
                shared_info.op_arrow().op_arrow(),
                LocalIsolate::GetMainThreadIsolateUnsafe(isolate),
            ) {
                coverage_info = MaybeHandle_CoverageInfo::new_CoverageInfo(UnoptimizedCompilationInfo::coverage_info(
                    compilation_info,
                ));
            }
        }
        FinalizeUnoptimizedCompilationDataList::emplace_back_dfbc(
            finalize_unoptimized_compilation_data_list,
            &raw mut isolate,
            &raw mut shared_info,
            &raw mut coverage_info,
            &mut UnoptimizedCompilationJob::time_taken_to_execute(job),
            &mut UnoptimizedCompilationJob::time_taken_to_finalize(job),
        );
    }
    status
}

pub unsafe fn ExecuteSingleUnoptimizedCompilationJob(
    parse_info: *mut ParseInfo,
    literal: *mut FunctionLiteral,
    script: Handle_Script,
    allocator: *mut AccountingAllocator,
    eager_inner_literals: *mut vector_FunctionLiteral_ptr,
    local_isolate: *mut LocalIsolate,
) -> unique_ptr_UnoptimizedCompilationJob {
    let mut job =
        Interpreter::NewCompilationJob(parse_info, literal, script, allocator, eager_inner_literals, local_isolate);
    let _job = rt::guard(&raw mut job);
    if UnoptimizedCompilationJob::ExecuteJob(job.op_arrow()) as i32 != CompilationJob::SUCCEEDED as i32 {
        // Compilation failed, return null.
        return unique_ptr_UnoptimizedCompilationJob::new_4508();
    }
    unique_ptr_UnoptimizedCompilationJob::new(&raw mut job)
}

pub unsafe fn IterativelyExecuteAndFinalizeUnoptimizedCompilationJobs_Isolate(
    mut isolate: *mut Isolate,
    script: Handle_Script,
    parse_info: *mut ParseInfo,
    allocator: *mut AccountingAllocator,
    is_compiled_scope: *mut IsCompiledScope,
    finalize_unoptimized_compilation_data_list: *mut FinalizeUnoptimizedCompilationDataList,
    jobs_to_retry_finalization_on_main_thread: *mut DeferredFinalizationJobDataList,
) -> bool {
    DeclarationScope::AllocateScopeInfos_Isolate(parse_info, DirectHandle_Script::new_Script(script), isolate);
    let mut functions_to_compile = vector_FunctionLiteral_ptr::new();
    let _functions_to_compile = rt::guard(&raw mut functions_to_compile);
    vector_FunctionLiteral_ptr::__Cr_push_back_FunctionLiteral_ptr_ref_e3148(
        &raw mut functions_to_compile,
        &mut ParseInfo::literal(parse_info),
    );
    let mut compilation_succeeded: bool = true;
    while !vector_FunctionLiteral_ptr::empty(&raw const functions_to_compile) {
        let literal = *vector_FunctionLiteral_ptr::back(&raw mut functions_to_compile);
        vector_FunctionLiteral_ptr::pop_back(&raw mut functions_to_compile);
        let mut shared_info = FunctionLiteral::shared_function_info(literal);
        // It's possible that compilation of an outer function overflowed the stack,
        // so a literal we'd like to compile won't have its SFI yet. Skip compiling
        // the inner function in that case.
        if shared_info.base.is_null() {
            continue;
        }
        if SharedFunctionInfo::is_compiled(shared_info.op_arrow().op_arrow()) {
            continue;
        }
        let mut job = ExecuteSingleUnoptimizedCompilationJob(
            parse_info,
            literal,
            script,
            allocator,
            &raw mut functions_to_compile,
            Isolate::AsLocalIsolate(isolate),
        );
        let _job = rt::guard(&raw mut job);
        if !job.to_bool() {
            // Compilation failed presumably because of stack overflow, make sure
            // the shared function info contains uncompiled data for the next
            // compilation attempts.
            if !SharedFunctionInfo::HasUncompiledData(
                shared_info.op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ) {
                SharedFunctionInfo::CreateAndSetUncompiledData_Isolate(isolate, literal);
            }
            compilation_succeeded = false;
            // Proceed finalizing other functions in case they don't have uncompiled
            // data.
            continue;
        }
        UpdateSharedFunctionFlagsAfterCompilation(literal);
        let finalization_status = FinalizeSingleUnoptimizedCompilationJob_Isolate(
            job.get(),
            shared_info,
            isolate,
            finalize_unoptimized_compilation_data_list,
        );
        match finalization_status {
            CompilationJob::SUCCEEDED => {
                if literal == ParseInfo::literal(parse_info) {
                    // Ensure that the top level function is retained.
                    IsCompiledScope::op_assign(
                        is_compiled_scope,
                        &mut SharedFunctionInfo::is_compiled_scope_Isolate(shared_info.op_arrow().op_arrow(), isolate),
                    );
                }
            }
            CompilationJob::FAILED => {
                compilation_succeeded = false;
                // Proceed finalizing other functions in case they don't have uncompiled
                // data.
            }
            CompilationJob::RETRY_ON_MAIN_THREAD => {
                // Clear the literal and ParseInfo to prevent further attempts to
                // access them.
                UnoptimizedCompilationInfo::ClearLiteral(UnoptimizedCompilationJob::compilation_info(job.op_arrow()));
                UnoptimizedCompilationJob::ClearParseInfo(job.op_arrow());
                DeferredFinalizationJobDataList::emplace_back_Isolate_ptr_ref_b8c6(
                    jobs_to_retry_finalization_on_main_thread,
                    &raw mut isolate,
                    &raw mut shared_info,
                    &raw mut job,
                );
            }
            _ => {}
        }
    }
    // Report any warnings generated during compilation.
    if PendingCompilationErrorHandler::has_pending_warnings(ParseInfo::pending_error_handler(parse_info)) {
        PendingCompilationErrorHandler::PrepareWarnings_Isolate(ParseInfo::pending_error_handler(parse_info), isolate);
    }
    compilation_succeeded
}

pub unsafe fn IterativelyExecuteAndFinalizeUnoptimizedCompilationJobs_LocalIsolate(
    mut isolate: *mut LocalIsolate,
    script: Handle_Script,
    parse_info: *mut ParseInfo,
    allocator: *mut AccountingAllocator,
    is_compiled_scope: *mut IsCompiledScope,
    finalize_unoptimized_compilation_data_list: *mut FinalizeUnoptimizedCompilationDataList,
    jobs_to_retry_finalization_on_main_thread: *mut DeferredFinalizationJobDataList,
) -> bool {
    DeclarationScope::AllocateScopeInfos_LocalIsolate(parse_info, DirectHandle_Script::new_Script(script), isolate);
    let mut functions_to_compile = vector_FunctionLiteral_ptr::new();
    let _functions_to_compile = rt::guard(&raw mut functions_to_compile);
    vector_FunctionLiteral_ptr::__Cr_push_back_FunctionLiteral_ptr_ref_e3148(
        &raw mut functions_to_compile,
        &mut ParseInfo::literal(parse_info),
    );
    let mut compilation_succeeded: bool = true;
    while !vector_FunctionLiteral_ptr::empty(&raw const functions_to_compile) {
        let literal = *vector_FunctionLiteral_ptr::back(&raw mut functions_to_compile);
        vector_FunctionLiteral_ptr::pop_back(&raw mut functions_to_compile);
        let mut shared_info = FunctionLiteral::shared_function_info(literal);
        // It's possible that compilation of an outer function overflowed the stack,
        // so a literal we'd like to compile won't have its SFI yet. Skip compiling
        // the inner function in that case.
        if shared_info.base.is_null() {
            continue;
        }
        if SharedFunctionInfo::is_compiled(shared_info.op_arrow().op_arrow()) {
            continue;
        }
        let mut job = ExecuteSingleUnoptimizedCompilationJob(
            parse_info,
            literal,
            script,
            allocator,
            &raw mut functions_to_compile,
            LocalIsolate::AsLocalIsolate(isolate),
        );
        let _job = rt::guard(&raw mut job);
        if !job.to_bool() {
            // Compilation failed presumably because of stack overflow, make sure
            // the shared function info contains uncompiled data for the next
            // compilation attempts.
            if !SharedFunctionInfo::HasUncompiledData(
                shared_info.op_arrow().op_arrow(),
                IsolateForSandbox::new_LocalIsolate(isolate),
            ) {
                SharedFunctionInfo::CreateAndSetUncompiledData_LocalIsolate(isolate, literal);
            }
            compilation_succeeded = false;
            // Proceed finalizing other functions in case they don't have uncompiled
            // data.
            continue;
        }
        UpdateSharedFunctionFlagsAfterCompilation(literal);
        let finalization_status = FinalizeSingleUnoptimizedCompilationJob_LocalIsolate(
            job.get(),
            shared_info,
            isolate,
            finalize_unoptimized_compilation_data_list,
        );
        match finalization_status {
            CompilationJob::SUCCEEDED => {
                if literal == ParseInfo::literal(parse_info) {
                    // Ensure that the top level function is retained.
                    IsCompiledScope::op_assign(
                        is_compiled_scope,
                        &mut SharedFunctionInfo::is_compiled_scope_LocalIsolate(
                            shared_info.op_arrow().op_arrow(),
                            isolate,
                        ),
                    );
                }
            }
            CompilationJob::FAILED => {
                compilation_succeeded = false;
                // Proceed finalizing other functions in case they don't have uncompiled
                // data.
            }
            CompilationJob::RETRY_ON_MAIN_THREAD => {
                // Clear the literal and ParseInfo to prevent further attempts to
                // access them.
                UnoptimizedCompilationInfo::ClearLiteral(UnoptimizedCompilationJob::compilation_info(job.op_arrow()));
                UnoptimizedCompilationJob::ClearParseInfo(job.op_arrow());
                DeferredFinalizationJobDataList::emplace_back_7f97(
                    jobs_to_retry_finalization_on_main_thread,
                    &raw mut isolate,
                    &raw mut shared_info,
                    &raw mut job,
                );
            }
            _ => {}
        }
    }
    // Report any warnings generated during compilation.
    if PendingCompilationErrorHandler::has_pending_warnings(ParseInfo::pending_error_handler(parse_info)) {
        PendingCompilationErrorHandler::PrepareWarnings_LocalIsolate(
            ParseInfo::pending_error_handler(parse_info),
            isolate,
        );
    }
    compilation_succeeded
}

pub unsafe fn FinalizeDeferredUnoptimizedCompilationJobs(
    isolate: *mut Isolate,
    script: DirectHandle_Script,
    deferred_jobs: *mut DeferredFinalizationJobDataList,
    pending_error_handler: *mut PendingCompilationErrorHandler,
    finalize_unoptimized_compilation_data_list: *mut FinalizeUnoptimizedCompilationDataList,
) -> bool {
    if DeferredFinalizationJobDataList::empty(deferred_jobs) {
        return true;
    }
    // Finalize the deferred compilation jobs.
    let range_1: *mut DeferredFinalizationJobDataList = deferred_jobs;
    for job in rt::each(
        DeferredFinalizationJobDataList::begin(range_1).__i_,
        DeferredFinalizationJobDataList::end(range_1).__i_,
    ) {
        let shared_info: Handle_SharedFunctionInfo = (*job).function_handle();
        if FinalizeSingleUnoptimizedCompilationJob_Isolate(
            (*job).job(),
            shared_info,
            isolate,
            finalize_unoptimized_compilation_data_list,
        ) as i32
            != CompilationJob::SUCCEEDED as i32
        {
            return false;
        }
    }
    // Report any warnings generated during deferred finalization.
    if PendingCompilationErrorHandler::has_pending_warnings(pending_error_handler) {
        PendingCompilationErrorHandler::PrepareWarnings_Isolate(pending_error_handler, isolate);
    }
    true
}

// A wrapper to access the optimized code cache slots on the feedback vector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizedOSRCodeCache {
    pub _empty: u8,
}

impl OptimizedOSRCodeCache {
    #[inline]
    pub unsafe fn Get(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        osr_offset: BytecodeOffset,
        code_kind: CodeKind,
    ) -> MaybeHandle_Code {
        rt::check!(IsOSR(osr_offset), V8_Fatal, c"IsOSR(osr_offset)");
        if !CodeKindIsStoredInOptimizedCodeCache(code_kind) {
            return MaybeHandle_Code::new();
        }
        if !JSFunction::has_feedback_vector(function.op_arrow().op_arrow().op_arrow()) {
            return MaybeHandle_Code::new();
        }
        let shared = JSFunction::shared(function.op_arrow().op_arrow().op_arrow());
        let mut code = Tagged_Code::new();
        let feedback_vector = JSFunction::feedback_vector(function.op_arrow().op_arrow().op_arrow());
        let bytecode = Handle_BytecodeArray::new_Tagged_BytecodeArray_Isolate_ptr(
            SharedFunctionInfo::GetBytecodeArray_Isolate(shared.op_arrow(), isolate),
            isolate,
        );
        let mut it = rt::room!(BytecodeArrayIterator);
        BytecodeArrayIterator::ctor(&raw mut it, bytecode, osr_offset.ToInt());
        let _it = rt::guard(&raw mut it);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(
            BytecodeArrayIterator::CurrentBytecodeIsValidOSREntry(&raw const it),
            V8_Fatal,
            c"it.CurrentBytecodeIsValidOSREntry()"
        );
        let mut maybe_code = FeedbackVector::GetOptimizedOsrCode(
            feedback_vector.op_arrow(),
            isolate,
            bytecode,
            BytecodeArrayIterator::GetSlotOperand(&raw const it, 2),
        );
        if maybe_code.base.base.base.base.base.has_value() {
            code = *optional_Tagged_Code::value(&raw mut maybe_code);
        }
        if code.base.is_null() || Code::kind(code.op_arrow()) < code_kind {
            return MaybeHandle_Code::new();
        }
        CompilerTracer::TraceOptimizedCodeCacheHit(isolate, function, osr_offset, code_kind);
        MaybeHandle_Code::new_Code(handle_Code(code, isolate))
    }

    #[inline]
    pub unsafe fn Insert(
        isolate: *mut Isolate,
        function: Tagged_JSFunction,
        osr_offset: BytecodeOffset,
        code: Tagged_Code,
        is_function_context_specializing: bool,
    ) {
        rt::check!(IsOSR(osr_offset), V8_Fatal, c"IsOSR(osr_offset)");
        let kind = Code::kind(code.op_arrow());
        if !CodeKindIsStoredInOptimizedCodeCache(kind) {
            return;
        }
        let feedback_vector = JSFunction::feedback_vector(function.op_arrow());
        let shared = JSFunction::shared(function.op_arrow());
        let bytecode = Handle_BytecodeArray::new_Tagged_BytecodeArray_Isolate_ptr(
            SharedFunctionInfo::GetBytecodeArray_Isolate(shared.op_arrow(), isolate),
            isolate,
        );
        let mut it = rt::room!(BytecodeArrayIterator);
        BytecodeArrayIterator::ctor(&raw mut it, bytecode, osr_offset.ToInt());
        let _it = rt::guard(&raw mut it);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(
            BytecodeArrayIterator::CurrentBytecodeIsValidOSREntry(&raw const it),
            V8_Fatal,
            c"it.CurrentBytecodeIsValidOSREntry()"
        );
        FeedbackVector::SetOptimizedOsrCode(
            feedback_vector.op_arrow(),
            isolate,
            BytecodeArrayIterator::GetSlotOperand(&raw const it, 2),
            code,
        );
    }
}

// Runs PrepareJob in the proper compilation scopes. Handles will be allocated
// in a persistent handle scope that is detached and handed off to the
// {compilation_info} after PrepareJob.
pub unsafe fn PrepareJobWithHandleScope(
    job: *mut OptimizedCompilationJob,
    isolate: *mut Isolate,
    compilation_info: *mut OptimizedCompilationInfo,
    mode: ConcurrencyMode,
) -> bool {
    let mut compilation = rt::room!(CompilationHandleScope);
    CompilationHandleScope::ctor(&raw mut compilation, isolate, compilation_info);
    let _compilation = rt::guard(&raw mut compilation);
    CompilerTracer::TracePrepareJob(isolate, compilation_info, mode);
    OptimizedCompilationInfo::ReopenAndCanonicalizeHandlesInNewScope(compilation_info, isolate);
    OptimizedCompilationJob::PrepareJob(job, isolate) as i32 == CompilationJob::SUCCEEDED as i32
}

pub unsafe fn CompileTurbofan_NotConcurrent(isolate: *mut Isolate, job: *mut TurbofanCompilationJob) -> bool {
    let compilation_info = TurbofanCompilationJob::compilation_info(job);
    let _timer = rt::scoped(TimerEventScope_TimerEventRecompileSynchronous::new(isolate));
    if !PrepareJobWithHandleScope(
        job as *mut OptimizedCompilationJob,
        isolate,
        compilation_info,
        concurrency_mode::kSynchronous,
    ) {
        CompilerTracer::TraceAbortedJob(
            isolate,
            compilation_info,
            OptimizedCompilationJob::prepare_in_ms(job as *const OptimizedCompilationJob),
            OptimizedCompilationJob::execute_in_ms(job as *const OptimizedCompilationJob),
            OptimizedCompilationJob::finalize_in_ms(job as *const OptimizedCompilationJob),
        );
        return false;
    }
    if OptimizedCompilationJob::ExecuteJob(
        job as *mut OptimizedCompilationJob,
        Counters::runtime_call_stats(Isolate::counters(isolate)),
        Isolate::main_thread_local_isolate(isolate),
    ) != 0
    {
        CompilerTracer::TraceAbortedJob(
            isolate,
            compilation_info,
            OptimizedCompilationJob::prepare_in_ms(job as *const OptimizedCompilationJob),
            OptimizedCompilationJob::execute_in_ms(job as *const OptimizedCompilationJob),
            OptimizedCompilationJob::finalize_in_ms(job as *const OptimizedCompilationJob),
        );
        return false;
    }
    if OptimizedCompilationJob::FinalizeJob(job as *mut OptimizedCompilationJob, isolate) as i32
        != CompilationJob::SUCCEEDED as i32
    {
        CompilerTracer::TraceAbortedJob(
            isolate,
            compilation_info,
            OptimizedCompilationJob::prepare_in_ms(job as *const OptimizedCompilationJob),
            OptimizedCompilationJob::execute_in_ms(job as *const OptimizedCompilationJob),
            OptimizedCompilationJob::finalize_in_ms(job as *const OptimizedCompilationJob),
        );
        return false;
    }
    // Success!
    TurbofanCompilationJob::RecordCompilationStats(job, concurrency_mode::kSynchronous, isolate);
    if !OptimizedCompilationInfo::discard_result_for_testing(compilation_info) {
        if OptimizedCompilationInfo::is_osr(TurbofanCompilationJob::compilation_info(job)) {
            OptimizedOSRCodeCache::Insert(
                isolate,
                OptimizedCompilationInfo::closure(compilation_info).op_deref(),
                OptimizedCompilationInfo::osr_offset(compilation_info),
                OptimizedCompilationInfo::code(compilation_info).op_deref(),
                OptimizedCompilationInfo::function_context_specializing(compilation_info),
            );
        } else {
            if !OptimizedCompilationInfo::function_context_specializing(compilation_info) {
                SharedFunctionInfo::set_function_context_independent_compiled(
                    OptimizedCompilationInfo::shared_info(compilation_info).op_arrow().op_arrow(),
                    true,
                );
            }
            JSFunction::UpdateOptimizedCode(
                OptimizedCompilationInfo::closure(compilation_info).op_arrow().op_arrow(),
                isolate,
                OptimizedCompilationInfo::code(compilation_info).op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
    }
    TurbofanCompilationJob::RecordFunctionCompilation(job, log_event_listener_code_tag::kFunction, isolate);
    true
}

pub unsafe fn CompileTurbofan_Concurrent(isolate: *mut Isolate, mut job: unique_ptr_TurbofanCompilationJob) -> bool {
    let _job = rt::guard(&raw mut job);
    let compilation_info = TurbofanCompilationJob::compilation_info(job.op_arrow());
    let function = DirectHandle_JSFunction::new_JSFunction(OptimizedCompilationInfo::closure(compilation_info));
    if !OptimizingCompileDispatcher::IsQueueAvailable(Isolate::optimizing_compile_dispatcher(isolate)) {
        if (*v8_flags.p()).trace_concurrent_recompilation.to_bool() {
            PrintF(c"  ** Compilation queue full, will retry optimizing ".as_ptr(), rt::va!());
            ShortPrint_1_usize__IO_FILE_ptr(function.op_deref().base.base, *stdout.p());
            PrintF(c" later.\n".as_ptr(), rt::va!());
        }
        return false;
    }
    if Heap::HighMemoryPressure(Isolate::heap(isolate)) {
        if (*v8_flags.p()).trace_concurrent_recompilation.to_bool() {
            PrintF(c"  ** High memory pressure, will retry optimizing ".as_ptr(), rt::va!());
            ShortPrint_1_usize__IO_FILE_ptr(function.op_deref().base.base, *stdout.p());
            PrintF(c" later.\n".as_ptr(), rt::va!());
        }
        return false;
    }
    let _timer = rt::scoped(TimerEventScope_TimerEventRecompileSynchronous::new(isolate));
    if !PrepareJobWithHandleScope(
        job.get() as *mut OptimizedCompilationJob,
        isolate,
        compilation_info,
        concurrency_mode::kConcurrent,
    ) {
        return false;
    }
    if !OptimizedCompilationInfo::discard_result_for_testing(compilation_info) {
        JSFunction::SetTieringInProgress(
            function.op_arrow().op_arrow().op_arrow(),
            isolate,
            true,
            OptimizedCompilationInfo::osr_offset(compilation_info),
        );
    }
    // The background recompile will own this job.
    if !OptimizingCompileDispatcher::TryQueueForOptimization(
        Isolate::optimizing_compile_dispatcher(isolate),
        &raw mut job,
    ) {
        JSFunction::SetTieringInProgress(
            function.op_arrow().op_arrow().op_arrow(),
            isolate,
            false,
            OptimizedCompilationInfo::osr_offset(compilation_info),
        );
        if (*v8_flags.p()).trace_concurrent_recompilation.to_bool() {
            PrintF(c"  ** Compilation queue full, will retry optimizing ".as_ptr(), rt::va!());
            ShortPrint_1_usize__IO_FILE_ptr(function.op_deref().base.base, *stdout.p());
            PrintF(c" later.\n".as_ptr(), rt::va!());
        }
        return false;
    }
    if (*v8_flags.p()).trace_concurrent_recompilation.to_bool() {
        PrintF(c"  ** Queued ".as_ptr(), rt::va!());
        ShortPrint_1_usize__IO_FILE_ptr(function.op_deref().base.base, *stdout.p());
        PrintF(c" for concurrent optimization.\n".as_ptr(), rt::va!());
    }
    true
}

pub type CompileResultBehavior = i32;
pub mod compile_result_behavior {
    pub const kDefault: i32 = 0;
    pub const kDiscardForTesting: i32 = 1;
}

pub unsafe fn ShouldOptimize(code_kind: CodeKind, shared: DirectHandle_SharedFunctionInfo) -> bool {
    match code_kind {
        code_kind::TURBOFAN_JS => {
            (*v8_flags.p()).turbofan.to_bool()
                && SharedFunctionInfo::PassesFilter(
                    shared.op_arrow().op_arrow().op_arrow(),
                    (*v8_flags.p()).turbo_filter.to_i8_ptr(),
                )
        }
        code_kind::MAGLEV => {
            IsMaglevEnabled()
                && SharedFunctionInfo::PassesFilter(
                    shared.op_arrow().op_arrow().op_arrow(),
                    (*v8_flags.p()).maglev_filter.to_i8_ptr(),
                )
        }
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn CompileTurbofan(
    isolate: *mut Isolate,
    function: Handle_JSFunction,
    shared: DirectHandle_SharedFunctionInfo,
    mode: ConcurrencyMode,
    osr_offset: BytecodeOffset,
    result_behavior: CompileResultBehavior,
) -> MaybeHandle_Code {
    let _state = rt::scoped(VMState_4::new(isolate));
    let _optimize_code_timer = rt::scoped(TimerEventScope_TimerEventOptimizeCode::new(isolate));
    let mut postpone = rt::room!(PostponeInterruptsScope);
    PostponeInterruptsScope::ctor(&raw mut postpone, isolate, StackGuard::ALL_INTERRUPTS);
    let _postpone = rt::guard(&raw mut postpone);
    let has_script: IsScriptAvailable =
        if IsScript_Tagged_HeapObject(SharedFunctionInfo::script(shared.op_arrow().op_arrow().op_arrow())) {
            is_script_available::kYes
        } else {
            is_script_available::kNo
        };
    let mut job = NewCompilationJob(isolate, function, has_script, osr_offset);
    let _job = rt::guard(&raw mut job);
    if result_behavior == compile_result_behavior::kDiscardForTesting {
        OptimizedCompilationInfo::set_discard_result_for_testing(TurbofanCompilationJob::compilation_info(
            job.op_arrow(),
        ));
    }
    if IsOSR(osr_offset) {
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kTurboFanOsrCompileStarted);
    }
    // Prepare the job and launch concurrent compilation, or compile now.
    if IsConcurrent(mode) {
        if CompileTurbofan_Concurrent(isolate, unique_ptr_TurbofanCompilationJob::new(&raw mut job)) {
            return MaybeHandle_Code::new();
        }
    } else if CompileTurbofan_NotConcurrent(isolate, job.get()) {
        return MaybeHandle_Code::new_Code(OptimizedCompilationInfo::code(TurbofanCompilationJob::compilation_info(
            job.op_arrow(),
        )));
    }
    if Isolate::has_exception(isolate) {
        Isolate::clear_exception(isolate);
    }
    MaybeHandle_Code::new()
}

// TODO(v8:7700): Record maglev compilations better.
pub unsafe fn RecordMaglevFunctionCompilation(
    isolate: *mut Isolate,
    function: DirectHandle_JSFunction,
    code: DirectHandle_AbstractCode,
) {
    let shared = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
        JSFunction::shared(function.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    let script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
        Cast_Script_HeapObject_Tagged(
            SharedFunctionInfo::script(shared.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let feedback_vector = DirectHandle_FeedbackVector::new_Tagged_FeedbackVector(
        JSFunction::feedback_vector(function.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    // Optimistic estimate.
    let time_taken_ms: f64 = 0.0;
    Compiler::LogFunctionCompilation(
        isolate,
        log_event_listener_code_tag::kFunction,
        script,
        shared,
        feedback_vector,
        code,
        AbstractCode::kind(code.op_arrow().op_arrow().op_arrow()),
        time_taken_ms,
    );
}

// A bailout on a property of the function itself repeats on every attempt.
// Recording it stops the tiering manager from picking Maglev again, so the
// function tiers up to Turbofan instead of recompiling Maglev forever.
pub unsafe fn MaybeMarkMaglevCompilationFailed(
    function: DirectHandle_JSFunction,
    osr_offset: BytecodeOffset,
    reason: BailoutReason,
) {
    // The bit lives on the SharedFunctionInfo, so an OSR-only bailout must not
    // disable Maglev for the regular entry point too.
    if IsOSR(osr_offset) {
        return;
    }
    match reason {
        bailout_reason::kMaglevGraphBuildingFailed => {
            SharedFunctionInfo::set_maglev_compilation_failed(
                JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
                true,
            );
        }
        _ => {}
    }
}

pub unsafe fn AbortMaglevCompilationJob(
    isolate: *mut Isolate,
    function: DirectHandle_JSFunction,
    osr_offset: BytecodeOffset,
    reason: BailoutReason,
) {
    CompilerTracer::TraceAbortedMaglevCompile(isolate, function, reason);
    MaybeMarkMaglevCompilationFailed(function, osr_offset, reason);
    JSFunction::SetTieringInProgress(function.op_arrow().op_arrow().op_arrow(), isolate, false, osr_offset);
    SharedFunctionInfo::set_cached_tiering_decision(
        JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        cached_tiering_decision::kDelayMaglev,
    );
}

pub unsafe fn CompileMaglev(
    isolate: *mut Isolate,
    function: Handle_JSFunction,
    mut mode: ConcurrencyMode,
    osr_offset: BytecodeOffset,
    result_behavior: CompileResultBehavior,
) -> MaybeHandle_Code {
    rt::check!(
        result_behavior == compile_result_behavior::kDefault,
        V8_Fatal,
        c"result_behavior == CompileResultBehavior::kDefault"
    );
    let mut postpone = rt::room!(PostponeInterruptsScope);
    PostponeInterruptsScope::ctor(&raw mut postpone, isolate, StackGuard::ALL_INTERRUPTS);
    let _postpone = rt::guard(&raw mut postpone);
    let is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
        JSFunction::shared(function.op_arrow().op_arrow()).op_arrow(),
        isolate,
    );
    if !is_compiled_scope.is_compiled() {
        return MaybeHandle_Code::new();
    }
    // Prepare the job.
    let mut job = MaglevCompilationJob::New(isolate, function, osr_offset);
    let _job = rt::guard(&raw mut job);
    if IsConcurrent(mode) && !MaglevConcurrentDispatcher::is_enabled(Isolate::maglev_concurrent_dispatcher(isolate)) {
        mode = concurrency_mode::kSynchronous;
    }
    CompilerTracer::TraceStartMaglevCompile(
        isolate,
        DirectHandle_JSFunction::new_JSFunction(function),
        MaglevCompilationJob::is_osr(job.op_arrow()),
        mode,
    );
    let status = OptimizedCompilationJob::PrepareJob(job.op_arrow() as *mut OptimizedCompilationJob, isolate);
    if status as i32 != CompilationJob::SUCCEEDED as i32 {
        return MaybeHandle_Code::new();
    }
    if IsSynchronous(mode) {
        let status = OptimizedCompilationJob::ExecuteJob(
            job.op_arrow() as *mut OptimizedCompilationJob,
            Counters::runtime_call_stats(Isolate::counters(isolate)),
            Isolate::main_thread_local_isolate(isolate),
        );
        if status as i32 == CompilationJob::FAILED as i32 {
            // Synchronous compilation never sets tiering_in_progress, so unlike
            // FinalizeMaglevCompilationJob this must not reset it.
            CompilerTracer::TraceAbortedMaglevCompile(
                isolate,
                DirectHandle_JSFunction::new_JSFunction(function),
                (*job.op_arrow()).bailout_reason_,
            );
            MaybeMarkMaglevCompilationFailed(
                DirectHandle_JSFunction::new_JSFunction(function),
                osr_offset,
                (*job.op_arrow()).bailout_reason_,
            );
            return MaybeHandle_Code::new();
        }
        let _cmp = CmpEQImpl_Status_Status(status, CompilationJob::SUCCEEDED);
        rt::check!(_cmp, V8_Fatal, c"status == CompilationJob::SUCCEEDED");
        Compiler::FinalizeMaglevCompilationJob(job.get(), isolate);
        return MaglevCompilationJob::code(job.op_arrow());
    }
    // Enqueue it.
    MaglevConcurrentDispatcher::EnqueueJob(Isolate::maglev_concurrent_dispatcher(isolate), &raw mut job);
    // Remember that the function is currently being processed.
    JSFunction::SetTieringInProgress(function.op_arrow().op_arrow(), isolate, true, osr_offset);
    JSFunction::SetInterruptBudget(
        function.op_arrow().op_arrow(),
        isolate,
        budget_modification::kRaise,
        optional_CodeKind::new_CodeKind_0(code_kind::MAGLEV),
    );
    MaybeHandle_Code::new()
}

pub unsafe fn GetOrCompileOptimized(
    isolate: *mut Isolate,
    function: DirectHandle_JSFunction,
    mode: ConcurrencyMode,
    code_kind: CodeKind,
    osr_offset: BytecodeOffset,
    result_behavior: CompileResultBehavior,
) -> MaybeHandle_Code {
    if IsOSR(osr_offset) {
        JSFunction::TraceOptimizationStatus(
            function.op_arrow().op_arrow().op_arrow(),
            c"^%s (osr %i)".as_ptr(),
            rt::va!(CodeKindToString(code_kind), osr_offset.ToInt()),
        );
    } else {
        JSFunction::TraceOptimizationStatus(
            function.op_arrow().op_arrow().op_arrow(),
            c"^%s".as_ptr(),
            rt::va!(CodeKindToString(code_kind)),
        );
    }
    let shared = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
        JSFunction::shared(function.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    // Reset the OSR urgency. If we enter a function OSR should not be triggered.
    // If we are in fact in a loop we should avoid triggering this compilation
    // request on every iteration and thereby skipping other interrupts.
    FeedbackVector::reset_osr_urgency(
        JSFunction::feedback_vector(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
    );
    // Clear the optimization marker on the function so that we don't try to
    // re-optimize.
    if !IsOSR(osr_offset) {
        JSFunction::ResetTieringRequests(function.op_arrow().op_arrow().op_arrow(), isolate);
        // Always reset the OSR urgency to ensure we reset it on function entry.
        let invocation_count = FeedbackVector::invocation_count_RelaxedLoadTag(
            JSFunction::feedback_vector(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
            kRelaxedLoad,
        );
        if !((*v8_flags.p()).allow_natives_syntax.to_bool()
            && ManualOptimizationTable::IsMarkedForManualOptimization(isolate, function.op_deref()))
            && invocation_count < (*v8_flags.p()).minimum_invocations_before_optimization.to_i32()
        {
            FeedbackVector::set_invocation_count(
                JSFunction::feedback_vector(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
                invocation_count.wrapping_add(1),
                kRelaxedStore,
            );
            return MaybeHandle_Code::new();
        }
    }
    if SharedFunctionInfo::optimization_disabled(shared.op_arrow().op_arrow().op_arrow(), code_kind::MAGLEV) {
        return MaybeHandle_Code::new();
    }
    // Do not optimize when debugger needs to hook into every call.
    if Debug::needs_check_on_function_call(Isolate::debug(isolate)) {
        return MaybeHandle_Code::new();
    }
    // Do not optimize if we need to be able to set break points.
    if SharedFunctionInfo::HasBreakInfo(shared.op_arrow().op_arrow().op_arrow(), isolate) {
        return MaybeHandle_Code::new();
    }
    // Do not optimize if optimization is disabled or function doesn't pass
    // turbo_filter.
    if !ShouldOptimize(code_kind, shared) {
        return MaybeHandle_Code::new();
    }
    if IsOSR(osr_offset) {
        let mut cached_code = Handle_Code::new();
        if OptimizedOSRCodeCache::Get(isolate, function, osr_offset, code_kind).ToHandle_Code(&raw mut cached_code) {
            return MaybeHandle_Code::new_Code(cached_code);
        }
        if IsOSR(osr_offset) {
            // One OSR job per function at a time.
            if JSFunction::osr_tiering_in_progress(function.op_arrow().op_arrow().op_arrow()) {
                return MaybeHandle_Code::new();
            }
        }
    }
    if code_kind == code_kind::TURBOFAN_JS {
        CompileTurbofan(
            isolate,
            indirect_handle_JSFunction_Isolate_ptr(function, isolate),
            shared,
            mode,
            osr_offset,
            result_behavior,
        )
    } else {
        CompileMaglev(
            isolate,
            indirect_handle_JSFunction_Isolate_ptr(function, isolate),
            mode,
            osr_offset,
            result_behavior,
        )
    }
}

// When --stress-concurrent-inlining is enabled, spawn concurrent jobs in
// addition to non-concurrent compiles to increase coverage in mjsunit tests
// (where most interesting compiles are non-concurrent). The result of the
// compilation is thrown out.
pub unsafe fn SpawnDuplicateConcurrentJobForStressTesting(
    isolate: *mut Isolate,
    function: DirectHandle_JSFunction,
    mode: ConcurrencyMode,
    code_kind: CodeKind,
) {
    // TODO(v8:7700): Support Maglev (--maglev-as-top-tier currently explicitly
    // disables --stress-concurrent-inlining).
    if code_kind == code_kind::MAGLEV {
        return;
    }
    if JSFunction::ActiveTierIsTurbofan(
        function.op_arrow().op_arrow().op_arrow(),
        IsolateForSandbox::new_Isolate(isolate),
    ) {
        return;
    }
    let result_behavior: CompileResultBehavior = if (*v8_flags.p()).stress_concurrent_inlining_attach_code.to_bool() {
        compile_result_behavior::kDefault
    } else {
        compile_result_behavior::kDiscardForTesting
    };
    let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_MaybeHandle_Code(&mut GetOrCompileOptimized(
        isolate,
        function,
        concurrency_mode::kConcurrent,
        code_kind,
        BytecodeOffset::None_(),
        result_behavior,
    ))];
}

pub unsafe fn FailAndClearException(isolate: *mut Isolate) -> bool {
    Isolate::clear_internal_exception(isolate);
    false
}

pub unsafe fn PrepareException_Isolate(isolate: *mut Isolate, parse_info: *mut ParseInfo) -> bool {
    if PendingCompilationErrorHandler::has_pending_error(ParseInfo::pending_error_handler(parse_info)) {
        PendingCompilationErrorHandler::PrepareErrors_Isolate(
            ParseInfo::pending_error_handler(parse_info),
            isolate,
            ParseInfo::ast_value_factory(parse_info),
        );
    }
    false
}

pub unsafe fn PrepareException_LocalIsolate(isolate: *mut LocalIsolate, parse_info: *mut ParseInfo) -> bool {
    if PendingCompilationErrorHandler::has_pending_error(ParseInfo::pending_error_handler(parse_info)) {
        PendingCompilationErrorHandler::PrepareErrors_LocalIsolate(
            ParseInfo::pending_error_handler(parse_info),
            isolate,
            ParseInfo::ast_value_factory(parse_info),
        );
    }
    false
}

pub unsafe fn FailWithPreparedException(
    isolate: *mut Isolate,
    script: Handle_Script,
    pending_error_handler: *const PendingCompilationErrorHandler,
    flag: Compiler_ClearExceptionFlag,
) -> bool {
    if flag as i32 == Compiler::CLEAR_EXCEPTION as i32 {
        return FailAndClearException(isolate);
    }
    if !Isolate::has_exception(isolate) {
        if PendingCompilationErrorHandler::has_pending_error(pending_error_handler) {
            PendingCompilationErrorHandler::ReportErrors(pending_error_handler, isolate, script);
        } else {
            Isolate::StackOverflow(isolate);
        }
    }
    false
}

pub unsafe fn FailWithException(
    isolate: *mut Isolate,
    script: Handle_Script,
    parse_info: *mut ParseInfo,
    flag: Compiler_ClearExceptionFlag,
) -> bool {
    PrepareException_Isolate(isolate, parse_info);
    FailWithPreparedException(isolate, script, ParseInfo::pending_error_handler(parse_info), flag)
}

pub unsafe fn FinalizeUnoptimizedCompilation(
    isolate: *mut Isolate,
    script: Handle_Script,
    flags: *const UnoptimizedCompileFlags,
    compile_state: *const UnoptimizedCompileState,
    finalize_unoptimized_compilation_data_list: *const FinalizeUnoptimizedCompilationDataList,
) {
    if PendingCompilationErrorHandler::has_pending_warnings(UnoptimizedCompileState::pending_error_handler_const(
        compile_state,
    )) {
        PendingCompilationErrorHandler::ReportWarnings(
            UnoptimizedCompileState::pending_error_handler_const(compile_state),
            isolate,
            script,
        );
    }
    let need_source_positions: bool = (*v8_flags.p()).stress_lazy_source_positions.to_bool()
        || (!(*flags).collect_source_positions() && Isolate::NeedsSourcePositions(isolate));
    for finalize_data in rt::each(
        FinalizeUnoptimizedCompilationDataList::begin(finalize_unoptimized_compilation_data_list).__i_,
        FinalizeUnoptimizedCompilationDataList::end_const(finalize_unoptimized_compilation_data_list).__i_,
    ) {
        let mut shared_info = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(
            FinalizeUnoptimizedCompilationData::function_handle(finalize_data),
        );
        // If the compilation was merged into a cached script, skip any newly
        // compiled SFI that was discarded in favor of an already-compiled cached
        // SFI, and otherwise resolve the surviving SFI from the script's SFI list.
        if SharedFunctionInfo::script(shared_info.op_arrow().op_arrow().op_arrow())
            .base
            .op_ne_1_usize(script.op_deref().base.base)
        {
            continue;
        }
        if (*flags).is_toplevel() {
            let mut heap_object = Tagged_HeapObject::new();
            if !TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                Script::infos(script.op_arrow().op_arrow()).op_arrow()
                    as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                SharedFunctionInfo::function_literal_id(shared_info.op_arrow().op_arrow().op_arrow(), kRelaxedLoad)
                    as u32,
            )
            .base
            .GetHeapObjectIfWeak(&raw mut heap_object)
            {
                continue;
            }
            shared_info = direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140(
                Cast_d483(heap_object, SourceLocation::CurrentIfDebug()),
                isolate,
            );
        }
        // It's unlikely, but possible, that the bytecode was flushed between being
        // allocated and now, so guard against that case, and against it being
        // flushed in the middle of this loop.
        let is_compiled_scope = IsCompiledScope::new_Tagged_SharedFunctionInfo(shared_info.op_deref(), isolate);
        if !is_compiled_scope.is_compiled() {
            continue;
        }
        if need_source_positions {
            SharedFunctionInfo::EnsureSourcePositionsAvailable(isolate, shared_info);
        }
        let mut log_tag: LogEventListener_CodeTag = 0;
        if SharedFunctionInfo::is_toplevel(shared_info.op_arrow().op_arrow().op_arrow()) {
            log_tag = if (*flags).is_eval() {
                log_event_listener_code_tag::kEval
            } else {
                log_event_listener_code_tag::kScript
            };
        } else {
            log_tag = log_event_listener_code_tag::kFunction;
        }
        log_tag = V8FileLogger::ToNativeByScript(log_tag, script.op_deref());
        if Isolate::interpreted_frames_native_stack(isolate)
            && Logger::is_listening_to_code_events(Isolate::logger(isolate))
        {
            Compiler::InstallInterpreterTrampolineCopy(isolate, shared_info, log_tag);
        }
        let mut coverage_info = DirectHandle_CoverageInfo::new();
        if FinalizeUnoptimizedCompilationData::coverage_info(finalize_data)
            .ToHandle_CoverageInfo(&raw mut coverage_info)
        {
            Debug::InstallCoverageInfo(Isolate::debug(isolate), shared_info, coverage_info);
        }
        LogUnoptimizedCompilation(
            isolate,
            shared_info,
            log_tag,
            FinalizeUnoptimizedCompilationData::time_taken_to_execute(finalize_data),
            FinalizeUnoptimizedCompilationData::time_taken_to_finalize(finalize_data),
        );
    }
}

pub unsafe fn StressLazy(isolate: *mut Isolate, script: Handle_Script) {
    if !(*v8_flags.p()).stress_lazy.to_bool() {
        return;
    }
    let _scope = rt::scoped(HandleScope::new(isolate));
    let infos =
        DirectHandle_WeakFixedArray::new_Tagged_WeakFixedArray(Script::infos(script.op_arrow().op_arrow()), isolate);
    let infos_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
        &raw const (*infos.op_arrow().op_arrow().op_arrow()).base.base,
    ));
    for i in 0..infos_len {
        let _loop_scope = rt::scoped(HandleScope::new(isolate));
        let maybe_obj = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
            infos.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            i,
        );
        let mut obj = Tagged_HeapObject::new();
        if maybe_obj.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut obj)
            && IsSharedFunctionInfo_Tagged_HeapObject(obj)
        {
            let shared = Handle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
                Cast_d483(obj, SourceLocation::CurrentIfDebug()),
                isolate,
            );
            if !SharedFunctionInfo::is_compiled(shared.op_arrow().op_arrow()) {
                let mut is_compiled_scope = IsCompiledScope::new_Tagged_SharedFunctionInfo(shared.op_deref(), isolate);
                Compiler::Compile_Handle_SharedFunctionInfo(
                    isolate,
                    shared,
                    Compiler::CLEAR_EXCEPTION,
                    &raw mut is_compiled_scope,
                    CreateSourcePositions::new(false),
                );
            }
        }
    }
}

pub unsafe fn FinalizeUnoptimizedScriptCompilation(
    isolate: *mut Isolate,
    script: Handle_Script,
    flags: *const UnoptimizedCompileFlags,
    compile_state: *const UnoptimizedCompileState,
    finalize_unoptimized_compilation_data_list: *const FinalizeUnoptimizedCompilationDataList,
) {
    FinalizeUnoptimizedCompilation(isolate, script, flags, compile_state, finalize_unoptimized_compilation_data_list);
    StressLazy(isolate, script);
    Script::set_compilation_state(script.op_arrow().op_arrow(), script_compilation_state::kCompiled);
}

pub unsafe fn CompileAllWithBaseline(
    isolate: *mut Isolate,
    finalize_unoptimized_compilation_data_list: *const FinalizeUnoptimizedCompilationDataList,
) {
    for finalize_data in rt::each(
        FinalizeUnoptimizedCompilationDataList::begin(finalize_unoptimized_compilation_data_list).__i_,
        FinalizeUnoptimizedCompilationDataList::end_const(finalize_unoptimized_compilation_data_list).__i_,
    ) {
        let shared_info = FinalizeUnoptimizedCompilationData::function_handle(finalize_data);
        let mut is_compiled_scope = IsCompiledScope::new_Tagged_SharedFunctionInfo(shared_info.op_deref(), isolate);
        if !is_compiled_scope.is_compiled() {
            continue;
        }
        if !CanCompileWithBaseline(isolate, shared_info.op_deref()) {
            continue;
        }
        Compiler::CompileSharedWithBaseline(
            isolate,
            shared_info,
            Compiler::CLEAR_EXCEPTION,
            &raw mut is_compiled_scope,
        );
    }
}

// Create shared function info for top level and shared function infos array for
// inner functions.
pub unsafe fn CreateTopLevelSharedFunctionInfo_Isolate(
    parse_info: *mut ParseInfo,
    script: DirectHandle_Script,
    isolate: *mut Isolate,
) -> Handle_SharedFunctionInfo {
    EnsureInfosArrayOnScript_Isolate(script, parse_info, isolate);
    FactoryBase_Factory::NewSharedFunctionInfoForLiteral(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ParseInfo::literal(parse_info),
        script,
        true,
    )
}

pub unsafe fn CreateTopLevelSharedFunctionInfo_LocalIsolate(
    parse_info: *mut ParseInfo,
    script: DirectHandle_Script,
    isolate: *mut LocalIsolate,
) -> Handle_SharedFunctionInfo {
    EnsureInfosArrayOnScript_LocalIsolate(script, parse_info, isolate);
    FactoryBase_LocalFactory::NewSharedFunctionInfoForLiteral(
        LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
        ParseInfo::literal(parse_info),
        script,
        true,
    )
}

pub unsafe fn GetOrCreateTopLevelSharedFunctionInfo(
    parse_info: *mut ParseInfo,
    script: DirectHandle_Script,
    isolate: *mut Isolate,
    is_compiled_scope: *mut IsCompiledScope,
) -> Handle_SharedFunctionInfo {
    EnsureInfosArrayOnScript_Isolate(script, parse_info, isolate);
    let maybe_shared = Script::FindSharedFunctionInfo_Isolate(script, isolate, ParseInfo::literal(parse_info));
    let mut shared = Handle_SharedFunctionInfo::new();
    if maybe_shared.ToHandle_SharedFunctionInfo(&raw mut shared) {
        IsCompiledScope::op_assign(
            is_compiled_scope,
            &mut SharedFunctionInfo::is_compiled_scope_Isolate(shared.op_arrow().op_arrow(), isolate),
        );
        return shared;
    }
    CreateTopLevelSharedFunctionInfo_Isolate(parse_info, script, isolate)
}

pub unsafe fn CompileToplevel(
    parse_info: *mut ParseInfo,
    script: Handle_Script,
    maybe_outer_scope_info: MaybeDirectHandle_ScopeInfo,
    isolate: *mut Isolate,
    is_compiled_scope: *mut IsCompiledScope,
) -> MaybeHandle_SharedFunctionInfo {
    let _top_level_timer = rt::scoped(TimerEventScope_TimerEventCompileCode::new(isolate));
    let mut postpone = rt::room!(PostponeInterruptsScope);
    PostponeInterruptsScope::ctor(&raw mut postpone, isolate, StackGuard::ALL_INTERRUPTS);
    let _postpone = rt::guard(&raw mut postpone);
    let _state = rt::scoped(VMState_3::new(isolate));
    if ParseInfo::literal(parse_info).is_null()
        && !ParseProgram_MaybeDirectHandle_ScopeInfo(
            parse_info,
            DirectHandle_Script::new_Script(script),
            maybe_outer_scope_info,
            isolate,
            ReportStatisticsMode::new(true),
        )
    {
        FailWithException(isolate, script, parse_info, Compiler::KEEP_EXCEPTION);
        return MaybeHandle_SharedFunctionInfo::new();
    }
    // Measure how long it takes to do the compilation; only take the
    // rest of the function into account to avoid overlap with the
    // parsing statistics.
    let rate: *mut NestedTimedHistogram = if (*ParseInfo::flags(parse_info)).is_eval() {
        Counters::compile_eval(Isolate::counters(isolate))
    } else {
        Counters::compile(Isolate::counters(isolate))
    };
    let mut timer = rt::room!(NestedTimedHistogramScope);
    NestedTimedHistogramScope::ctor(&raw mut timer, rate, std::ptr::null_mut::<Isolate>());
    let _timer = rt::guard(&raw mut timer);
    // Create the SharedFunctionInfo and add it to the script's list.
    let shared_info = GetOrCreateTopLevelSharedFunctionInfo(
        parse_info,
        DirectHandle_Script::new_Script(script),
        isolate,
        is_compiled_scope,
    );
    let mut finalize_unoptimized_compilation_data_list = FinalizeUnoptimizedCompilationDataList::new();
    let _finalize_unoptimized_compilation_data_list = rt::guard(&raw mut finalize_unoptimized_compilation_data_list);
    // Prepare and execute compilation of the outer-most function.
    if !IterativelyExecuteAndFinalizeUnoptimizedCompilationJobs_Isolate(
        isolate,
        script,
        parse_info,
        Isolate::allocator(isolate),
        is_compiled_scope,
        &raw mut finalize_unoptimized_compilation_data_list,
        std::ptr::null_mut::<DeferredFinalizationJobDataList>(),
    ) {
        FailWithException(isolate, script, parse_info, Compiler::KEEP_EXCEPTION);
        return MaybeHandle_SharedFunctionInfo::new();
    }
    // Character stream shouldn't be used again.
    ParseInfo::ResetCharacterStream(parse_info);
    FinalizeUnoptimizedScriptCompilation(
        isolate,
        script,
        ParseInfo::flags(parse_info),
        ParseInfo::state(parse_info),
        &raw const finalize_unoptimized_compilation_data_list,
    );
    if (*v8_flags.p()).always_sparkplug.to_bool() {
        CompileAllWithBaseline(isolate, &raw const finalize_unoptimized_compilation_data_list);
    }
    MaybeHandle_SharedFunctionInfo::new_SharedFunctionInfo(shared_info)
}

impl CompilationHandleScope {
    pub unsafe fn dtor(this: *mut Self) {
        OptimizedCompilationInfo::set_persistent_handles(
            (*this).info_,
            PersistentHandlesScope::Detach(&raw mut (*this).persistent_),
        );
        PersistentHandlesScope::dtor(&raw mut (*this).persistent_);
    }
}

impl FinalizeUnoptimizedCompilationData {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        function_handle: Handle_SharedFunctionInfo,
        coverage_info: MaybeHandle_CoverageInfo,
        time_taken_to_execute: TimeDelta,
        time_taken_to_finalize: TimeDelta,
    ) {
        (*this).time_taken_to_execute_ = time_taken_to_execute;
        (*this).time_taken_to_finalize_ = time_taken_to_finalize;
        (*this).function_handle_ =
            LocalHeap::NewPersistentHandle_SharedFunctionInfo_Handle(LocalIsolate::heap(isolate), function_handle);
        (*this).coverage_info_ =
            LocalHeap::NewPersistentMaybeHandle_CoverageInfo_MaybeHandle(LocalIsolate::heap(isolate), coverage_info);
    }
}

impl DeferredFinalizationJobData {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        function_handle: Handle_SharedFunctionInfo,
        mut job: unique_ptr_UnoptimizedCompilationJob,
    ) {
        let _job = rt::guard(&raw mut job);
        (*this).function_handle_ =
            LocalHeap::NewPersistentHandle_SharedFunctionInfo_Handle(LocalIsolate::heap(isolate), function_handle);
        (*this).job_ = unique_ptr_UnoptimizedCompilationJob::new(&raw mut job);
    }
}

impl BackgroundCompileTask {
    pub unsafe fn ctor_ScriptStreamingData_ptr(
        this: *mut Self,
        streamed_data: *mut ScriptStreamingData,
        isolate: *mut Isolate,
        type_: ScriptType,
        options: ScriptCompiler_CompileOptions,
        compilation_details: *mut ScriptCompiler_CompilationDetails,
        compile_hint_callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
        compile_hint_callback_data: *mut rt::c_void,
    ) {
        (*this).isolate_for_local_isolate_ = isolate;
        (*this).flags_ = UnoptimizedCompileFlags::ForToplevelCompile(
            isolate,
            true,
            construct_language_mode((*v8_flags.p()).use_strict.to_bool()),
            repl_mode::kNo,
            type_,
            (options as i32 & ScriptCompiler::kEagerCompile as i32) == 0 && (*v8_flags.p()).lazy_streaming.to_bool(),
        );
        (*this).compile_state_ = UnoptimizedCompileState::new();
        (*this).character_stream_ =
            unique_ptr_Utf16CharacterStream::new_9969(ScannerStream::For_ExternalSourceStreamBase_ptr(
                (*streamed_data).source_stream.get(),
                (*streamed_data).encoding,
            ));
        (*this).stack_size_ = (*v8_flags.p()).stack_size.to_i32();
        (*this).worker_thread_runtime_call_stats_ =
            Counters::worker_thread_runtime_call_stats(Isolate::counters(isolate));
        (*this).timer_ = Counters::compile_script_on_background(Isolate::counters(isolate));
        (*this).compilation_details_ = compilation_details;
        (*this).persistent_handles_ = unique_ptr_PersistentHandles::new_98e8();
        (*this).outer_function_sfi_ = MaybeHandle_SharedFunctionInfo::new();
        (*this).script_ = Handle_Script::new();
        (*this).is_compiled_scope_ = IsCompiledScope::new();
        (*this).finalize_unoptimized_compilation_data_ = FinalizeUnoptimizedCompilationDataList::new();
        (*this).jobs_to_retry_finalization_on_main_thread_ = DeferredFinalizationJobDataList::new();
        SmallVector_UseCounterFeature_8::ctor(&raw mut (*this).use_counts_);
        (*this).total_preparse_skipped_ = 0;
        (*this).debug_magic_comment_locations_ = Scanner_DebugMagicCommentLocations::new();
        (*this).input_shared_info_ = MaybeHandle_SharedFunctionInfo::new();
        (*this).start_position_ = 0;
        (*this).end_position_ = 0;
        (*this).function_literal_id_ = kFunctionLiteralIdTopLevel;
        (*this).compile_hint_callback_ = compile_hint_callback;
        (*this).compile_hint_callback_data_ = compile_hint_callback_data;
        if (options as i32 & ScriptCompiler::kProduceCompileHints as i32) != 0 {
            UnoptimizedCompileFlags::set_produce_compile_hints(&raw mut (*this).flags_, true);
        }
        if (options as i32 & ScriptCompiler::kConsumeCompileHints as i32) != 0 {}
        UnoptimizedCompileFlags::set_compile_hints_magic_enabled(
            &raw mut (*this).flags_,
            (*v8_flags.p()).compile_hints_magic.to_bool()
                || (options as i32 & ScriptCompiler::kFollowCompileHintsMagicComment as i32) != 0,
        );
        UnoptimizedCompileFlags::set_compile_hints_per_function_magic_enabled(
            &raw mut (*this).flags_,
            (*v8_flags.p()).compile_hints_magic.to_bool()
                || (options as i32 & ScriptCompiler::kFollowCompileHintsPerFunctionMagicComment as i32) != 0,
        );
    }

    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        shared_info: Handle_SharedFunctionInfo,
        mut character_stream: unique_ptr_Utf16CharacterStream,
        worker_thread_runtime_stats: *mut WorkerThreadRuntimeCallStats,
        timer: *mut TimedHistogram,
        max_stack_size: i32,
    ) {
        let _character_stream = rt::guard(&raw mut character_stream);
        (*this).isolate_for_local_isolate_ = isolate;
        (*this).flags_ = UnoptimizedCompileFlags::ForFunctionCompile(isolate, shared_info.op_deref());
        (*this).compile_state_ = UnoptimizedCompileState::new();
        (*this).character_stream_ = unique_ptr_Utf16CharacterStream::new(&raw mut character_stream);
        (*this).stack_size_ = max_stack_size;
        (*this).worker_thread_runtime_call_stats_ = worker_thread_runtime_stats;
        (*this).timer_ = timer;
        (*this).compilation_details_ = std::ptr::null_mut::<ScriptCompiler_CompilationDetails>();
        (*this).persistent_handles_ = unique_ptr_PersistentHandles::new_98e8();
        (*this).outer_function_sfi_ = MaybeHandle_SharedFunctionInfo::new();
        (*this).script_ = Handle_Script::new();
        (*this).is_compiled_scope_ = IsCompiledScope::new();
        (*this).finalize_unoptimized_compilation_data_ = FinalizeUnoptimizedCompilationDataList::new();
        (*this).jobs_to_retry_finalization_on_main_thread_ = DeferredFinalizationJobDataList::new();
        SmallVector_UseCounterFeature_8::ctor(&raw mut (*this).use_counts_);
        (*this).total_preparse_skipped_ = 0;
        (*this).debug_magic_comment_locations_ = Scanner_DebugMagicCommentLocations::new();
        (*this).input_shared_info_ = MaybeHandle_SharedFunctionInfo::new();
        (*this).start_position_ = SharedFunctionInfo::StartPosition(shared_info.op_arrow().op_arrow());
        (*this).end_position_ = SharedFunctionInfo::EndPosition(shared_info.op_arrow().op_arrow());
        (*this).function_literal_id_ =
            SharedFunctionInfo::function_literal_id(shared_info.op_arrow().op_arrow(), kRelaxedLoad);
        (*this).compile_hint_callback_ = None;
        (*this).compile_hint_callback_data_ = std::ptr::null_mut::<rt::c_void>();
        Utf16CharacterStream::Seek((*this).character_stream_.op_arrow(), (*this).start_position_ as usize);
        // Get the script out of the outer ParseInfo and turn it into a persistent
        // handle we can transfer to the background thread.
        unique_ptr_PersistentHandles::op_assign(
            &raw mut (*this).persistent_handles_,
            &mut rt::scoped(make_unique_c6ee(isolate)).0,
        );
        (*this).input_shared_info_ = MaybeHandle_SharedFunctionInfo::new_SharedFunctionInfo(
            PersistentHandles::NewHandle_SharedFunctionInfo((*this).persistent_handles_.op_arrow(), shared_info),
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        SmallVector_UseCounterFeature_8::dtor(&raw mut (*this).use_counts_);
        DeferredFinalizationJobDataList::dtor(&raw mut (*this).jobs_to_retry_finalization_on_main_thread_);
        FinalizeUnoptimizedCompilationDataList::dtor(&raw mut (*this).finalize_unoptimized_compilation_data_);
        unique_ptr_PersistentHandles::dtor(&raw mut (*this).persistent_handles_);
        unique_ptr_Utf16CharacterStream::dtor(&raw mut (*this).character_stream_);
        UnoptimizedCompileState::dtor(&raw mut (*this).compile_state_);
    }
}

pub unsafe fn SetScriptFieldsFromDetails(
    isolate: *mut Isolate,
    script: Tagged_Script,
    script_details: *const ScriptDetails,
    no_gc: *mut DisallowGarbageCollection,
) {
    let mut script_name = Handle_Object::new();
    if (*script_details).name_obj.ToHandle_Object(&raw mut script_name) {
        Script::set_name(script.op_arrow(), script_name.op_deref(), UPDATE_WRITE_BARRIER);
        Script::set_line_offset(script.op_arrow(), (*script_details).line_offset);
        Script::set_column_offset(script.op_arrow(), (*script_details).column_offset);
    }
    // The API can provide a source map URL, but a source map URL could also have
    // been inferred by the parser from a magic comment. The API source map URL
    // takes precedence (as long as it is a non-empty string).
    let mut source_map_url = Handle_Object::new();
    if (*script_details).source_map_url.ToHandle_Object(&raw mut source_map_url)
        && IsString(source_map_url.op_deref())
        && String_::length(
            Cast_String__Object_Tagged(source_map_url.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
        ) > 0
    {
        Script::set_source_mapping_url(script.op_arrow(), source_map_url.op_deref(), UPDATE_WRITE_BARRIER);
    }
    let mut host_defined_options = Handle_Object::new();
    if (*script_details).host_defined_options.ToHandle_Object(&raw mut host_defined_options) {
        // TODO(cbruni, chromium:1244145): Remove once migrated to the context.
        if IsFixedArray(host_defined_options.op_deref()) {
            Script::set_host_defined_options(
                script.op_arrow(),
                Cast_FixedArray_Object_Tagged(host_defined_options.op_deref(), SourceLocation::CurrentIfDebug()),
                UPDATE_WRITE_BARRIER,
            );
        }
    }
}

impl BackgroundCompileTask {
    pub unsafe fn is_streaming_compilation(this: *const Self) -> bool {
        (*this).function_literal_id_ == kFunctionLiteralIdTopLevel
    }

    pub unsafe fn Run(this: *mut Self) {
        rt::large!(isolate, LocalIsolate);
        LocalIsolate::ctor(
            isolate,
            (*this).isolate_for_local_isolate_,
            thread_kind::kBackground,
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _isolate = rt::guard(isolate);
        let _unparked_scope = rt::scoped(UnparkedScope::new_LocalIsolate_ptr(isolate));
        let mut handle_scope = rt::room!(LocalHandleScope);
        LocalHandleScope::ctor_LocalIsolate_ptr(&raw mut handle_scope, isolate);
        let _handle_scope = rt::guard(&raw mut handle_scope);
        rt::large!(reusable_state, ReusableUnoptimizedCompileState);
        ReusableUnoptimizedCompileState::ctor_LocalIsolate_ptr(reusable_state, isolate);
        let _reusable_state = rt::guard(reusable_state);
        Self::Run_LocalIsolate_ptr(this, isolate, reusable_state);
    }

    pub unsafe fn RunOnMainThread(this: *mut Self, isolate: *mut Isolate) {
        let mut handle_scope = rt::room!(LocalHandleScope);
        LocalHandleScope::ctor_LocalIsolate_ptr(&raw mut handle_scope, Isolate::main_thread_local_isolate(isolate));
        let _handle_scope = rt::guard(&raw mut handle_scope);
        rt::large!(reusable_state, ReusableUnoptimizedCompileState);
        ReusableUnoptimizedCompileState::ctor(reusable_state, isolate);
        let _reusable_state = rt::guard(reusable_state);
        Self::Run_LocalIsolate_ptr(this, Isolate::main_thread_local_isolate(isolate), reusable_state);
    }

    pub unsafe fn Run_LocalIsolate_ptr(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        reusable_state: *mut ReusableUnoptimizedCompileState,
    ) {
        let _timer = rt::scoped(TimedHistogramScope::new(
            (*this).timer_,
            std::ptr::null_mut::<Isolate>(),
            if !(*this).compilation_details_.is_null() {
                &raw mut (*(*this).compilation_details_).background_time_in_microseconds
            } else {
                std::ptr::null_mut::<isize>()
            },
        ));
        let mut script_type_timer = optional_TimedHistogramScope::new();
        let _script_type_timer = rt::guard(&raw mut script_type_timer);
        if (*this).flags_.is_toplevel() {
            optional_TimedHistogramScope::emplace_TimedHistogram_ptr_0(
                &raw mut script_type_timer,
                &mut if (*this).flags_.is_module() {
                    Counters::compile_script_on_background_module(Isolate::counters((*this).isolate_for_local_isolate_))
                } else {
                    Counters::compile_script_on_background_classic(Isolate::counters(
                        (*this).isolate_for_local_isolate_,
                    ))
                },
            );
        }
        let toplevel_script_compilation: bool = (*this).flags_.is_toplevel();
        rt::large!(info, ParseInfo);
        ParseInfo::ctor_LocalIsolate_ptr(
            info,
            isolate,
            (*this).flags_,
            &raw mut (*this).compile_state_,
            reusable_state,
            GetCurrentStackPosition().wrapping_sub((*this).stack_size_.wrapping_mul(KB) as usize),
        );
        let _info = rt::guard(info);
        ParseInfo::set_character_stream(info, unique_ptr_Utf16CharacterStream::new(&raw mut (*this).character_stream_));
        ParseInfo::SetCompileHintCallbackAndData(
            info,
            (*this).compile_hint_callback_,
            (*this).compile_hint_callback_data_,
        );
        if Self::is_streaming_compilation(this) {
            ParseInfo::set_is_streaming_compilation(info);
        }
        if toplevel_script_compilation {
            // We don't have the script source, origin, or details yet, so use default
            // values for them. These will be fixed up during the main-thread merge.
            let script = ParseInfo::CreateScript_LocalIsolate(
                info,
                isolate,
                DirectHandle_String_::new_InternalizedString(FactoryBase_LocalFactory::empty_string(
                    LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                )),
                MaybeDirectHandle_FixedArray::new_NullMaybeHandleType(kNullMaybeHandle),
                ScriptOriginOptions::new_bool(false, false, false, (*ParseInfo::flags(info)).is_module()),
                NOT_NATIVES_CODE,
            );
            (*this).script_ = LocalHeap::NewPersistentHandle_Script_Handle(LocalIsolate::heap(isolate), script);
        } else {
            LocalHeap::AttachPersistentHandles(
                LocalIsolate::heap(isolate),
                unique_ptr_PersistentHandles::new(&raw mut (*this).persistent_handles_),
            );
            let shared_info =
                DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo((*this).input_shared_info_.ToHandleChecked());
            (*this).script_ = LocalHeap::NewPersistentHandle_Script(
                LocalIsolate::heap(isolate),
                Cast_Script_HeapObject_Tagged(
                    SharedFunctionInfo::script(shared_info.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            ParseInfo::CheckFlagsForFunctionFromScript(info, (*this).script_.op_deref());
            {
                let mut access_guard = rt::room!(SharedStringAccessGuardIfNeeded);
                SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(&raw mut access_guard, isolate);
                let _access_guard = rt::guard(&raw mut access_guard);
                ParseInfo::set_function_name(
                    info,
                    AstValueFactory::GetString(
                        ParseInfo::ast_value_factory(info),
                        SharedFunctionInfo::Name(shared_info.op_arrow().op_arrow().op_arrow()),
                        &raw const access_guard,
                    ),
                );
            }
            // Get preparsed scope data from the function literal.
            if SharedFunctionInfo::HasUncompiledDataWithPreparseData(
                shared_info.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_LocalIsolate(isolate),
            ) {
                ParseInfo::set_consumed_preparse_data(
                    info,
                    ConsumedPreparseData::For_LocalIsolate_ptr(
                        isolate,
                        handle_PreparseData_Tagged_PreparseData_LocalIsolate_ptr_77(
                            UncompiledDataWithPreparseData::preparse_data(
                                SharedFunctionInfo::uncompiled_data_with_preparse_data(
                                    shared_info.op_arrow().op_arrow().op_arrow(),
                                    IsolateForSandbox::new_LocalIsolate(isolate),
                                )
                                .op_arrow(),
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
        rt::large!(parser, Parser);
        Parser::ctor(parser, isolate, info);
        let _parser = rt::guard(parser);
        if Self::flags(this).is_toplevel() {
            Parser::InitializeEmptyScopeChain(parser, info);
        } else {
            // TODO(leszeks): Consider keeping Scope zones alive between compile tasks
            // and passing the Scope for the FunctionLiteral through here directly
            // without copying/deserializing.
            let shared_info =
                DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo((*this).input_shared_info_.ToHandleChecked());
            let mut maybe_outer_scope_info = MaybeDirectHandle_ScopeInfo::new();
            if SharedFunctionInfo::HasOuterScopeInfo(shared_info.op_arrow().op_arrow().op_arrow()) {
                maybe_outer_scope_info = MaybeDirectHandle_ScopeInfo::new_ScopeInfo_DirectHandle_ScopeInfo(
                    direct_handle_ScopeInfo_LocalIsolate_ptr(
                        SharedFunctionInfo::GetOuterScopeInfo(shared_info.op_arrow().op_arrow().op_arrow()),
                        isolate,
                    ),
                );
            }
            Parser::DeserializeScopeChain_LocalIsolate(
                parser,
                isolate,
                info,
                maybe_outer_scope_info,
                scope_deserialization_mode::kIncludingVariables,
                DirectHandle_Script::new_Script((*this).script_),
            );
        }
        Parser::ParseOnBackground(
            parser,
            isolate,
            info,
            DirectHandle_Script::new_Script((*this).script_),
            (*this).start_position_,
            (*this).end_position_,
            (*this).function_literal_id_,
        );
        Parser::UpdateStatistics_DirectHandle_Script(
            parser,
            DirectHandle_Script::new_Script((*this).script_),
            &raw mut (*this).use_counts_,
            &raw mut (*this).total_preparse_skipped_,
        );
        if toplevel_script_compilation {
            (*this).debug_magic_comment_locations_ = *Parser::debug_magic_comment_locations(parser);
        }
        let mut maybe_result = MaybeHandle_SharedFunctionInfo::new();
        if !ParseInfo::literal(info).is_null() {
            if toplevel_script_compilation {
                CreateTopLevelSharedFunctionInfo_LocalIsolate(
                    info,
                    DirectHandle_Script::new_Script((*this).script_),
                    isolate,
                );
            } else {
                // Clone into a placeholder SFI for storing the results.
                FunctionLiteral::set_shared_function_info(
                    ParseInfo::literal(info),
                    FactoryBase_LocalFactory::CloneSharedFunctionInfo(
                        LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                        DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(
                            (*this).input_shared_info_.ToHandleChecked(),
                        ),
                    ),
                );
            }
            if IterativelyExecuteAndFinalizeUnoptimizedCompilationJobs_LocalIsolate(
                isolate,
                (*this).script_,
                info,
                ReusableUnoptimizedCompileState::allocator(reusable_state),
                &raw mut (*this).is_compiled_scope_,
                &raw mut (*this).finalize_unoptimized_compilation_data_,
                &raw mut (*this).jobs_to_retry_finalization_on_main_thread_,
            ) {
                maybe_result = MaybeHandle_SharedFunctionInfo::new_SharedFunctionInfo(
                    FunctionLiteral::shared_function_info(ParseInfo::literal(info)),
                );
            }
        }
        if maybe_result.base.is_null() {
            PrepareException_LocalIsolate(isolate, info);
        } else if FlagValues::enable_slow_asserts.to_bool() {
        }
        (*this).outer_function_sfi_ = LocalHeap::NewPersistentMaybeHandle_SharedFunctionInfo_MaybeHandle(
            LocalIsolate::heap(isolate),
            maybe_result,
        );
        unique_ptr_PersistentHandles::op_assign(
            &raw mut (*this).persistent_handles_,
            &mut rt::scoped(LocalHeap::DetachPersistentHandles(LocalIsolate::heap(isolate))).0,
        );
    }
}

// A class which traverses the constant pools of newly compiled
// SharedFunctionInfos and updates any pointers which need updating.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantPoolPointerForwarder {
    pub local_heap_: *mut LocalHeap,
    pub old_script_: DirectHandle_Script,
    pub bytecode_arrays_to_update_: vector_Handle_BytecodeArray,
    // Indicates whether we have any shared function info to forward.
    pub has_shared_function_info_to_forward_: bool,
    pub scope_infos_to_update_: unordered_map_i32_Handle_ScopeInfo,
}

impl rt::Destroy for ConstantPoolPointerForwarder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstantPoolPointerForwarder) { ConstantPoolPointerForwarder::dtor(this) }
}

impl ConstantPoolPointerForwarder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_i32_Handle_ScopeInfo::dtor(&raw mut (*this).scope_infos_to_update_);
        vector_Handle_BytecodeArray::dtor(&raw mut (*this).bytecode_arrays_to_update_);
    }

    #[inline]
    pub unsafe fn new(local_heap: *mut LocalHeap, old_script: DirectHandle_Script) -> Self {
        Self {
            local_heap_: local_heap,
            old_script_: old_script,
            bytecode_arrays_to_update_: vector_Handle_BytecodeArray::new(),
            has_shared_function_info_to_forward_: false,
            scope_infos_to_update_: unordered_map_i32_Handle_ScopeInfo::new(),
        }
    }

    #[inline]
    pub unsafe fn AddBytecodeArray(this: *mut Self, mut bytecode_array: Tagged_BytecodeArray) {
        rt::check!(
            IsBytecodeArray_Tagged_HeapObject(bytecode_array.base),
            V8_Fatal,
            c"IsBytecodeArray(bytecode_array)"
        );
        vector_Handle_BytecodeArray::emplace_back_f4af(
            &raw mut (*this).bytecode_arrays_to_update_,
            &raw mut bytecode_array,
            &raw mut (*this).local_heap_,
        );
    }

    #[inline]
    pub unsafe fn RecordScopeInfos_Tagged_MaybeObject(this: *mut Self, maybe_old_info: Tagged_MaybeObject) {
        Self::RecordScopeInfos(this, maybe_old_info.base.GetHeapObjectAssumeWeak());
    }

    // Record all scope infos relevant for a shared function info or scope info
    // (recorded for eval).
    #[inline]
    pub unsafe fn RecordScopeInfos(this: *mut Self, info: Tagged_HeapObject) {
        let mut scope_info = Tagged_ScopeInfo::new();
        if Is_SharedFunctionInfo_HeapObject(info) {
            // We can get an empty scope info here for a function that is racily
            // getting compiled, which is ok because we will revisit it during
            // foreground merging.
            scope_info = SharedFunctionInfo::TryGetScopeInfoForMerge(
                Cast_d483(info, SourceLocation::CurrentIfDebug()).op_arrow(),
            );
            if ScopeInfo::IsEmpty(scope_info.op_arrow()) {
                return;
            }
        } else {
            scope_info = Cast_ScopeInfo_HeapObject_Tagged(info, SourceLocation::CurrentIfDebug());
        }
        loop {
            let it = unordered_map_i32_Handle_ScopeInfo::find(
                &raw mut (*this).scope_infos_to_update_,
                &ScopeInfo::UniqueIdInScript(scope_info.op_arrow()),
            );
            if !op_eq___hash_map_iterator_ba50_ref(
                it,
                unordered_map_i32_Handle_ScopeInfo::end(&raw mut (*this).scope_infos_to_update_),
            ) {
                // Once we find an already recorded scope info, it need to match the one
                // on the chain.
                if (*it.op_arrow()).second.op_deref().base.base.op_ne_1_usize(scope_info.base.base) {
                    Print_1_usize(info.base);
                    Print_1_usize((*it.op_arrow()).second.op_deref().base.base);
                    Print_1_usize(scope_info.base.base);
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                return;
            }
            *unordered_map_i32_Handle_ScopeInfo::__Cr_op_index_i32_ref_f435e(
                &raw mut (*this).scope_infos_to_update_,
                &mut ScopeInfo::UniqueIdInScript(scope_info.op_arrow()),
            ) = handle_ScopeInfo_LocalHeap_ptr(scope_info, (*this).local_heap_);
            if !ScopeInfo::HasOuterScopeInfo(scope_info.op_arrow()) {
                break;
            }
            scope_info = ScopeInfo::OuterScopeInfo(scope_info.op_arrow());
        }
    }

    // Runs the update after the setup functions above specified the work to do.
    #[inline]
    pub unsafe fn IterateAndForwardPointers(this: *mut Self) {
        let mut begin_1 = vector_Handle_BytecodeArray::begin(&raw mut (*this).bytecode_arrays_to_update_);
        let end_1 = vector_Handle_BytecodeArray::end(&raw mut (*this).bytecode_arrays_to_update_);
        while !op_eq___wrap_iter_Handle_BytecodeArray_ptr_ref(begin_1, end_1) {
            let entry = DirectHandle_BytecodeArray::new_BytecodeArray(*begin_1.op_deref());
            LocalHeap::Safepoint((*this).local_heap_);
            Self::IterateConstantPool(this, BytecodeArray::constant_pool(entry.op_arrow().op_arrow().op_arrow()));
            __wrap_iter_Handle_BytecodeArray_ptr::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn set_has_shared_function_info_to_forward(this: *mut Self) {
        (*this).has_shared_function_info_to_forward_ = true;
    }

    #[inline]
    pub unsafe fn HasAnythingToForward(this: *const Self) -> bool {
        (*this).has_shared_function_info_to_forward_
            || !unordered_map_i32_Handle_ScopeInfo::empty(&raw const (*this).scope_infos_to_update_)
    }

    // Find an own scope info for the sfi based on the UniqueIdInScript that the
    // own scope info would have. This works even if the SFI doesn't yet have a
    // scope info attached by computing UniqueIdInScript from the SFI position.
    //
    // This should only directly be used for SFIs that already existed on the
    // script. Their outer scope info will already be correct.
    #[inline]
    pub unsafe fn InstallOwnScopeInfo(this: *mut Self, sfi: Tagged_SharedFunctionInfo) -> bool {
        let it = unordered_map_i32_Handle_ScopeInfo::find(
            &raw mut (*this).scope_infos_to_update_,
            &SharedFunctionInfo::UniqueIdInScript(sfi.op_arrow()),
        );
        if op_eq___hash_map_iterator_ba50_ref(
            it,
            unordered_map_i32_Handle_ScopeInfo::end(&raw mut (*this).scope_infos_to_update_),
        ) {
            return false;
        }
        SharedFunctionInfo::SetScopeInfo(sfi.op_arrow(), (*it.op_arrow()).second.op_deref(), UPDATE_WRITE_BARRIER);
        true
    }

    // Either replace the own scope info of the sfi, or the first outer scope info
    // that was recorded.
    //
    // This has to be used for all newly created SFIs since their outer scope info
    // also may need to be reattached.
    #[inline]
    pub unsafe fn UpdateScopeInfo(this: *mut Self, sfi: Tagged_SharedFunctionInfo) {
        if Self::InstallOwnScopeInfo(this, sfi) {
            return;
        }
        if !SharedFunctionInfo::HasOuterScopeInfo(sfi.op_arrow()) {
            return;
        }
        let mut parent: Tagged_ScopeInfo = if SharedFunctionInfo::HasScopeInfo(sfi.op_arrow()) {
            SharedFunctionInfo::scope_info(sfi.op_arrow())
        } else {
            Tagged_ScopeInfo::new()
        };
        let mut outer_info = SharedFunctionInfo::GetOuterScopeInfo(sfi.op_arrow());
        let mut it = unordered_map_i32_Handle_ScopeInfo::find(
            &raw mut (*this).scope_infos_to_update_,
            &ScopeInfo::UniqueIdInScript(outer_info.op_arrow()),
        );
        while op_eq___hash_map_iterator_ba50_ref(
            it,
            unordered_map_i32_Handle_ScopeInfo::end(&raw mut (*this).scope_infos_to_update_),
        ) {
            if !ScopeInfo::HasOuterScopeInfo(outer_info.op_arrow()) {
                return;
            }
            parent = outer_info;
            outer_info = ScopeInfo::OuterScopeInfo(outer_info.op_arrow());
            it = unordered_map_i32_Handle_ScopeInfo::find(
                &raw mut (*this).scope_infos_to_update_,
                &ScopeInfo::UniqueIdInScript(outer_info.op_arrow()),
            );
        }
        if outer_info.base.base.op_eq_1_usize((*it.op_arrow()).second.op_deref().base.base) {
            return;
        }
        Self::VerifyScopeInfo(this, outer_info, (*it.op_arrow()).second.op_deref());
        if parent.base.is_null() {
            SharedFunctionInfo::set_raw_outer_scope_info_or_feedback_metadata(
                sfi.op_arrow(),
                Tagged_487e::new_ScopeInfo((*it.op_arrow()).second.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            ScopeInfo::set_outer_scope_info(
                parent.op_arrow(),
                (*it.op_arrow()).second.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
    }

    #[inline]
    pub unsafe fn UpdateStandaloneScopeInfo(this: *mut Self, scope_info: Tagged_ScopeInfo) {
        if !ScopeInfo::HasOuterScopeInfo(scope_info.op_arrow()) {
            return;
        }
        let mut parent = scope_info;
        let mut outer_info = ScopeInfo::OuterScopeInfo(scope_info.op_arrow());
        let mut it = unordered_map_i32_Handle_ScopeInfo::find(
            &raw mut (*this).scope_infos_to_update_,
            &ScopeInfo::UniqueIdInScript(outer_info.op_arrow()),
        );
        while op_eq___hash_map_iterator_ba50_ref(
            it,
            unordered_map_i32_Handle_ScopeInfo::end(&raw mut (*this).scope_infos_to_update_),
        ) {
            if !ScopeInfo::HasOuterScopeInfo(outer_info.op_arrow()) {
                return;
            }
            parent = outer_info;
            outer_info = ScopeInfo::OuterScopeInfo(outer_info.op_arrow());
            it = unordered_map_i32_Handle_ScopeInfo::find(
                &raw mut (*this).scope_infos_to_update_,
                &ScopeInfo::UniqueIdInScript(outer_info.op_arrow()),
            );
        }
        if outer_info.base.base.op_eq_1_usize((*it.op_arrow()).second.op_deref().base.base) {
            return;
        }
        Self::VerifyScopeInfo(this, outer_info, (*it.op_arrow()).second.op_deref());
        ScopeInfo::set_outer_scope_info(parent.op_arrow(), (*it.op_arrow()).second.op_deref(), UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn VerifyScopeInfo(this: *mut Self, scope_info: Tagged_ScopeInfo, replacement: Tagged_ScopeInfo) {
        if ScopeInfo::scope_type(replacement.op_arrow()) == SCRIPT_SCOPE
            || ScopeInfo::scope_type(replacement.op_arrow()) == MODULE_SCOPE
        {
            rt::check!(
                ScopeInfo::scope_type(scope_info.op_arrow()) == SCRIPT_SCOPE
                    || ScopeInfo::scope_type(scope_info.op_arrow()) == MODULE_SCOPE,
                V8_Fatal,
                c"scope_info->scope_type() == SCRIPT_SCOPE || scope_info->scope_type() == MODULE_SCOPE"
            );
        } else {
            let _cmp = CmpEQImpl_i32_i32(
                ScopeInfo::EndPosition(replacement.op_arrow()),
                ScopeInfo::EndPosition(scope_info.op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"replacement->EndPosition() == scope_info->EndPosition()");
            let _cmp = CmpEQImpl_ScopeType_ScopeType(
                ScopeInfo::scope_type(replacement.op_arrow()),
                ScopeInfo::scope_type(scope_info.op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"replacement->scope_type() == scope_info->scope_type()");
            let _cmp = CmpEQImpl_i32_i32(
                ScopeInfo::ContextLength(replacement.op_arrow()),
                ScopeInfo::ContextLength(scope_info.op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"replacement->ContextLength() == scope_info->ContextLength()");
        }
    }

    #[inline]
    pub unsafe fn IterateConstantPoolEntry_FixedArray(this: *mut Self, constant_pool: Tagged_FixedArray, i: u32) {
        let obj = TaggedArrayBase_FixedArray_Object::get(
            constant_pool.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            i,
        );
        if IsSmi_Tagged_Object(obj) {
            return;
        }
        let heap_obj = Cast_HeapObject_Object_Tagged(obj, SourceLocation::CurrentIfDebug());
        if IsFixedArray_Tagged_HeapObject(heap_obj) {
            // Constant pools can have nested fixed arrays, but such relationships
            // are acyclic and never more than a few layers deep, so recursion is
            // fine here.
            Self::IterateConstantPoolNestedArray(
                this,
                Cast_FixedArray_HeapObject_Tagged(heap_obj, SourceLocation::CurrentIfDebug()),
            );
        } else if (*this).has_shared_function_info_to_forward_ && IsSharedFunctionInfo_Tagged_HeapObject(heap_obj) {
            Self::VisitSharedFunctionInfo_FixedArray(
                this,
                constant_pool,
                i,
                Cast_d483(heap_obj, SourceLocation::CurrentIfDebug()),
            );
        } else if !unordered_map_i32_Handle_ScopeInfo::empty(&raw const (*this).scope_infos_to_update_)
            && IsScopeInfo_Tagged_HeapObject(heap_obj)
        {
            Self::VisitScopeInfo_FixedArray(
                this,
                constant_pool,
                i,
                Cast_ScopeInfo_HeapObject_Tagged(heap_obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsObjectBoilerplateDescription_Tagged_HeapObject(heap_obj) {
            Self::VisitObjectBoilerplateDescription(this, Cast_4329(heap_obj, SourceLocation::CurrentIfDebug()));
        }
    }

    #[inline]
    pub unsafe fn IterateConstantPoolEntry_TrustedFixedArray(
        this: *mut Self,
        constant_pool: Tagged_TrustedFixedArray,
        i: u32,
    ) {
        let obj = TaggedArrayBase_bb52::get(constant_pool.op_arrow() as *const TaggedArrayBase_bb52, i);
        if IsSmi_Tagged_Object(obj) {
            return;
        }
        let heap_obj = Cast_HeapObject_Object_Tagged(obj, SourceLocation::CurrentIfDebug());
        if IsFixedArray_Tagged_HeapObject(heap_obj) {
            // Constant pools can have nested fixed arrays, but such relationships
            // are acyclic and never more than a few layers deep, so recursion is
            // fine here.
            Self::IterateConstantPoolNestedArray(
                this,
                Cast_FixedArray_HeapObject_Tagged(heap_obj, SourceLocation::CurrentIfDebug()),
            );
        } else if (*this).has_shared_function_info_to_forward_ && IsSharedFunctionInfo_Tagged_HeapObject(heap_obj) {
            Self::VisitSharedFunctionInfo_TrustedFixedArray(
                this,
                constant_pool,
                i,
                Cast_d483(heap_obj, SourceLocation::CurrentIfDebug()),
            );
        } else if !unordered_map_i32_Handle_ScopeInfo::empty(&raw const (*this).scope_infos_to_update_)
            && IsScopeInfo_Tagged_HeapObject(heap_obj)
        {
            Self::VisitScopeInfo_TrustedFixedArray(
                this,
                constant_pool,
                i,
                Cast_ScopeInfo_HeapObject_Tagged(heap_obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsObjectBoilerplateDescription_Tagged_HeapObject(heap_obj) {
            Self::VisitObjectBoilerplateDescription(this, Cast_4329(heap_obj, SourceLocation::CurrentIfDebug()));
        }
    }

    #[inline]
    pub unsafe fn VisitObjectBoilerplateDescription(this: *mut Self, boilerplate: Tagged_ObjectBoilerplateDescription) {
        let mut idx: i32 = 0;
        while idx < ObjectBoilerplateDescription::boilerplate_properties_count(boilerplate.op_arrow()) {
            'next: {
                // there is an SFI at entry "idx"
                let maybe_sfi = ObjectBoilerplateDescription::value(boilerplate.op_arrow(), idx);
                if IsUninitializedHole(maybe_sfi) {
                    break 'next;
                }
                let mut new_sfi = Tagged_SharedFunctionInfo::new();
                if TryCast_SharedFunctionInfo_Object_Tagged(maybe_sfi, &raw mut new_sfi) {
                    // The same SFI on the old script by function_literal_id
                    let maybe_old_sfi = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                        Script::infos((*this).old_script_.op_arrow().op_arrow().op_arrow()).op_arrow()
                            as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                        SharedFunctionInfo::function_literal_id(new_sfi.op_arrow(), kRelaxedLoad) as u32,
                    );
                    if maybe_old_sfi.base.IsWeak() {
                        ObjectBoilerplateDescription::set_value(
                            boilerplate.op_arrow(),
                            idx,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Cast_d483(
                                    maybe_old_sfi.base.GetHeapObjectAssumeWeak(),
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .base
                                .base,
                            ),
                        );
                    }
                }
            }
            idx = idx.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn VisitSharedFunctionInfo_FixedArray(
        this: *mut Self,
        constant_pool: Tagged_FixedArray,
        i: u32,
        sfi: Tagged_SharedFunctionInfo,
    ) {
        let maybe_old_sfi = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
            Script::infos((*this).old_script_.op_arrow().op_arrow().op_arrow()).op_arrow()
                as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            SharedFunctionInfo::function_literal_id(sfi.op_arrow(), kRelaxedLoad) as u32,
        );
        if maybe_old_sfi.base.IsWeak() {
            TaggedArrayBase_FixedArray_Object::set(
                constant_pool.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_d483(maybe_old_sfi.base.GetHeapObjectAssumeWeak(), SourceLocation::CurrentIfDebug()).base.base,
                ),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
    }

    #[inline]
    pub unsafe fn VisitSharedFunctionInfo_TrustedFixedArray(
        this: *mut Self,
        constant_pool: Tagged_TrustedFixedArray,
        i: u32,
        sfi: Tagged_SharedFunctionInfo,
    ) {
        let maybe_old_sfi = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
            Script::infos((*this).old_script_.op_arrow().op_arrow().op_arrow()).op_arrow()
                as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            SharedFunctionInfo::function_literal_id(sfi.op_arrow(), kRelaxedLoad) as u32,
        );
        if maybe_old_sfi.base.IsWeak() {
            TaggedArrayBase_bb52::set(
                constant_pool.op_arrow() as *mut TaggedArrayBase_bb52,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_d483(maybe_old_sfi.base.GetHeapObjectAssumeWeak(), SourceLocation::CurrentIfDebug()).base.base,
                ),
                TaggedArrayBase_bb52::kDefaultMode,
            );
        }
    }

    #[inline]
    pub unsafe fn VisitScopeInfo_FixedArray(
        this: *mut Self,
        constant_pool: Tagged_FixedArray,
        i: u32,
        scope_info: Tagged_ScopeInfo,
    ) {
        let mut it = unordered_map_i32_Handle_ScopeInfo::find(
            &raw mut (*this).scope_infos_to_update_,
            &ScopeInfo::UniqueIdInScript(scope_info.op_arrow()),
        );
        // Try to replace the scope info itself with an already existing version.
        if !op_eq___hash_map_iterator_ba50_ref(
            it,
            unordered_map_i32_Handle_ScopeInfo::end(&raw mut (*this).scope_infos_to_update_),
        ) {
            if scope_info.base.base.op_ne_1_usize((*it.op_arrow()).second.op_deref().base.base) {
                Self::VerifyScopeInfo(this, scope_info, (*it.op_arrow()).second.op_deref());
                TaggedArrayBase_FixedArray_Object::set(
                    constant_pool.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    i,
                    Tagged_Object::new_TaggedImpl_1_usize((*it.op_arrow()).second.op_deref().base.base),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
            }
        } else if ScopeInfo::HasOuterScopeInfo(scope_info.op_arrow()) {
            // If we didn't find a match, but we have an outer scope info, try to
            // replace the outer scope info with an already existing outer scope
            // info. We only need to look at the direct outer scope info since we'll
            // process all scope infos that are created by this compilation task.
            let outer = ScopeInfo::OuterScopeInfo(scope_info.op_arrow());
            it = unordered_map_i32_Handle_ScopeInfo::find(
                &raw mut (*this).scope_infos_to_update_,
                &ScopeInfo::UniqueIdInScript(outer.op_arrow()),
            );
            if !op_eq___hash_map_iterator_ba50_ref(
                it,
                unordered_map_i32_Handle_ScopeInfo::end(&raw mut (*this).scope_infos_to_update_),
            ) && outer.base.base.op_ne_1_usize((*it.op_arrow()).second.op_deref().base.base)
            {
                Self::VerifyScopeInfo(this, outer, (*it.op_arrow()).second.op_deref());
                ScopeInfo::set_outer_scope_info(
                    scope_info.op_arrow(),
                    (*it.op_arrow()).second.op_deref(),
                    UPDATE_WRITE_BARRIER,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn VisitScopeInfo_TrustedFixedArray(
        this: *mut Self,
        constant_pool: Tagged_TrustedFixedArray,
        i: u32,
        scope_info: Tagged_ScopeInfo,
    ) {
        let mut it = unordered_map_i32_Handle_ScopeInfo::find(
            &raw mut (*this).scope_infos_to_update_,
            &ScopeInfo::UniqueIdInScript(scope_info.op_arrow()),
        );
        // Try to replace the scope info itself with an already existing version.
        if !op_eq___hash_map_iterator_ba50_ref(
            it,
            unordered_map_i32_Handle_ScopeInfo::end(&raw mut (*this).scope_infos_to_update_),
        ) {
            if scope_info.base.base.op_ne_1_usize((*it.op_arrow()).second.op_deref().base.base) {
                Self::VerifyScopeInfo(this, scope_info, (*it.op_arrow()).second.op_deref());
                TaggedArrayBase_bb52::set(
                    constant_pool.op_arrow() as *mut TaggedArrayBase_bb52,
                    i,
                    Tagged_Object::new_TaggedImpl_1_usize((*it.op_arrow()).second.op_deref().base.base),
                    TaggedArrayBase_bb52::kDefaultMode,
                );
            }
        } else if ScopeInfo::HasOuterScopeInfo(scope_info.op_arrow()) {
            // If we didn't find a match, but we have an outer scope info, try to
            // replace the outer scope info with an already existing outer scope
            // info. We only need to look at the direct outer scope info since we'll
            // process all scope infos that are created by this compilation task.
            let outer = ScopeInfo::OuterScopeInfo(scope_info.op_arrow());
            it = unordered_map_i32_Handle_ScopeInfo::find(
                &raw mut (*this).scope_infos_to_update_,
                &ScopeInfo::UniqueIdInScript(outer.op_arrow()),
            );
            if !op_eq___hash_map_iterator_ba50_ref(
                it,
                unordered_map_i32_Handle_ScopeInfo::end(&raw mut (*this).scope_infos_to_update_),
            ) && outer.base.base.op_ne_1_usize((*it.op_arrow()).second.op_deref().base.base)
            {
                Self::VerifyScopeInfo(this, outer, (*it.op_arrow()).second.op_deref());
                ScopeInfo::set_outer_scope_info(
                    scope_info.op_arrow(),
                    (*it.op_arrow()).second.op_deref(),
                    UPDATE_WRITE_BARRIER,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn IterateConstantPool(this: *mut Self, constant_pool: Tagged_TrustedFixedArray) {
        let length = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
            &raw const (*constant_pool.op_arrow()).base.base,
        ));
        for i in 0..length {
            Self::IterateConstantPoolEntry_TrustedFixedArray(this, constant_pool, i);
        }
    }

    #[inline]
    pub unsafe fn IterateConstantPoolNestedArray(this: *mut Self, nested_array: Tagged_FixedArray) {
        let length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*nested_array.op_arrow()).base.base,
        ));
        for i in 0..length {
            Self::IterateConstantPoolEntry_FixedArray(this, nested_array, i);
        }
    }
}

impl BackgroundMergeTask {
    pub unsafe fn SetUpOnMainThread_Handle_String_(
        this: *mut Self,
        isolate: *mut Isolate,
        source_text: Handle_String_,
        script_details: *const ScriptDetails,
        language_mode: LanguageMode,
    ) {
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let lookup_result = CompilationCache::LookupScript(
            Isolate::compilation_cache(isolate),
            source_text,
            script_details,
            language_mode,
        );
        let mut script = DirectHandle_Script::new();
        if !CompilationCacheScriptLookupResult::script(&raw const lookup_result)
            .ToHandle_Script_DirectHandle_Script_ptr(&raw mut script)
        {
            (*this).state_ = Self::kDone;
            return;
        }
        if CompilationCacheScriptLookupResult::is_compiled_scope(&raw const lookup_result).is_compiled() {
            // There already exists a compiled top-level SFI, so the main thread will
            // discard the background serialization results and use the top-level SFI
            // from the cache, assuming the top-level SFI is still compiled by then.
            // Thus, there is no need to keep the Script pointer for background merging.
            // Do nothing in this case.
            (*this).state_ = Self::kDone;
        } else {
            // A background merge is required.
            Self::SetUpOnMainThread(this, isolate, script);
        }
    }
}

pub unsafe fn VerifyCodeMerge(mut isolate: *mut Isolate, script: DirectHandle_Script) {
    // Check that:
    //   * There aren't any duplicate scope info. Every scope/context should
    //     correspond to at most one scope info.
    //   * All published SFIs refer to the old script (i.e. we chose new vs old
    //     correctly, and updated new SFIs where needed).
    //   * All constant pool SFI entries point to an SFI referring to the old
    //     script (i.e. references were updated correctly).
    let mut scope_infos = unordered_map_i32_Tagged_ScopeInfo::new();
    let _scope_infos = rt::guard(&raw mut scope_infos);
    let verify_scope_info = VerifyCodeMerge_Lambda { scope_infos: &raw mut scope_infos, isolate: &raw mut isolate };
    let script_infos_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*Script::infos(script.op_arrow().op_arrow().op_arrow()).op_arrow()).base.base,
    ));
    for info_idx in 0..script_infos_len {
        let mut scope_info = Tagged_ScopeInfo::new();
        if !TaggedArrayBase_WeakFixedArray_MaybeObject::get(
            Script::infos(script.op_arrow().op_arrow().op_arrow()).op_arrow()
                as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            info_idx,
        )
        .base
        .IsWeak()
        {
            continue;
        }
        let info: Tagged_HeapObject = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
            Script::infos(script.op_arrow().op_arrow().op_arrow()).op_arrow()
                as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            info_idx,
        )
        .base
        .GetHeapObjectAssumeWeak();
        if Is_SharedFunctionInfo_HeapObject(info) {
            let sfi = Cast_d483(info, SourceLocation::CurrentIfDebug());
            let _cmp = CmpEQImpl_deaa(SharedFunctionInfo::script(sfi.op_arrow()), script.op_deref());
            rt::check!(_cmp, V8_Fatal, c"sfi->script() == *script");
            if SharedFunctionInfo::HasBytecodeArray(sfi.op_arrow()) {
                let bytecode = SharedFunctionInfo::GetBytecodeArray_Isolate(sfi.op_arrow(), isolate);
                let constant_pool = BytecodeArray::constant_pool(bytecode.op_arrow());
                let constant_pool_len = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                    &raw const (*constant_pool.op_arrow()).base.base,
                ));
                for constant_idx in 0..constant_pool_len {
                    let entry = TaggedArrayBase_bb52::get(
                        constant_pool.op_arrow() as *const TaggedArrayBase_bb52,
                        constant_idx,
                    );
                    if Is_SharedFunctionInfo_Object(entry) {
                        let inner_sfi = Cast_SharedFunctionInfo_Object_Tagged(entry, SourceLocation::CurrentIfDebug());
                        let id = SharedFunctionInfo::function_literal_id(inner_sfi.op_arrow(), kRelaxedLoad);
                        let _cmp = CmpEQImpl_62a1(
                            MakeWeak_SharedFunctionInfo(inner_sfi),
                            TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                                Script::infos(script.op_arrow().op_arrow().op_arrow()).op_arrow()
                                    as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                                id as u32,
                            ),
                        );
                        rt::check!(_cmp, V8_Fatal, c"MakeWeak(inner_sfi) == script->infos()->get(id)");
                        let _cmp = CmpEQImpl_deaa(SharedFunctionInfo::script(inner_sfi.op_arrow()), script.op_deref());
                        rt::check!(_cmp, V8_Fatal, c"inner_sfi->script() == *script");
                    } else if Is_ScopeInfo_Object(entry) {
                        VerifyCodeMerge_Lambda::call(
                            &raw const verify_scope_info,
                            Cast_ScopeInfo_Object_Tagged(entry, SourceLocation::CurrentIfDebug()),
                        );
                    }
                }
            }
            if SharedFunctionInfo::HasScopeInfo(sfi.op_arrow()) {
                scope_info = SharedFunctionInfo::scope_info(sfi.op_arrow());
            } else if SharedFunctionInfo::HasOuterScopeInfo(sfi.op_arrow()) {
                scope_info = SharedFunctionInfo::GetOuterScopeInfo(sfi.op_arrow());
            } else {
                continue;
            }
        } else {
            scope_info = Cast_ScopeInfo_HeapObject_Tagged(info, SourceLocation::CurrentIfDebug());
        }
        VerifyCodeMerge_Lambda::call(&raw const verify_scope_info, scope_info);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyCodeMerge_Lambda {
    pub scope_infos: *mut unordered_map_i32_Tagged_ScopeInfo,
    pub isolate: *mut *mut Isolate,
}

impl VerifyCodeMerge_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut scope_info: Tagged_ScopeInfo) {
        loop {
            let it = unordered_map_i32_Tagged_ScopeInfo::find(
                (*this).scope_infos,
                &ScopeInfo::UniqueIdInScript(scope_info.op_arrow()),
            );
            if !op_eq___hash_map_iterator_3599_ref(it, unordered_map_i32_Tagged_ScopeInfo::end((*this).scope_infos)) {
                if (*it.op_arrow()).second.base.base.op_ne_1_usize(scope_info.base.base) {
                    Isolate::PushParamsAndDie(
                        *(*this).isolate,
                        c"duplicate scope info unique id".as_ptr(),
                        (*it.op_arrow()).second.base.base.ptr() as *mut rt::c_void,
                        scope_info.base.base.ptr() as *mut rt::c_void,
                        std::ptr::null_mut::<rt::c_void>(),
                        std::ptr::null_mut::<rt::c_void>(),
                        std::ptr::null_mut::<rt::c_void>(),
                        std::ptr::null_mut::<rt::c_void>(),
                    );
                }
                break;
            }
            *unordered_map_i32_Tagged_ScopeInfo::op_index(
                (*this).scope_infos,
                &mut ScopeInfo::UniqueIdInScript(scope_info.op_arrow()),
            ) = scope_info;
            if !ScopeInfo::HasOuterScopeInfo(scope_info.op_arrow()) {
                break;
            }
            scope_info = ScopeInfo::OuterScopeInfo(scope_info.op_arrow());
        }
    }
}

impl BackgroundMergeTask {
    pub unsafe fn SetUpOnMainThread(this: *mut Self, isolate: *mut Isolate, cached_script: DirectHandle_Script) {
        if (*v8_flags.p()).verify_code_merge.to_bool() {
            VerifyCodeMerge(isolate, cached_script);
        }
        unique_ptr_PersistentHandles::op_assign(
            &raw mut (*this).persistent_handles_,
            &mut rt::scoped(make_unique_c6ee(isolate)).0,
        );
        (*this).state_ = Self::kPendingBackgroundWork;
        (*this).cached_script_ = MaybeHandle_Script::new_Script(PersistentHandles::NewHandle_Script(
            (*this).persistent_handles_.op_arrow(),
            cached_script.op_deref(),
        ));
    }
}

pub static force_gc_during_next_merge_for_testing_: rt::Global<bool> = rt::Global::new(false);

impl BackgroundMergeTask {
    pub unsafe fn ForceGCDuringNextMergeForTesting() { *force_gc_during_next_merge_for_testing_.p() = true; }

    pub unsafe fn BeginMergeInBackground(this: *mut Self, isolate: *mut LocalIsolate, new_script: DirectHandle_Script) {
        let local_heap = LocalIsolate::heap(isolate);
        LocalHeap::AttachPersistentHandles(
            local_heap,
            unique_ptr_PersistentHandles::new(&raw mut (*this).persistent_handles_),
        );
        let mut handle_scope = rt::room!(LocalHandleScope);
        LocalHandleScope::ctor(&raw mut handle_scope, local_heap);
        let _handle_scope = rt::guard(&raw mut handle_scope);
        let old_script = DirectHandle_Script::new_Script((*this).cached_script_.ToHandleChecked());
        let mut forwarder = ConstantPoolPointerForwarder::new(local_heap, old_script);
        let _forwarder = rt::guard(&raw mut forwarder);
        let maybe_old_toplevel_sfi = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
            Script::infos(old_script.op_arrow().op_arrow().op_arrow()).op_arrow()
                as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            kFunctionLiteralIdTopLevel as u32,
        );
        if maybe_old_toplevel_sfi.base.IsWeak() {
            let old_toplevel_sfi =
                Cast_d483(maybe_old_toplevel_sfi.base.GetHeapObjectAssumeWeak(), SourceLocation::CurrentIfDebug());
            (*this).toplevel_sfi_from_cached_script_ = MaybeHandle_SharedFunctionInfo::new_SharedFunctionInfo(
                LocalHeap::NewPersistentHandle_SharedFunctionInfo(local_heap, old_toplevel_sfi),
            );
        }
        // Iterate the SFI lists on both Scripts to set up the forwarding table and
        // follow-up worklists for the main thread.
        let old_script_infos_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*Script::infos(old_script.op_arrow().op_arrow().op_arrow()).op_arrow()).base.base,
        ));
        let new_script_infos_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*Script::infos(new_script.op_arrow().op_arrow().op_arrow()).op_arrow()).base.base,
        ));
        let _cmp = CmpEQImpl_u32_u32(old_script_infos_len, new_script_infos_len);
        rt::check!(_cmp, V8_Fatal, c"old_script_infos_len == new_script_infos_len");
        for i in 0..old_script_infos_len {
            let maybe_new_sfi = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                Script::infos(new_script.op_arrow().op_arrow().op_arrow()).op_arrow()
                    as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                i,
            );
            // Acquire-load: pairs with the release-store in
            // SharedFunctionInfo::SetScript so that a freshly-published SFI's field
            // initialisation is visible before we dereference it below.
            let maybe_old_info = TaggedArrayBase_WeakFixedArray_MaybeObject::get_AcquireLoadTag(
                Script::infos(old_script.op_arrow().op_arrow().op_arrow()).op_arrow()
                    as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                i,
                kAcquireLoad,
            );
            // We might have scope infos in the table if it's deserialized from a code
            // cache.
            if maybe_new_sfi.base.IsWeak()
                && Is_SharedFunctionInfo_HeapObject(maybe_new_sfi.base.GetHeapObjectAssumeWeak())
            {
                let new_sfi = Cast_d483(maybe_new_sfi.base.GetHeapObjectAssumeWeak(), SourceLocation::CurrentIfDebug());
                if maybe_old_info.base.IsWeak() {
                    ConstantPoolPointerForwarder::set_has_shared_function_info_to_forward(&raw mut forwarder);
                    // The old script and the new script both have SharedFunctionInfos for
                    // this function literal.
                    let old_sfi =
                        Cast_d483(maybe_old_info.base.GetHeapObjectAssumeWeak(), SourceLocation::CurrentIfDebug());
                    // Make sure to allocate a persistent handle to the old sfi whether or
                    // not it or the new sfi have bytecode -- this is necessary to keep the
                    // old sfi reference in the old script list alive, so that pointers to
                    // the new sfi are redirected to the old sfi.
                    let old_sfi_handle = LocalHeap::NewPersistentHandle_SharedFunctionInfo(local_heap, old_sfi);
                    if SharedFunctionInfo::HasBytecodeArray(old_sfi.op_arrow()) {
                        // Reset the old SFI's bytecode age so that it won't likely get
                        // flushed right away. This operation might be racing against
                        // concurrent modification by another thread, but such a race is not
                        // catastrophic.
                        SharedFunctionInfo::set_age(old_sfi.op_arrow(), 0);
                    } else if SharedFunctionInfo::HasBytecodeArray(new_sfi.op_arrow()) {
                        // Also push the old_sfi to make sure it stays alive / isn't replaced.
                        vector_NewCompiledDataForCachedSfi::push_back(
                            &raw mut (*this).new_compiled_data_for_cached_sfis_,
                            &mut BackgroundMergeTask_NewCompiledDataForCachedSfi {
                                cached_sfi: old_sfi_handle,
                                new_sfi: LocalHeap::NewPersistentHandle_SharedFunctionInfo(local_heap, new_sfi),
                            },
                        );
                        if SharedFunctionInfo::HasScopeInfo(old_sfi.op_arrow()) {
                            SharedFunctionInfo::SetScopeInfo(
                                new_sfi.op_arrow(),
                                SharedFunctionInfo::scope_info(old_sfi.op_arrow()),
                                UPDATE_WRITE_BARRIER,
                            );
                        } else {
                            let outer_info = SharedFunctionInfo::TryGetOuterScopeInfo(old_sfi.op_arrow());
                            if !ScopeInfo::IsEmpty(outer_info.op_arrow()) {
                                ScopeInfo::set_outer_scope_info(
                                    SharedFunctionInfo::scope_info(new_sfi.op_arrow()).op_arrow(),
                                    outer_info,
                                    UPDATE_WRITE_BARRIER,
                                );
                            }
                        }
                        ConstantPoolPointerForwarder::AddBytecodeArray(
                            &raw mut forwarder,
                            SharedFunctionInfo::GetBytecodeArray_LocalIsolate(new_sfi.op_arrow(), isolate),
                        );
                    }
                } else {
                    // The old script didn't have a SharedFunctionInfo for this function
                    // literal, so it can use the new SharedFunctionInfo.
                    SharedFunctionInfo::set_script(
                        new_sfi.op_arrow(),
                        old_script.op_deref().base,
                        kReleaseStore,
                        UPDATE_WRITE_BARRIER,
                    );
                    vector_Handle_SharedFunctionInfo::__Cr_push_back_Handle_SharedFunctionInfo_ref_cbae8(
                        &raw mut (*this).used_new_sfis_,
                        &mut LocalHeap::NewPersistentHandle_SharedFunctionInfo(local_heap, new_sfi),
                    );
                    if SharedFunctionInfo::HasBytecodeArray(new_sfi.op_arrow()) {
                        ConstantPoolPointerForwarder::AddBytecodeArray(
                            &raw mut forwarder,
                            SharedFunctionInfo::GetBytecodeArray_LocalIsolate(new_sfi.op_arrow(), isolate),
                        );
                    }
                }
            } else if maybe_new_sfi.base.IsWeak()
                && Is_ScopeInfo_HeapObject(maybe_new_sfi.base.GetHeapObjectAssumeWeak())
            {
                if !maybe_old_info.base.IsWeak() {
                    vector_Handle_ScopeInfo::push_back(
                        &raw mut (*this).used_new_scope_infos_,
                        &mut LocalHeap::NewPersistentHandle_ScopeInfo(
                            local_heap,
                            Cast_ScopeInfo_HeapObject_Tagged(
                                maybe_new_sfi.base.GetHeapObjectAssumeWeak(),
                                SourceLocation::CurrentIfDebug(),
                            ),
                        ),
                    );
                }
            }
            if maybe_old_info.base.IsWeak() {
                let mut sfi = Tagged_SharedFunctionInfo::new();
                if TryCast_5d64(maybe_old_info.base.GetHeapObjectAssumeWeak(), &raw mut sfi) {
                    if !SharedFunctionInfo::HasScopeInfo(sfi.op_arrow()) {
                        unordered_set_i32::__Cr_insert_i32_ref_d5794(
                            &raw mut (*this).sfis_without_scope_info_,
                            &mut (i as i32),
                        );
                    }
                }
                ConstantPoolPointerForwarder::RecordScopeInfos_Tagged_MaybeObject(&raw mut forwarder, maybe_old_info);
                // If the old script has a SFI, point to it from the new script to
                // indicate we've already seen it and we'll reuse it if necessary (if
                // newly compiled bytecode points to it).
                TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                    Script::infos(new_script.op_arrow().op_arrow().op_arrow()).op_arrow()
                        as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                    i,
                    maybe_old_info,
                    TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
                );
            }
        }
        // Since we are walking the script infos weak list both when figuring out
        // which SFIs to merge above, and actually merging them below, make sure that
        // a GC here which clears any dead weak refs or flushes any bytecode doesn't
        // break anything.
        if *force_gc_during_next_merge_for_testing_.p() {
            Heap::CollectAllAvailableGarbage(LocalHeap::AsHeap(local_heap), garbage_collection_reason::kTesting);
        }
        if ConstantPoolPointerForwarder::HasAnythingToForward(&raw const forwarder) {
            let mut begin_1 = vector_Handle_SharedFunctionInfo::begin(&raw mut (*this).used_new_sfis_);
            let end_1 = vector_Handle_SharedFunctionInfo::end(&raw mut (*this).used_new_sfis_);
            while !op_eq___wrap_iter_Handle_SharedFunctionInfo_ptr_ref(begin_1, end_1) {
                let new_sfi = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(*begin_1.op_deref());
                ConstantPoolPointerForwarder::UpdateScopeInfo(&raw mut forwarder, new_sfi.op_deref());
                __wrap_iter_Handle_SharedFunctionInfo_ptr::op_inc(&raw mut begin_1);
            }
            let mut begin_2 = vector_Handle_ScopeInfo::begin(&raw mut (*this).used_new_scope_infos_);
            let end_2 = vector_Handle_ScopeInfo::end(&raw mut (*this).used_new_scope_infos_);
            while !op_eq___wrap_iter_Handle_ScopeInfo_ptr_ref(begin_2, end_2) {
                let new_scope = DirectHandle_ScopeInfo::new_ScopeInfo(*begin_2.op_deref());
                ConstantPoolPointerForwarder::UpdateStandaloneScopeInfo(&raw mut forwarder, new_scope.op_deref());
                __wrap_iter_Handle_ScopeInfo_ptr::op_inc(&raw mut begin_2);
            }
            for new_compiled_data in rt::each(
                vector_NewCompiledDataForCachedSfi::begin(&raw mut (*this).new_compiled_data_for_cached_sfis_).__i_,
                vector_NewCompiledDataForCachedSfi::end(&raw mut (*this).new_compiled_data_for_cached_sfis_).__i_,
            ) {
                // It's possible that new_compiled_data.cached_sfi had
                // scope_info()->IsEmpty() while an inner function has scope info if the
                // cached_sfi was recreated when an outer function was recompiled. If so,
                // new_compiled_data.new_sfi does not have a reused scope info yet, and
                // we'll have found it when we visited the inner function. Try to pick it
                // up here.
                ConstantPoolPointerForwarder::InstallOwnScopeInfo(
                    &raw mut forwarder,
                    (*new_compiled_data).new_sfi.op_deref(),
                );
            }
            ConstantPoolPointerForwarder::IterateAndForwardPointers(&raw mut forwarder);
        }
        unique_ptr_PersistentHandles::op_assign(
            &raw mut (*this).persistent_handles_,
            &mut rt::scoped(LocalHeap::DetachPersistentHandles(local_heap)).0,
        );
        (*this).state_ = Self::kPendingForegroundWork;
    }

    pub unsafe fn CompleteMergeInForeground(
        this: *mut Self,
        isolate: *mut Isolate,
        new_script: DirectHandle_Script,
    ) -> Handle_SharedFunctionInfo {
        let mut handle_scope = HandleScope::new(isolate);
        let _handle_scope = rt::guard(&raw mut handle_scope);
        let old_script = DirectHandle_Script::new_Script((*this).cached_script_.ToHandleChecked());
        let mut forwarder = ConstantPoolPointerForwarder::new(Isolate::main_thread_local_heap(isolate), old_script);
        let _forwarder = rt::guard(&raw mut forwarder);
        // Find infos that didn't exist during the background work, but do now. This
        // means a re-merge is necessary. Potential references to the new script's SFI
        // need to be updated to point to the cached script's SFI instead. The cached
        // script's SFI's outer scope infos need to be used by the new script's outer
        // SFIs.
        let old_script_infos_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*Script::infos(old_script.op_arrow().op_arrow().op_arrow()).op_arrow()).base.base,
        ));
        for i in 0..old_script_infos_len {
            let maybe_old_info = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                Script::infos(old_script.op_arrow().op_arrow().op_arrow()).op_arrow()
                    as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                i,
            );
            let maybe_new_info = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                Script::infos(new_script.op_arrow().op_arrow().op_arrow()).op_arrow()
                    as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                i,
            );
            if maybe_old_info.base.IsWeak() {
                if maybe_new_info.base.op_ne_0_usize(maybe_old_info.base)
                    && Is_SharedFunctionInfo_HeapObject(maybe_old_info.base.GetHeapObjectAssumeWeak())
                {
                    ConstantPoolPointerForwarder::set_has_shared_function_info_to_forward(&raw mut forwarder);
                }
                ConstantPoolPointerForwarder::RecordScopeInfos_Tagged_MaybeObject(&raw mut forwarder, maybe_old_info);
            }
        }
        // If we found anything in the pass before, update the new data that we'll
        // merge in before actually merging it in.
        if ConstantPoolPointerForwarder::HasAnythingToForward(&raw const forwarder) {
            let mut begin_1 = vector_Handle_SharedFunctionInfo::begin(&raw mut (*this).used_new_sfis_);
            let end_1 = vector_Handle_SharedFunctionInfo::end(&raw mut (*this).used_new_sfis_);
            while !op_eq___wrap_iter_Handle_SharedFunctionInfo_ptr_ref(begin_1, end_1) {
                let new_sfi = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(*begin_1.op_deref());
                ConstantPoolPointerForwarder::UpdateScopeInfo(&raw mut forwarder, new_sfi.op_deref());
                if SharedFunctionInfo::HasBytecodeArray(new_sfi.op_arrow().op_arrow().op_arrow()) {
                    ConstantPoolPointerForwarder::AddBytecodeArray(
                        &raw mut forwarder,
                        SharedFunctionInfo::GetBytecodeArray_Isolate(new_sfi.op_arrow().op_arrow().op_arrow(), isolate),
                    );
                }
                __wrap_iter_Handle_SharedFunctionInfo_ptr::op_inc(&raw mut begin_1);
            }
            let mut begin_2 = vector_Handle_ScopeInfo::begin(&raw mut (*this).used_new_scope_infos_);
            let end_2 = vector_Handle_ScopeInfo::end(&raw mut (*this).used_new_scope_infos_);
            while !op_eq___wrap_iter_Handle_ScopeInfo_ptr_ref(begin_2, end_2) {
                let new_scope = DirectHandle_ScopeInfo::new_ScopeInfo(*begin_2.op_deref());
                ConstantPoolPointerForwarder::UpdateStandaloneScopeInfo(&raw mut forwarder, new_scope.op_deref());
                __wrap_iter_Handle_ScopeInfo_ptr::op_inc(&raw mut begin_2);
            }
            for new_compiled_data in rt::each(
                vector_NewCompiledDataForCachedSfi::begin(&raw mut (*this).new_compiled_data_for_cached_sfis_).__i_,
                vector_NewCompiledDataForCachedSfi::end(&raw mut (*this).new_compiled_data_for_cached_sfis_).__i_,
            ) {
                // Unconditionally track the new_compiled_data for updating, even if we
                // might not use it because old_sfi is already compiled. It's possible
                // that the old_sfi bytecode is dropped before we decide whether to
                // actually copy it.
                let sfi: Tagged_SharedFunctionInfo = (*new_compiled_data).new_sfi.op_deref();
                ConstantPoolPointerForwarder::UpdateScopeInfo(&raw mut forwarder, sfi);
                if SharedFunctionInfo::HasBytecodeArray((*new_compiled_data).new_sfi.op_arrow().op_arrow()) {
                    ConstantPoolPointerForwarder::AddBytecodeArray(
                        &raw mut forwarder,
                        SharedFunctionInfo::GetBytecodeArray_Isolate(
                            (*new_compiled_data).new_sfi.op_arrow().op_arrow(),
                            isolate,
                        ),
                    );
                }
            }
            ConstantPoolPointerForwarder::IterateAndForwardPointers(&raw mut forwarder);
        }
        let mut compiled_data_it =
            vector_NewCompiledDataForCachedSfi::rbegin(&raw mut (*this).new_compiled_data_for_cached_sfis_);
        // Release the compiled data backwards to make sure that subtrees are always
        // consistent. Infos in the table are ordered by nesting, so this ensures that
        // e.g. by the time we release bytecode, its scope infos and sfis are already
        // in the table as well.
        // This is important because other background merge tasks as well as
        // concurrently running optimizing compile jobs might be looking at what we
        // release here.
        for index in 0..old_script_infos_len {
            let i: u32 = old_script_infos_len.wrapping_sub(1).wrapping_sub(index);
            let maybe_old_info = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                Script::infos(old_script.op_arrow().op_arrow().op_arrow()).op_arrow()
                    as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                i,
            );
            let maybe_new_info = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                Script::infos(new_script.op_arrow().op_arrow().op_arrow()).op_arrow()
                    as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                i,
            );
            if maybe_new_info.base.op_eq_0_usize(maybe_old_info.base) {
                let a_2 = vector_NewCompiledDataForCachedSfi::rend(&raw mut (*this).new_compiled_data_for_cached_sfis_);
                if op_ne_11bb(compiled_data_it, a_2)
                    && SharedFunctionInfo::function_literal_id(
                        (*compiled_data_it.op_arrow()).cached_sfi.op_arrow().op_arrow(),
                        kRelaxedLoad,
                    ) >= i as i32
                {
                    let _cmp = CmpEQImpl_i32_u32(
                        SharedFunctionInfo::function_literal_id(
                            (*compiled_data_it.op_arrow()).cached_sfi.op_arrow().op_arrow(),
                            kRelaxedLoad,
                        ),
                        i,
                    );
                    rt::check!(_cmp, V8_Fatal, c"compiled_data_it->cached_sfi->function_literal_id(kRelaxedLoad) == i");
                    let sfi: Tagged_SharedFunctionInfo = (*compiled_data_it.op_arrow()).cached_sfi.op_deref();
                    if !SharedFunctionInfo::is_compiled(sfi.op_arrow())
                        && SharedFunctionInfo::is_compiled((*compiled_data_it.op_arrow()).new_sfi.op_arrow().op_arrow())
                    {
                        // The goal here is to copy every field except script from
                        // new_sfi to cached_sfi. The safest way to do so (including a DCHECK
                        // that no fields were skipped) is to first copy the script from
                        // cached_sfi to new_sfi, and then copy every field using CopyFrom.
                        SharedFunctionInfo::set_script(
                            (*compiled_data_it.op_arrow()).new_sfi.op_arrow().op_arrow(),
                            SharedFunctionInfo::script_AcquireLoadTag(sfi.op_arrow(), kAcquireLoad),
                            kReleaseStore,
                            UPDATE_WRITE_BARRIER,
                        );
                        SharedFunctionInfo::CopyFrom(
                            sfi.op_arrow(),
                            (*compiled_data_it.op_arrow()).new_sfi.op_deref(),
                            IsolateForSandbox::new_Isolate(isolate),
                        );
                    }
                    reverse_iterator_4e78::op_post_inc(&raw mut compiled_data_it, 0);
                }
            } else if !maybe_old_info.base.IsWeak() {
                TaggedArrayBase_WeakFixedArray_MaybeObject::set_ReleaseStoreTag(
                    Script::infos(old_script.op_arrow().op_arrow().op_arrow()).op_arrow()
                        as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                    i,
                    maybe_new_info,
                    kReleaseStore,
                    TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
                );
            }
        }
        let maybe_toplevel_sfi = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
            Script::infos(old_script.op_arrow().op_arrow().op_arrow()).op_arrow()
                as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            kFunctionLiteralIdTopLevel as u32,
        );
        rt::check!(maybe_toplevel_sfi.base.IsWeak(), V8_Fatal, c"maybe_toplevel_sfi.IsWeak()");
        let result = handle_SharedFunctionInfo(
            Cast_d483(maybe_toplevel_sfi.base.GetHeapObjectAssumeWeak(), SourceLocation::CurrentIfDebug()),
            isolate,
        );
        (*this).state_ = Self::kDone;
        if Isolate::NeedsSourcePositions(isolate) {
            Script::InitLineEnds(isolate, old_script);
            SharedFunctionInfo::EnsureSourcePositionsAvailable(
                isolate,
                DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(result),
            );
        }
        if (*v8_flags.p()).verify_code_merge.to_bool() {
            VerifyCodeMerge(isolate, old_script);
        }
        HandleScope::CloseAndEscape_SharedFunctionInfo_Handle(&raw mut handle_scope, result)
    }
}

impl BackgroundCompileTask {
    pub unsafe fn FinalizeScript(
        this: *mut Self,
        isolate: *mut Isolate,
        source: DirectHandle_String_,
        script_details: *const ScriptDetails,
        maybe_cached_script: MaybeDirectHandle_Script,
    ) -> MaybeHandle_SharedFunctionInfo {
        let origin_options = (*script_details).origin_options;
        let mut maybe_result = MaybeDirectHandle_SharedFunctionInfo::new();
        let mut script = (*this).script_;
        // We might not have been able to finalize all jobs on the background
        // thread, so finalize those deferred jobs now.
        if FinalizeDeferredUnoptimizedCompilationJobs(
            isolate,
            DirectHandle_Script::new_Script(script),
            &raw mut (*this).jobs_to_retry_finalization_on_main_thread_,
            UnoptimizedCompileState::pending_error_handler(&raw mut (*this).compile_state_),
            &raw mut (*this).finalize_unoptimized_compilation_data_,
        ) {
            maybe_result = MaybeDirectHandle_SharedFunctionInfo::new_SharedFunctionInfo_MaybeHandle_SharedFunctionInfo(
                (*this).outer_function_sfi_,
            );
        }
        let mut cached_script = DirectHandle_Script::new();
        if maybe_cached_script.ToHandle_Script(&raw mut cached_script) && !maybe_result.is_null() {
            rt::large!(merge, BackgroundMergeTask);
            BackgroundMergeTask::ctor(merge);
            let _merge = rt::guard(merge);
            BackgroundMergeTask::SetUpOnMainThread(merge, isolate, cached_script);
            rt::check!(
                BackgroundMergeTask::HasPendingBackgroundWork(merge),
                V8_Fatal,
                c"merge.HasPendingBackgroundWork()"
            );
            BackgroundMergeTask::BeginMergeInBackground(
                merge,
                Isolate::AsLocalIsolate(isolate),
                DirectHandle_Script::new_Script(script),
            );
            rt::check!(
                BackgroundMergeTask::HasPendingForegroundWork(merge),
                V8_Fatal,
                c"merge.HasPendingForegroundWork()"
            );
            let mut result = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(
                BackgroundMergeTask::CompleteMergeInForeground(merge, isolate, DirectHandle_Script::new_Script(script)),
            );
            maybe_result =
                MaybeDirectHandle_SharedFunctionInfo::new_SharedFunctionInfo_DirectHandle_SharedFunctionInfo(result);
            script = handle_Script(
                Cast_Script_HeapObject_Tagged(
                    SharedFunctionInfo::script(result.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
        } else {
            Script::SetSource(isolate, DirectHandle_Script::new_Script(script), source);
            Script::set_origin_options(script.op_arrow().op_arrow(), origin_options);
            // The one post-hoc fix-up: Add the script to the script list.
            let mut scripts =
                DirectHandle_WeakArrayList::new_WeakArrayList(Factory::script_list(Isolate::factory(isolate)));
            scripts = WeakArrayList::Append(
                isolate,
                scripts,
                MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_Script(script)),
                allocation_type::kYoung,
            );
            Heap::SetRootScriptList(
                Isolate::heap(isolate),
                Tagged_Object::new_TaggedImpl_1_usize(scripts.op_deref().base.base),
            );
            // Set the script fields after finalization, to keep this path the same
            // between main-thread and off-thread finalization.
            let mut no_gc = DisallowGarbageCollection::new();
            SetScriptFieldsFromDetails(isolate, script.op_deref(), script_details, &raw mut no_gc);
            // After SetScriptFieldsFromDetails, so that a source map URL provided
            // through the API takes precedence. The locations come from the streamed
            // source; the embedder is expected to pass the same source here, but an
            // out-of-bounds location is ignored.
            Parser::SetDebugMagicCommentFields(
                isolate,
                DirectHandle_Script::new_Script(script),
                source,
                &raw const (*this).debug_magic_comment_locations_,
            );
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::ScriptDetails(Isolate::v8_file_logger(isolate), script.op_deref());
            }
        }
        Self::ReportStatistics(this, isolate);
        let mut result = DirectHandle_SharedFunctionInfo::new();
        if !maybe_result.ToHandle_SharedFunctionInfo(&raw mut result) {
            FailWithPreparedException(
                isolate,
                script,
                UnoptimizedCompileState::pending_error_handler(&raw mut (*this).compile_state_),
                Compiler::KEEP_EXCEPTION,
            );
            return MaybeHandle_SharedFunctionInfo::new_NullMaybeHandleType(kNullMaybeHandle);
        }
        FinalizeUnoptimizedScriptCompilation(
            isolate,
            script,
            &raw const (*this).flags_,
            &raw const (*this).compile_state_,
            &raw const (*this).finalize_unoptimized_compilation_data_,
        );
        MaybeHandle_SharedFunctionInfo::new_SharedFunctionInfo(handle_SharedFunctionInfo(result.op_deref(), isolate))
    }

    pub unsafe fn FinalizeFunction(this: *mut Self, isolate: *mut Isolate, flag: Compiler_ClearExceptionFlag) -> bool {
        let mut maybe_result = MaybeDirectHandle_SharedFunctionInfo::new();
        let input_shared_info =
            DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo((*this).input_shared_info_.ToHandleChecked());
        // We might not have been able to finalize all jobs on the background
        // thread, so finalize those deferred jobs now.
        if FinalizeDeferredUnoptimizedCompilationJobs(
            isolate,
            DirectHandle_Script::new_Script((*this).script_),
            &raw mut (*this).jobs_to_retry_finalization_on_main_thread_,
            UnoptimizedCompileState::pending_error_handler(&raw mut (*this).compile_state_),
            &raw mut (*this).finalize_unoptimized_compilation_data_,
        ) {
            maybe_result = MaybeDirectHandle_SharedFunctionInfo::new_SharedFunctionInfo_MaybeHandle_SharedFunctionInfo(
                (*this).outer_function_sfi_,
            );
        }
        Self::ReportStatistics(this, isolate);
        let mut result = DirectHandle_SharedFunctionInfo::new();
        if !maybe_result.ToHandle_SharedFunctionInfo(&raw mut result) {
            FailWithPreparedException(
                isolate,
                (*this).script_,
                UnoptimizedCompileState::pending_error_handler(&raw mut (*this).compile_state_),
                flag,
            );
            return false;
        }
        FinalizeUnoptimizedCompilation(
            isolate,
            (*this).script_,
            &raw const (*this).flags_,
            &raw const (*this).compile_state_,
            &raw const (*this).finalize_unoptimized_compilation_data_,
        );
        // Move the compiled data from the placeholder SFI back to the real SFI.
        SharedFunctionInfo::CopyFrom(
            input_shared_info.op_arrow().op_arrow().op_arrow(),
            result.op_deref(),
            IsolateForSandbox::new_Isolate(isolate),
        );
        true
    }

    pub unsafe fn ReportStatistics(this: *mut Self, isolate: *mut Isolate) {
        // Update use-counts.
        for feature in rt::values(
            SmallVector_UseCounterFeature_8::begin(&raw mut (*this).use_counts_),
            SmallVector_UseCounterFeature_8::end(&raw mut (*this).use_counts_),
        ) {
            Isolate::CountUsage(isolate, feature);
        }
    }
}

impl BackgroundDeserializeTask {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, mut cached_data: unique_ptr_CachedData) {
        let _cached_data = rt::guard(&raw mut cached_data);
        (*this).isolate_for_local_isolate_ = isolate;
        AlignedCachedData::ctor(
            &raw mut (*this).cached_data_,
            (*cached_data.op_arrow()).data,
            (*cached_data.op_arrow()).length,
        );
        (*this).off_thread_data_ = OffThreadDeserializeData::new();
        BackgroundMergeTask::ctor(&raw mut (*this).background_merge_task_);
        (*this).timer_ = Counters::deserialize_script_on_background(Isolate::counters(isolate));
        (*this).background_time_in_microseconds_ = 0;
        // If the passed in cached data has ownership of the buffer, move it to the
        // task.
        if (*cached_data.op_arrow()).buffer_policy as i32 == ScriptCompiler_CachedData::BufferOwned as i32
            && !AlignedCachedData::HasDataOwnership(&raw const (*this).cached_data_)
        {
            (*cached_data.op_arrow()).buffer_policy = ScriptCompiler_CachedData::BufferNotOwned;
            AlignedCachedData::AcquireDataOwnership(&raw mut (*this).cached_data_);
        }
    }

    pub unsafe fn Run(this: *mut Self) {
        let _timer = rt::scoped(TimedHistogramScope::new(
            (*this).timer_,
            std::ptr::null_mut::<Isolate>(),
            &raw mut (*this).background_time_in_microseconds_,
        ));
        let mut script_type_timer = LazyTimedHistogramScope::new(std::ptr::null_mut::<isize>());
        let _script_type_timer = rt::guard(&raw mut script_type_timer);
        rt::large!(isolate, LocalIsolate);
        LocalIsolate::ctor(
            isolate,
            (*this).isolate_for_local_isolate_,
            thread_kind::kBackground,
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _isolate = rt::guard(isolate);
        let _unparked_scope = rt::scoped(UnparkedScope::new_LocalIsolate_ptr(isolate));
        let mut handle_scope = rt::room!(LocalHandleScope);
        LocalHandleScope::ctor_LocalIsolate_ptr(&raw mut handle_scope, isolate);
        let _handle_scope = rt::guard(&raw mut handle_scope);
        CodeSerializer::StartDeserializeOffThread(
            isolate,
            &raw mut (*this).cached_data_,
            &raw mut (*this).off_thread_data_,
        );
        if OffThreadDeserializeData::HasResult(&raw const (*this).off_thread_data_) {
            let script: Tagged_Script =
                OffThreadDeserializeData::GetOnlyScript(&raw mut (*this).off_thread_data_, LocalIsolate::heap(isolate))
                    .op_deref();
            LazyTimedHistogramScope::set_histogram(
                &raw mut script_type_timer,
                if Script::origin_options(script.op_arrow()).IsModule() {
                    Counters::deserialize_script_on_background_module(Isolate::counters(
                        (*this).isolate_for_local_isolate_,
                    ))
                } else {
                    Counters::deserialize_script_on_background_classic(Isolate::counters(
                        (*this).isolate_for_local_isolate_,
                    ))
                },
            );
            if FlagValues::enable_slow_asserts.to_bool() {}
        }
    }

    pub unsafe fn SourceTextAvailable(
        this: *mut Self,
        isolate: *mut Isolate,
        source_text: Handle_String_,
        script_details: *const ScriptDetails,
    ) {
        if !CodeSerializer::NotifySourceTextAvailable(
            isolate,
            &raw mut (*this).off_thread_data_,
            &raw const (*this).cached_data_,
            DirectHandle_String_::new_String_(source_text),
            script_details,
        ) {
            return;
        }
        let language_mode = construct_language_mode((*v8_flags.p()).use_strict.to_bool());
        BackgroundMergeTask::SetUpOnMainThread_Handle_String_(
            &raw mut (*this).background_merge_task_,
            isolate,
            source_text,
            script_details,
            language_mode,
        );
    }

    pub unsafe fn ShouldMergeWithExistingScript(this: *const Self) -> bool {
        BackgroundMergeTask::HasPendingBackgroundWork(&raw const (*this).background_merge_task_)
            && OffThreadDeserializeData::HasResult(&raw const (*this).off_thread_data_)
    }

    pub unsafe fn MergeWithExistingScript(this: *mut Self) {
        rt::large!(isolate, LocalIsolate);
        LocalIsolate::ctor(
            isolate,
            (*this).isolate_for_local_isolate_,
            thread_kind::kBackground,
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _isolate = rt::guard(isolate);
        let _unparked_scope = rt::scoped(UnparkedScope::new_LocalIsolate_ptr(isolate));
        let mut handle_scope = rt::room!(LocalHandleScope);
        LocalHandleScope::ctor(&raw mut handle_scope, LocalIsolate::heap(isolate));
        let _handle_scope = rt::guard(&raw mut handle_scope);
        BackgroundMergeTask::BeginMergeInBackground(
            &raw mut (*this).background_merge_task_,
            isolate,
            OffThreadDeserializeData::GetOnlyScript(&raw mut (*this).off_thread_data_, LocalIsolate::heap(isolate)),
        );
    }

    pub unsafe fn Finish(
        this: *mut Self,
        isolate: *mut Isolate,
        source: DirectHandle_String_,
        script_details: *const ScriptDetails,
    ) -> MaybeDirectHandle_SharedFunctionInfo {
        CodeSerializer::FinishOffThreadDeserialize(
            isolate,
            &raw mut (*this).off_thread_data_,
            &raw mut (*this).cached_data_,
            source,
            script_details,
            &raw mut (*this).background_merge_task_,
        )
    }
}

impl Compiler {
    // static
    pub unsafe fn CollectSourcePositions(isolate: *mut Isolate, shared_info: DirectHandle_SharedFunctionInfo) -> bool {
        // Source position collection should be context independent.
        let mut null_context_scope = rt::room!(NullContextScope);
        NullContextScope::ctor(&raw mut null_context_scope, isolate);
        let _null_context_scope = rt::guard(&raw mut null_context_scope);
        let bytecode = handle_BytecodeArray(
            SharedFunctionInfo::GetBytecodeArray_Isolate(shared_info.op_arrow().op_arrow().op_arrow(), isolate),
            isolate,
        );
        // TODO(v8:8510): Push the CLEAR_EXCEPTION flag or something like it down into
        // the parser so it aborts without setting an exception, which then
        // gets thrown. This would avoid the situation where potentially we'd reparse
        // several times (running out of stack each time) before hitting this limit.
        if GetCurrentStackPosition() < StackGuard::real_climit(Isolate::stack_guard(isolate)) {
            // Stack is already exhausted.
            return false;
        }
        // Unfinalized scripts don't yet have the proper source string attached and
        // thus can't be reparsed.
        if Script::IsMaybeUnfinalized(
            Cast_Script_HeapObject_Tagged(
                SharedFunctionInfo::script(shared_info.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            isolate,
        ) {
            return false;
        }
        let _state = rt::scoped(VMState_3::new(isolate));
        let mut postpone = rt::room!(PostponeInterruptsScope);
        PostponeInterruptsScope::ctor(&raw mut postpone, isolate, StackGuard::ALL_INTERRUPTS);
        let _postpone = rt::guard(&raw mut postpone);
        let mut timer = rt::room!(NestedTimedHistogramScope);
        NestedTimedHistogramScope::ctor(
            &raw mut timer,
            Counters::collect_source_positions(Isolate::counters(isolate)),
            std::ptr::null_mut::<Isolate>(),
        );
        let _timer = rt::guard(&raw mut timer);
        // Set up parse info.
        let mut flags = UnoptimizedCompileFlags::ForFunctionCompile(isolate, shared_info.op_deref());
        UnoptimizedCompileFlags::set_collect_source_positions(&raw mut flags, true);
        UnoptimizedCompileFlags::set_is_reparse(&raw mut flags, true);
        // Prevent parallel tasks from being spawned by this job.
        UnoptimizedCompileFlags::set_post_parallel_compile_tasks_for_eager_toplevel(&raw mut flags, false);
        UnoptimizedCompileFlags::set_post_parallel_compile_tasks_for_lazy(&raw mut flags, false);
        let mut compile_state = UnoptimizedCompileState::new();
        let _compile_state = rt::guard(&raw mut compile_state);
        rt::large!(reusable_state, ReusableUnoptimizedCompileState);
        ReusableUnoptimizedCompileState::ctor(reusable_state, isolate);
        let _reusable_state = rt::guard(reusable_state);
        rt::large!(parse_info, ParseInfo);
        ParseInfo::ctor(parse_info, isolate, flags, &raw mut compile_state, reusable_state);
        let _parse_info = rt::guard(parse_info);
        // Parse and update ParseInfo with the results. Don't update parsing
        // statistics since we've already parsed the code before.
        if !ParseAny(parse_info, shared_info, isolate, ReportStatisticsMode::new(false)) {
            // Parsing failed probably as a result of stack exhaustion.
            return FailAndClearException(isolate);
        }
        // Character stream shouldn't be used again.
        ParseInfo::ResetCharacterStream(parse_info);
        // Generate the unoptimized bytecode.
        // TODO(v8:8510): Consider forcing preparsing of inner functions to avoid
        // wasting time fully parsing them when they won't ever be used.
        let mut job = unique_ptr_UnoptimizedCompilationJob::new_4508();
        let _job = rt::guard(&raw mut job);
        unique_ptr_UnoptimizedCompilationJob::op_assign(
            &raw mut job,
            &mut rt::scoped(Interpreter::NewSourcePositionCollectionJob(
                parse_info,
                ParseInfo::literal(parse_info),
                bytecode,
                Isolate::allocator(isolate),
                Isolate::main_thread_local_isolate(isolate),
            ))
            .0,
        );
        if !job.to_bool()
            || UnoptimizedCompilationJob::ExecuteJob(job.op_arrow()) as i32 != CompilationJob::SUCCEEDED as i32
            || UnoptimizedCompilationJob::FinalizeJob(job.op_arrow(), shared_info, isolate) as i32
                != CompilationJob::SUCCEEDED as i32
        {
            // Recompiling failed probably as a result of stack exhaustion.
            return FailAndClearException(isolate);
        }
        // If debugging, make sure that instrumented bytecode has the source position
        // table set on it as well.
        let mut debug_info = SharedFunctionInfo::TryGetDebugInfo(shared_info.op_arrow().op_arrow().op_arrow(), isolate);
        if debug_info.to_bool() {
            if DebugInfo::HasInstrumentedBytecodeArray(
                (*optional_Tagged_DebugInfo::__Cr_value_da7f7(&raw mut debug_info)).op_arrow(),
            ) {
                let source_position_table = BytecodeArray::SourcePositionTable(
                    UnoptimizedCompilationInfo::bytecode_array(UnoptimizedCompilationJob::compilation_info(
                        job.op_arrow(),
                    ))
                    .op_arrow()
                    .op_arrow(),
                );
                BytecodeArray::set_source_position_table(
                    DebugInfo::DebugBytecodeArray(
                        (*optional_Tagged_DebugInfo::__Cr_value_da7f7(&raw mut debug_info)).op_arrow(),
                        isolate,
                    )
                    .op_arrow(),
                    source_position_table,
                    kReleaseStore,
                    UPDATE_WRITE_BARRIER,
                );
            }
        }
        true
    }

    // static
    pub unsafe fn Compile_Handle_SharedFunctionInfo(
        isolate: *mut Isolate,
        shared_info: Handle_SharedFunctionInfo,
        flag: Compiler_ClearExceptionFlag,
        is_compiled_scope: *mut IsCompiledScope,
        create_source_positions_flag: CreateSourcePositions,
    ) -> bool {
        let _state = rt::scoped(VMState_3::new(isolate));
        let mut postpone = rt::room!(PostponeInterruptsScope);
        PostponeInterruptsScope::ctor(&raw mut postpone, isolate, StackGuard::ALL_INTERRUPTS);
        let _postpone = rt::guard(&raw mut postpone);
        let _compile_timer = rt::scoped(TimerEventScope_TimerEventCompileCode::new(isolate));
        let _timer = rt::scoped(AggregatedHistogramTimerScope::new(Counters::compile_lazy(Isolate::counters(isolate))));
        let script = Handle_Script::new_Tagged_Script_Isolate_ptr(
            Cast_Script_HeapObject_Tagged(
                SharedFunctionInfo::script(shared_info.op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        // Set up parse info.
        let mut flags = UnoptimizedCompileFlags::ForFunctionCompile(isolate, shared_info.op_deref());
        if *CreateSourcePositions::to_bool_ref(&raw const create_source_positions_flag) {
            UnoptimizedCompileFlags::set_collect_source_positions(&raw mut flags, true);
        }
        let mut compile_state = UnoptimizedCompileState::new();
        let _compile_state = rt::guard(&raw mut compile_state);
        rt::large!(reusable_state, ReusableUnoptimizedCompileState);
        ReusableUnoptimizedCompileState::ctor(reusable_state, isolate);
        let _reusable_state = rt::guard(reusable_state);
        rt::large!(parse_info, ParseInfo);
        ParseInfo::ctor(parse_info, isolate, flags, &raw mut compile_state, reusable_state);
        let _parse_info = rt::guard(parse_info);
        // Check if the compiler dispatcher has shared_info enqueued for compile.
        let dispatcher = Isolate::lazy_compile_dispatcher(isolate);
        if !dispatcher.is_null()
            && LazyCompileDispatcher::IsEnqueued(
                dispatcher,
                DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(shared_info),
            )
        {
            if !LazyCompileDispatcher::FinishNow(
                dispatcher,
                DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(shared_info),
            ) {
                return FailWithException(isolate, script, parse_info, flag);
            }
            IsCompiledScope::op_assign(
                is_compiled_scope,
                &mut SharedFunctionInfo::is_compiled_scope_Isolate(shared_info.op_arrow().op_arrow(), isolate),
            );
            return true;
        }
        if SharedFunctionInfo::HasUncompiledDataWithPreparseData(
            shared_info.op_arrow().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ) {
            ParseInfo::set_consumed_preparse_data(
                parse_info,
                ConsumedPreparseData::For_Isolate_ptr(
                    isolate,
                    handle_PreparseData_Tagged_PreparseData_Isolate_ptr_72(
                        UncompiledDataWithPreparseData::preparse_data(
                            SharedFunctionInfo::uncompiled_data_with_preparse_data(
                                shared_info.op_arrow().op_arrow(),
                                IsolateForSandbox::new_Isolate(isolate),
                            )
                            .op_arrow(),
                        ),
                        isolate,
                    ),
                ),
            );
        }
        // Parse and update ParseInfo with the results.
        if !ParseAny(
            parse_info,
            DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(shared_info),
            isolate,
            ReportStatisticsMode::new(true),
        ) {
            return FailWithException(isolate, script, parse_info, flag);
        }
        FunctionLiteral::set_shared_function_info(ParseInfo::literal(parse_info), shared_info);
        // Generate the unoptimized bytecode.
        let mut finalize_unoptimized_compilation_data_list = FinalizeUnoptimizedCompilationDataList::new();
        let _finalize_unoptimized_compilation_data_list =
            rt::guard(&raw mut finalize_unoptimized_compilation_data_list);
        if !IterativelyExecuteAndFinalizeUnoptimizedCompilationJobs_Isolate(
            isolate,
            script,
            parse_info,
            Isolate::allocator(isolate),
            is_compiled_scope,
            &raw mut finalize_unoptimized_compilation_data_list,
            std::ptr::null_mut::<DeferredFinalizationJobDataList>(),
        ) {
            return FailWithException(isolate, script, parse_info, flag);
        }
        FinalizeUnoptimizedCompilation(
            isolate,
            script,
            &raw const flags,
            &raw const compile_state,
            &raw const finalize_unoptimized_compilation_data_list,
        );
        if (*v8_flags.p()).always_sparkplug.to_bool() {
            CompileAllWithBaseline(isolate, &raw const finalize_unoptimized_compilation_data_list);
        }
        if Script::produce_compile_hints(script.op_arrow().op_arrow()) {
            // Log lazy function compilation.
            let mut list = DirectHandle_ArrayList::new();
            if IsUndefined_Tagged_HeapObject(
                Script::compiled_lazy_function_positions(script.op_arrow().op_arrow()).base,
            ) {
                let kInitialLazyFunctionPositionListSize: u32 = 100;
                list = ArrayList::New_Isolate(isolate, kInitialLazyFunctionPositionListSize, allocation_type::kYoung);
            } else {
                list = direct_handle_ArrayList(
                    Cast_ArrayList_607a(
                        Script::compiled_lazy_function_positions(script.op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
            }
            list = ArrayList::Add(
                isolate,
                list,
                Smi::FromInt(SharedFunctionInfo::StartPosition(shared_info.op_arrow().op_arrow())),
                allocation_type::kYoung,
            );
            Script::set_compiled_lazy_function_positions(
                script.op_arrow().op_arrow(),
                Tagged_Union_ArrayList_Undefined::new_ArrayList(list.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
        }
        true
    }

    // static
    pub unsafe fn Compile(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        flag: Compiler_ClearExceptionFlag,
        is_compiled_scope: *mut IsCompiledScope,
    ) -> bool {
        // Reset the JSFunction if we are recompiling due to the bytecode having been
        // flushed.
        JSFunction::ResetIfCodeFlushed(
            function.op_arrow().op_arrow().op_arrow(),
            isolate,
            &mut rt::scoped(__Cr_optional_function_fn_d5052::new(nullopt)).0,
        );
        let shared_info = Handle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            JSFunction::shared(function.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        // Ensure shared function info is compiled.
        IsCompiledScope::op_assign(
            is_compiled_scope,
            &mut SharedFunctionInfo::is_compiled_scope_Isolate(shared_info.op_arrow().op_arrow(), isolate),
        );
        if !(*is_compiled_scope).is_compiled()
            && !Self::Compile_Handle_SharedFunctionInfo(
                isolate,
                shared_info,
                flag,
                is_compiled_scope,
                CreateSourcePositions::new(false),
            )
        {
            return false;
        }
        let code = DirectHandle_Code::new_Tagged_Code_Isolate_ptr(
            SharedFunctionInfo::GetCode(shared_info.op_arrow().op_arrow(), isolate),
            isolate,
        );
        // Initialize the feedback cell for this JSFunction and reset the interrupt
        // budget for feedback vector allocation even if there is a closure feedback
        // cell array. We are re-compiling when we have a closure feedback cell array
        // which means we are compiling after a bytecode flush.
        // TODO(verwaest/mythria): Investigate if allocating feedback vector
        // immediately after a flush would be better.
        JSFunction::InitializeFeedbackCell(isolate, function, is_compiled_scope, true);
        JSFunction::ResetTieringRequests(function.op_arrow().op_arrow().op_arrow(), isolate);
        JSFunction::UpdateCode(
            function.op_arrow().op_arrow().op_arrow(),
            isolate,
            code.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        // Install a feedback vector if necessary.
        if Code::kind(code.op_arrow().op_arrow().op_arrow()) == code_kind::BASELINE {
            JSFunction::EnsureFeedbackVector(isolate, function, is_compiled_scope);
        }
        true
    }

    // static
    pub unsafe fn CompileSharedWithBaseline(
        isolate: *mut Isolate,
        shared: Handle_SharedFunctionInfo,
        flag: Compiler_ClearExceptionFlag,
        is_compiled_scope: *mut IsCompiledScope,
    ) -> bool {
        // Early return for already baseline-compiled functions.
        if SharedFunctionInfo::HasBaselineCode(shared.op_arrow().op_arrow()) {
            return true;
        }
        // Check if we actually can compile with baseline.
        if !CanCompileWithBaseline(isolate, shared.op_deref()) {
            return false;
        }
        let check = StackLimitCheck::new(isolate);
        if StackLimitCheck::JsHasOverflowed(&raw const check, (kStackSpaceRequiredForCompilation * KB) as usize) {
            if flag as i32 == Self::KEEP_EXCEPTION as i32 {
                Isolate::StackOverflow(isolate);
            }
            return false;
        }
        CompilerTracer::TraceStartBaselineCompile(
            isolate,
            DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(shared),
        );
        let mut code = DirectHandle_Code::new();
        let mut time_taken = TimeDelta::new();
        {
            let _timer = rt::scoped(ScopedTimer::new(
                if (*v8_flags.p()).trace_baseline.to_bool() || (*v8_flags.p()).log_function_events.to_bool() {
                    &raw mut time_taken
                } else {
                    std::ptr::null_mut::<TimeDelta>()
                },
            ));
            if !GenerateBaselineCode(isolate, shared).ToHandle_Code(&raw mut code) {
                // TODO(leszeks): This can only fail because of an OOM. Do we want to
                // report these somehow, or silently ignore them?
                return false;
            }
            SharedFunctionInfo::set_baseline_code(
                shared.op_arrow().op_arrow(),
                code.op_deref(),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
            SharedFunctionInfo::set_age(shared.op_arrow().op_arrow(), 0);
        }
        let time_taken_ms = TimeDelta::InMillisecondsF(&raw const time_taken);
        CompilerTracer::TraceFinishBaselineCompile(
            isolate,
            DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(shared),
            time_taken_ms,
        );
        if IsScript_Tagged_HeapObject(SharedFunctionInfo::script(shared.op_arrow().op_arrow())) {
            Self::LogFunctionCompilation(
                isolate,
                log_event_listener_code_tag::kFunction,
                direct_handle_Script_Tagged_Script_Isolate_ptr_140(
                    Cast_Script_HeapObject_Tagged(
                        SharedFunctionInfo::script(shared.op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ),
                DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(shared),
                DirectHandle_FeedbackVector::new(),
                Cast_AbstractCode_Code_DirectHandle(code, SourceLocation::CurrentIfDebug()),
                code_kind::BASELINE,
                time_taken_ms,
            );
        }
        true
    }

    // static
    pub unsafe fn CompileBaseline(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        flag: Compiler_ClearExceptionFlag,
        is_compiled_scope: *mut IsCompiledScope,
    ) -> bool {
        let shared = Handle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            JSFunction::shared(function.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        if !Self::CompileSharedWithBaseline(isolate, shared, flag, is_compiled_scope) {
            return false;
        }
        // Baseline code needs a feedback vector.
        JSFunction::EnsureFeedbackVector(isolate, function, is_compiled_scope);
        let baseline_code = SharedFunctionInfo::baseline_code(shared.op_arrow().op_arrow(), kAcquireLoad);
        JSFunction::UpdateCodeKeepTieringRequests(
            function.op_arrow().op_arrow().op_arrow(),
            isolate,
            baseline_code,
            UPDATE_WRITE_BARRIER,
        );
        true
    }

    // static
    pub unsafe fn CompileToplevel(
        parse_info: *mut ParseInfo,
        script: Handle_Script,
        isolate: *mut Isolate,
        is_compiled_scope: *mut IsCompiledScope,
    ) -> MaybeHandle_SharedFunctionInfo {
        CompileToplevel(
            parse_info,
            script,
            MaybeDirectHandle_ScopeInfo::new_NullMaybeHandleType(kNullMaybeHandle),
            isolate,
            is_compiled_scope,
        )
    }

    // static
    pub unsafe fn FinalizeBackgroundCompileTask(
        task: *mut BackgroundCompileTask,
        isolate: *mut Isolate,
        flag: Compiler_ClearExceptionFlag,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new(isolate));
        if !BackgroundCompileTask::FinalizeFunction(task, isolate, flag) {
            return false;
        }
        true
    }

    // static
    pub unsafe fn CompileOptimized(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        mode: ConcurrencyMode,
        code_kind: CodeKind,
    ) {
        JSFunction::TraceOptimizationStatus(
            function.op_arrow().op_arrow().op_arrow(),
            c"^%s".as_ptr(),
            rt::va!(CodeKindToString(code_kind)),
        );
        if (*v8_flags.p()).stress_concurrent_inlining.to_bool()
            && Isolate::concurrent_recompilation_enabled(isolate)
            && IsSynchronous(mode)
            && Isolate::node_observer(isolate).is_null()
        {
            SpawnDuplicateConcurrentJobForStressTesting(isolate, function, mode, code_kind);
        }
        let mut code = DirectHandle_Code::new();
        if !GetOrCompileOptimized(
            isolate,
            function,
            mode,
            code_kind,
            BytecodeOffset::None_(),
            compile_result_behavior::kDefault,
        )
        .ToHandle_Code_DirectHandle_Code_ptr(&raw mut code)
        {
            // We can get here from CompileLazy when we have requested optimized code
            // which isn't yet ready. Without Leaptiering, we'll already have set the
            // function's code to the bytecode/baseline code on the SFI. However, in the
            // leaptiering case, we potentially need to do this now.
            if !JSFunction::is_compiled(
                function.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ) {
                JSFunction::UpdateCodeKeepTieringRequests(
                    function.op_arrow().op_arrow().op_arrow(),
                    isolate,
                    SharedFunctionInfo::GetCode(
                        JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
                        isolate,
                    ),
                    UPDATE_WRITE_BARRIER,
                );
            }
        }
    }

    // static
    pub unsafe fn GetFunctionFromEval(
        isolate: *mut Isolate,
        source: DirectHandle_String_,
        mut outer_info: DirectHandle_SharedFunctionInfo,
        context: DirectHandle_Context,
        language_mode: LanguageMode,
        restriction: ParseRestriction,
        parameters_end_pos: i32,
        mut eval_position: i32,
        parsing_while_debugging: ParsingWhileDebugging,
        private_name_lookup_skips_outer_class: bool,
    ) -> MaybeDirectHandle_JSFunction {
        // The cache lookup key needs to be aware of the separation between the
        // parameters and the body to prevent this valid invocation:
        //   Function("", "function anonymous(\n/**/) {\n}");
        // from adding an entry that falsely approves this invalid invocation:
        //   Function("\n/**/) {\nfunction anonymous(", "}");
        // The actual eval_position for indirect eval and CreateDynamicFunction
        // is unused (just 0), which means it's an available field to use to indicate
        // this separation. But to make sure we're not causing other false hits, we
        // negate the scope position.
        let mut eval_cache_position = eval_position;
        if restriction == ONLY_SINGLE_FUNCTION_LITERAL && parameters_end_pos != kNoSourcePosition {
            eval_cache_position = parameters_end_pos.wrapping_neg();
        }
        let mut compilation_kind: Script_CompilationKind = 0;
        let mut allow_eval_cache: bool = true;
        if eval_position == kNoSourcePosition {
            compilation_kind = if restriction == ONLY_SINGLE_FUNCTION_LITERAL {
                script_compilation_kind::kFunctionConstructor
            } else {
                script_compilation_kind::kIndirectEval
            };
            // If the position is missing, attempt to get the code offset by
            // walking the stack. Do not translate the code offset into source
            // position, but store it as negative value for lazy translation.
            let mut it = rt::room!(DebuggableStackFrameIterator);
            DebuggableStackFrameIterator::ctor(&raw mut it, isolate);
            if !DebuggableStackFrameIterator::done(&raw const it)
                && DebuggableStackFrameIterator::is_javascript(&raw const it)
            {
                rt::large!(summary, FrameSummary);
                DebuggableStackFrameIterator::GetTopValidFrame(summary, &raw const it);
                let _summary = rt::guard(summary);
                outer_info = direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140(
                    JSFunction::shared(
                        FrameSummary_JavaScriptFrameSummary::function(FrameSummary::AsJavaScript(summary))
                            .op_arrow()
                            .op_arrow(),
                    ),
                    isolate,
                );
                eval_position = FrameSummary::code_offset(summary).wrapping_neg();
            } else {
                eval_position = 0;
                allow_eval_cache = false;
            }
        } else {
            compilation_kind = script_compilation_kind::kDirectEval;
        }
        let compilation_cache = Isolate::compilation_cache(isolate);
        let mut eval_result = InfoCellPair::new();
        if allow_eval_cache {
            eval_result = CompilationCache::LookupEval(
                compilation_cache,
                source,
                outer_info,
                context,
                language_mode,
                eval_cache_position,
            );
        }
        if InfoCellPair::has_js_function(&raw const eval_result) {
            let mut result = direct_handle_JSFunction(InfoCellPair::js_function(&raw const eval_result), isolate);
            let _cmp = CmpEQImpl_50af(
                Context::scope_info(JSFunction::context(result.op_arrow().op_arrow().op_arrow()).op_arrow()),
                Context::scope_info(context.op_arrow().op_arrow().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"result->context()->scope_info() == context->scope_info()");
            let feedback_cell = JSFunction::raw_feedback_cell(result.op_arrow().op_arrow().op_arrow());
            let cell_transition = FeedbackCell::IncrementClosureCount(feedback_cell.op_arrow(), isolate);
            if cell_transition as i32 == FeedbackCell::kOneToMany as i32
                && Code::is_context_specialized(
                    JSFunction::code(result.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate))
                        .op_arrow(),
                )
            {
                JSFunction::UpdateCode(
                    result.op_arrow().op_arrow().op_arrow(),
                    isolate,
                    Builtins::code_handle(Isolate::builtins(isolate), builtin::CompileLazy).op_deref(),
                    UPDATE_WRITE_BARRIER,
                );
            }
            JSFunction::set_context_ReleaseStoreTag(
                result.op_arrow().op_arrow().op_arrow(),
                context.op_deref(),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
            return MaybeDirectHandle_JSFunction::new_JSFunction_DirectHandle_JSFunction(result);
        }
        let mut shared_info = DirectHandle_SharedFunctionInfo::new();
        let mut script = Handle_Script::new();
        let mut is_compiled_scope = IsCompiledScope::new();
        if InfoCellPair::has_shared(&raw const eval_result) {
            rt::check!(IsNativeContext_Tagged_HeapObject(context.op_deref().base) || SharedFunctionInfo::GetOuterScopeInfo(InfoCellPair::shared(&raw const eval_result).op_arrow()).base.base.op_eq_1_usize(Context::scope_info(context.op_arrow().op_arrow().op_arrow()).base.base), V8_Fatal, c"!IsNativeContext(*context) implies eval_result.shared()->GetOuterScopeInfo() == context->scope_info()");
            shared_info = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
                InfoCellPair::shared(&raw const eval_result),
                isolate,
            );
            script = Handle_Script::new_Tagged_Script_Isolate_ptr(
                Cast_Script_HeapObject_Tagged(
                    SharedFunctionInfo::script(shared_info.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            is_compiled_scope =
                SharedFunctionInfo::is_compiled_scope_Isolate(shared_info.op_arrow().op_arrow().op_arrow(), isolate);
        } else {
            let mut flags = UnoptimizedCompileFlags::ForToplevelCompile(
                isolate,
                true,
                language_mode,
                repl_mode::kNo,
                script_type::kClassic,
                (*v8_flags.p()).lazy_eval.to_bool(),
            );
            UnoptimizedCompileFlags::set_is_eval(&raw mut flags, true);
            UnoptimizedCompileFlags::set_parsing_while_debugging(&raw mut flags, parsing_while_debugging);
            UnoptimizedCompileFlags::set_private_name_lookup_skips_outer_class(
                &raw mut flags,
                private_name_lookup_skips_outer_class,
            );
            UnoptimizedCompileFlags::set_parse_restriction(&raw mut flags, restriction);
            let mut compile_state = UnoptimizedCompileState::new();
            let _compile_state = rt::guard(&raw mut compile_state);
            rt::large!(reusable_state, ReusableUnoptimizedCompileState);
            ReusableUnoptimizedCompileState::ctor(reusable_state, isolate);
            let _reusable_state = rt::guard(reusable_state);
            rt::large!(parse_info, ParseInfo);
            ParseInfo::ctor(parse_info, isolate, flags, &raw mut compile_state, reusable_state);
            let _parse_info = rt::guard(parse_info);
            ParseInfo::set_parameters_end_pos(parse_info, parameters_end_pos);
            let mut maybe_outer_scope_info = MaybeDirectHandle_ScopeInfo::new();
            if !IsNativeContext_Tagged_HeapObject(context.op_deref().base) {
                maybe_outer_scope_info = MaybeDirectHandle_ScopeInfo::new_ScopeInfo_DirectHandle_ScopeInfo(
                    direct_handle_ScopeInfo(Context::scope_info(context.op_arrow().op_arrow().op_arrow()), isolate),
                );
            }
            script = ParseInfo::CreateScript_Isolate(
                parse_info,
                isolate,
                source,
                MaybeDirectHandle_FixedArray::new_NullMaybeHandleType(kNullMaybeHandle),
                OriginOptionsForEval(
                    Tagged_Object::new_TaggedImpl_1_usize(
                        SharedFunctionInfo::script(outer_info.op_arrow().op_arrow().op_arrow()).base,
                    ),
                    parsing_while_debugging,
                ),
                NOT_NATIVES_CODE,
            );
            Script::set_outer_language_mode(script.op_arrow().op_arrow(), language_mode);
            Script::set_compilation_kind(script.op_arrow().op_arrow(), compilation_kind);
            Script::set_eval_from_shared(script.op_arrow().op_arrow(), outer_info.op_deref(), UPDATE_WRITE_BARRIER);
            Script::set_eval_from_position(script.op_arrow().op_arrow(), eval_position);
            if !maybe_outer_scope_info.is_null() {
                Script::set_eval_from_scope_info(
                    script.op_arrow().op_arrow(),
                    Tagged_Object::new_TaggedImpl_1_usize(
                        maybe_outer_scope_info.ToHandleChecked().op_deref().base.base,
                    ),
                    UPDATE_WRITE_BARRIER,
                );
            }
            if !CompileToplevel(parse_info, script, maybe_outer_scope_info, isolate, &raw mut is_compiled_scope)
                .ToHandle_SharedFunctionInfo_DirectHandle_SharedFunctionInfo_ptr(&raw mut shared_info)
            {
                return MaybeDirectHandle_JSFunction::new();
            }
            if !ParseInfo::allow_eval_cache(parse_info) {
                allow_eval_cache = false;
            }
        }
        let mut result = DirectHandle_JSFunction::new();
        if InfoCellPair::has_shared(&raw const eval_result) {
            {
                let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
                Factory_JSFunctionBuilder::ctor(&raw mut t_1, isolate, shared_info, context);
                result = DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(
                    Factory_JSFunctionBuilder::set_allocation_type(&raw mut t_1, allocation_type::kYoung),
                ));
            }
            // TODO(mythria): I don't think we need this here. PostInstantiation
            // already initializes feedback cell.
            JSFunction::InitializeFeedbackCell(isolate, result, &raw mut is_compiled_scope, true);
            if allow_eval_cache {
                // Make sure to cache this result.
                let new_feedback_cell = DirectHandle_FeedbackCell::new_Tagged_FeedbackCell(
                    JSFunction::raw_feedback_cell(result.op_arrow().op_arrow().op_arrow()),
                    isolate,
                );
                CompilationCache::UpdateEval(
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
                let mut t_2 = rt::room!(Factory_JSFunctionBuilder);
                Factory_JSFunctionBuilder::ctor(&raw mut t_2, isolate, shared_info, context);
                result = DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(
                    Factory_JSFunctionBuilder::set_allocation_type(&raw mut t_2, allocation_type::kYoung),
                ));
            }
            // TODO(mythria): I don't think we need this here. PostInstantiation
            // already initializes feedback cell.
            JSFunction::InitializeFeedbackCell(isolate, result, &raw mut is_compiled_scope, true);
            if allow_eval_cache {
                CompilationCache::PutEval(compilation_cache, source, outer_info, result, eval_cache_position);
            }
            if Isolate::dynamic_script_callback(isolate).is_some()
                && !SharedFunctionInfo::IsUserJavaScript(
                    Script::eval_from_shared(script.op_arrow().op_arrow()).op_arrow(),
                )
            {
                let _state = rt::scoped(VMState_6::new(isolate));
                let native_context = DirectHandle_NativeContext::new_Tagged_NativeContext(
                    Context::native_context(context.op_arrow().op_arrow().op_arrow()),
                    isolate,
                );
                rt::known(Isolate::dynamic_script_callback(isolate))(
                    rt::same_bytes(Utils::ToLocal_DirectHandle_NativeContext(native_context)),
                    Script::id(script.op_arrow().op_arrow()),
                );
            }
        }
        rt::check!(is_compiled_scope.is_compiled(), V8_Fatal, c"is_compiled_scope.is_compiled()");
        MaybeDirectHandle_JSFunction::new_JSFunction_DirectHandle_JSFunction(result)
    }
}

// Check whether embedder allows code generation in this context.
// (via v8::Isolate::SetModifyCodeGenerationFromStringsCallback)
pub unsafe fn ModifyCodeGenerationFromStrings(
    isolate: *mut Isolate,
    context: DirectHandle_NativeContext,
    source: *mut Handle_Object,
    is_code_like: bool,
) -> bool {
    // Callback set. Run it, and use the return value as source, or block
    // execution if it's not set.
    let _state = rt::scoped(VMState_6::new(isolate));
    let mut result: ModifyCodeGenerationFromStringsResult = rt::known(Isolate::modify_code_gen_callback(isolate))(
        rt::same_bytes(Utils::ToLocal_DirectHandle_NativeContext(context)),
        rt::same_bytes(Utils::ToLocal_Handle_Object(*source)),
        is_code_like,
    );
    if result.codegen_allowed && !result.modified_source.IsEmpty() {
        // Use the new source (which might be the same as the old source).
        *source = Handle_Object::new_String_(Utils::OpenHandle_String__ptr(
            Local_String_::op_deref(&MaybeLocal_String_::ToLocalChecked(&raw mut result.modified_source)),
            false,
        ));
    }
    result.codegen_allowed
}

impl Compiler {
    // static
    pub unsafe fn ValidateDynamicCompilationSource(
        isolate: *mut Isolate,
        context: DirectHandle_NativeContext,
        original_source: Handle_Object,
        is_code_like: bool,
    ) -> pair_MaybeDirectHandle_String__bool {
        // Check if the context unconditionally allows code gen from strings.
        // allow_code_gen_from_strings can be many things, so we'll always check
        // against the 'false' literal, so that e.g. undefined and 'true' are treated
        // the same.
        if !IsFalse(Context::allow_code_gen_from_strings(context.op_arrow().op_arrow().op_arrow() as *const Context))
            && IsString(original_source.op_deref())
        {
            return pair_MaybeDirectHandle_String__bool::new_Handle_String__bool_0(
                Cast_String__Object_Handle(original_source, SourceLocation::CurrentIfDebug()),
                false,
            );
        }
        // Check if the context wants to block or modify this source object.
        // Double-check that we really have a string now.
        // (Let modify_code_gen_callback decide, if it's been set.)
        if Isolate::modify_code_gen_callback(isolate).is_some() {
            let mut modified_source = original_source;
            if !ModifyCodeGenerationFromStrings(isolate, context, &raw mut modified_source, is_code_like) {
                return pair_MaybeDirectHandle_String__bool::new_MaybeHandle_String__bool_0(
                    MaybeHandle_String_::new(),
                    false,
                );
            }
            if !IsString(modified_source.op_deref()) {
                return pair_MaybeDirectHandle_String__bool::new_MaybeHandle_String__bool_0(
                    MaybeHandle_String_::new(),
                    true,
                );
            }
            return pair_MaybeDirectHandle_String__bool::new_Handle_String__bool_0(
                Cast_String__Object_Handle(modified_source, SourceLocation::CurrentIfDebug()),
                false,
            );
        }
        if !IsFalse(Context::allow_code_gen_from_strings(context.op_arrow().op_arrow().op_arrow() as *const Context))
            && Object::IsCodeLike(original_source.op_deref(), isolate)
        {
            // Codegen is unconditionally allowed, and we're been given a CodeLike
            // object. Stringify.
            let stringified_source = Object::ToString_Object_Handle(isolate, original_source);
            return pair_MaybeDirectHandle_String__bool::new_MaybeHandle_String__ref_bool_0(
                stringified_source,
                stringified_source.base.is_null(),
            );
        }
        // If unconditional codegen was disabled, and no callback defined, we block
        // strings and allow all other objects.
        pair_MaybeDirectHandle_String__bool::new_MaybeHandle_String__bool_0(
            MaybeHandle_String_::new(),
            !IsString(original_source.op_deref()),
        )
    }

    // static
    pub unsafe fn GetFunctionFromValidatedString(
        isolate: *mut Isolate,
        native_context: DirectHandle_NativeContext,
        source: MaybeDirectHandle_String_,
        restriction: ParseRestriction,
        parameters_end_pos: i32,
    ) -> MaybeDirectHandle_JSFunction {
        // Raise an EvalError if we did not receive a string.
        if source.is_null() {
            let error_message = Context::ErrorMessageForCodeGenerationFromStrings(
                native_context.op_arrow().op_arrow().op_arrow() as *mut Context,
            );
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewEvalError_Handle_Object(
                        Isolate::factory(isolate__),
                        message_template::kCodeGenFromStrings,
                        error_message,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSFunction::new_NullMaybeType(kNullMaybe);
        }
        // Compile source string in the native context.
        let eval_position: i32 = kNoSourcePosition;
        let outer_info = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            JSFunction::shared(
                Context::empty_function(native_context.op_arrow().op_arrow().op_arrow() as *const Context).op_arrow(),
            ),
            isolate,
        );
        Self::GetFunctionFromEval(
            isolate,
            source.ToHandleChecked(),
            outer_info,
            DirectHandle_Context::new_NativeContext_DirectHandle_NativeContext(native_context),
            language_mode::kSloppy,
            restriction,
            parameters_end_pos,
            eval_position,
            parsing_while_debugging::kNo,
            false,
        )
    }

    // static
    pub unsafe fn GetFunctionFromString(
        isolate: *mut Isolate,
        context: DirectHandle_NativeContext,
        source: Handle_Object,
        parameters_end_pos: i32,
        is_code_like: bool,
    ) -> MaybeDirectHandle_JSFunction {
        let validated_source = Self::ValidateDynamicCompilationSource(isolate, context, source, is_code_like).first;
        Self::GetFunctionFromValidatedString(
            isolate,
            context,
            validated_source,
            ONLY_SINGLE_FUNCTION_LITERAL,
            parameters_end_pos,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCompileTimerScope {
    pub isolate_: *mut Isolate,
    pub histogram_scope_: LazyTimedHistogramScope,
    // TODO(leszeks): This timer is the sum of the other times, consider removing
    // it to save space.
    pub all_scripts_histogram_scope_: NestedTimedHistogramScope,
    pub script_type_histogram_scope_: NestedTimedHistogramScope,
    pub no_cache_reason_: ScriptCompiler_NoCacheReason,
    pub hit_isolate_cache_: bool,
    pub consuming_code_cache_: bool,
    pub consuming_code_cache_failed_: bool,
}

impl rt::Destroy for ScriptCompileTimerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScriptCompileTimerScope) { ScriptCompileTimerScope::dtor(this) }
}

// TODO(leszeks): There are too many blink-specific entries in this enum,
// figure out a way to push produce/hit-isolate-cache/consume/consume-failed
// back up the API and log them in blink instead.
pub type ScriptCompileTimerScope_CacheBehaviour = i32;
pub mod script_compile_timer_scope_cache_behaviour {
    pub const kProduceCodeCache: i32 = 0;
    pub const kHitIsolateCacheWhenNoCache: i32 = 1;
    pub const kConsumeCodeCache: i32 = 2;
    pub const kConsumeCodeCacheFailed: i32 = 3;
    pub const kNoCacheBecauseInlineScript: i32 = 4;
    pub const kNoCacheBecauseScriptTooSmall: i32 = 5;
    pub const kNoCacheBecauseCacheTooCold: i32 = 6;
    pub const kNoCacheNoReason: i32 = 7;
    pub const kNoCacheBecauseNoResource: i32 = 8;
    pub const kNoCacheBecauseInspector: i32 = 9;
    pub const kNoCacheBecauseCachingDisabled: i32 = 10;
    pub const kNoCacheBecauseModule: i32 = 11;
    pub const kNoCacheBecauseStreamingSource: i32 = 12;
    pub const kNoCacheBecauseV8Extension: i32 = 13;
    pub const kHitIsolateCacheWhenProduceCodeCache: i32 = 14;
    pub const kHitIsolateCacheWhenConsumeCodeCache: i32 = 15;
    pub const kNoCacheBecauseExtensionModule: i32 = 16;
    pub const kNoCacheBecausePacScript: i32 = 17;
    pub const kNoCacheBecauseInDocumentWrite: i32 = 18;
    pub const kNoCacheBecauseResourceWithNoCacheHandler: i32 = 19;
    pub const kHitIsolateCacheWhenStreamingSource: i32 = 20;
    pub const kNoCacheBecauseStaticCodeCache: i32 = 21;
    pub const kNoCacheBecauseInlineScriptCacheTooCold: i32 = 22;
    pub const kCount: i32 = 23;
}

impl ScriptCompileTimerScope {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        no_cache_reason: ScriptCompiler_NoCacheReason,
        script_type: ScriptType,
        compilation_details: *mut ScriptCompiler_CompilationDetails,
    ) {
        (*this).isolate_ = isolate;
        (*this).histogram_scope_ =
            LazyTimedHistogramScope::new(&raw mut (*compilation_details).foreground_time_in_microseconds);
        NestedTimedHistogramScope::ctor(
            &raw mut (*this).all_scripts_histogram_scope_,
            Counters::compile_script(Isolate::counters(isolate)),
            std::ptr::null_mut::<Isolate>(),
        );
        NestedTimedHistogramScope::ctor(
            &raw mut (*this).script_type_histogram_scope_,
            if script_type == script_type::kModule {
                Counters::compile_script_module(Isolate::counters(isolate))
            } else {
                Counters::compile_script_classic(Isolate::counters(isolate))
            },
            std::ptr::null_mut::<Isolate>(),
        );
        (*this).no_cache_reason_ = no_cache_reason;
        (*this).hit_isolate_cache_ = false;
        (*this).consuming_code_cache_ = false;
        (*this).consuming_code_cache_failed_ = false;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let cache_behaviour = Self::GetCacheBehaviour(this);
        let cache_behaviour_histogram = Counters::compile_script_cache_behaviour(Isolate::counters((*this).isolate_));
        Histogram::AddSample(cache_behaviour_histogram, cache_behaviour);
        LazyTimedHistogramScope::set_histogram(
            &raw mut (*this).histogram_scope_,
            Self::GetCacheBehaviourTimedHistogram(this, cache_behaviour),
        );
        NestedTimedHistogramScope::dtor(&raw mut (*this).script_type_histogram_scope_);
        NestedTimedHistogramScope::dtor(&raw mut (*this).all_scripts_histogram_scope_);
        LazyTimedHistogramScope::dtor(&raw mut (*this).histogram_scope_);
    }

    #[inline]
    pub unsafe fn set_hit_isolate_cache(this: *mut Self) { (*this).hit_isolate_cache_ = true; }

    #[inline]
    pub unsafe fn set_consuming_code_cache(this: *mut Self) { (*this).consuming_code_cache_ = true; }

    #[inline]
    pub unsafe fn set_consuming_code_cache_failed(this: *mut Self) { (*this).consuming_code_cache_failed_ = true; }

    #[inline]
    pub unsafe fn GetCacheBehaviour(this: *mut Self) -> ScriptCompileTimerScope_CacheBehaviour {
        if (*this).consuming_code_cache_ {
            if (*this).hit_isolate_cache_ {
                return script_compile_timer_scope_cache_behaviour::kHitIsolateCacheWhenConsumeCodeCache;
            } else if (*this).consuming_code_cache_failed_ {
                return script_compile_timer_scope_cache_behaviour::kConsumeCodeCacheFailed;
            }
            return script_compile_timer_scope_cache_behaviour::kConsumeCodeCache;
        }
        if (*this).hit_isolate_cache_ {
            // A roundabout way of knowing the embedder is going to produce a code
            // cache (which is done by a separate API call later) is to check whether
            // no_cache_reason_ is
            // ScriptCompiler::kNoCacheBecauseDeferredProduceCodeCache.
            if (*this).no_cache_reason_ as i32 == ScriptCompiler::kNoCacheBecauseDeferredProduceCodeCache as i32 {
                return script_compile_timer_scope_cache_behaviour::kHitIsolateCacheWhenProduceCodeCache;
            } else if (*this).no_cache_reason_ as i32 == ScriptCompiler::kNoCacheBecauseStreamingSource as i32 {
                return script_compile_timer_scope_cache_behaviour::kHitIsolateCacheWhenStreamingSource;
            }
            return script_compile_timer_scope_cache_behaviour::kHitIsolateCacheWhenNoCache;
        }
        match (*this).no_cache_reason_ {
            ScriptCompiler::kNoCacheBecauseInlineScript => {
                return script_compile_timer_scope_cache_behaviour::kNoCacheBecauseInlineScript;
            }
            ScriptCompiler::kNoCacheBecauseScriptTooSmall => {
                return script_compile_timer_scope_cache_behaviour::kNoCacheBecauseScriptTooSmall;
            }
            ScriptCompiler::kNoCacheBecauseCacheTooCold => {
                return script_compile_timer_scope_cache_behaviour::kNoCacheBecauseCacheTooCold;
            }
            ScriptCompiler::kNoCacheNoReason => return script_compile_timer_scope_cache_behaviour::kNoCacheNoReason,
            ScriptCompiler::kNoCacheBecauseNoResource => {
                return script_compile_timer_scope_cache_behaviour::kNoCacheBecauseNoResource;
            }
            ScriptCompiler::kNoCacheBecauseInspector => {
                return script_compile_timer_scope_cache_behaviour::kNoCacheBecauseInspector;
            }
            ScriptCompiler::kNoCacheBecauseCachingDisabled => {
                return script_compile_timer_scope_cache_behaviour::kNoCacheBecauseCachingDisabled;
            }
            ScriptCompiler::kNoCacheBecauseModule => {
                return script_compile_timer_scope_cache_behaviour::kNoCacheBecauseModule;
            }
            ScriptCompiler::kNoCacheBecauseStreamingSource => {
                return script_compile_timer_scope_cache_behaviour::kNoCacheBecauseStreamingSource;
            }
            ScriptCompiler::kNoCacheBecauseV8Extension => {
                return script_compile_timer_scope_cache_behaviour::kNoCacheBecauseV8Extension;
            }
            ScriptCompiler::kNoCacheBecauseExtensionModule => {
                return script_compile_timer_scope_cache_behaviour::kNoCacheBecauseExtensionModule;
            }
            ScriptCompiler::kNoCacheBecausePacScript => {
                return script_compile_timer_scope_cache_behaviour::kNoCacheBecausePacScript;
            }
            ScriptCompiler::kNoCacheBecauseInDocumentWrite => {
                return script_compile_timer_scope_cache_behaviour::kNoCacheBecauseInDocumentWrite;
            }
            ScriptCompiler::kNoCacheBecauseResourceWithNoCacheHandler => {
                return script_compile_timer_scope_cache_behaviour::kNoCacheBecauseResourceWithNoCacheHandler;
            }
            ScriptCompiler::kNoCacheBecauseDeferredProduceCodeCache => {
                return script_compile_timer_scope_cache_behaviour::kProduceCodeCache;
            }
            ScriptCompiler::kNoCacheBecauseStaticCodeCache => {
                return script_compile_timer_scope_cache_behaviour::kNoCacheBecauseStaticCodeCache;
            }
            ScriptCompiler::kNoCacheBecauseInlineScriptCacheTooCold => {
                return script_compile_timer_scope_cache_behaviour::kNoCacheBecauseInlineScriptCacheTooCold;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn GetCacheBehaviourTimedHistogram(
        this: *mut Self,
        cache_behaviour: ScriptCompileTimerScope_CacheBehaviour,
    ) -> *mut TimedHistogram {
        match cache_behaviour {
            script_compile_timer_scope_cache_behaviour::kProduceCodeCache
            | script_compile_timer_scope_cache_behaviour::kHitIsolateCacheWhenProduceCodeCache => {
                return Counters::compile_script_with_produce_cache(Isolate::counters((*this).isolate_));
            }
            script_compile_timer_scope_cache_behaviour::kHitIsolateCacheWhenNoCache
            | script_compile_timer_scope_cache_behaviour::kHitIsolateCacheWhenConsumeCodeCache
            | script_compile_timer_scope_cache_behaviour::kHitIsolateCacheWhenStreamingSource => {
                return Counters::compile_script_with_isolate_cache_hit(Isolate::counters((*this).isolate_));
            }
            script_compile_timer_scope_cache_behaviour::kConsumeCodeCacheFailed => {
                return Counters::compile_script_consume_failed(Isolate::counters((*this).isolate_));
            }
            script_compile_timer_scope_cache_behaviour::kConsumeCodeCache => {
                return Counters::compile_script_with_consume_cache(Isolate::counters((*this).isolate_));
            }
            script_compile_timer_scope_cache_behaviour::kNoCacheBecauseStreamingSource => {
                return Counters::compile_script_streaming_finalization(Isolate::counters((*this).isolate_));
            }
            script_compile_timer_scope_cache_behaviour::kNoCacheBecauseInlineScript => {
                return Counters::compile_script_no_cache_because_inline_script(Isolate::counters((*this).isolate_));
            }
            script_compile_timer_scope_cache_behaviour::kNoCacheBecauseScriptTooSmall => {
                return Counters::compile_script_no_cache_because_script_too_small(Isolate::counters((*this).isolate_));
            }
            script_compile_timer_scope_cache_behaviour::kNoCacheBecauseCacheTooCold
            | script_compile_timer_scope_cache_behaviour::kNoCacheBecauseInlineScriptCacheTooCold => {
                return Counters::compile_script_no_cache_because_cache_too_cold(Isolate::counters((*this).isolate_));
            }
            script_compile_timer_scope_cache_behaviour::kNoCacheNoReason
            | script_compile_timer_scope_cache_behaviour::kNoCacheBecauseNoResource
            | script_compile_timer_scope_cache_behaviour::kNoCacheBecauseInspector
            | script_compile_timer_scope_cache_behaviour::kNoCacheBecauseCachingDisabled
            | script_compile_timer_scope_cache_behaviour::kNoCacheBecauseModule
            | script_compile_timer_scope_cache_behaviour::kNoCacheBecauseV8Extension
            | script_compile_timer_scope_cache_behaviour::kNoCacheBecauseExtensionModule
            | script_compile_timer_scope_cache_behaviour::kNoCacheBecausePacScript
            | script_compile_timer_scope_cache_behaviour::kNoCacheBecauseInDocumentWrite
            | script_compile_timer_scope_cache_behaviour::kNoCacheBecauseResourceWithNoCacheHandler
            | script_compile_timer_scope_cache_behaviour::kNoCacheBecauseStaticCodeCache => {
                return Counters::compile_script_no_cache_other(Isolate::counters((*this).isolate_));
            }
            script_compile_timer_scope_cache_behaviour::kCount => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub unsafe fn NewScript(
    isolate: *mut Isolate,
    parse_info: *mut ParseInfo,
    source: DirectHandle_String_,
    script_details: ScriptDetails,
    natives: NativesFlag,
) -> Handle_Script {
    // Create a script object describing the script to be compiled.
    let script = ParseInfo::CreateScript_Isolate(
        parse_info,
        isolate,
        source,
        MaybeDirectHandle_FixedArray::new_FixedArray_MaybeHandle_FixedArray(script_details.wrapped_arguments),
        script_details.origin_options,
        natives,
    );
    let mut no_gc = DisallowGarbageCollection::new();
    SetScriptFieldsFromDetails(isolate, script.op_deref(), &raw const script_details, &raw mut no_gc);
    if (*v8_flags.p()).log.to_bool() {
        V8FileLogger::ScriptDetails(Isolate::v8_file_logger(isolate), script.op_deref());
    }
    script
}

pub unsafe fn CompileScriptOnMainThread(
    flags: UnoptimizedCompileFlags,
    source: DirectHandle_String_,
    script_details: *const ScriptDetails,
    natives: NativesFlag,
    extension: *mut Extension,
    isolate: *mut Isolate,
    maybe_script: MaybeHandle_Script,
    is_compiled_scope: *mut IsCompiledScope,
    compile_hint_callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
    compile_hint_callback_data: *mut rt::c_void,
) -> MaybeDirectHandle_SharedFunctionInfo {
    let mut main_thread_timer = rt::room!(NestedTimedHistogramScope);
    NestedTimedHistogramScope::ctor(
        &raw mut main_thread_timer,
        Counters::compile_script_main_thread(Isolate::counters(isolate)),
        std::ptr::null_mut::<Isolate>(),
    );
    let _main_thread_timer = rt::guard(&raw mut main_thread_timer);
    let mut main_thread_script_type_timer = rt::room!(NestedTimedHistogramScope);
    NestedTimedHistogramScope::ctor(
        &raw mut main_thread_script_type_timer,
        if flags.is_module() {
            Counters::compile_script_main_thread_module(Isolate::counters(isolate))
        } else {
            Counters::compile_script_main_thread_classic(Isolate::counters(isolate))
        },
        std::ptr::null_mut::<Isolate>(),
    );
    let _main_thread_script_type_timer = rt::guard(&raw mut main_thread_script_type_timer);
    let mut compile_state = UnoptimizedCompileState::new();
    let _compile_state = rt::guard(&raw mut compile_state);
    rt::large!(reusable_state, ReusableUnoptimizedCompileState);
    ReusableUnoptimizedCompileState::ctor(reusable_state, isolate);
    let _reusable_state = rt::guard(reusable_state);
    rt::large!(parse_info, ParseInfo);
    ParseInfo::ctor(parse_info, isolate, flags, &raw mut compile_state, reusable_state);
    let _parse_info = rt::guard(parse_info);
    ParseInfo::set_extension(parse_info, extension);
    ParseInfo::SetCompileHintCallbackAndData(parse_info, compile_hint_callback, compile_hint_callback_data);
    let mut script = Handle_Script::new();
    if !maybe_script.ToHandle_Script(&raw mut script) {
        script = NewScript(isolate, parse_info, source, *script_details, natives);
    }
    MaybeDirectHandle_SharedFunctionInfo::new_SharedFunctionInfo_MaybeHandle_SharedFunctionInfo(
        Compiler::CompileToplevel(parse_info, script, isolate, is_compiled_scope),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressBackgroundCompileThread {
    pub base: ParkingThread,
    pub source_: Handle_String_,
    pub streamed_source_: ScriptCompiler_StreamedSource,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressBackgroundCompileThread_vtable {
    pub destroy: unsafe fn(*mut StressBackgroundCompileThread),
    pub delete: unsafe fn(*mut StressBackgroundCompileThread),
    pub Run: unsafe fn(*mut StressBackgroundCompileThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut StressBackgroundCompileThread),
    pub Dispatch: unsafe fn(*mut StressBackgroundCompileThread),
}

impl rt::Destroy for StressBackgroundCompileThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut StressBackgroundCompileThread) { StressBackgroundCompileThread::dtor(this) }
}

pub static StressBackgroundCompileThread_VTABLE: rt::Const<(rt::VTable<StressBackgroundCompileThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StressBackgroundCompileThread_vtable {
            destroy: StressBackgroundCompileThread::dtor,
            delete: |p0| unsafe {
                StressBackgroundCompileThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: StressBackgroundCompileThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
        },
    },));

impl StressBackgroundCompileThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const StressBackgroundCompileThread_VTABLE.0.0.slots as *const rt::Table;
        ScriptCompiler_StreamedSource::dtor(&raw mut (*this).streamed_source_);
        ParkingThread::dtor(this as *mut ParkingThread);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        source: Handle_String_,
        script_details: *const ScriptDetails,
    ) {
        ParkingThread::ctor(
            this as *mut ParkingThread,
            &Thread_Options::new_i8_ptr_i32(c"StressBackgroundCompileThread".as_ptr(), 2 * MB),
        );
        *(this as *mut *const rt::Table) =
            &raw const StressBackgroundCompileThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).source_ = source;
        ScriptCompiler_StreamedSource::ctor_unique_ptr_ExternalSourceStream(
            &raw mut (*this).streamed_source_,
            unique_ptr_ExternalSourceStream::new_SourceStream_e948(
                &mut rt::scoped(make_unique_SourceStream_c1a8(source, isolate)).0,
            ),
            ScriptCompiler_StreamedSource::TWO_BYTE,
        );
        let type_: ScriptType =
            if (*script_details).origin_options.IsModule() { script_type::kModule } else { script_type::kClassic };
        {
            rt::temp!(t_2, unique_ptr_BackgroundCompileTask);
            *t_2.p() = make_unique_316b(
                Self::data(this),
                isolate,
                type_,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler_StreamedSource::compilation_details(&raw mut (*this).streamed_source_),
            );
            let a_1 = t_2.live();
            unique_ptr_BackgroundCompileTask::op_assign(&raw mut (*Self::data(this)).task, a_1)
        };
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) { BackgroundCompileTask::Run((*Self::data(this)).task.op_arrow()); }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut ScriptStreamingData {
        ScriptCompiler_StreamedSource::impl_(&raw const (*this).streamed_source_)
    }
}

// Dummy external source stream which returns the whole source in one go.
// TODO(leszeks): Also test chunking the data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressBackgroundCompileThread_SourceStream {
    pub base: ScriptCompiler_ExternalSourceStream,
    pub source_length_: u32,
    pub source_buffer_: __Cr_unique_ptr_u16_array_96984,
    pub done_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressBackgroundCompileThread_SourceStream_vtable {
    pub destroy: unsafe fn(*mut StressBackgroundCompileThread_SourceStream),
    pub delete: unsafe fn(*mut StressBackgroundCompileThread_SourceStream),
    pub GetMoreData: unsafe fn(*mut StressBackgroundCompileThread_SourceStream, *mut *const u8) -> usize,
}

pub static StressBackgroundCompileThread_SourceStream_VTABLE: rt::Const<(
    rt::VTable<StressBackgroundCompileThread_SourceStream_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StressBackgroundCompileThread_SourceStream_vtable {
        destroy: StressBackgroundCompileThread_SourceStream::dtor,
        delete: |p0| unsafe {
            StressBackgroundCompileThread_SourceStream::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetMoreData: StressBackgroundCompileThread_SourceStream::GetMoreData,
    },
},));

impl StressBackgroundCompileThread_SourceStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const StressBackgroundCompileThread_SourceStream_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_u16_array_96984::dtor(&raw mut (*this).source_buffer_);
        ScriptCompiler_ExternalSourceStream::dtor(this as *mut ScriptCompiler_ExternalSourceStream);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, source: DirectHandle_String_, isolate: *mut Isolate) {
        *(this as *mut ScriptCompiler_ExternalSourceStream) = ScriptCompiler_ExternalSourceStream::new();
        (*this).base.base.vptr =
            &raw const StressBackgroundCompileThread_SourceStream_VTABLE.0.0.slots as *const rt::Table;
        (*this).source_buffer_ = __Cr_unique_ptr_u16_array_96984::new_default_delete_u16_array_0();
        (*this).done_ = false;
        (*this).source_length_ = String_::length(source.op_arrow().op_arrow().op_arrow());
        __Cr_unique_ptr_u16_array_96984::op_assign(
            &raw mut (*this).source_buffer_,
            &mut rt::scoped(make_unique_u16_array_0((*this).source_length_ as usize)).0,
        );
        String_::WriteToFlat_u16(source.op_deref(), (*this).source_buffer_.get(), 0, (*this).source_length_);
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
}

pub unsafe fn CanBackgroundCompile(
    script_details: *const ScriptDetails,
    extension: *mut Extension,
    compile_options: ScriptCompiler_CompileOptions,
    natives: NativesFlag,
) -> bool {
    // TODO(leszeks): Remove the module check once background compilation of
    // modules is supported.
    !(*script_details).origin_options.IsModule()
        && extension.is_null()
        && (*script_details).repl_mode == repl_mode::kNo
        && compile_options as i32 == ScriptCompiler::kNoCompileOptions as i32
        && natives as i32 == NOT_NATIVES_CODE as i32
}

pub unsafe fn CompilationExceptionIsRangeError(isolate: *mut Isolate, obj: DirectHandle_Object) -> bool {
    if !IsJSError(obj.op_deref()) {
        return false;
    }
    let js_obj = Cast_JSReceiver_Object_DirectHandle(obj, SourceLocation::CurrentIfDebug());
    let mut constructor = DirectHandle_JSReceiver::new();
    if !JSReceiver::GetConstructor(isolate, js_obj).ToHandle_JSReceiver(&raw mut constructor) {
        return false;
    }
    constructor.op_deref().base.base.op_eq_1_usize(Isolate::range_error_function(isolate).op_deref().base.base)
}

pub unsafe fn CompileScriptOnBothBackgroundAndMainThread(
    source: Handle_String_,
    script_details: *const ScriptDetails,
    isolate: *mut Isolate,
    is_compiled_scope: *mut IsCompiledScope,
) -> MaybeDirectHandle_SharedFunctionInfo {
    // Start a background thread compiling the script.
    rt::large!(background_compile_thread, StressBackgroundCompileThread);
    StressBackgroundCompileThread::ctor(background_compile_thread, isolate, source, script_details);
    let _background_compile_thread = rt::guard(background_compile_thread);
    let mut flags_copy =
        BackgroundCompileTask::flags((*StressBackgroundCompileThread::data(background_compile_thread)).task.op_arrow());
    rt::check!(Thread::Start(background_compile_thread as *mut Thread), V8_Fatal, c"background_compile_thread.Start()");
    let mut main_thread_maybe_result = MaybeDirectHandle_SharedFunctionInfo::new();
    let mut main_thread_had_stack_overflow: bool = false;
    // In parallel, compile on the main thread to flush out any data races.
    {
        let mut inner_is_compiled_scope = IsCompiledScope::new();
        // The background thread should also create any relevant exceptions, so we
        // can ignore the main-thread created ones.
        // TODO(leszeks): Maybe verify that any thrown (or unthrown) exceptions are
        // equivalent.
        let mut ignore_try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut ignore_try_catch, isolate as *mut crate::include::v8_isolate::Isolate);
        let _ignore_try_catch = rt::guard(&raw mut ignore_try_catch);
        UnoptimizedCompileFlags::set_script_id(&raw mut flags_copy, Script::kTemporaryScriptId);
        main_thread_maybe_result = CompileScriptOnMainThread(
            flags_copy,
            DirectHandle_String_::new_String_(source),
            script_details,
            NOT_NATIVES_CODE,
            std::ptr::null_mut::<Extension>(),
            isolate,
            MaybeHandle_Script::new(),
            &raw mut inner_is_compiled_scope,
            None,
            std::ptr::null_mut::<rt::c_void>(),
        );
        if main_thread_maybe_result.is_null() {
            // Assume all range errors are stack overflows.
            main_thread_had_stack_overflow =
                CompilationExceptionIsRangeError(isolate, direct_handle_Object(Isolate::exception(isolate), isolate));
            Isolate::clear_exception(isolate);
        }
    }
    // Join with background thread and finalize compilation.
    ParkingThread::ParkedJoin_LocalIsolate_ptr(
        background_compile_thread as *mut ParkingThread,
        Isolate::main_thread_local_isolate(isolate),
    );
    let mut compilation_details = ScriptCompiler_CompilationDetails::new();
    let maybe_result = Compiler::GetSharedFunctionInfoForStreamedScript(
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
        rt::check!(main_thread_maybe_result.is_null(), V8_Fatal, c"main_thread_maybe_result.is_null()");
    } else {
        let _cmp = CmpEQImpl_bool_bool(maybe_result.is_null(), main_thread_maybe_result.is_null());
        rt::check!(_cmp, V8_Fatal, c"maybe_result.is_null() == main_thread_maybe_result.is_null()");
    }
    maybe_result
}

pub unsafe fn CategorizeLookupResult(
    lookup_result: *const CompilationCacheScriptLookupResult,
) -> ScriptCompiler_InMemoryCacheResult {
    if !CompilationCacheScriptLookupResult::toplevel_sfi(lookup_result).base.is_null() {
        script_compiler_in_memory_cache_result::kHit
    } else if !CompilationCacheScriptLookupResult::script(lookup_result).base.is_null() {
        script_compiler_in_memory_cache_result::kPartial
    } else {
        script_compiler_in_memory_cache_result::kMiss
    }
}

pub unsafe fn GetSharedFunctionInfoForScriptImpl(
    isolate: *mut Isolate,
    source: Handle_String_,
    script_details: *const ScriptDetails,
    extension: *mut Extension,
    cached_data: *mut AlignedCachedData,
    deserialize_task: *mut BackgroundDeserializeTask,
    compile_hint_callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
    compile_hint_callback_data: *mut rt::c_void,
    compile_options: ScriptCompiler_CompileOptions,
    no_cache_reason: ScriptCompiler_NoCacheReason,
    natives: NativesFlag,
    compilation_details: *mut ScriptCompiler_CompilationDetails,
) -> MaybeDirectHandle_SharedFunctionInfo {
    let script_type: ScriptType =
        if (*script_details).origin_options.IsModule() { script_type::kModule } else { script_type::kClassic };
    let mut compile_timer = rt::room!(ScriptCompileTimerScope);
    ScriptCompileTimerScope::ctor(&raw mut compile_timer, isolate, no_cache_reason, script_type, compilation_details);
    let _compile_timer = rt::guard(&raw mut compile_timer);
    if (compile_options as i32 & ScriptCompiler::kConsumeCodeCache as i32) != 0 {}
    if (compile_options as i32 & ScriptCompiler::kConsumeCompileHints as i32) != 0 {}
    (*compilation_details).background_time_in_microseconds = if !deserialize_task.is_null() {
        BackgroundDeserializeTask::background_time_in_microseconds(deserialize_task)
    } else {
        0
    };
    let language_mode = construct_language_mode((*v8_flags.p()).use_strict.to_bool());
    let compilation_cache = Isolate::compilation_cache(isolate);
    // For extensions or REPL mode scripts neither do a compilation cache lookup,
    // nor put the compilation result back into the cache.
    let use_compilation_cache: bool = extension.is_null() && (*script_details).repl_mode == repl_mode::kNo;
    let mut maybe_result = MaybeDirectHandle_SharedFunctionInfo::new();
    let mut maybe_script = MaybeHandle_Script::new();
    let mut is_compiled_scope = IsCompiledScope::new();
    if use_compilation_cache {
        let can_consume_code_cache: bool = (compile_options as i32 & ScriptCompiler::kConsumeCodeCache as i32) != 0
            && !Isolate::requires_bytecode_for_code_coverage(isolate);
        if can_consume_code_cache {
            ScriptCompileTimerScope::set_consuming_code_cache(&raw mut compile_timer);
        }
        // First check per-isolate compilation cache.
        let lookup_result = CompilationCache::LookupScript(compilation_cache, source, script_details, language_mode);
        (*compilation_details).in_memory_cache_result = CategorizeLookupResult(&raw const lookup_result);
        maybe_script = CompilationCacheScriptLookupResult::script(&raw const lookup_result);
        maybe_result = MaybeDirectHandle_SharedFunctionInfo::new_SharedFunctionInfo_MaybeHandle_SharedFunctionInfo(
            CompilationCacheScriptLookupResult::toplevel_sfi(&raw const lookup_result),
        );
        is_compiled_scope = CompilationCacheScriptLookupResult::is_compiled_scope(&raw const lookup_result);
        if !maybe_result.is_null() {
            ScriptCompileTimerScope::set_hit_isolate_cache(&raw mut compile_timer);
        } else if can_consume_code_cache {
            ScriptCompileTimerScope::set_consuming_code_cache(&raw mut compile_timer);
            // Then check cached code provided by embedder.
            let mut timer = rt::room!(NestedTimedHistogramScope);
            NestedTimedHistogramScope::ctor(
                &raw mut timer,
                Counters::compile_deserialize(Isolate::counters(isolate)),
                std::ptr::null_mut::<Isolate>(),
            );
            let _timer = rt::guard(&raw mut timer);
            let mut script_type_timer = rt::room!(NestedTimedHistogramScope);
            NestedTimedHistogramScope::ctor(
                &raw mut script_type_timer,
                if script_type == script_type::kModule {
                    Counters::compile_deserialize_module(Isolate::counters(isolate))
                } else {
                    Counters::compile_deserialize_classic(Isolate::counters(isolate))
                },
                std::ptr::null_mut::<Isolate>(),
            );
            let _script_type_timer = rt::guard(&raw mut script_type_timer);
            if !deserialize_task.is_null() {
                // If there's a cache consume task, finish it.
                maybe_result = BackgroundDeserializeTask::Finish(
                    deserialize_task,
                    isolate,
                    DirectHandle_String_::new_String_(source),
                    script_details,
                );
            } else {
                let mut main_thread_timer = rt::room!(NestedTimedHistogramScope);
                NestedTimedHistogramScope::ctor(
                    &raw mut main_thread_timer,
                    Counters::compile_deserialize_main_thread(Isolate::counters(isolate)),
                    std::ptr::null_mut::<Isolate>(),
                );
                let _main_thread_timer = rt::guard(&raw mut main_thread_timer);
                let mut main_thread_script_type_timer = rt::room!(NestedTimedHistogramScope);
                NestedTimedHistogramScope::ctor(
                    &raw mut main_thread_script_type_timer,
                    if script_type == script_type::kModule {
                        Counters::compile_deserialize_main_thread_module(Isolate::counters(isolate))
                    } else {
                        Counters::compile_deserialize_main_thread_classic(Isolate::counters(isolate))
                    },
                    std::ptr::null_mut::<Isolate>(),
                );
                let _main_thread_script_type_timer = rt::guard(&raw mut main_thread_script_type_timer);
                maybe_result = CodeSerializer::Deserialize(
                    isolate,
                    cached_data,
                    DirectHandle_String_::new_String_(source),
                    script_details,
                    MaybeDirectHandle_Script::new_Script_MaybeHandle_Script(maybe_script),
                );
            }
            let mut consuming_code_cache_succeeded: bool = false;
            let mut result = DirectHandle_SharedFunctionInfo::new();
            if maybe_result.ToHandle_SharedFunctionInfo(&raw mut result) {
                is_compiled_scope =
                    SharedFunctionInfo::is_compiled_scope_Isolate(result.op_arrow().op_arrow().op_arrow(), isolate);
                if is_compiled_scope.is_compiled() {
                    consuming_code_cache_succeeded = true;
                    // Promote to per-isolate compilation cache.
                    CompilationCache::PutScript(compilation_cache, source, language_mode, result);
                }
            }
            if !consuming_code_cache_succeeded {
                // Deserializer failed. Fall through to compile.
                ScriptCompileTimerScope::set_consuming_code_cache_failed(&raw mut compile_timer);
            }
        }
    }
    if maybe_result.is_null() {
        // No cache entry found compile the script.
        if (*v8_flags.p()).stress_background_compile.to_bool()
            && CanBackgroundCompile(script_details, extension, compile_options, natives)
        {
            // If the --stress-background-compile flag is set, do the actual
            // compilation on a background thread, and wait for its result.
            maybe_result =
                CompileScriptOnBothBackgroundAndMainThread(source, script_details, isolate, &raw mut is_compiled_scope);
        } else {
            let mut flags = UnoptimizedCompileFlags::ForToplevelCompile(
                isolate,
                natives as i32 == NOT_NATIVES_CODE as i32,
                language_mode,
                (*script_details).repl_mode,
                script_type,
                (*v8_flags.p()).lazy.to_bool(),
            );
            UnoptimizedCompileFlags::set_is_eager(
                &raw mut flags,
                (compile_options as i32 & ScriptCompiler::kEagerCompile as i32) != 0,
            );
            UnoptimizedCompileFlags::set_compile_hints_magic_enabled(
                &raw mut flags,
                (*v8_flags.p()).compile_hints_magic.to_bool()
                    || (compile_options as i32 & ScriptCompiler::kFollowCompileHintsMagicComment as i32) != 0,
            );
            UnoptimizedCompileFlags::set_compile_hints_per_function_magic_enabled(
                &raw mut flags,
                (*v8_flags.p()).compile_hints_magic.to_bool()
                    || (compile_options as i32 & ScriptCompiler::kFollowCompileHintsPerFunctionMagicComment as i32)
                        != 0,
            );
            let mut script = DirectHandle_Script::new();
            if maybe_script.ToHandle_Script_DirectHandle_Script_ptr(&raw mut script) {
                UnoptimizedCompileFlags::set_script_id(
                    &raw mut flags,
                    Script::id(script.op_arrow().op_arrow().op_arrow()),
                );
            }
            maybe_result = CompileScriptOnMainThread(
                flags,
                DirectHandle_String_::new_String_(source),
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
        let mut result = DirectHandle_SharedFunctionInfo::new();
        if use_compilation_cache && maybe_result.ToHandle_SharedFunctionInfo(&raw mut result) {
            CompilationCache::PutScript(compilation_cache, source, language_mode, result);
        } else if maybe_result.is_null() && natives as i32 != EXTENSION_CODE as i32 {
            Isolate::ReportPendingMessages(isolate, true);
        }
    }
    let mut result = DirectHandle_SharedFunctionInfo::new();
    if (compile_options as i32 & ScriptCompiler::kProduceCompileHints as i32) != 0
        && maybe_result.ToHandle_SharedFunctionInfo(&raw mut result)
    {
        Script::set_produce_compile_hints(
            Cast_Script_HeapObject_Tagged(
                SharedFunctionInfo::script(result.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            true,
        );
    }
    maybe_result
}

impl Compiler {
    pub unsafe fn GetSharedFunctionInfoForScript(
        isolate: *mut Isolate,
        source: Handle_String_,
        script_details: *const ScriptDetails,
        compile_options: ScriptCompiler_CompileOptions,
        no_cache_reason: ScriptCompiler_NoCacheReason,
        natives: NativesFlag,
        compilation_details: *mut ScriptCompiler_CompilationDetails,
    ) -> MaybeDirectHandle_SharedFunctionInfo {
        GetSharedFunctionInfoForScriptImpl(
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

    pub unsafe fn GetSharedFunctionInfoForScriptWithExtension(
        isolate: *mut Isolate,
        source: Handle_String_,
        script_details: *const ScriptDetails,
        extension: *mut Extension,
        compile_options: ScriptCompiler_CompileOptions,
        natives: NativesFlag,
        compilation_details: *mut ScriptCompiler_CompilationDetails,
    ) -> MaybeDirectHandle_SharedFunctionInfo {
        GetSharedFunctionInfoForScriptImpl(
            isolate,
            source,
            script_details,
            extension,
            std::ptr::null_mut::<AlignedCachedData>(),
            std::ptr::null_mut::<BackgroundDeserializeTask>(),
            None,
            std::ptr::null_mut::<rt::c_void>(),
            compile_options,
            ScriptCompiler::kNoCacheBecauseV8Extension,
            natives,
            compilation_details,
        )
    }

    pub unsafe fn GetSharedFunctionInfoForScriptWithCachedData(
        isolate: *mut Isolate,
        source: Handle_String_,
        script_details: *const ScriptDetails,
        cached_data: *mut AlignedCachedData,
        compile_options: ScriptCompiler_CompileOptions,
        no_cache_reason: ScriptCompiler_NoCacheReason,
        natives: NativesFlag,
        compilation_details: *mut ScriptCompiler_CompilationDetails,
    ) -> MaybeDirectHandle_SharedFunctionInfo {
        GetSharedFunctionInfoForScriptImpl(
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

    pub unsafe fn GetSharedFunctionInfoForScriptWithDeserializeTask(
        isolate: *mut Isolate,
        source: Handle_String_,
        script_details: *const ScriptDetails,
        deserialize_task: *mut BackgroundDeserializeTask,
        compile_options: ScriptCompiler_CompileOptions,
        no_cache_reason: ScriptCompiler_NoCacheReason,
        natives: NativesFlag,
        compilation_details: *mut ScriptCompiler_CompilationDetails,
    ) -> MaybeDirectHandle_SharedFunctionInfo {
        GetSharedFunctionInfoForScriptImpl(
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

    pub unsafe fn GetSharedFunctionInfoForScriptWithCompileHints(
        isolate: *mut Isolate,
        source: Handle_String_,
        script_details: *const ScriptDetails,
        compile_hint_callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
        compile_hint_callback_data: *mut rt::c_void,
        compile_options: ScriptCompiler_CompileOptions,
        no_cache_reason: ScriptCompiler_NoCacheReason,
        natives: NativesFlag,
        compilation_details: *mut ScriptCompiler_CompilationDetails,
    ) -> MaybeDirectHandle_SharedFunctionInfo {
        GetSharedFunctionInfoForScriptImpl(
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

    // static
    pub unsafe fn GetWrappedFunction(
        isolate: *mut Isolate,
        source: Handle_String_,
        context: DirectHandle_Context,
        script_details: *const ScriptDetails,
        cached_data: *mut AlignedCachedData,
        compile_options: ScriptCompiler_CompileOptions,
        no_cache_reason: ScriptCompiler_NoCacheReason,
    ) -> MaybeDirectHandle_JSFunction {
        let mut compilation_details = ScriptCompiler_CompilationDetails::new();
        let mut compile_timer = rt::room!(ScriptCompileTimerScope);
        ScriptCompileTimerScope::ctor(
            &raw mut compile_timer,
            isolate,
            no_cache_reason,
            script_type::kClassic,
            &raw mut compilation_details,
        );
        let _compile_timer = rt::guard(&raw mut compile_timer);
        if (compile_options as i32 & ScriptCompiler::kConsumeCodeCache as i32) != 0 {}
        let language_mode = construct_language_mode((*v8_flags.p()).use_strict.to_bool());
        let mut maybe_result = MaybeDirectHandle_SharedFunctionInfo::new();
        let mut result = DirectHandle_SharedFunctionInfo::new();
        let mut script = Handle_Script::new();
        let mut is_compiled_scope = IsCompiledScope::new();
        let can_consume_code_cache: bool = (compile_options as i32 & ScriptCompiler::kConsumeCodeCache as i32) != 0
            && !Isolate::requires_bytecode_for_code_coverage(isolate);
        let compilation_cache = Isolate::compilation_cache(isolate);
        // First check per-isolate compilation cache.
        let lookup_result = CompilationCache::LookupScript(compilation_cache, source, script_details, language_mode);
        maybe_result = MaybeDirectHandle_SharedFunctionInfo::new_SharedFunctionInfo_MaybeHandle_SharedFunctionInfo(
            CompilationCacheScriptLookupResult::toplevel_sfi(&raw const lookup_result),
        );
        if maybe_result.ToHandle_SharedFunctionInfo(&raw mut result) {
            is_compiled_scope =
                SharedFunctionInfo::is_compiled_scope_Isolate(result.op_arrow().op_arrow().op_arrow(), isolate);
            ScriptCompileTimerScope::set_hit_isolate_cache(&raw mut compile_timer);
        } else if can_consume_code_cache {
            ScriptCompileTimerScope::set_consuming_code_cache(&raw mut compile_timer);
            // Then check cached code provided by embedder.
            let mut timer = rt::room!(NestedTimedHistogramScope);
            NestedTimedHistogramScope::ctor(
                &raw mut timer,
                Counters::compile_deserialize(Isolate::counters(isolate)),
                std::ptr::null_mut::<Isolate>(),
            );
            let _timer = rt::guard(&raw mut timer);
            let mut script_type_timer = rt::room!(NestedTimedHistogramScope);
            NestedTimedHistogramScope::ctor(
                &raw mut script_type_timer,
                Counters::compile_deserialize_classic(Isolate::counters(isolate)),
                std::ptr::null_mut::<Isolate>(),
            );
            let _script_type_timer = rt::guard(&raw mut script_type_timer);
            let mut main_thread_timer = rt::room!(NestedTimedHistogramScope);
            NestedTimedHistogramScope::ctor(
                &raw mut main_thread_timer,
                Counters::compile_deserialize_main_thread(Isolate::counters(isolate)),
                std::ptr::null_mut::<Isolate>(),
            );
            let _main_thread_timer = rt::guard(&raw mut main_thread_timer);
            let mut main_thread_script_type_timer = rt::room!(NestedTimedHistogramScope);
            NestedTimedHistogramScope::ctor(
                &raw mut main_thread_script_type_timer,
                Counters::compile_deserialize_main_thread_classic(Isolate::counters(isolate)),
                std::ptr::null_mut::<Isolate>(),
            );
            let _main_thread_script_type_timer = rt::guard(&raw mut main_thread_script_type_timer);
            maybe_result = CodeSerializer::Deserialize(
                isolate,
                cached_data,
                DirectHandle_String_::new_String_(source),
                script_details,
                MaybeDirectHandle_Script::new(),
            );
            let mut consuming_code_cache_succeeded: bool = false;
            if maybe_result.ToHandle_SharedFunctionInfo(&raw mut result) {
                is_compiled_scope =
                    SharedFunctionInfo::is_compiled_scope_Isolate(result.op_arrow().op_arrow().op_arrow(), isolate);
                if is_compiled_scope.is_compiled() {
                    consuming_code_cache_succeeded = true;
                    // Promote to per-isolate compilation cache.
                    CompilationCache::PutScript(compilation_cache, source, language_mode, result);
                }
            }
            if !consuming_code_cache_succeeded {
                // Deserializer failed. Fall through to compile.
                ScriptCompileTimerScope::set_consuming_code_cache_failed(&raw mut compile_timer);
            }
        }
        if maybe_result.is_null() {
            let mut main_thread_timer = rt::room!(NestedTimedHistogramScope);
            NestedTimedHistogramScope::ctor(
                &raw mut main_thread_timer,
                Counters::compile_script_main_thread(Isolate::counters(isolate)),
                std::ptr::null_mut::<Isolate>(),
            );
            let _main_thread_timer_2 = rt::guard(&raw mut main_thread_timer);
            let mut main_thread_script_type_timer = rt::room!(NestedTimedHistogramScope);
            NestedTimedHistogramScope::ctor(
                &raw mut main_thread_script_type_timer,
                Counters::compile_script_main_thread_classic(Isolate::counters(isolate)),
                std::ptr::null_mut::<Isolate>(),
            );
            let _main_thread_script_type_timer_2 = rt::guard(&raw mut main_thread_script_type_timer);
            let mut flags = UnoptimizedCompileFlags::ForToplevelCompile(
                isolate,
                true,
                language_mode,
                (*script_details).repl_mode,
                script_type::kClassic,
                (*v8_flags.p()).lazy.to_bool(),
            );
            UnoptimizedCompileFlags::set_is_eval(&raw mut flags, true);
            UnoptimizedCompileFlags::set_function_syntax_kind(&raw mut flags, function_syntax_kind::kWrapped);
            // TODO(delphick): Remove this and instead make the wrapped and wrapper
            // functions fully non-lazy instead thus preventing source positions from
            // being omitted.
            UnoptimizedCompileFlags::set_collect_source_positions(&raw mut flags, true);
            UnoptimizedCompileFlags::set_is_eager(
                &raw mut flags,
                (compile_options as i32 & ScriptCompiler::kEagerCompile as i32) != 0,
            );
            let mut compile_state = UnoptimizedCompileState::new();
            let _compile_state = rt::guard(&raw mut compile_state);
            rt::large!(reusable_state, ReusableUnoptimizedCompileState);
            ReusableUnoptimizedCompileState::ctor(reusable_state, isolate);
            let _reusable_state = rt::guard(reusable_state);
            rt::large!(parse_info, ParseInfo);
            ParseInfo::ctor(parse_info, isolate, flags, &raw mut compile_state, reusable_state);
            let _parse_info = rt::guard(parse_info);
            let mut maybe_outer_scope_info = MaybeDirectHandle_ScopeInfo::new();
            if !IsNativeContext_Tagged_HeapObject(context.op_deref().base) {
                maybe_outer_scope_info = MaybeDirectHandle_ScopeInfo::new_ScopeInfo_DirectHandle_ScopeInfo(
                    direct_handle_ScopeInfo(Context::scope_info(context.op_arrow().op_arrow().op_arrow()), isolate),
                );
            }
            script = NewScript(
                isolate,
                parse_info,
                DirectHandle_String_::new_String_(source),
                *script_details,
                NOT_NATIVES_CODE,
            );
            let mut top_level = DirectHandle_SharedFunctionInfo::new();
            maybe_result = MaybeDirectHandle_SharedFunctionInfo::new_SharedFunctionInfo_MaybeHandle_SharedFunctionInfo(
                CompileToplevel(parse_info, script, maybe_outer_scope_info, isolate, &raw mut is_compiled_scope),
            );
            if maybe_result.is_null() {
                Isolate::ReportPendingMessages(isolate, true);
            }
            if !maybe_result.To_SharedFunctionInfo(&raw mut top_level) {
                return MaybeDirectHandle_JSFunction::new_NullMaybeType(kNullMaybe);
            }
            let mut infos = rt::room!(SharedFunctionInfo_ScriptIterator);
            SharedFunctionInfo_ScriptIterator::ctor_Isolate_ptr(&raw mut infos, isolate, script.op_deref());
            let mut info = SharedFunctionInfo_ScriptIterator::Next(&raw mut infos);
            while !info.base.is_null() {
                if SharedFunctionInfo::is_wrapped(info.op_arrow()) {
                    result = direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140(info, isolate);
                    break;
                }
                info = SharedFunctionInfo_ScriptIterator::Next(&raw mut infos);
            }
            is_compiled_scope =
                SharedFunctionInfo::is_compiled_scope_Isolate(result.op_arrow().op_arrow().op_arrow(), isolate);
            script = Handle_Script::new_Tagged_Script_Isolate_ptr(
                Cast_Script_HeapObject_Tagged(
                    SharedFunctionInfo::script(result.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            // Add the result to the isolate cache if there's no context extension.
            if maybe_outer_scope_info.is_null() {
                CompilationCache::PutScript(compilation_cache, source, language_mode, result);
            }
        }
        {
            let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(&raw mut t_1, isolate, result, context);
            MaybeDirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(
                Factory_JSFunctionBuilder::set_allocation_type(&raw mut t_1, allocation_type::kYoung),
            ))
        }
    }

    // static
    pub unsafe fn GetSharedFunctionInfoForStreamedScript(
        isolate: *mut Isolate,
        source: Handle_String_,
        script_details: *const ScriptDetails,
        streaming_data: *mut ScriptStreamingData,
        is_compiled_scope: *mut IsCompiledScope,
        compilation_details: *mut ScriptCompiler_CompilationDetails,
    ) -> MaybeDirectHandle_SharedFunctionInfo {
        let mut compile_timer = rt::room!(ScriptCompileTimerScope);
        ScriptCompileTimerScope::ctor(
            &raw mut compile_timer,
            isolate,
            ScriptCompiler::kNoCacheBecauseStreamingSource,
            if (*script_details).origin_options.IsModule() { script_type::kModule } else { script_type::kClassic },
            compilation_details,
        );
        let _compile_timer = rt::guard(&raw mut compile_timer);
        let mut postpone = rt::room!(PostponeInterruptsScope);
        PostponeInterruptsScope::ctor(&raw mut postpone, isolate, StackGuard::ALL_INTERRUPTS);
        let _postpone = rt::guard(&raw mut postpone);
        let task: *mut BackgroundCompileTask = (*streaming_data).task.get();
        let mut maybe_result = MaybeDirectHandle_SharedFunctionInfo::new();
        let mut maybe_cached_script = MaybeDirectHandle_Script::new();
        // Check if compile cache already holds the SFI, if so no need to finalize
        // the code compiled on the background thread.
        let compilation_cache = Isolate::compilation_cache(isolate);
        let lookup_result = CompilationCache::LookupScript(
            compilation_cache,
            source,
            script_details,
            BackgroundCompileTask::flags(task).outer_language_mode(),
        );
        (*compilation_details).in_memory_cache_result = CategorizeLookupResult(&raw const lookup_result);
        IsCompiledScope::op_assign(
            is_compiled_scope,
            &mut CompilationCacheScriptLookupResult::is_compiled_scope(&raw const lookup_result),
        );
        if !CompilationCacheScriptLookupResult::toplevel_sfi(&raw const lookup_result).base.is_null() {
            maybe_result = MaybeDirectHandle_SharedFunctionInfo::new_SharedFunctionInfo_MaybeHandle_SharedFunctionInfo(
                CompilationCacheScriptLookupResult::toplevel_sfi(&raw const lookup_result),
            );
        }
        if !maybe_result.is_null() {
            ScriptCompileTimerScope::set_hit_isolate_cache(&raw mut compile_timer);
        } else {
            maybe_cached_script = MaybeDirectHandle_Script::new_Script_MaybeHandle_Script(
                CompilationCacheScriptLookupResult::script(&raw const lookup_result),
            );
        }
        if maybe_result.is_null() {
            maybe_result = MaybeDirectHandle_SharedFunctionInfo::new_SharedFunctionInfo_MaybeHandle_SharedFunctionInfo(
                BackgroundCompileTask::FinalizeScript(
                    task,
                    isolate,
                    DirectHandle_String_::new_String_(source),
                    script_details,
                    maybe_cached_script,
                ),
            );
            let mut result = DirectHandle_SharedFunctionInfo::new();
            if maybe_result.ToHandle_SharedFunctionInfo(&raw mut result) {
                // Get a new is_compiled_scope off the result before the task's data
                // (including the persistent handles owned by its IsCompiledScope) are
                // released.
                IsCompiledScope::op_assign(
                    is_compiled_scope,
                    &mut SharedFunctionInfo::is_compiled_scope_Isolate(
                        result.op_arrow().op_arrow().op_arrow(),
                        isolate,
                    ),
                );
                if BackgroundCompileTask::flags(task).produce_compile_hints() {
                    Script::set_produce_compile_hints(
                        Cast_Script_HeapObject_Tagged(
                            SharedFunctionInfo::script(result.op_arrow().op_arrow().op_arrow()),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                        true,
                    );
                }
                CompilationCache::PutScript(
                    compilation_cache,
                    source,
                    BackgroundCompileTask::flags(task).outer_language_mode(),
                    result,
                );
            }
        }
        ScriptStreamingData::Release(streaming_data);
        maybe_result
    }

    // static
    pub unsafe fn GetSharedFunctionInfo_Isolate(
        literal: *mut FunctionLiteral,
        script: DirectHandle_Script,
        isolate: *mut Isolate,
    ) -> DirectHandle_SharedFunctionInfo {
        // If we're parallel compiling functions, we might already have attached a SFI
        // to this literal.
        if !FunctionLiteral::shared_function_info(literal).base.is_null() {
            return DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(FunctionLiteral::shared_function_info(
                literal,
            ));
        }
        // Precondition: code has been parsed and scopes have been analyzed.
        let mut maybe_existing = MaybeDirectHandle_SharedFunctionInfo::new();
        // Find any previously allocated shared function info for the given literal.
        maybe_existing = MaybeDirectHandle_SharedFunctionInfo::new_SharedFunctionInfo_MaybeHandle_SharedFunctionInfo(
            Script::FindSharedFunctionInfo_Isolate(script, isolate, literal),
        );
        // If we found an existing shared function info, return it.
        let mut existing = DirectHandle_SharedFunctionInfo::new();
        if maybe_existing.ToHandle_SharedFunctionInfo(&raw mut existing) {
            // If the function has been uncompiled (bytecode flushed) it will have lost
            // any preparsed data. If we produced preparsed data during this compile for
            // this function, replace the uncompiled data with one that includes it.
            if !FunctionLiteral::produced_preparse_data(literal).is_null()
                && SharedFunctionInfo::HasUncompiledDataWithoutPreparseData(
                    existing.op_arrow().op_arrow().op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                )
            {
                let existing_uncompiled_data = DirectHandle_UncompiledData::new_Tagged_UncompiledData_Isolate_ptr(
                    SharedFunctionInfo::uncompiled_data(
                        existing.op_arrow().op_arrow().op_arrow(),
                        IsolateForSandbox::new_Isolate(isolate),
                    ),
                    isolate,
                );
                // Use existing uncompiled data's inferred name as it may be more
                // accurate than the literal we preparsed.
                let inferred_name = handle_String_(
                    UncompiledData::inferred_name(existing_uncompiled_data.op_arrow().op_arrow().op_arrow()),
                    isolate,
                );
                let this_1 = FunctionLiteral::produced_preparse_data(literal);
                let preparse_data: Handle_PreparseData =
                    ((**(this_1 as *const *const ProducedPreparseData_vtable)).Serialize)(this_1, isolate);
                let new_uncompiled_data = DirectHandle_UncompiledData::new_UncompiledDataWithPreparseData(
                    FactoryBase_Factory::NewUncompiledDataWithPreparseData(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        DirectHandle_String_::new_String_(inferred_name),
                        UncompiledData::start_position(existing_uncompiled_data.op_arrow().op_arrow().op_arrow()),
                        UncompiledData::end_position(existing_uncompiled_data.op_arrow().op_arrow().op_arrow()),
                        DirectHandle_PreparseData::new_PreparseData(preparse_data),
                    ),
                );
                SharedFunctionInfo::set_uncompiled_data(
                    existing.op_arrow().op_arrow().op_arrow(),
                    new_uncompiled_data.op_deref(),
                    UPDATE_WRITE_BARRIER,
                );
            }
            return existing;
        }
        // Allocate a shared function info object which will be compiled lazily.
        let result = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(
            FactoryBase_Factory::NewSharedFunctionInfoForLiteral(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                literal,
                script,
                false,
            ),
        );
        result
    }

    pub unsafe fn GetSharedFunctionInfo_LocalIsolate(
        literal: *mut FunctionLiteral,
        script: DirectHandle_Script,
        isolate: *mut LocalIsolate,
    ) -> DirectHandle_SharedFunctionInfo {
        // If we're parallel compiling functions, we might already have attached a SFI
        // to this literal.
        if !FunctionLiteral::shared_function_info(literal).base.is_null() {
            return DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(FunctionLiteral::shared_function_info(
                literal,
            ));
        }
        // Precondition: code has been parsed and scopes have been analyzed.
        let mut maybe_existing = MaybeDirectHandle_SharedFunctionInfo::new();
        // Find any previously allocated shared function info for the given literal.
        maybe_existing = MaybeDirectHandle_SharedFunctionInfo::new_SharedFunctionInfo_MaybeHandle_SharedFunctionInfo(
            Script::FindSharedFunctionInfo_LocalIsolate(script, isolate, literal),
        );
        // If we found an existing shared function info, return it.
        let mut existing = DirectHandle_SharedFunctionInfo::new();
        if maybe_existing.ToHandle_SharedFunctionInfo(&raw mut existing) {
            // If the function has been uncompiled (bytecode flushed) it will have lost
            // any preparsed data. If we produced preparsed data during this compile for
            // this function, replace the uncompiled data with one that includes it.
            if !FunctionLiteral::produced_preparse_data(literal).is_null()
                && SharedFunctionInfo::HasUncompiledDataWithoutPreparseData(
                    existing.op_arrow().op_arrow().op_arrow(),
                    IsolateForSandbox::new_LocalIsolate(isolate),
                )
            {
                let existing_uncompiled_data = DirectHandle_UncompiledData::new_Tagged_UncompiledData_LocalIsolate_ptr(
                    SharedFunctionInfo::uncompiled_data(
                        existing.op_arrow().op_arrow().op_arrow(),
                        IsolateForSandbox::new_LocalIsolate(isolate),
                    ),
                    isolate,
                );
                // Use existing uncompiled data's inferred name as it may be more
                // accurate than the literal we preparsed.
                let inferred_name = handle_String__LocalIsolate_ptr(
                    UncompiledData::inferred_name(existing_uncompiled_data.op_arrow().op_arrow().op_arrow()),
                    isolate,
                );
                let this_1 = FunctionLiteral::produced_preparse_data(literal);
                let preparse_data: Handle_PreparseData =
                    ((**(this_1 as *const *const ProducedPreparseData_vtable)).Serialize_2)(this_1, isolate);
                let new_uncompiled_data = DirectHandle_UncompiledData::new_UncompiledDataWithPreparseData(
                    FactoryBase_LocalFactory::NewUncompiledDataWithPreparseData(
                        LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                        DirectHandle_String_::new_String_(inferred_name),
                        UncompiledData::start_position(existing_uncompiled_data.op_arrow().op_arrow().op_arrow()),
                        UncompiledData::end_position(existing_uncompiled_data.op_arrow().op_arrow().op_arrow()),
                        DirectHandle_PreparseData::new_PreparseData(preparse_data),
                    ),
                );
                SharedFunctionInfo::set_uncompiled_data(
                    existing.op_arrow().op_arrow().op_arrow(),
                    new_uncompiled_data.op_deref(),
                    UPDATE_WRITE_BARRIER,
                );
            }
            return existing;
        }
        // Allocate a shared function info object which will be compiled lazily.
        let result = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(
            FactoryBase_LocalFactory::NewSharedFunctionInfoForLiteral(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                literal,
                script,
                false,
            ),
        );
        result
    }

    // static
    pub unsafe fn CompileOptimizedOSR(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        osr_offset: BytecodeOffset,
        mode: ConcurrencyMode,
        code_kind: CodeKind,
    ) -> MaybeHandle_Code {
        if Isolate::serializer_enabled(isolate) {
            return MaybeHandle_Code::new();
        }
        if SharedFunctionInfo::optimization_disabled(
            JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
            code_kind,
        ) {
            return MaybeHandle_Code::new();
        }
        // TODO(chromium:1031479): Currently, OSR triggering mechanism is tied to the
        // bytecode array. So, it might be possible to mark closure in one native
        // context and optimize a closure from a different native context. So check if
        // there is a feedback vector before OSRing. We don't expect this to happen
        // often.
        if !JSFunction::has_feedback_vector(function.op_arrow().op_arrow().op_arrow()) {
            return MaybeHandle_Code::new();
        }
        CompilerTracer::TraceOptimizeOSRStarted(isolate, function, osr_offset, mode);
        let result =
            GetOrCompileOptimized(isolate, function, mode, code_kind, osr_offset, compile_result_behavior::kDefault);
        if result.base.is_null() {
            CompilerTracer::TraceOptimizeOSRUnavailable(isolate, function, osr_offset, mode);
        } else {
            CompilerTracer::TraceOptimizeOSRAvailable(isolate, function, osr_offset, mode);
        }
        result
    }

    // static
    pub unsafe fn DisposeTurbofanCompilationJob(isolate: *mut Isolate, job: *mut TurbofanCompilationJob) {
        let function = DirectHandle_JSFunction::new_JSFunction(OptimizedCompilationInfo::closure(
            TurbofanCompilationJob::compilation_info(job),
        ));
        JSFunction::SetTieringInProgress(
            function.op_arrow().op_arrow().op_arrow(),
            isolate,
            false,
            OptimizedCompilationInfo::osr_offset(TurbofanCompilationJob::compilation_info(job)),
        );
        CompilerTracer::TraceFlushedTurbofanCompile(
            isolate,
            function,
            OptimizedCompilationInfo::is_osr(TurbofanCompilationJob::compilation_info(job)),
        );
    }

    // static
    pub unsafe fn FinalizeTurbofanCompilationJob(job: *mut TurbofanCompilationJob, isolate: *mut Isolate) {
        let _state = rt::scoped(VMState_4::new(isolate));
        let compilation_info = TurbofanCompilationJob::compilation_info(job);
        let _timer = rt::scoped(TimerEventScope_TimerEventRecompileSynchronous::new(isolate));
        let function = DirectHandle_JSFunction::new_JSFunction(OptimizedCompilationInfo::closure(compilation_info));
        let shared = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(OptimizedCompilationInfo::shared_info(
            compilation_info,
        ));
        let use_result: bool = !OptimizedCompilationInfo::discard_result_for_testing(compilation_info);
        let osr_offset = OptimizedCompilationInfo::osr_offset(compilation_info);
        if SharedFunctionInfo::HasBreakInfo(shared.op_arrow().op_arrow().op_arrow(), isolate) {
            Self::DisposeTurbofanCompilationJob(isolate, job);
            return;
        }
        // 1) Optimization on the concurrent thread may have failed.
        // 2) The function may have already been optimized by OSR.  Simply continue.
        //    Except when OSR already disabled optimization for some reason.
        // 3) The code may have already been invalidated due to dependency change.
        // 4) InstructionStream generation may have failed.
        if CompilationJob::state(job as *const CompilationJob) == compilation_job_state::kReadyToFinalize {
            if SharedFunctionInfo::optimization_disabled(
                shared.op_arrow().op_arrow().op_arrow(),
                code_kind::TURBOFAN_JS,
            ) {
                TurbofanCompilationJob::RetryOptimization(
                    job,
                    SharedFunctionInfo::disabled_optimization_reason(shared.op_arrow().op_arrow().op_arrow()),
                );
            } else if OptimizedCompilationJob::FinalizeJob(job as *mut OptimizedCompilationJob, isolate) as i32
                == CompilationJob::SUCCEEDED as i32
            {
                TurbofanCompilationJob::RecordCompilationStats(job, concurrency_mode::kConcurrent, isolate);
                TurbofanCompilationJob::RecordFunctionCompilation(job, log_event_listener_code_tag::kFunction, isolate);
                if use_result {
                    JSFunction::SetTieringInProgress(
                        function.op_arrow().op_arrow().op_arrow(),
                        isolate,
                        false,
                        OptimizedCompilationInfo::osr_offset(TurbofanCompilationJob::compilation_info(job)),
                    );
                    if IsOSR(osr_offset) {
                        OptimizedOSRCodeCache::Insert(
                            isolate,
                            OptimizedCompilationInfo::closure(compilation_info).op_deref(),
                            OptimizedCompilationInfo::osr_offset(compilation_info),
                            OptimizedCompilationInfo::code(compilation_info).op_deref(),
                            OptimizedCompilationInfo::function_context_specializing(compilation_info),
                        );
                    } else if !OptimizedCompilationInfo::function_context_specializing(compilation_info) {
                        SharedFunctionInfo::set_function_context_independent_compiled(
                            shared.op_arrow().op_arrow().op_arrow(),
                            true,
                        );
                    }
                    CompilerTracer::TraceCompletedJob(isolate, compilation_info);
                    if IsOSR(osr_offset) {
                        CompilerTracer::TraceOptimizeOSRFinished(isolate, function, osr_offset);
                    } else {
                        JSFunction::UpdateOptimizedCode(
                            function.op_arrow().op_arrow().op_arrow(),
                            isolate,
                            OptimizedCompilationInfo::code(compilation_info).op_deref(),
                            UPDATE_WRITE_BARRIER,
                        );
                    }
                }
                return;
            }
        }
        CompilerTracer::TraceAbortedJob(
            isolate,
            compilation_info,
            OptimizedCompilationJob::prepare_in_ms(job as *const OptimizedCompilationJob),
            OptimizedCompilationJob::execute_in_ms(job as *const OptimizedCompilationJob),
            OptimizedCompilationJob::finalize_in_ms(job as *const OptimizedCompilationJob),
        );
        if use_result {
            JSFunction::SetTieringInProgress(
                function.op_arrow().op_arrow().op_arrow(),
                isolate,
                false,
                OptimizedCompilationInfo::osr_offset(TurbofanCompilationJob::compilation_info(job)),
            );
        }
    }

    // static
    pub unsafe fn DisposeMaglevCompilationJob(job: *mut MaglevCompilationJob, isolate: *mut Isolate) {
        let function = DirectHandle_JSFunction::new_JSFunction(MaglevCompilationJob::function(job));
        CompilerTracer::TraceFlushedMaglevCompile(isolate, function, MaglevCompilationJob::is_osr(job));
        JSFunction::SetTieringInProgress(
            function.op_arrow().op_arrow().op_arrow(),
            isolate,
            false,
            MaglevCompilationJob::osr_offset(job),
        );
    }

    // static
    pub unsafe fn FinalizeMaglevCompilationJob(job: *mut MaglevCompilationJob, isolate: *mut Isolate) {
        let _state = rt::scoped(VMState_4::new(isolate));
        let function = DirectHandle_JSFunction::new_JSFunction(MaglevCompilationJob::function(job));
        let osr_offset = MaglevCompilationJob::osr_offset(job);
        if CompilationJob::state(job as *const CompilationJob) == compilation_job_state::kFailed {
            AbortMaglevCompilationJob(isolate, function, osr_offset, (*job).bailout_reason_);
            return;
        }
        if JSFunction::ActiveTierIsTurbofan(
            function.op_arrow().op_arrow().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ) && !MaglevCompilationJob::is_osr(job)
        {
            AbortMaglevCompilationJob(isolate, function, osr_offset, bailout_reason::kCancelled);
            return;
        }
        // Discard code compiled for a discarded native context without finalization.
        if NativeContext::IsDetached(JSFunction::native_context(function.op_arrow().op_arrow().op_arrow()).op_arrow()) {
            AbortMaglevCompilationJob(isolate, function, osr_offset, bailout_reason::kDetachedNativeContext);
            return;
        }
        let status = OptimizedCompilationJob::FinalizeJob(job as *mut OptimizedCompilationJob, isolate);
        if status as i32 == CompilationJob::SUCCEEDED as i32 {
            let shared = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
                JSFunction::shared(function.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            if SharedFunctionInfo::HasBreakInfo(shared.op_arrow().op_arrow().op_arrow(), isolate) {
                Self::DisposeMaglevCompilationJob(job, isolate);
                return;
            }
            let code = DirectHandle_Code::new_Code(MaglevCompilationJob::code(job).ToHandleChecked());
            if !MaglevCompilationJob::is_osr(job) {
                JSFunction::UpdateOptimizedCode(
                    MaglevCompilationJob::function(job).op_arrow().op_arrow(),
                    isolate,
                    code.op_deref(),
                    UPDATE_WRITE_BARRIER,
                );
            }
            if IsOSR(osr_offset) {
                OptimizedOSRCodeCache::Insert(
                    isolate,
                    function.op_deref(),
                    osr_offset,
                    code.op_deref(),
                    MaglevCompilationJob::specialize_to_function_context(job),
                );
            } else if !MaglevCompilationJob::specialize_to_function_context(job) {
                SharedFunctionInfo::set_function_context_independent_compiled(
                    shared.op_arrow().op_arrow().op_arrow(),
                    true,
                );
            }
            RecordMaglevFunctionCompilation(
                isolate,
                function,
                Cast_AbstractCode_Code_DirectHandle(code, SourceLocation::CurrentIfDebug()),
            );
            MaglevCompilationJob::RecordCompilationStats(job, isolate);
            if (*v8_flags.p()).profile_guided_optimization.to_bool()
                && SharedFunctionInfo::cached_tiering_decision(shared.op_arrow().op_arrow().op_arrow())
                    <= cached_tiering_decision::kEarlySparkplug
            {
                SharedFunctionInfo::set_cached_tiering_decision(
                    shared.op_arrow().op_arrow().op_arrow(),
                    cached_tiering_decision::kEarlyMaglev,
                );
            }
            CompilerTracer::TraceFinishMaglevCompile(
                isolate,
                function,
                MaglevCompilationJob::is_osr(job),
                OptimizedCompilationJob::prepare_in_ms(job as *const OptimizedCompilationJob),
                OptimizedCompilationJob::execute_in_ms(job as *const OptimizedCompilationJob),
                OptimizedCompilationJob::finalize_in_ms(job as *const OptimizedCompilationJob),
            );
            JSFunction::SetTieringInProgress(function.op_arrow().op_arrow().op_arrow(), isolate, false, osr_offset);
        } else {
            AbortMaglevCompilationJob(isolate, function, osr_offset, (*job).bailout_reason_);
        }
    }

    // static
    pub unsafe fn PostInstantiation(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        is_compiled_scope: *mut IsCompiledScope,
    ) {
        let shared = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            JSFunction::shared(function.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        // If code is compiled to bytecode, then allocate a
        // feedback and check for optimized code.
        if (*is_compiled_scope).is_compiled()
            && SharedFunctionInfo::HasBytecodeArray(shared.op_arrow().op_arrow().op_arrow())
        {
            // Don't reset budget if there is a closure feedback cell array already. We
            // are just creating a new closure that shares the same feedback cell.
            JSFunction::InitializeFeedbackCell(isolate, function, is_compiled_scope, false);
        }
        if SharedFunctionInfo::is_toplevel(shared.op_arrow().op_arrow().op_arrow())
            || SharedFunctionInfo::is_wrapped(shared.op_arrow().op_arrow().op_arrow())
        {
            // If it's a top-level script, report compilation to the debugger.
            let script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
                Cast_Script_HeapObject_Tagged(
                    SharedFunctionInfo::script(shared.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            Debug::OnAfterCompile(Isolate::debug(isolate), script);
            let mut trace_event_unique_category_group_enabled4797: *const u8 =
                Acquire_Load_isize(Compiler_PostInstantiation_trace_event_unique_atomic4797.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled4797.is_null() {
                let this_1 = TraceEventHelper::GetTracingController();
                trace_event_unique_category_group_enabled4797 =
                    ((**(this_1 as *const *const TracingController_vtable)).GetCategoryGroupEnabled)(
                        this_1,
                        c"disabled-by-default-devtools.v8-source-rundown".as_ptr(),
                    );
                Release_Store_isize(
                    Compiler_PostInstantiation_trace_event_unique_atomic4797.p(),
                    trace_event_unique_category_group_enabled4797 as usize as isize,
                );
            }
            let source_rundown_enabled: bool =
                (Relaxed_Load_i8(trace_event_unique_category_group_enabled4797 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0;
            if source_rundown_enabled {
                Script::TraceScriptRundown(script.op_arrow().op_arrow().op_arrow());
            }
            let mut trace_event_unique_category_group_enabled4802: *const u8 =
                Acquire_Load_isize(Compiler_PostInstantiation_trace_event_unique_atomic4802.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled4802.is_null() {
                let this_2 = TraceEventHelper::GetTracingController();
                trace_event_unique_category_group_enabled4802 =
                    ((**(this_2 as *const *const TracingController_vtable)).GetCategoryGroupEnabled)(
                        this_2,
                        c"disabled-by-default-devtools.v8-source-rundown-sources".as_ptr(),
                    );
                Release_Store_isize(
                    Compiler_PostInstantiation_trace_event_unique_atomic4802.p(),
                    trace_event_unique_category_group_enabled4802 as usize as isize,
                );
            }
            let source_rundown_sources_enabled: bool =
                (Relaxed_Load_i8(trace_event_unique_category_group_enabled4802 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0;
            if source_rundown_sources_enabled {
                Script::TraceScriptRundownSources(script.op_arrow().op_arrow().op_arrow());
            }
        }
    }
}

pub static Compiler_PostInstantiation_trace_event_unique_atomic4797: rt::Global<isize> = rt::Global::new(0);

pub static Compiler_PostInstantiation_trace_event_unique_atomic4802: rt::Global<isize> = rt::Global::new(0);

impl ScriptStreamingData {
    pub unsafe fn ctor(
        this: *mut Self,
        mut source_stream: unique_ptr_ExternalSourceStreamBase,
        encoding: ScriptCompiler_StreamedSource_Encoding,
    ) {
        let _source_stream = rt::guard(&raw mut source_stream);
        (*this).source_stream = unique_ptr_ExternalSourceStreamBase::new(&raw mut source_stream);
        (*this).encoding = encoding;
        (*this).task = unique_ptr_BackgroundCompileTask::new_d16f();
    }

    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_BackgroundCompileTask::dtor(&raw mut (*this).task);
        unique_ptr_ExternalSourceStreamBase::dtor(&raw mut (*this).source_stream);
    }

    pub unsafe fn Release(this: *mut Self) {
        unique_ptr_BackgroundCompileTask::reset(&raw mut (*this).task, std::ptr::null_mut::<BackgroundCompileTask>());
    }
}

#[inline]
pub unsafe fn IsMaglevEnabled() -> bool { (*v8_flags.p()).maglev.to_bool() }

#[inline]
pub unsafe fn IsMaglevOsrEnabled() -> bool { IsMaglevEnabled() && (*v8_flags.p()).maglev_osr.to_bool() }

// The V8 compiler API.
//
// This is the central hub for dispatching to the various compilers within V8.
// Logic for which compiler to choose and how to wire compilation results into
// the object heap should be kept inside this class.
//
// General strategy: Scripts are translated into anonymous functions w/o
// parameters which then can be executed. If the source code contains other
// functions, they might be compiled and allocated as part of the compilation
// of the source code or deferred for lazy compilation at a later point.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Compiler {
    pub _empty: u8,
}

pub type Compiler_ClearExceptionFlag = u32;
impl Compiler {
    pub const KEEP_EXCEPTION: Compiler_ClearExceptionFlag = 0;
    pub const CLEAR_EXCEPTION: Compiler_ClearExceptionFlag = 1;
}

// A base class for compilation jobs intended to run concurrent to the main
// thread. The current state of the job can be checked using {state()}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationJob_vtable {
    pub destroy: unsafe fn(*mut CompilationJob),
    pub delete: unsafe fn(*mut CompilationJob),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationJob {
    pub vptr: *const rt::Table,
    pub state_: CompilationJob_State,
}

pub static CompilationJob_VTABLE: rt::Const<(rt::VTable<CompilationJob_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilationJob_vtable {
        destroy: CompilationJob::dtor,
        delete: |p0| unsafe {
            CompilationJob::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

pub type CompilationJob_Status = u32;
impl CompilationJob {
    pub const SUCCEEDED: CompilationJob_Status = 0;
    pub const FAILED: CompilationJob_Status = 1;
    pub const RETRY_ON_MAIN_THREAD: CompilationJob_Status = 2;
}

pub type CompilationJob_State = i32;
pub mod compilation_job_state {
    pub const kReadyToPrepare: i32 = 0;
    pub const kReadyToExecute: i32 = 1;
    pub const kReadyToFinalize: i32 = 2;
    pub const kSucceeded: i32 = 3;
    pub const kFailed: i32 = 4;
}

impl CompilationJob {
    #[inline]
    pub unsafe fn new(initial_state: CompilationJob_State) -> Self {
        Self { vptr: &raw const CompilationJob_VTABLE.0.0.slots as *const rt::Table, state_: initial_state }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn state(this: *const Self) -> CompilationJob_State { (*this).state_ }

    #[inline]
    pub unsafe fn UpdateState(
        this: *mut Self,
        status: CompilationJob_Status,
        next_state: CompilationJob_State,
    ) -> CompilationJob_Status {
        match status {
            Self::SUCCEEDED => {
                (*this).state_ = next_state;
            }
            Self::FAILED => {
                (*this).state_ = compilation_job_state::kFailed;
            }
            Self::RETRY_ON_MAIN_THREAD => {
                // Don't change the state, we'll re-try on the main thread.
            }
            _ => {}
        }
        status
    }
}

// A base class for unoptimized compilation jobs.
//
// The job is split into two phases which are called in sequence on
// different threads and with different limitations:
//  1) ExecuteJob:   Runs concurrently. No heap allocation or handle derefs.
//  2) FinalizeJob:  Runs on main thread. No dependency changes.
//
// Either of phases can either fail or succeed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnoptimizedCompilationJob {
    pub base: CompilationJob,
    pub stack_limit_: usize,
    pub parse_info_: *mut ParseInfo,
    pub compilation_info_: *mut UnoptimizedCompilationInfo,
    pub time_taken_to_execute_: TimeDelta,
    pub time_taken_to_finalize_: TimeDelta,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnoptimizedCompilationJob_vtable {
    pub destroy: unsafe fn(*mut UnoptimizedCompilationJob),
    pub delete: unsafe fn(*mut UnoptimizedCompilationJob),
    pub ExecuteJobImpl: unsafe fn(*mut UnoptimizedCompilationJob) -> CompilationJob_Status,
    pub FinalizeJobImpl: unsafe fn(*mut UnoptimizedCompilationJob, usize, *mut Isolate) -> CompilationJob_Status,
    pub FinalizeJobImpl_2: unsafe fn(*mut UnoptimizedCompilationJob, usize, *mut LocalIsolate) -> CompilationJob_Status,
}

pub static UnoptimizedCompilationJob_VTABLE: rt::Const<(rt::VTable<UnoptimizedCompilationJob_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnoptimizedCompilationJob_vtable {
            destroy: UnoptimizedCompilationJob::dtor,
            delete: |p0| unsafe {
                UnoptimizedCompilationJob::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ExecuteJobImpl: |p0| rt::pure_virtual(),
            FinalizeJobImpl: |p0, p1, p2| rt::pure_virtual(),
            FinalizeJobImpl_2: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl UnoptimizedCompilationJob {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompilationJob::dtor(this as *mut CompilationJob); }

    #[inline]
    pub unsafe fn new(
        stack_limit: usize,
        parse_info: *mut ParseInfo,
        compilation_info: *mut UnoptimizedCompilationInfo,
    ) -> Self {
        let mut this = Self {
            base: CompilationJob::new(compilation_job_state::kReadyToExecute),
            stack_limit_: stack_limit,
            parse_info_: parse_info,
            compilation_info_: compilation_info,
            time_taken_to_execute_: TimeDelta::new(),
            time_taken_to_finalize_: TimeDelta::new(),
        };
        this.base.vptr = &raw const UnoptimizedCompilationJob_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn parse_info(this: *const Self) -> *mut ParseInfo { (*this).parse_info_ }

    #[inline]
    pub unsafe fn compilation_info(this: *const Self) -> *mut UnoptimizedCompilationInfo { (*this).compilation_info_ }

    #[inline]
    pub unsafe fn stack_limit(this: *const Self) -> usize { (*this).stack_limit_ }

    #[inline]
    pub unsafe fn time_taken_to_execute(this: *const Self) -> TimeDelta { (*this).time_taken_to_execute_ }

    #[inline]
    pub unsafe fn time_taken_to_finalize(this: *const Self) -> TimeDelta { (*this).time_taken_to_finalize_ }

    #[inline]
    pub unsafe fn ClearParseInfo(this: *mut Self) { (*this).parse_info_ = std::ptr::null_mut::<ParseInfo>(); }
}

// A base class for optimized compilation jobs.
//
// The job is split into three phases which are called in sequence on
// different threads and with different limitations:
//  1) PrepareJob:   Runs on main thread. No major limitations.
//  2) ExecuteJob:   Runs concurrently. No heap allocation or handle derefs.
//  3) FinalizeJob:  Runs on main thread. No dependency changes.
//
// Each of the three phases can either fail or succeed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizedCompilationJob {
    pub base: CompilationJob,
    pub time_taken_to_prepare_: TimeDelta,
    pub time_taken_to_execute_: TimeDelta,
    pub time_taken_to_finalize_: TimeDelta,
    pub timer_: ElapsedTimer,
    pub compiler_name_: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizedCompilationJob_vtable {
    pub destroy: unsafe fn(*mut OptimizedCompilationJob),
    pub delete: unsafe fn(*mut OptimizedCompilationJob),
    pub PrepareJobImpl: unsafe fn(*mut OptimizedCompilationJob, *mut Isolate) -> CompilationJob_Status,
    pub ExecuteJobImpl:
        unsafe fn(*mut OptimizedCompilationJob, *mut RuntimeCallStats, *mut LocalIsolate) -> CompilationJob_Status,
    pub FinalizeJobImpl: unsafe fn(*mut OptimizedCompilationJob, *mut Isolate) -> CompilationJob_Status,
}

pub static OptimizedCompilationJob_VTABLE: rt::Const<(rt::VTable<OptimizedCompilationJob_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OptimizedCompilationJob_vtable {
            destroy: OptimizedCompilationJob::dtor,
            delete: |p0| unsafe {
                OptimizedCompilationJob::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PrepareJobImpl: |p0, p1| rt::pure_virtual(),
            ExecuteJobImpl: |p0, p1, p2| rt::pure_virtual(),
            FinalizeJobImpl: |p0, p1| rt::pure_virtual(),
        },
    },));

impl OptimizedCompilationJob {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompilationJob::dtor(this as *mut CompilationJob); }

    #[inline]
    pub unsafe fn new(compiler_name: *const i8, initial_state: CompilationJob_State) -> Self {
        let mut this = Self {
            base: CompilationJob::new(initial_state),
            time_taken_to_prepare_: TimeDelta::new(),
            time_taken_to_execute_: TimeDelta::new(),
            time_taken_to_finalize_: TimeDelta::new(),
            timer_: ElapsedTimer::new(),
            compiler_name_: compiler_name,
        };
        this.base.vptr = &raw const OptimizedCompilationJob_VTABLE.0.0.slots as *const rt::Table;
        ElapsedTimer::Start(&raw mut this.timer_);
        this
    }

    #[inline]
    pub unsafe fn prepare_in_ms(this: *const Self) -> f64 {
        TimeDelta::InMillisecondsF(&raw const (*this).time_taken_to_prepare_)
    }

    #[inline]
    pub unsafe fn execute_in_ms(this: *const Self) -> f64 {
        TimeDelta::InMillisecondsF(&raw const (*this).time_taken_to_execute_)
    }

    #[inline]
    pub unsafe fn finalize_in_ms(this: *const Self) -> f64 {
        TimeDelta::InMillisecondsF(&raw const (*this).time_taken_to_finalize_)
    }

    #[inline]
    pub unsafe fn ElapsedTime(this: *const Self) -> TimeDelta { ElapsedTimer::Elapsed(&raw const (*this).timer_) }
}

// Thin wrapper to split off Turbofan-specific parts.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanCompilationJob {
    pub base: OptimizedCompilationJob,
    pub isolate_: *mut Isolate,
    pub compilation_info_: *mut OptimizedCompilationInfo,
    pub trace_id_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanCompilationJob_vtable {
    pub destroy: unsafe fn(*mut TurbofanCompilationJob),
    pub delete: unsafe fn(*mut TurbofanCompilationJob),
    pub PrepareJobImpl: unsafe fn(*mut TurbofanCompilationJob, *mut Isolate) -> CompilationJob_Status,
    pub ExecuteJobImpl:
        unsafe fn(*mut TurbofanCompilationJob, *mut RuntimeCallStats, *mut LocalIsolate) -> CompilationJob_Status,
    pub FinalizeJobImpl: unsafe fn(*mut TurbofanCompilationJob, *mut Isolate) -> CompilationJob_Status,
    pub FinalizeOrder: unsafe fn(*const TurbofanCompilationJob) -> i32,
}

pub static TurbofanCompilationJob_VTABLE: rt::Const<(rt::VTable<TurbofanCompilationJob_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurbofanCompilationJob_vtable {
            destroy: TurbofanCompilationJob::dtor,
            delete: |p0| unsafe {
                TurbofanCompilationJob::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PrepareJobImpl: |p0, p1| rt::pure_virtual(),
            ExecuteJobImpl: |p0, p1, p2| rt::pure_virtual(),
            FinalizeJobImpl: |p0, p1| rt::pure_virtual(),
            FinalizeOrder: TurbofanCompilationJob::FinalizeOrder,
        },
    },));

impl TurbofanCompilationJob {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { OptimizedCompilationJob::dtor(this as *mut OptimizedCompilationJob); }

    #[inline]
    pub unsafe fn compilation_info(this: *const Self) -> *mut OptimizedCompilationInfo { (*this).compilation_info_ }

    // Only used for concurrent builtin generation, which needs to be
    // deterministic and reproducible.
    #[inline]
    pub unsafe fn FinalizeOrder(this: *const Self) -> i32 { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizeUnoptimizedCompilationData {
    pub time_taken_to_execute_: TimeDelta,
    pub time_taken_to_finalize_: TimeDelta,
    pub function_handle_: Handle_SharedFunctionInfo,
    pub coverage_info_: MaybeHandle_CoverageInfo,
}

impl FinalizeUnoptimizedCompilationData {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        function_handle: Handle_SharedFunctionInfo,
        coverage_info: MaybeHandle_CoverageInfo,
        time_taken_to_execute: TimeDelta,
        time_taken_to_finalize: TimeDelta,
    ) -> Self {
        Self {
            time_taken_to_execute_: time_taken_to_execute,
            time_taken_to_finalize_: time_taken_to_finalize,
            function_handle_: function_handle,
            coverage_info_: coverage_info,
        }
    }

    #[inline]
    pub unsafe fn function_handle(this: *const Self) -> Handle_SharedFunctionInfo { (*this).function_handle_ }

    #[inline]
    pub unsafe fn coverage_info(this: *const Self) -> MaybeDirectHandle_CoverageInfo {
        MaybeDirectHandle_CoverageInfo::new_CoverageInfo((*this).coverage_info_)
    }

    #[inline]
    pub unsafe fn time_taken_to_execute(this: *const Self) -> TimeDelta { (*this).time_taken_to_execute_ }

    #[inline]
    pub unsafe fn time_taken_to_finalize(this: *const Self) -> TimeDelta { (*this).time_taken_to_finalize_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredFinalizationJobData {
    pub function_handle_: Handle_SharedFunctionInfo,
    pub job_: unique_ptr_UnoptimizedCompilationJob,
}

impl DeferredFinalizationJobData {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            function_handle_: (*p1).function_handle_,
            job_: unique_ptr_UnoptimizedCompilationJob::new(&raw mut (*p1).job_),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_UnoptimizedCompilationJob::dtor(&raw mut (*this).job_); }

    #[inline]
    pub unsafe fn new_Isolate_ptr(
        isolate: *mut Isolate,
        function_handle: DirectHandle_SharedFunctionInfo,
        mut job: unique_ptr_UnoptimizedCompilationJob,
    ) -> Self {
        let _job = rt::guard(&raw mut job);
        let this = Self {
            function_handle_: Handle_SharedFunctionInfo::new(),
            job_: unique_ptr_UnoptimizedCompilationJob::new_4508(),
        };
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn function_handle(self) -> Handle_SharedFunctionInfo { self.function_handle_ }

    #[inline]
    pub unsafe fn job(self) -> *mut UnoptimizedCompilationJob { self.job_.get() }
}

// A wrapper around a OptimizedCompilationInfo that detaches the Handles from
// the underlying PersistentHandlesScope and stores them in info_ on
// destruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationHandleScope {
    pub persistent_: PersistentHandlesScope,
    pub info_: *mut OptimizedCompilationInfo,
}

impl rt::Destroy for CompilationHandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompilationHandleScope) { CompilationHandleScope::dtor(this) }
}

impl CompilationHandleScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, info: *mut OptimizedCompilationInfo) {
        PersistentHandlesScope::ctor(&raw mut (*this).persistent_, isolate);
        (*this).info_ = info;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTask {
    // Data needed for parsing and compilation. These need to be initialized
    // before the compilation starts.
    pub isolate_for_local_isolate_: *mut Isolate,
    pub flags_: UnoptimizedCompileFlags,
    pub compile_state_: UnoptimizedCompileState,
    pub character_stream_: unique_ptr_Utf16CharacterStream,
    pub stack_size_: i32,
    pub worker_thread_runtime_call_stats_: *mut WorkerThreadRuntimeCallStats,
    pub timer_: *mut TimedHistogram,
    pub compilation_details_: *mut ScriptCompiler_CompilationDetails,
    // Data needed for merging onto the main thread after background finalization.
    pub persistent_handles_: unique_ptr_PersistentHandles,
    pub outer_function_sfi_: MaybeHandle_SharedFunctionInfo,
    pub script_: Handle_Script,
    pub is_compiled_scope_: IsCompiledScope,
    pub finalize_unoptimized_compilation_data_: FinalizeUnoptimizedCompilationDataList,
    pub jobs_to_retry_finalization_on_main_thread_: DeferredFinalizationJobDataList,
    pub use_counts_: SmallVector_UseCounterFeature_8,
    pub total_preparse_skipped_: i32,
    // The source is not available on the background thread, so the debug magic
    // comment values are created from these locations when finalizing.
    pub debug_magic_comment_locations_: Scanner_DebugMagicCommentLocations,
    // Single function data for top-level function compilation.
    pub input_shared_info_: MaybeHandle_SharedFunctionInfo,
    pub start_position_: i32,
    pub end_position_: i32,
    pub function_literal_id_: i32,
    pub compile_hint_callback_: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
    pub compile_hint_callback_data_: *mut rt::c_void,
}

impl BackgroundCompileTask {
    #[inline]
    pub unsafe fn NewPersistentHandle_256d(this: *mut Self, obj: Tagged_466b) -> Handle_82b7 {
        PersistentHandles::NewHandle_6a1a((*this).persistent_handles_.op_arrow(), obj)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_7fe3(this: *mut Self, obj: Tagged_c912) -> Handle_4195 {
        PersistentHandles::NewHandle_0c79((*this).persistent_handles_.op_arrow(), obj)
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> UnoptimizedCompileFlags { (*this).flags_ }
}

// Contains all data which needs to be transmitted between threads for
// background parsing and compiling and finalizing it on the main thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptStreamingData {
    // Internal implementation of v8::ScriptCompiler::StreamedSource.
    pub source_stream: unique_ptr_ExternalSourceStreamBase,
    pub encoding: ScriptCompiler_StreamedSource_Encoding,
    // Task that performs background parsing and compilation.
    pub task: unique_ptr_BackgroundCompileTask,
}

impl rt::Destroy for ScriptStreamingData {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScriptStreamingData) { ScriptStreamingData::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundDeserializeTask {
    pub isolate_for_local_isolate_: *mut Isolate,
    pub cached_data_: AlignedCachedData,
    pub off_thread_data_: OffThreadDeserializeData,
    pub background_merge_task_: BackgroundMergeTask,
    pub timer_: *mut TimedHistogram,
    pub background_time_in_microseconds_: isize,
}

impl BackgroundDeserializeTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BackgroundMergeTask::dtor(&raw mut (*this).background_merge_task_);
        OffThreadDeserializeData::dtor(&raw mut (*this).off_thread_data_);
        AlignedCachedData::dtor(&raw mut (*this).cached_data_);
    }

    #[inline]
    pub unsafe fn rejected(this: *const Self) -> bool { AlignedCachedData::rejected(&raw const (*this).cached_data_) }

    #[inline]
    pub unsafe fn background_time_in_microseconds(this: *const Self) -> isize {
        (*this).background_time_in_microseconds_
    }
}
