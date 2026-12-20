// Copyright 2006-2009 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/log-inl.h, src/logging/log.cc, src/logging/log.h

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::{fwrite, setvbuf};
use crate::include::v8_callbacks::{
    JitCodeEvent, JitCodeEvent_CodeType, JitCodeEvent_PositionType, JitCodeEvent_line_info_t,
    JitCodeEvent_wasm_source_info_t, LogEventStatus, kEnd, kJitCodeEventEnumExisting, kLog, kStart,
};
use crate::include::v8_internal::{KB, WrappedIterator_cab9, kNullAddress};
use crate::include::v8_local_handle::Local;
use crate::include::v8_platform::Platform;
use crate::include::v8_profiler::{
    CodeEventHandler, CodeEventHandler_vtable, CodeEventType, kBuiltinType, kBytecodeHandlerType, kCallbackType,
    kEvalType, kFunctionType, kHandlerType, kRegExpType, kRelocationType, kScriptType, kStubType,
};
use crate::include::v8_script::UnboundScript;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_unwinder::{IsIdle, LOGGING, RegisterState};
use crate::lib::__atomic::atomic::{__Cr_atomic_d82f7, __atomic_base_ForceState_0, __atomic_base_bool_0};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__hash_table::__hash_const_iterator_0cb0;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, make_unique_T_712, unique_ptr_JitLogger, unique_ptr_LogFile, unique_ptr_LowLevelLogger,
    unique_ptr_NameBuffer, unique_ptr_PerfBasicLogger, unique_ptr_PerfJitLogger, unique_ptr_Profiler,
    unique_ptr_SamplingThread, unique_ptr_Ticker, unique_ptr_wasm_source_info_t,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_BytecodeOffsetIterator_0, optional_VMState_9,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_51565, __Cr_op_ne_T_T_76893};
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, pair_d290};
use crate::lib::__vector::vector::{vector_61ba, vector_SharedLibraryAddress, vector_WasmFunction, vector_line_info_t};
use crate::lib::ios::{dec, hex};
use crate::lib::set::set_i32;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::unordered_set_b965;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag};
use crate::src::api::api::ToApiHandle;
use crate::src::base::atomicops::{Acquire_Load_i32, Relaxed_Load_i32, Relaxed_Store_i32, Release_Store_i32};
use crate::src::base::flags::Flags;
use crate::src::base::hashing::hash_combine;
use crate::src::base::lazy_instance::LazyRecursiveMutex;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::mutex::{LockGuard, Mutex, RecursiveMutex};
use crate::src::base::platform::platform::{OS, Thread, Thread_Options};
use crate::src::base::platform::platform_posix::OS_LogFileOpenMode;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::platform::wrappers::Fclose;
use crate::src::base::strings::SNPrintF;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::thread_id::ThreadId;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::baseline::bytecode_offset_iterator::BytecodeOffsetIterator;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::bailout_reason::GetBailoutReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::source_position::{InliningPosition, SourcePosition};
use crate::src::codegen::source_position_table::{SourcePositionTableIterator, SourcePositionTableIterator_IterationFilter};
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{DeoptimizeKind, ScriptEventType, kAcquireLoad, script_event_type};
use crate::src::copies::base::logging::CmpNEImpl_i32_i32;
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_JitLogger_0, make_unique_LogFile_41ad, make_unique_LowLevelLogger_0, make_unique_NameBuffer_0,
    make_unique_PerfBasicLogger_0, make_unique_PerfJitLogger_0, make_unique_Profiler_0, make_unique_SamplingThread_0,
    make_unique_Ticker_0,
};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReasonToString;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::diagnostics::perf_jit::PerfJitLogger;
use crate::src::execution::isolate::{Isolate, Isolate_PerIsolateThreadData};
use crate::src::execution::v8threads::ThreadManager;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleVector, Handle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
    internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::combined_heap::CombinedHeapObjectIterator;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{Heap, HeapObjectIterator};
use crate::src::heap::heap_layout::TrustedHeapLayout;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::init::v8::V8;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::{
    LogEventListener, LogEventListener_CodeTag, LogEventListener_Event, LogEventListener_vtable, Logger,
    log_event_listener_code_tag, log_event_listener_event,
};
use crate::src::logging::log_file::{LogFile, LogFile_MessageBuilder, LogSeparator, log_separator};
use crate::src::logging::tracing_flags::TracingFlags_runtime_stats;
use crate::src::objects::abstract_code::{AbstractCode, op_eq};
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    CheckedCast_Code_AbstractCode_Tagged, TryCast_5d64, TryCast_Name_HeapObject_Tagged,
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{
    CodeKind, CodeKindIsBuiltinOrJSFunction, CodeKindToMarker, CodeKindToString, code_kind,
};
use crate::src::objects::deoptimization_data::DeoptimizationData;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::{
    HeapObject, IsAccessorInfo_Tagged_HeapObject, IsCode_Tagged_HeapObject, IsJSFunction_Tagged_HeapObject,
    IsMap_Tagged_HeapObject, IsName, IsName_Tagged_HeapObject, IsScript, IsScript_Tagged_HeapObject,
    IsSharedFunctionInfo_Tagged_HeapObject, IsString, IsString_Tagged_HeapObject, IsWasmModuleObject_Tagged_HeapObject,
};
use crate::src::objects::instance_type::{IsBytecodeArray_InstanceType, IsCode_InstanceType};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::{IsNumber, IsSmi_Tagged_Object};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{IsInaccessible, IsUndefined_Tagged_HeapObject};
use crate::src::objects::pod_array::PodArrayBase;
use crate::src::objects::script::{Script, Script_Iterator_, Script_PositionInfo, script_offset_flag, script_type};
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfo_ScriptIterator};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::profiler::tick_sample::TickSample;
use crate::src::sandbox::hardware_support::HardwareSandboxingDisabledOrSupportsSignalDeliveryInSandbox;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::tracing::tracing_category_observer::TracingCategoryObserver;
use crate::src::utils::memcopy::MemCopy;
use crate::src::utils::ostreams::AsHex;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
use crate::src::wasm::wasm_engine::{GetWasmEngine, GetWasmImportWrapperCache, GetWasmStackEntryWrapperCache, WasmEngine};
use crate::src::wasm::wasm_import_wrapper_cache::{ImportWrapperCacheKey, ImportWrapperCacheKey_Hash};
use crate::src::wasm::wasm_module_sourcemap::WasmModuleSourceMap;
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::wasm::wasm_stack_wrapper_cache::{StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash};
use crate::src::wasm::wasm_tier::ExecutionTierToString;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperCache;

impl V8FileLogger {
    // Include the non-inl header before the rest of the headers.

    /// Converts tag to a corresponding NATIVE_... if the script is native.
    #[inline(always)]
    pub unsafe fn ToNativeByScript(
        tag: LogEventListener_CodeTag,
        script: internal_Tagged_c3d49<Script, Tagged_HeapObject>,
    ) -> LogEventListener_CodeTag {
        if Script::type_(script.op_arrow()) != script_type::kNative {
            return tag;
        }
        match tag {
            log_event_listener_code_tag::kFunction => log_event_listener_code_tag::kNativeFunction,
            log_event_listener_code_tag::kScript => log_event_listener_code_tag::kNativeScript,
            _ => tag,
        }
    }
}

impl TimerEventScope<TimerEventCompileCode> {
    pub unsafe fn internal_LogTimerEvent_LogEventStatus_415d7(this: *mut Self, se: LogEventStatus) {
        V8FileLogger::CallEventLogger(
            (*this).isolate_,
            TimerEventCompileCode::name(std::ptr::null_mut::<rt::c_void>()),
            se,
            TimerEventCompileCode::expose_to_api(),
        );
    }

    #[inline]
    pub unsafe fn internal_new_Isolate_ptr_49fd0(isolate: *mut Isolate) -> Self {
        let mut this = Self { isolate_: isolate, _of: std::marker::PhantomData };
        Self::internal_LogTimerEvent_LogEventStatus_415d7(&raw mut this, kStart);
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_71458(this: *mut Self) {
        Self::internal_LogTimerEvent_LogEventStatus_415d7(this, kEnd);
    }
}

impl TimerEventScope<TimerEventCompileCodeBackground> {
    pub unsafe fn internal_LogTimerEvent_LogEventStatus_ced14(this: *mut Self, se: LogEventStatus) {
        V8FileLogger::CallEventLogger(
            (*this).isolate_,
            TimerEventCompileCodeBackground::name(std::ptr::null_mut::<rt::c_void>()),
            se,
            TimerEventCompileCodeBackground::expose_to_api(),
        );
    }
}

impl TimerEventScope<TimerEventCompileFullCode> {
    pub unsafe fn internal_LogTimerEvent_LogEventStatus_75377(this: *mut Self, se: LogEventStatus) {
        V8FileLogger::CallEventLogger(
            (*this).isolate_,
            TimerEventCompileFullCode::name(std::ptr::null_mut::<rt::c_void>()),
            se,
            TimerEventCompileFullCode::expose_to_api(),
        );
    }
}

impl TimerEventScope<TimerEventCompileIgnition> {
    pub unsafe fn internal_LogTimerEvent_LogEventStatus_21bfb(this: *mut Self, se: LogEventStatus) {
        V8FileLogger::CallEventLogger(
            (*this).isolate_,
            TimerEventCompileIgnition::name(std::ptr::null_mut::<rt::c_void>()),
            se,
            TimerEventCompileIgnition::expose_to_api(),
        );
    }
}

impl TimerEventScope<TimerEventDeoptimizeCode> {
    pub unsafe fn internal_LogTimerEvent_LogEventStatus_c6cfc(this: *mut Self, se: LogEventStatus) {
        V8FileLogger::CallEventLogger(
            (*this).isolate_,
            TimerEventDeoptimizeCode::name(std::ptr::null_mut::<rt::c_void>()),
            se,
            TimerEventDeoptimizeCode::expose_to_api(),
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_Isolate_ptr_cc125(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        Self::internal_LogTimerEvent_LogEventStatus_c6cfc(this, kStart);
    }

    #[inline]
    pub unsafe fn internal_dtor_0db84(this: *mut Self) {
        Self::internal_LogTimerEvent_LogEventStatus_c6cfc(this, kEnd);
    }
}

impl TimerEventScope<TimerEventExecute> {
    pub unsafe fn internal_LogTimerEvent_LogEventStatus_47375(this: *mut Self, se: LogEventStatus) {
        V8FileLogger::CallEventLogger(
            (*this).isolate_,
            TimerEventExecute::name(std::ptr::null_mut::<rt::c_void>()),
            se,
            TimerEventExecute::expose_to_api(),
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_Isolate_ptr_318f3(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        Self::internal_LogTimerEvent_LogEventStatus_47375(this, kStart);
    }

    #[inline]
    pub unsafe fn internal_dtor_0178a(this: *mut Self) {
        Self::internal_LogTimerEvent_LogEventStatus_47375(this, kEnd);
    }
}

impl TimerEventScope<TimerEventOptimizeCode> {
    pub unsafe fn internal_LogTimerEvent_LogEventStatus_be26c(this: *mut Self, se: LogEventStatus) {
        V8FileLogger::CallEventLogger(
            (*this).isolate_,
            TimerEventOptimizeCode::name(std::ptr::null_mut::<rt::c_void>()),
            se,
            TimerEventOptimizeCode::expose_to_api(),
        );
    }

    #[inline]
    pub unsafe fn internal_new_Isolate_ptr_5c21c(isolate: *mut Isolate) -> Self {
        let mut this = Self { isolate_: isolate, _of: std::marker::PhantomData };
        Self::internal_LogTimerEvent_LogEventStatus_be26c(&raw mut this, kStart);
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_8e6fe(this: *mut Self) {
        Self::internal_LogTimerEvent_LogEventStatus_be26c(this, kEnd);
    }
}

impl TimerEventScope<TimerEventRecompileConcurrent> {
    pub unsafe fn internal_LogTimerEvent_LogEventStatus_3365c(this: *mut Self, se: LogEventStatus) {
        V8FileLogger::CallEventLogger(
            (*this).isolate_,
            TimerEventRecompileConcurrent::name(std::ptr::null_mut::<rt::c_void>()),
            se,
            TimerEventRecompileConcurrent::expose_to_api(),
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_Isolate_ptr_73fce(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        Self::internal_LogTimerEvent_LogEventStatus_3365c(this, kStart);
    }

    #[inline]
    pub unsafe fn internal_dtor_9a409(this: *mut Self) {
        Self::internal_LogTimerEvent_LogEventStatus_3365c(this, kEnd);
    }
}

impl TimerEventScope<TimerEventRecompileSynchronous> {
    pub unsafe fn internal_LogTimerEvent_LogEventStatus_dfe25(this: *mut Self, se: LogEventStatus) {
        V8FileLogger::CallEventLogger(
            (*this).isolate_,
            TimerEventRecompileSynchronous::name(std::ptr::null_mut::<rt::c_void>()),
            se,
            TimerEventRecompileSynchronous::expose_to_api(),
        );
    }

    #[inline]
    pub unsafe fn internal_new_Isolate_ptr_26710(isolate: *mut Isolate) -> Self {
        let mut this = Self { isolate_: isolate, _of: std::marker::PhantomData };
        Self::internal_LogTimerEvent_LogEventStatus_dfe25(&raw mut this, kStart);
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_71526(this: *mut Self) {
        Self::internal_LogTimerEvent_LogEventStatus_dfe25(this, kEnd);
    }
}

pub static kLogEventsNames: rt::Global<[*const i8; 9]> = rt::Global::new([
    c"code-creation".as_ptr(),
    c"code-disable-optimization".as_ptr(),
    c"code-move".as_ptr(),
    c"code-deopt".as_ptr(),
    c"code-delete".as_ptr(),
    c"code-moving-gc".as_ptr(),
    c"sfi-move".as_ptr(),
    c"snapshot-code-name".as_ptr(),
    c"tick".as_ptr(),
]);

pub static kCodeTagNames: rt::Global<[*const i8; 11]> = rt::Global::new([
    c"Builtin".as_ptr(),
    c"Callback".as_ptr(),
    c"Eval".as_ptr(),
    c"JS".as_ptr(),
    c"Handler".as_ptr(),
    c"BytecodeHandler".as_ptr(),
    c"RegExp".as_ptr(),
    c"Script".as_ptr(),
    c"Stub".as_ptr(),
    c"JS".as_ptr(),
    c"Script".as_ptr(),
]);

pub unsafe fn op_shl_CodeTag(os: *mut ostream, tag: LogEventListener_CodeTag) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, *(kCodeTagNames.p() as *mut *const i8).offset(tag as isize));
    os
}

pub unsafe fn op_shl(os: *mut ostream, event: LogEventListener_Event) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, *(kLogEventsNames.p() as *mut *const i8).offset(event as isize));
    os
}

pub unsafe fn GetCodeEventTypeForTag(tag: LogEventListener_CodeTag) -> CodeEventType {
    match tag {
        // Manually create this switch, since v8::CodeEventType is API expose and
        // cannot be easily modified.
        log_event_listener_code_tag::kLength | log_event_listener_code_tag::kBuiltin => return kBuiltinType,
        log_event_listener_code_tag::kCallback => return kCallbackType,
        log_event_listener_code_tag::kEval => return kEvalType,
        log_event_listener_code_tag::kNativeFunction | log_event_listener_code_tag::kFunction => return kFunctionType,
        log_event_listener_code_tag::kHandler => return kHandlerType,
        log_event_listener_code_tag::kBytecodeHandler => return kBytecodeHandlerType,
        log_event_listener_code_tag::kRegExp => return kRegExpType,
        log_event_listener_code_tag::kNativeScript | log_event_listener_code_tag::kScript => return kScriptType,
        log_event_listener_code_tag::kStub => return kStubType,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn ComputeMarker_Tagged_SharedFunctionInfo(
    shared: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    code: internal_Tagged_c3d49<AbstractCode, Tagged_HeapObject>,
) -> *const i8 {
    let mut kind = AbstractCode::kind(code.op_arrow());
    // We record interpreter trampoline builtin copies as having the
    // "interpreted" marker.
    if (*v8_flags.p()).interpreted_frames_native_stack.to_bool()
        && kind == code_kind::BUILTIN
        && AbstractCode::has_instruction_stream(code.op_arrow())
        && AbstractCode::builtin_id(code.op_arrow()) == builtin::InterpreterEntryTrampoline
    {
        kind = code_kind::INTERPRETED_FUNCTION;
    }
    if SharedFunctionInfo::all_optimization_disabled(shared.op_arrow()) && kind == code_kind::INTERPRETED_FUNCTION {
        return rt::EMPTY.as_ptr();
    }
    CodeKindToMarker(
        kind,
        AbstractCode::is_context_specialized(code.op_arrow()),
        AbstractCode::osr_offset(code.op_arrow()),
    )
}

pub unsafe fn ComputeMarker(code: *const WasmCode) -> *const i8 {
    match WasmCode::kind(code) {
        WasmCode::kWasmFunction => {
            if WasmCode::is_liftoff(code) {
                rt::EMPTY.as_ptr()
            } else {
                c"*".as_ptr()
            }
        }
        _ => rt::EMPTY.as_ptr(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventLogger_NameBuffer {
    pub utf8_pos_: usize,
    pub utf8_buffer_: [i8; CodeEventLogger_NameBuffer::kUtf8BufferSize],
}

impl CodeEventLogger_NameBuffer {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { Self::Reset(this); }

    #[inline]
    pub unsafe fn Reset(this: *mut Self) { (*this).utf8_pos_ = 0; }

    #[inline]
    pub unsafe fn Init(this: *mut Self, tag: LogEventListener_CodeTag) {
        Self::Reset(this);
        Self::AppendBytes(this, *(kCodeTagNames.p() as *mut *const i8).offset(tag as isize));
        Self::AppendByte(this, b':' as i8);
    }

    #[inline]
    pub unsafe fn AppendName(this: *mut Self, name: internal_Tagged_c3d49<Name, Tagged_HeapObject>) {
        if IsString_Tagged_HeapObject(name.base) {
            Self::AppendString(
                this,
                internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(name, SourceLocation::CurrentIfDebug()),
            );
        } else {
            let symbol =
                internal_Cast_T_SourceLocation_520_d1ea1::<Name, Symbol>(name, SourceLocation::CurrentIfDebug());
            Self::AppendBytes(this, c"symbol(".as_ptr());
            if !IsUndefined_Tagged_HeapObject(Symbol::description(symbol.op_arrow()).base) {
                Self::AppendBytes(this, c"\"".as_ptr());
                Self::AppendString(
                    this,
                    internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                        Symbol::description(symbol.op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
                Self::AppendBytes(this, c"\" ".as_ptr());
            }
            Self::AppendBytes(this, c"hash ".as_ptr());
            Self::AppendHex(this, Name::hash(symbol.op_arrow() as *const Name));
            Self::AppendByte(this, b')' as i8);
        }
    }

    #[inline]
    pub unsafe fn AppendString(this: *mut Self, str_: internal_Tagged_c3d49<String_, Tagged_HeapObject>) {
        if str_.base.is_null() {
            return;
        }
        let mut length: usize = 0;
        let mut c_str = String_::ToCString(str_.op_arrow(), &raw mut length);
        let _c_str = rt::guard(&raw mut c_str);
        Self::AppendBytes_usize(this, c_str.get(), length);
    }

    #[inline]
    pub unsafe fn AppendBytes_usize(this: *mut Self, bytes: *const i8, mut size: usize) {
        size = size.min(Self::kUtf8BufferSize.wrapping_sub((*this).utf8_pos_));
        MemCopy(
            (&raw mut (*this).utf8_buffer_ as *mut i8).add((*this).utf8_pos_) as *mut rt::c_void,
            bytes as *const rt::c_void,
            size,
        );
        (*this).utf8_pos_ = (*this).utf8_pos_.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn AppendBytes(this: *mut Self, bytes: *const i8) {
        let len: usize = rt::strlen(bytes);
        Self::AppendBytes_usize(this, bytes, len as i32 as usize);
    }

    #[inline]
    pub unsafe fn AppendByte(this: *mut Self, c: i8) {
        if (*this).utf8_pos_ >= Self::kUtf8BufferSize {
            return;
        }
        let v_1 = (*this).utf8_pos_;
        (*this).utf8_pos_ = v_1.wrapping_add(1);
        *(&raw mut (*this).utf8_buffer_ as *mut i8).add(v_1) = c;
    }

    #[inline]
    pub unsafe fn AppendInt(this: *mut Self, n: i32) {
        if (*this).utf8_pos_ >= Self::kUtf8BufferSize {
            return;
        }
        let space = Self::kUtf8BufferSize.wrapping_sub((*this).utf8_pos_);
        let buffer = base_Vector_02473::<i8>::new_T_usize(
            (&raw mut (*this).utf8_buffer_ as *mut i8).add((*this).utf8_pos_),
            space,
        );
        let size = SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer), c"%d".as_ptr(), rt::va!(n));
        if size > 0 && (*this).utf8_pos_.wrapping_add(size as usize) <= Self::kUtf8BufferSize {
            (*this).utf8_pos_ = (*this).utf8_pos_.wrapping_add(size as usize);
        }
    }

    #[inline]
    pub unsafe fn AppendHex(this: *mut Self, n: u32) {
        if (*this).utf8_pos_ >= Self::kUtf8BufferSize {
            return;
        }
        let space = Self::kUtf8BufferSize.wrapping_sub((*this).utf8_pos_);
        let buffer = base_Vector_02473::<i8>::new_T_usize(
            (&raw mut (*this).utf8_buffer_ as *mut i8).add((*this).utf8_pos_),
            space,
        );
        let size = SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer), c"%x".as_ptr(), rt::va!(n));
        if size > 0 && (*this).utf8_pos_.wrapping_add(size as usize) <= Self::kUtf8BufferSize {
            (*this).utf8_pos_ = (*this).utf8_pos_.wrapping_add(size as usize);
        }
    }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> *const i8 { &raw mut (*this).utf8_buffer_ as *const i8 }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).utf8_pos_ }

    pub const kUtf8BufferSize: usize = 4096;
}

impl CodeEventLogger {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        *(this as *mut LogEventListener) = LogEventListener::new();
        (*this).base.vptr = &raw const CodeEventLogger_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).name_buffer_ = make_unique_NameBuffer_0();
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const CodeEventLogger_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_NameBuffer::__Cr_dtor_e449d(&raw mut (*this).name_buffer_);
        LogEventListener::dtor(this as *mut LogEventListener);
    }

    pub unsafe fn CodeCreateEvent(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle<AbstractCode>,
        comment: *const i8,
    ) {
        CodeEventLogger_NameBuffer::Init((*this).name_buffer_.op_arrow(), tag);
        CodeEventLogger_NameBuffer::AppendBytes((*this).name_buffer_.op_arrow(), comment);
        ((**(this as *const *const CodeEventLogger_vtable)).LogRecordedBuffer)(
            this,
            rt::same_bytes(code.internal_op_deref_const_6bcd5()),
            rt::same_bytes(MaybeDirectHandle::<SharedFunctionInfo>::new()),
            CodeEventLogger_NameBuffer::get((*this).name_buffer_.op_arrow()),
            CodeEventLogger_NameBuffer::size((*this).name_buffer_.op_arrow()),
        );
    }

    pub unsafe fn CodeCreateEvent_DirectHandle_Name(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle<AbstractCode>,
        name: DirectHandle<Name>,
    ) {
        CodeEventLogger_NameBuffer::Init((*this).name_buffer_.op_arrow(), tag);
        CodeEventLogger_NameBuffer::AppendName((*this).name_buffer_.op_arrow(), name.internal_op_deref_const_6bcd5());
        ((**(this as *const *const CodeEventLogger_vtable)).LogRecordedBuffer)(
            this,
            rt::same_bytes(code.internal_op_deref_const_6bcd5()),
            rt::same_bytes(MaybeDirectHandle::<SharedFunctionInfo>::new()),
            CodeEventLogger_NameBuffer::get((*this).name_buffer_.op_arrow()),
            CodeEventLogger_NameBuffer::size((*this).name_buffer_.op_arrow()),
        );
    }

    pub unsafe fn internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__dbead(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<Name>,
    ) {
        CodeEventLogger_NameBuffer::Init((*this).name_buffer_.op_arrow(), tag);
        CodeEventLogger_NameBuffer::AppendBytes(
            (*this).name_buffer_.op_arrow(),
            ComputeMarker_Tagged_SharedFunctionInfo(
                shared.internal_op_deref_const_6bcd5(),
                code.internal_op_deref_const_6bcd5(),
            ),
        );
        CodeEventLogger_NameBuffer::AppendByte((*this).name_buffer_.op_arrow(), b' ' as i8);
        CodeEventLogger_NameBuffer::AppendName(
            (*this).name_buffer_.op_arrow(),
            script_name.internal_op_deref_const_6bcd5(),
        );
        ((**(this as *const *const CodeEventLogger_vtable)).LogRecordedBuffer)(
            this,
            rt::same_bytes(code.internal_op_deref_const_6bcd5()),
            rt::same_bytes(MaybeDirectHandle::<SharedFunctionInfo>::new_T_259::<SharedFunctionInfo>(shared)),
            CodeEventLogger_NameBuffer::get((*this).name_buffer_.op_arrow()),
            CodeEventLogger_NameBuffer::size((*this).name_buffer_.op_arrow()),
        );
    }

    pub unsafe fn internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__ae25f(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<Name>,
        line: i32,
        column: i32,
    ) {
        CodeEventLogger_NameBuffer::Init((*this).name_buffer_.op_arrow(), tag);
        CodeEventLogger_NameBuffer::AppendBytes(
            (*this).name_buffer_.op_arrow(),
            ComputeMarker_Tagged_SharedFunctionInfo(
                shared.internal_op_deref_const_6bcd5(),
                code.internal_op_deref_const_6bcd5(),
            ),
        );
        CodeEventLogger_NameBuffer::AppendBytes(
            (*this).name_buffer_.op_arrow(),
            rt::scoped(SharedFunctionInfo::DebugNameCStr(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
                .0
                .get(),
        );
        CodeEventLogger_NameBuffer::AppendByte((*this).name_buffer_.op_arrow(), b' ' as i8);
        if IsString_Tagged_HeapObject(script_name.internal_op_deref_const_6bcd5().base) {
            CodeEventLogger_NameBuffer::AppendString(
                (*this).name_buffer_.op_arrow(),
                internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(
                    script_name.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        } else {
            CodeEventLogger_NameBuffer::AppendBytes((*this).name_buffer_.op_arrow(), c"symbol(hash ".as_ptr());
            CodeEventLogger_NameBuffer::AppendHex(
                (*this).name_buffer_.op_arrow(),
                Name::hash(
                    internal_Cast_T_SourceLocation_520_d1ea1::<Name, Name>(
                        script_name.internal_op_deref_const_6bcd5(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
            );
            CodeEventLogger_NameBuffer::AppendByte((*this).name_buffer_.op_arrow(), b')' as i8);
        }
        CodeEventLogger_NameBuffer::AppendByte((*this).name_buffer_.op_arrow(), b':' as i8);
        CodeEventLogger_NameBuffer::AppendInt((*this).name_buffer_.op_arrow(), line);
        CodeEventLogger_NameBuffer::AppendByte((*this).name_buffer_.op_arrow(), b':' as i8);
        CodeEventLogger_NameBuffer::AppendInt((*this).name_buffer_.op_arrow(), column);
        ((**(this as *const *const CodeEventLogger_vtable)).LogRecordedBuffer)(
            this,
            rt::same_bytes(code.internal_op_deref_const_6bcd5()),
            rt::same_bytes(MaybeDirectHandle::<SharedFunctionInfo>::new_T_259::<SharedFunctionInfo>(shared)),
            CodeEventLogger_NameBuffer::get((*this).name_buffer_.op_arrow()),
            CodeEventLogger_NameBuffer::size((*this).name_buffer_.op_arrow()),
        );
    }

    pub unsafe fn CodeCreateEvent_WasmCode_ptr(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: *const WasmCode,
        name: base_Vector_d161b<i8>,
        source_url: basic_string_view<i8, char_traits_i8>,
        p5: i32,
        p6: i32,
    ) {
        CodeEventLogger_NameBuffer::Init((*this).name_buffer_.op_arrow(), tag);
        CodeEventLogger_NameBuffer::AppendBytes_usize(
            (*this).name_buffer_.op_arrow(),
            name.begin(),
            name.length() as usize,
        );
        CodeEventLogger_NameBuffer::AppendByte((*this).name_buffer_.op_arrow(), b'-' as i8);
        if WasmCode::IsAnonymous(code) {
            CodeEventLogger_NameBuffer::AppendBytes((*this).name_buffer_.op_arrow(), c"<anonymous>".as_ptr());
        } else {
            CodeEventLogger_NameBuffer::AppendInt((*this).name_buffer_.op_arrow(), WasmCode::index(code));
        }
        CodeEventLogger_NameBuffer::AppendByte((*this).name_buffer_.op_arrow(), b'-' as i8);
        CodeEventLogger_NameBuffer::AppendBytes(
            (*this).name_buffer_.op_arrow(),
            ExecutionTierToString(WasmCode::tier(code)),
        );
        ((**(this as *const *const CodeEventLogger_vtable)).LogRecordedBuffer_2)(
            this,
            code,
            CodeEventLogger_NameBuffer::get((*this).name_buffer_.op_arrow()),
            CodeEventLogger_NameBuffer::size((*this).name_buffer_.op_arrow()),
        );
    }

    pub unsafe fn RegExpCodeCreateEvent(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        escaped_source: DirectHandle<String_>,
        flags: Flags<i32, i32>,
    ) {
        // Note we don't call Init due to the required pprof demangling hack for
        // regexp patterns.
        CodeEventLogger_NameBuffer::Reset((*this).name_buffer_.op_arrow());
        // https://github.com/google/pprof/blob/4cf4322d492d108a9d6526d10844e04792982cbb/internal/symbolizer/symbolizer.go#L312.
        CodeEventLogger_NameBuffer::AppendBytes((*this).name_buffer_.op_arrow(), c"RegExp.<".as_ptr());
        CodeEventLogger_NameBuffer::AppendBytes((*this).name_buffer_.op_arrow(), c" src: '".as_ptr());
        CodeEventLogger_NameBuffer::AppendString(
            (*this).name_buffer_.op_arrow(),
            escaped_source.internal_op_deref_const_6bcd5(),
        );
        CodeEventLogger_NameBuffer::AppendBytes((*this).name_buffer_.op_arrow(), c"' flags: '".as_ptr());
        let flags_str = JSRegExp::StringFromFlags((*this).isolate_, JSRegExp::AsJSRegExpFlags(flags));
        CodeEventLogger_NameBuffer::AppendString(
            (*this).name_buffer_.op_arrow(),
            flags_str.internal_op_deref_const_6bcd5(),
        );
        CodeEventLogger_NameBuffer::AppendBytes((*this).name_buffer_.op_arrow(), c"'".as_ptr());
        ((**(this as *const *const CodeEventLogger_vtable)).LogRecordedBuffer)(
            this,
            rt::same_bytes(code.internal_op_deref_const_6bcd5()),
            rt::same_bytes(MaybeDirectHandle::<SharedFunctionInfo>::new()),
            CodeEventLogger_NameBuffer::get((*this).name_buffer_.op_arrow()),
            CodeEventLogger_NameBuffer::size((*this).name_buffer_.op_arrow()),
        );
    }
}

// Linux & Darwin perf tool logging support.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfBasicLogger {
    pub base: CodeEventLogger,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfBasicLogger_vtable {
    pub destroy: unsafe fn(*mut PerfBasicLogger),
    pub delete: unsafe fn(*mut PerfBasicLogger),
    pub CodeCreateEvent: unsafe fn(*mut PerfBasicLogger, LogEventListener_CodeTag, usize, *const i8),
    pub CodeCreateEvent_2: unsafe fn(*mut PerfBasicLogger, LogEventListener_CodeTag, usize, usize),
    pub CodeCreateEvent_3: unsafe fn(*mut PerfBasicLogger, LogEventListener_CodeTag, usize, usize, usize),
    pub CodeCreateEvent_4: unsafe fn(*mut PerfBasicLogger, LogEventListener_CodeTag, usize, usize, usize, i32, i32),
    pub CodeCreateEvent_5: unsafe fn(
        *mut PerfBasicLogger,
        LogEventListener_CodeTag,
        *const WasmCode,
        base_Vector_d161b<i8>,
        basic_string_view<i8, char_traits_i8>,
        i32,
        i32,
    ),
    pub CallbackEvent: unsafe fn(*mut PerfBasicLogger, usize, usize),
    pub GetterCallbackEvent: unsafe fn(*mut PerfBasicLogger, usize, usize),
    pub SetterCallbackEvent: unsafe fn(*mut PerfBasicLogger, usize, usize),
    pub RegExpCodeCreateEvent: unsafe fn(*mut PerfBasicLogger, usize, usize, u32),
    pub CodeMoveEvent: unsafe fn(*mut PerfBasicLogger, usize, usize),
    pub BytecodeMoveEvent: unsafe fn(*mut PerfBasicLogger, usize, usize),
    pub SharedFunctionInfoMoveEvent: unsafe fn(*mut PerfBasicLogger, usize, usize),
    pub NativeContextMoveEvent: unsafe fn(*mut PerfBasicLogger, usize, usize),
    pub CodeMovingGCEvent: unsafe fn(*mut PerfBasicLogger),
    pub CodeDisableOptEvent: unsafe fn(*mut PerfBasicLogger, usize, usize),
    pub CodeDeoptEvent: unsafe fn(*mut PerfBasicLogger, usize, DeoptimizeKind, usize, i32),
    pub CodeDependencyChangeEvent: unsafe fn(*mut PerfBasicLogger, usize, usize, *const i8),
    pub WeakCodeClearEvent: unsafe fn(*mut PerfBasicLogger),
    pub is_listening_to_code_events: unsafe fn(*mut PerfBasicLogger) -> bool,
    pub allows_code_compaction: unsafe fn(*mut PerfBasicLogger) -> bool,
    pub LogRecordedBuffer: unsafe fn(*mut PerfBasicLogger, usize, usize, *const i8, usize),
    pub LogRecordedBuffer_2: unsafe fn(*mut PerfBasicLogger, *const WasmCode, *const i8, usize),
}

pub static PerfBasicLogger_VTABLE: rt::Const<(rt::VTable<PerfBasicLogger_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PerfBasicLogger_vtable {
        destroy: PerfBasicLogger::dtor,
        delete: |p0| unsafe {
            PerfBasicLogger::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CodeCreateEvent: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::CodeCreateEvent(p0 as *mut CodeEventLogger, p1, rt::same_bytes(p2), p3)
        },
        CodeCreateEvent_2: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::CodeCreateEvent_DirectHandle_Name(
                p0 as *mut CodeEventLogger,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        CodeCreateEvent_3: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__dbead(
                p0 as *mut CodeEventLogger,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        CodeCreateEvent_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__ae25f(
                p0 as *mut CodeEventLogger,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        CodeCreateEvent_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::CodeCreateEvent_WasmCode_ptr(p0 as *mut CodeEventLogger, p1, p2, p3, p4, p5, p6)
        },
        CallbackEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::CallbackEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        GetterCallbackEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::GetterCallbackEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        SetterCallbackEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::SetterCallbackEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        RegExpCodeCreateEvent: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::RegExpCodeCreateEvent(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        CodeMoveEvent: |p0, p1, p2| unsafe {
            PerfBasicLogger::CodeMoveEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        BytecodeMoveEvent: |p0, p1, p2| unsafe {
            PerfBasicLogger::BytecodeMoveEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        SharedFunctionInfoMoveEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::SharedFunctionInfoMoveEvent(p0 as *mut CodeEventLogger, p1, p2)
        },
        NativeContextMoveEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::NativeContextMoveEvent(p0 as *mut CodeEventLogger, p1, p2)
        },
        CodeMovingGCEvent: |p0| unsafe { CodeEventLogger::CodeMovingGCEvent(p0 as *mut CodeEventLogger) },
        CodeDisableOptEvent: |p0, p1, p2| unsafe {
            PerfBasicLogger::CodeDisableOptEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        CodeDeoptEvent: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::CodeDeoptEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2, p3, p4)
        },
        CodeDependencyChangeEvent: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::CodeDependencyChangeEvent(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                p3,
            )
        },
        WeakCodeClearEvent: |p0| unsafe { CodeEventLogger::WeakCodeClearEvent(p0 as *mut CodeEventLogger) },
        is_listening_to_code_events: |p0| unsafe {
            CodeEventLogger::is_listening_to_code_events(p0 as *mut CodeEventLogger)
        },
        allows_code_compaction: |p0| unsafe { LogEventListener::allows_code_compaction(p0 as *mut LogEventListener) },
        LogRecordedBuffer: |p0, p1, p2, p3, p4| unsafe {
            PerfBasicLogger::LogRecordedBuffer_Tagged_AbstractCode(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
        },
        LogRecordedBuffer_2: PerfBasicLogger::LogRecordedBuffer,
    },
},));

impl PerfBasicLogger {
    #[inline]
    pub unsafe fn CodeMoveEvent(
        this: *mut Self,
        from: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        to: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
    ) {
    }

    #[inline]
    pub unsafe fn BytecodeMoveEvent(
        this: *mut Self,
        from: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
        to: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
    ) {
    }

    #[inline]
    pub unsafe fn CodeDisableOptEvent(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
    }

    /// Extra space for the "perf-%d.map" filename, including the PID.
    pub const kFilenameBufferPadding: i32 = 32;

    pub unsafe fn GetFileMutex() -> *mut LazyRecursiveMutex { PerfBasicLogger_GetFileMutex_file_mutex.p() }
}

pub static PerfBasicLogger_GetFileMutex_file_mutex: rt::Global<LazyRecursiveMutex> = rt::Global::zeroed();

/// The following static variables are protected by
/// PerfBasicLogger::GetFileMutex().
pub static PerfBasicLogger_reference_count_: rt::Global<usize> = rt::Global::new(0);

pub static PerfBasicLogger_perf_output_handle_: rt::Global<*mut _IO_FILE> =
    rt::Global::new(std::ptr::null_mut::<_IO_FILE>());

impl PerfBasicLogger {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        CodeEventLogger::ctor(this as *mut CodeEventLogger, isolate);
        (*this).base.base.vptr = &raw const PerfBasicLogger_VTABLE.0.0.slots as *const rt::Table;
        let _guard_file = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
            LazyRecursiveMutex::base_Pointer_b39cb(Self::GetFileMutex()),
        ));
        let process_id_ = OS::GetCurrentProcessId();
        *PerfBasicLogger_reference_count_.p() = (*PerfBasicLogger_reference_count_.p()).wrapping_add(1);
        // If this is the first logger, open the file.
        if *PerfBasicLogger_reference_count_.p() == 1 {
            rt::check!(
                (*PerfBasicLogger_perf_output_handle_.p()).is_null(),
                V8_Fatal,
                c"(perf_output_handle_) == nullptr"
            );
            rt::check!(
                !(*v8_flags.p()).perf_basic_prof_path.to_i8_ptr().is_null(),
                V8_Fatal,
                c"(v8_flags.perf_basic_prof_path) != nullptr"
            );
            let base_dir = (*v8_flags.p()).perf_basic_prof_path.to_i8_ptr();
            // Open the perf JIT dump file.
            let mut perf_dump_name = rt::room!(UniqueArray<i8, *mut i8>);
            UniqueArray::<i8, *mut i8>::base_NewForOverwrite_usize_e4919(
                &raw mut perf_dump_name,
                rt::strlen(base_dir).wrapping_add(Self::kFilenameBufferPadding as usize),
            );
            let _perf_dump_name = rt::guard(&raw mut perf_dump_name);
            let size = SNPrintF(
                UniqueArray::<i8, *mut i8>::base_as_span_const_05b4d(&raw const perf_dump_name),
                c"%s/perf-%d.map".as_ptr(),
                rt::va!(base_dir, process_id_),
            );
            let _cmp = CmpNEImpl_i32_i32(size, -1);
            rt::check!(_cmp, V8_Fatal, c"size != -1");
            *PerfBasicLogger_perf_output_handle_.p() =
                OS::FOpen(UniqueArray::<i8, *mut i8>::begin(&raw const perf_dump_name), *OS_LogFileOpenMode.p());
            if (*PerfBasicLogger_perf_output_handle_.p()).is_null() {
                FatalNoSecurityImpact(c"perf_output_handle_ != nullptr".as_ptr(), rt::va!());
            }
            setvbuf(*PerfBasicLogger_perf_output_handle_.p(), std::ptr::null_mut::<i8>(), 1, 0);
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const PerfBasicLogger_VTABLE.0.0.slots as *const rt::Table;
        {
            let _guard_file = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
                LazyRecursiveMutex::base_Pointer_b39cb(Self::GetFileMutex()),
            ));
            *PerfBasicLogger_reference_count_.p() = (*PerfBasicLogger_reference_count_.p()).wrapping_sub(1);
            // If this was the last logger, close the file.
            if *PerfBasicLogger_reference_count_.p() == 0 {
                rt::check!(
                    !(*PerfBasicLogger_perf_output_handle_.p()).is_null(),
                    V8_Fatal,
                    c"(perf_output_handle_) != nullptr"
                );
                Fclose(*PerfBasicLogger_perf_output_handle_.p());
                *PerfBasicLogger_perf_output_handle_.p() = std::ptr::null_mut::<_IO_FILE>();
            }
        }
        CodeEventLogger::dtor(this as *mut CodeEventLogger);
    }

    pub unsafe fn WriteLogRecordedBuffer(
        this: *mut Self,
        address: usize,
        size: usize,
        name: *const i8,
        name_length: usize,
    ) {
        // Linux perf expects hex literals without a leading 0x, while some
        // implementations of printf might prepend one when using the %p format
        // for pointers, leading to wrongly formatted JIT symbols maps. On the other
        // hand, Android's simpleperf does expect a leading 0x.
        //
        // Instead, we use V8PRIxPTR format string and cast pointer to uintpr_t,
        // so that we have control over the exact output format.
        let int_name_length = name_length as i32;
        OS::FPrint(
            *PerfBasicLogger_perf_output_handle_.p(),
            c"%lx %zx %.*s\n".as_ptr(),
            rt::va!(address, size, int_name_length, name),
        );
    }

    pub unsafe fn LogRecordedBuffer_Tagged_AbstractCode(
        this: *mut Self,
        code: internal_Tagged_c3d49<AbstractCode, Tagged_HeapObject>,
        p2: MaybeDirectHandle<SharedFunctionInfo>,
        name: *const i8,
        length: usize,
    ) {
        if (*v8_flags.p()).perf_basic_prof_only_functions.to_bool()
            && !CodeKindIsBuiltinOrJSFunction(AbstractCode::kind(code.op_arrow()))
        {
            return;
        }
        Self::WriteLogRecordedBuffer(
            this,
            AbstractCode::InstructionStart(code.op_arrow()),
            AbstractCode::InstructionSize(code.op_arrow()) as usize,
            name,
            length,
        );
    }

    pub unsafe fn LogRecordedBuffer(this: *mut Self, code: *const WasmCode, name: *const i8, length: usize) {
        Self::WriteLogRecordedBuffer(
            this,
            WasmCode::instruction_start(code),
            WasmCode::instructions(code).length() as usize,
            name,
            length,
        );
    }
}

impl ExternalLogEventListener {
    /// External LogEventListener
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        *(this as *mut LogEventListener) = LogEventListener::new();
        (*this).base.vptr = &raw const ExternalLogEventListener_VTABLE.0.0.slots as *const rt::Table;
        (*this).is_listening_ = false;
        (*this).isolate_ = isolate;
        (*this).code_event_handler_ = std::ptr::null_mut::<CodeEventHandler>();
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ExternalLogEventListener_VTABLE.0.0.slots as *const rt::Table;
        if (*this).is_listening_ {
            Self::StopListening(this);
        }
        LogEventListener::dtor(this as *mut LogEventListener);
    }

    pub unsafe fn LogExistingCode(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let mut logger = ExistingCodeLogger::new((*this).isolate_, this as *mut LogEventListener);
        ExistingCodeLogger::LogBuiltins(&raw mut logger);
        ExistingCodeLogger::LogCodeObjects(&raw mut logger);
        ExistingCodeLogger::LogCompiledFunctions(&raw mut logger, true);
    }

    pub unsafe fn StartListening(this: *mut Self, code_event_handler: *mut CodeEventHandler) {
        if (*this).is_listening_ || code_event_handler.is_null() {
            return;
        }
        (*this).code_event_handler_ = code_event_handler;
        (*this).is_listening_ = Logger::AddListener(Isolate::logger((*this).isolate_), this as *mut LogEventListener);
        if (*this).is_listening_ {
            Self::LogExistingCode(this);
        }
    }

    pub unsafe fn StopListening(this: *mut Self) {
        if !(*this).is_listening_ {
            return;
        }
        Logger::RemoveListener(Isolate::logger((*this).isolate_), this as *mut LogEventListener);
        (*this).is_listening_ = false;
    }

    pub unsafe fn CodeCreateEvent(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle<AbstractCode>,
        comment: *const i8,
    ) {
        let mut code_event = CodeEvent::new();
        code_event.code_start_address =
            AbstractCode::InstructionStart(code.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        code_event.code_size =
            AbstractCode::InstructionSize(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as usize;
        code_event.function_name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
            ),
        );
        code_event.script_name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
            ),
        );
        code_event.script_line = 0;
        code_event.script_column = 0;
        code_event.code_type = GetCodeEventTypeForTag(tag);
        code_event.comment = comment;
        ((**((*this).code_event_handler_ as *const *const CodeEventHandler_vtable)).Handle)(
            (*this).code_event_handler_,
            &raw mut code_event as *mut crate::include::v8_profiler::CodeEvent,
        );
    }

    pub unsafe fn CodeCreateEvent_DirectHandle_Name(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle<AbstractCode>,
        name: DirectHandle<Name>,
    ) {
        let name_string = Name::ToFunctionName((*this).isolate_, name).ToHandleChecked();
        let mut code_event = CodeEvent::new();
        code_event.code_start_address =
            AbstractCode::InstructionStart(code.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        code_event.code_size =
            AbstractCode::InstructionSize(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as usize;
        code_event.function_name = name_string;
        code_event.script_name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
            ),
        );
        code_event.script_line = 0;
        code_event.script_column = 0;
        code_event.code_type = GetCodeEventTypeForTag(tag);
        code_event.comment = rt::EMPTY.as_ptr();
        ((**((*this).code_event_handler_ as *const *const CodeEventHandler_vtable)).Handle)(
            (*this).code_event_handler_,
            &raw mut code_event as *mut crate::include::v8_profiler::CodeEvent,
        );
    }

    pub unsafe fn internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__e4f38(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        name: DirectHandle<Name>,
    ) {
        let name_string = Name::ToFunctionName((*this).isolate_, name).ToHandleChecked();
        let mut code_event = CodeEvent::new();
        code_event.code_start_address =
            AbstractCode::InstructionStart(code.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        code_event.code_size =
            AbstractCode::InstructionSize(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as usize;
        code_event.function_name = name_string;
        code_event.script_name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
            ),
        );
        code_event.script_line = 0;
        code_event.script_column = 0;
        code_event.code_type = GetCodeEventTypeForTag(tag);
        code_event.comment = rt::EMPTY.as_ptr();
        ((**((*this).code_event_handler_ as *const *const CodeEventHandler_vtable)).Handle)(
            (*this).code_event_handler_,
            &raw mut code_event as *mut crate::include::v8_profiler::CodeEvent,
        );
    }

    pub unsafe fn internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__6149c(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        source: DirectHandle<Name>,
        line: i32,
        column: i32,
    ) {
        let name_string = Name::ToFunctionName(
            (*this).isolate_,
            DirectHandle::<Name>::new_T_669::<String_>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<String_>(
                SharedFunctionInfo::Name(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                (*this).isolate_,
            )),
        )
        .ToHandleChecked();
        let source_string = Name::ToFunctionName((*this).isolate_, source).ToHandleChecked();
        let mut code_event = CodeEvent::new();
        code_event.code_start_address =
            AbstractCode::InstructionStart(code.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        code_event.code_size =
            AbstractCode::InstructionSize(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as usize;
        code_event.function_name = name_string;
        code_event.script_name = source_string;
        code_event.script_line = line;
        code_event.script_column = column;
        code_event.code_type = GetCodeEventTypeForTag(tag);
        code_event.comment = rt::EMPTY.as_ptr();
        ((**((*this).code_event_handler_ as *const *const CodeEventHandler_vtable)).Handle)(
            (*this).code_event_handler_,
            &raw mut code_event as *mut crate::include::v8_profiler::CodeEvent,
        );
    }

    pub unsafe fn CodeCreateEvent_WasmCode_ptr(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: *const WasmCode,
        name: base_Vector_d161b<i8>,
        source_url: basic_string_view<i8, char_traits_i8>,
        code_offset: i32,
        script_id: i32,
    ) {
        // TODO(mmarchini): handle later
    }

    pub unsafe fn RegExpCodeCreateEvent(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        escaped_source: DirectHandle<String_>,
        flags: Flags<i32, i32>,
    ) {
        let mut code_event = CodeEvent::new();
        code_event.code_start_address =
            AbstractCode::InstructionStart(code.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        code_event.code_size =
            AbstractCode::InstructionSize(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as usize;
        code_event.function_name = escaped_source;
        code_event.script_name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
            ),
        );
        code_event.script_line = 0;
        code_event.script_column = 0;
        code_event.code_type = GetCodeEventTypeForTag(log_event_listener_code_tag::kRegExp);
        code_event.comment = rt::EMPTY.as_ptr();
        ((**((*this).code_event_handler_ as *const *const CodeEventHandler_vtable)).Handle)(
            (*this).code_event_handler_,
            &raw mut code_event as *mut crate::include::v8_profiler::CodeEvent,
        );
    }
}

pub unsafe fn InitializeCodeEvent(
    isolate: *mut Isolate,
    event: *mut CodeEvent,
    previous_code_start_address: usize,
    code_start_address: usize,
    code_size: i32,
) {
    (*event).previous_code_start_address = previous_code_start_address;
    (*event).code_start_address = code_start_address;
    (*event).code_size = code_size as usize;
    (*event).function_name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
        FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    );
    (*event).script_name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
        FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    );
    (*event).script_line = 0;
    (*event).script_column = 0;
    (*event).code_type = kRelocationType;
    (*event).comment = rt::EMPTY.as_ptr();
}

impl ExternalLogEventListener {
    pub unsafe fn CodeMoveEvent(
        this: *mut Self,
        from: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        to: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
    ) {
        let mut code_event = CodeEvent::new();
        InitializeCodeEvent(
            (*this).isolate_,
            &raw mut code_event,
            InstructionStream::instruction_start(from.op_arrow()),
            InstructionStream::instruction_start(to.op_arrow()),
            Code::instruction_size(InstructionStream::code(to.op_arrow(), kAcquireLoad).op_arrow()),
        );
        ((**((*this).code_event_handler_ as *const *const CodeEventHandler_vtable)).Handle)(
            (*this).code_event_handler_,
            &raw mut code_event as *mut crate::include::v8_profiler::CodeEvent,
        );
    }

    pub unsafe fn BytecodeMoveEvent(
        this: *mut Self,
        from: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
        to: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
    ) {
        let mut code_event = CodeEvent::new();
        InitializeCodeEvent(
            (*this).isolate_,
            &raw mut code_event,
            BytecodeArray::GetFirstBytecodeAddress(from.op_arrow()),
            BytecodeArray::GetFirstBytecodeAddress(to.op_arrow()),
            BytecodeArray::length(to.op_arrow()),
        );
        ((**((*this).code_event_handler_ as *const *const CodeEventHandler_vtable)).Handle)(
            (*this).code_event_handler_,
            &raw mut code_event as *mut crate::include::v8_profiler::CodeEvent,
        );
    }
}

/// Low-level logging support.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LowLevelLogger {
    pub base: CodeEventLogger,
    pub ll_output_handle_: *mut _IO_FILE,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LowLevelLogger_vtable {
    pub destroy: unsafe fn(*mut LowLevelLogger),
    pub delete: unsafe fn(*mut LowLevelLogger),
    pub CodeCreateEvent: unsafe fn(*mut LowLevelLogger, LogEventListener_CodeTag, usize, *const i8),
    pub CodeCreateEvent_2: unsafe fn(*mut LowLevelLogger, LogEventListener_CodeTag, usize, usize),
    pub CodeCreateEvent_3: unsafe fn(*mut LowLevelLogger, LogEventListener_CodeTag, usize, usize, usize),
    pub CodeCreateEvent_4: unsafe fn(*mut LowLevelLogger, LogEventListener_CodeTag, usize, usize, usize, i32, i32),
    pub CodeCreateEvent_5: unsafe fn(
        *mut LowLevelLogger,
        LogEventListener_CodeTag,
        *const WasmCode,
        base_Vector_d161b<i8>,
        basic_string_view<i8, char_traits_i8>,
        i32,
        i32,
    ),
    pub CallbackEvent: unsafe fn(*mut LowLevelLogger, usize, usize),
    pub GetterCallbackEvent: unsafe fn(*mut LowLevelLogger, usize, usize),
    pub SetterCallbackEvent: unsafe fn(*mut LowLevelLogger, usize, usize),
    pub RegExpCodeCreateEvent: unsafe fn(*mut LowLevelLogger, usize, usize, u32),
    pub CodeMoveEvent: unsafe fn(*mut LowLevelLogger, usize, usize),
    pub BytecodeMoveEvent: unsafe fn(*mut LowLevelLogger, usize, usize),
    pub SharedFunctionInfoMoveEvent: unsafe fn(*mut LowLevelLogger, usize, usize),
    pub NativeContextMoveEvent: unsafe fn(*mut LowLevelLogger, usize, usize),
    pub CodeMovingGCEvent: unsafe fn(*mut LowLevelLogger),
    pub CodeDisableOptEvent: unsafe fn(*mut LowLevelLogger, usize, usize),
    pub CodeDeoptEvent: unsafe fn(*mut LowLevelLogger, usize, DeoptimizeKind, usize, i32),
    pub CodeDependencyChangeEvent: unsafe fn(*mut LowLevelLogger, usize, usize, *const i8),
    pub WeakCodeClearEvent: unsafe fn(*mut LowLevelLogger),
    pub is_listening_to_code_events: unsafe fn(*mut LowLevelLogger) -> bool,
    pub allows_code_compaction: unsafe fn(*mut LowLevelLogger) -> bool,
    pub LogRecordedBuffer: unsafe fn(*mut LowLevelLogger, usize, usize, *const i8, usize),
    pub LogRecordedBuffer_2: unsafe fn(*mut LowLevelLogger, *const WasmCode, *const i8, usize),
}

pub static LowLevelLogger_VTABLE: rt::Const<(rt::VTable<LowLevelLogger_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LowLevelLogger_vtable {
        destroy: LowLevelLogger::dtor,
        delete: |p0| unsafe {
            LowLevelLogger::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CodeCreateEvent: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::CodeCreateEvent(p0 as *mut CodeEventLogger, p1, rt::same_bytes(p2), p3)
        },
        CodeCreateEvent_2: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::CodeCreateEvent_DirectHandle_Name(
                p0 as *mut CodeEventLogger,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        CodeCreateEvent_3: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__dbead(
                p0 as *mut CodeEventLogger,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        CodeCreateEvent_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__ae25f(
                p0 as *mut CodeEventLogger,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        CodeCreateEvent_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::CodeCreateEvent_WasmCode_ptr(p0 as *mut CodeEventLogger, p1, p2, p3, p4, p5, p6)
        },
        CallbackEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::CallbackEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        GetterCallbackEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::GetterCallbackEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        SetterCallbackEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::SetterCallbackEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        RegExpCodeCreateEvent: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::RegExpCodeCreateEvent(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        CodeMoveEvent: |p0, p1, p2| unsafe {
            LowLevelLogger::CodeMoveEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        BytecodeMoveEvent: |p0, p1, p2| unsafe {
            LowLevelLogger::BytecodeMoveEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        SharedFunctionInfoMoveEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::SharedFunctionInfoMoveEvent(p0 as *mut CodeEventLogger, p1, p2)
        },
        NativeContextMoveEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::NativeContextMoveEvent(p0 as *mut CodeEventLogger, p1, p2)
        },
        CodeMovingGCEvent: LowLevelLogger::CodeMovingGCEvent,
        CodeDisableOptEvent: |p0, p1, p2| unsafe {
            LowLevelLogger::CodeDisableOptEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        CodeDeoptEvent: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::CodeDeoptEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2, p3, p4)
        },
        CodeDependencyChangeEvent: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::CodeDependencyChangeEvent(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                p3,
            )
        },
        WeakCodeClearEvent: |p0| unsafe { CodeEventLogger::WeakCodeClearEvent(p0 as *mut CodeEventLogger) },
        is_listening_to_code_events: |p0| unsafe {
            CodeEventLogger::is_listening_to_code_events(p0 as *mut CodeEventLogger)
        },
        allows_code_compaction: |p0| unsafe { LogEventListener::allows_code_compaction(p0 as *mut LogEventListener) },
        LogRecordedBuffer: |p0, p1, p2, p3, p4| unsafe {
            LowLevelLogger::LogRecordedBuffer_Tagged_AbstractCode(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
        },
        LogRecordedBuffer_2: LowLevelLogger::LogRecordedBuffer,
    },
},));

impl LowLevelLogger {
    #[inline]
    pub unsafe fn CodeDisableOptEvent(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
    }
}

/// Low-level profiling event structures.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LowLevelLogger_CodeCreateStruct {
    pub name_size: i32,
    pub code_address: usize,
    pub code_size: i32,
}

impl LowLevelLogger_CodeCreateStruct {
    pub const kTag: i8 = b'C' as i8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LowLevelLogger_CodeMoveStruct {
    pub from_address: usize,
    pub to_address: usize,
}

impl LowLevelLogger_CodeMoveStruct {
    pub const kTag: i8 = b'M' as i8;
}

impl LowLevelLogger {
    pub const kCodeMovingGCTag: i8 = b'G' as i8;

    #[inline]
    pub unsafe fn LogWriteStruct<T: Copy, const N: i8>(this: *mut Self, s: *const T) {
        let tag = N;
        Self::LogWriteBytes(this, &raw const tag, size_of::<i8>());
        Self::LogWriteBytes(this, s as *const i8, size_of::<T>());
    }
}

pub static LowLevelLogger_kLogExt: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b".ll"));

impl LowLevelLogger {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, name: *const i8) {
        CodeEventLogger::ctor(this as *mut CodeEventLogger, isolate);
        (*this).base.base.vptr = &raw const LowLevelLogger_VTABLE.0.0.slots as *const rt::Table;
        (*this).ll_output_handle_ = std::ptr::null_mut::<_IO_FILE>();
        // Open the low-level log file.
        let len: usize = rt::strlen(name);
        let mut ll_name = rt::room!(UniqueArray<i8, *mut i8>);
        UniqueArray::<i8, *mut i8>::base_NewForOverwrite_usize_e4919(
            &raw mut ll_name,
            len.wrapping_add(size_of::<[i8; 4]>()),
        );
        let _ll_name = rt::guard(&raw mut ll_name);
        MemCopy(
            UniqueArray::<i8, *mut i8>::begin(&raw const ll_name) as *mut rt::c_void,
            name as *const rt::c_void,
            len,
        );
        MemCopy(
            UniqueArray::<i8, *mut i8>::begin(&raw const ll_name).add(len) as *mut rt::c_void,
            LowLevelLogger_kLogExt.p() as *const rt::c_void,
            size_of::<[i8; 4]>(),
        );
        (*this).ll_output_handle_ =
            OS::FOpen(UniqueArray::<i8, *mut i8>::begin(&raw const ll_name), *OS_LogFileOpenMode.p());
        setvbuf((*this).ll_output_handle_, std::ptr::null_mut::<i8>(), 1, 0);
        Self::LogCodeInfo(this);
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const LowLevelLogger_VTABLE.0.0.slots as *const rt::Table;
        Fclose((*this).ll_output_handle_);
        (*this).ll_output_handle_ = std::ptr::null_mut::<_IO_FILE>();
        CodeEventLogger::dtor(this as *mut CodeEventLogger);
    }

    pub unsafe fn LogCodeInfo(this: *mut Self) {
        Self::LogWriteBytes(this, LowLevelLogger_LogCodeInfo_arch.p() as *const i8, size_of::<[i8; 4]>());
    }
}

pub static LowLevelLogger_LogCodeInfo_arch: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"x64"));

impl LowLevelLogger {
    pub unsafe fn LogRecordedBuffer_Tagged_AbstractCode(
        this: *mut Self,
        code: internal_Tagged_c3d49<AbstractCode, Tagged_HeapObject>,
        p2: MaybeDirectHandle<SharedFunctionInfo>,
        name: *const i8,
        length: usize,
    ) {
        let mut event = rt::room!(LowLevelLogger_CodeCreateStruct);
        event.name_size = length as i32;
        event.code_address = AbstractCode::InstructionStart(code.op_arrow());
        event.code_size = AbstractCode::InstructionSize(code.op_arrow());
        Self::LogWriteStruct::<LowLevelLogger_CodeCreateStruct, { LowLevelLogger_CodeCreateStruct::kTag }>(
            this,
            &raw const event,
        );
        Self::LogWriteBytes(this, name, length);
        Self::LogWriteBytes(
            this,
            AbstractCode::InstructionStart(code.op_arrow()) as *const i8,
            AbstractCode::InstructionSize(code.op_arrow()) as usize,
        );
    }

    pub unsafe fn LogRecordedBuffer(this: *mut Self, code: *const WasmCode, name: *const i8, length: usize) {
        let mut event = rt::room!(LowLevelLogger_CodeCreateStruct);
        event.name_size = length as i32;
        event.code_address = WasmCode::instruction_start(code);
        event.code_size = WasmCode::instructions(code).length();
        Self::LogWriteStruct::<LowLevelLogger_CodeCreateStruct, { LowLevelLogger_CodeCreateStruct::kTag }>(
            this,
            &raw const event,
        );
        Self::LogWriteBytes(this, name, length);
        Self::LogWriteBytes(
            this,
            WasmCode::instruction_start(code) as *const i8,
            WasmCode::instructions(code).length() as usize,
        );
    }

    pub unsafe fn CodeMoveEvent(
        this: *mut Self,
        from: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        to: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
    ) {
        let mut event = rt::room!(LowLevelLogger_CodeMoveStruct);
        event.from_address = InstructionStream::instruction_start(from.op_arrow());
        event.to_address = InstructionStream::instruction_start(to.op_arrow());
        Self::LogWriteStruct::<LowLevelLogger_CodeMoveStruct, { LowLevelLogger_CodeMoveStruct::kTag }>(
            this,
            &raw const event,
        );
    }

    pub unsafe fn BytecodeMoveEvent(
        this: *mut Self,
        from: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
        to: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
    ) {
        let mut event = rt::room!(LowLevelLogger_CodeMoveStruct);
        event.from_address = BytecodeArray::GetFirstBytecodeAddress(from.op_arrow());
        event.to_address = BytecodeArray::GetFirstBytecodeAddress(to.op_arrow());
        Self::LogWriteStruct::<LowLevelLogger_CodeMoveStruct, { LowLevelLogger_CodeMoveStruct::kTag }>(
            this,
            &raw const event,
        );
    }

    pub unsafe fn LogWriteBytes(this: *mut Self, bytes: *const i8, size: usize) {
        fwrite(bytes as *const rt::c_void, 1, size, (*this).ll_output_handle_);
    }

    pub unsafe fn CodeMovingGCEvent(this: *mut Self) {
        let tag = Self::kCodeMovingGCTag;
        Self::LogWriteBytes(this, &raw const tag, size_of::<i8>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JitLogger {
    pub base: CodeEventLogger,
    pub code_event_handler_: Option<unsafe fn(*const JitCodeEvent)>,
    pub logger_mutex_: Mutex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JitLogger_vtable {
    pub destroy: unsafe fn(*mut JitLogger),
    pub delete: unsafe fn(*mut JitLogger),
    pub CodeCreateEvent: unsafe fn(*mut JitLogger, LogEventListener_CodeTag, usize, *const i8),
    pub CodeCreateEvent_2: unsafe fn(*mut JitLogger, LogEventListener_CodeTag, usize, usize),
    pub CodeCreateEvent_3: unsafe fn(*mut JitLogger, LogEventListener_CodeTag, usize, usize, usize),
    pub CodeCreateEvent_4: unsafe fn(*mut JitLogger, LogEventListener_CodeTag, usize, usize, usize, i32, i32),
    pub CodeCreateEvent_5: unsafe fn(
        *mut JitLogger,
        LogEventListener_CodeTag,
        *const WasmCode,
        base_Vector_d161b<i8>,
        basic_string_view<i8, char_traits_i8>,
        i32,
        i32,
    ),
    pub CallbackEvent: unsafe fn(*mut JitLogger, usize, usize),
    pub GetterCallbackEvent: unsafe fn(*mut JitLogger, usize, usize),
    pub SetterCallbackEvent: unsafe fn(*mut JitLogger, usize, usize),
    pub RegExpCodeCreateEvent: unsafe fn(*mut JitLogger, usize, usize, u32),
    pub CodeMoveEvent: unsafe fn(*mut JitLogger, usize, usize),
    pub BytecodeMoveEvent: unsafe fn(*mut JitLogger, usize, usize),
    pub SharedFunctionInfoMoveEvent: unsafe fn(*mut JitLogger, usize, usize),
    pub NativeContextMoveEvent: unsafe fn(*mut JitLogger, usize, usize),
    pub CodeMovingGCEvent: unsafe fn(*mut JitLogger),
    pub CodeDisableOptEvent: unsafe fn(*mut JitLogger, usize, usize),
    pub CodeDeoptEvent: unsafe fn(*mut JitLogger, usize, DeoptimizeKind, usize, i32),
    pub CodeDependencyChangeEvent: unsafe fn(*mut JitLogger, usize, usize, *const i8),
    pub WeakCodeClearEvent: unsafe fn(*mut JitLogger),
    pub is_listening_to_code_events: unsafe fn(*mut JitLogger) -> bool,
    pub allows_code_compaction: unsafe fn(*mut JitLogger) -> bool,
    pub LogRecordedBuffer: unsafe fn(*mut JitLogger, usize, usize, *const i8, usize),
    pub LogRecordedBuffer_2: unsafe fn(*mut JitLogger, *const WasmCode, *const i8, usize),
}

pub static JitLogger_VTABLE: rt::Const<(rt::VTable<JitLogger_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JitLogger_vtable {
        destroy: JitLogger::dtor,
        delete: |p0| unsafe {
            JitLogger::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CodeCreateEvent: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::CodeCreateEvent(p0 as *mut CodeEventLogger, p1, rt::same_bytes(p2), p3)
        },
        CodeCreateEvent_2: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::CodeCreateEvent_DirectHandle_Name(
                p0 as *mut CodeEventLogger,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        CodeCreateEvent_3: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__dbead(
                p0 as *mut CodeEventLogger,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        CodeCreateEvent_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__ae25f(
                p0 as *mut CodeEventLogger,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        CodeCreateEvent_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::CodeCreateEvent_WasmCode_ptr(p0 as *mut CodeEventLogger, p1, p2, p3, p4, p5, p6)
        },
        CallbackEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::CallbackEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        GetterCallbackEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::GetterCallbackEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        SetterCallbackEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::SetterCallbackEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        RegExpCodeCreateEvent: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::RegExpCodeCreateEvent(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        CodeMoveEvent: |p0, p1, p2| unsafe { JitLogger::CodeMoveEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2)) },
        BytecodeMoveEvent: |p0, p1, p2| unsafe {
            JitLogger::BytecodeMoveEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        SharedFunctionInfoMoveEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::SharedFunctionInfoMoveEvent(p0 as *mut CodeEventLogger, p1, p2)
        },
        NativeContextMoveEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::NativeContextMoveEvent(p0 as *mut CodeEventLogger, p1, p2)
        },
        CodeMovingGCEvent: |p0| unsafe { CodeEventLogger::CodeMovingGCEvent(p0 as *mut CodeEventLogger) },
        CodeDisableOptEvent: |p0, p1, p2| unsafe {
            JitLogger::CodeDisableOptEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        CodeDeoptEvent: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::CodeDeoptEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2, p3, p4)
        },
        CodeDependencyChangeEvent: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::CodeDependencyChangeEvent(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                p3,
            )
        },
        WeakCodeClearEvent: |p0| unsafe { CodeEventLogger::WeakCodeClearEvent(p0 as *mut CodeEventLogger) },
        is_listening_to_code_events: |p0| unsafe {
            CodeEventLogger::is_listening_to_code_events(p0 as *mut CodeEventLogger)
        },
        allows_code_compaction: |p0| unsafe { LogEventListener::allows_code_compaction(p0 as *mut LogEventListener) },
        LogRecordedBuffer: |p0, p1, p2, p3, p4| unsafe {
            JitLogger::LogRecordedBuffer_Tagged_AbstractCode(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
        },
        LogRecordedBuffer_2: JitLogger::LogRecordedBuffer,
    },
},));

impl JitLogger {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const JitLogger_VTABLE.0.0.slots as *const rt::Table;
        Mutex::dtor(&raw mut (*this).logger_mutex_);
        CodeEventLogger::dtor(this as *mut CodeEventLogger);
    }

    #[inline]
    pub unsafe fn CodeDisableOptEvent(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
    }

    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        code_event_handler: Option<unsafe fn(*const JitCodeEvent)>,
    ) {
        CodeEventLogger::ctor(this as *mut CodeEventLogger, isolate);
        (*this).base.base.vptr = &raw const JitLogger_VTABLE.0.0.slots as *const rt::Table;
        (*this).code_event_handler_ = code_event_handler;
        Mutex::ctor(&raw mut (*this).logger_mutex_);
    }

    pub unsafe fn LogRecordedBuffer_Tagged_AbstractCode(
        this: *mut Self,
        code: internal_Tagged_c3d49<AbstractCode, Tagged_HeapObject>,
        maybe_shared: MaybeDirectHandle<SharedFunctionInfo>,
        name: *const i8,
        length: usize,
    ) {
        let mut event = JitCodeEvent::new();
        event.type_ = JitCodeEvent::CODE_ADDED;
        event.code_start = AbstractCode::InstructionStart(code.op_arrow()) as *mut rt::c_void;
        event.code_type =
            if IsCode_Tagged_HeapObject(code.base) { JitCodeEvent::JIT_CODE } else { JitCodeEvent::BYTE_CODE };
        event.code_len = AbstractCode::InstructionSize(code.op_arrow()) as usize;
        let mut shared = DirectHandle::<SharedFunctionInfo>::new();
        if maybe_shared.internal_ToHandle_T_const_282_87837(&raw mut shared)
            && IsScript_Tagged_HeapObject(SharedFunctionInfo::script(
                shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ))
        {
            event.script =
                ToApiHandle::<UnboundScript>(DirectHandle::<Object>::new_T_669::<SharedFunctionInfo>(shared));
        } else {
            event.script = Local::<UnboundScript>::new();
        }
        (*event.name()).str_ = name;
        (*event.name()).len = length;
        event.isolate = (*this).base.isolate_ as *mut crate::include::v8_isolate::Isolate;
        rt::known((*this).code_event_handler_)(&raw const event);
    }

    pub unsafe fn LogRecordedBuffer(this: *mut Self, code: *const WasmCode, name: *const i8, length: usize) {
        let mut event = JitCodeEvent::new();
        event.type_ = JitCodeEvent::CODE_ADDED;
        event.code_type = JitCodeEvent::WASM_CODE;
        event.code_start = WasmCode::instructions(code).begin() as *mut rt::c_void;
        event.code_len = WasmCode::instructions(code).length() as usize;
        (*event.name()).str_ = name;
        (*event.name()).len = length;
        event.isolate = (*this).base.isolate_ as *mut crate::include::v8_isolate::Isolate;
        if !WasmCode::IsAnonymous(code) {
            // Skip for WasmCode::Kind::kWasmToJsWrapper.
            let source_map = NativeModule::GetWasmSourceMap(WasmCode::native_module(code));
            let code_ref = (*vector_WasmFunction::op_index_const(
                &raw const (*NativeModule::module(WasmCode::native_module(code))).functions,
                WasmCode::index(code) as usize,
            ))
            .code;
            let code_offset = code_ref.offset();
            let code_end_offset = code_ref.end_offset();
            let mut mapping_info = vector_line_info_t::new();
            let _mapping_info = rt::guard(&raw mut mapping_info);
            rt::local!(filename, string);
            string::ctor(filename);
            let _filename = rt::guard(filename);
            let mut wasm_source_info = unique_ptr_wasm_source_info_t::new_157();
            let _wasm_source_info = rt::guard(&raw mut wasm_source_info);
            if !source_map.is_null()
                && WasmModuleSourceMap::IsValid(source_map)
                && WasmModuleSourceMap::HasSource(source_map, code_offset as usize, code_end_offset as usize)
            {
                let mut last_line_number: usize = 0;
                {
                    rt::local!(iterator, SourcePositionTableIterator);
                    SourcePositionTableIterator::ctor(
                        iterator,
                        WasmCode::source_positions(code),
                        SourcePositionTableIterator::kJavaScriptOnly,
                        SourcePositionTableIterator::kSkipFunctionEntry,
                    );
                    while !SourcePositionTableIterator::done(iterator) {
                        'next: {
                            let offset = (SourcePositionTableIterator::source_position(iterator).ScriptOffset() as u32)
                                .wrapping_add(code_offset);
                            if !WasmModuleSourceMap::HasValidEntry(source_map, code_offset as usize, offset as usize) {
                                break 'next;
                            }
                            if string::__Cr_empty_const_672c8(filename) {
                                {
                                    rt::temp!(t_1, string);
                                    WasmModuleSourceMap::GetFilename(t_1.p(), source_map, offset as usize);
                                    string::__Cr_op_assign_string_ref_7549b(filename, t_1.live());
                                }
                            }
                            vector_line_info_t::__Cr_push_back_T_6da8b(
                                &raw mut mapping_info,
                                &mut JitCodeEvent_line_info_t {
                                    offset: SourcePositionTableIterator::code_offset(iterator) as usize,
                                    pos: last_line_number,
                                    position_type: JitCodeEvent::POSITION,
                                },
                            );
                            last_line_number =
                                WasmModuleSourceMap::GetSourceLine(source_map, offset as usize).wrapping_add(1);
                        }
                        SourcePositionTableIterator::Advance(iterator);
                    }
                }
                unique_ptr_wasm_source_info_t::__Cr_op_assign_T_93b4f(
                    &raw mut wasm_source_info,
                    &mut rt::scoped(make_unique_T_712::<JitCodeEvent_wasm_source_info_t>(rt::zeroed!(
                        JitCodeEvent_wasm_source_info_t
                    )))
                    .0,
                );
                (*wasm_source_info.op_arrow()).filename = string::__Cr_c_str_const_e0295(filename);
                (*wasm_source_info.op_arrow()).filename_size = string::__Cr_size_const_a6eef(filename);
                (*wasm_source_info.op_arrow()).line_number_table_size =
                    vector_line_info_t::size(&raw const mapping_info);
                (*wasm_source_info.op_arrow()).line_number_table = vector_line_info_t::data(&raw mut mapping_info);
                event.wasm_source_info = wasm_source_info.get();
            }
        }
        rt::known((*this).code_event_handler_)(&raw const event);
    }

    pub unsafe fn CodeMoveEvent(
        this: *mut Self,
        from: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        to: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).logger_mutex_));
        let mut code = internal_Tagged_c3d49::<Code, Tagged_HeapObject>::new();
        if !InstructionStream::TryGetCodeUnchecked(from.op_arrow(), &raw mut code, kAcquireLoad) {
            // Not yet fully initialized and no CodeCreateEvent has been emitted yet.
            return;
        }
        let mut event = JitCodeEvent::new();
        event.type_ = JitCodeEvent::CODE_MOVED;
        event.code_type = JitCodeEvent::JIT_CODE;
        event.code_start = InstructionStream::instruction_start(from.op_arrow()) as *mut rt::c_void;
        event.code_len = Code::instruction_size(code.op_arrow()) as usize;
        *event.new_code_start() = InstructionStream::instruction_start(to.op_arrow()) as *mut rt::c_void;
        event.isolate = (*this).base.isolate_ as *mut crate::include::v8_isolate::Isolate;
        rt::known((*this).code_event_handler_)(&raw const event);
    }

    pub unsafe fn BytecodeMoveEvent(
        this: *mut Self,
        from: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
        to: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).logger_mutex_));
        let mut event = JitCodeEvent::new();
        event.type_ = JitCodeEvent::CODE_MOVED;
        event.code_type = JitCodeEvent::BYTE_CODE;
        event.code_start = BytecodeArray::GetFirstBytecodeAddress(from.op_arrow()) as *mut rt::c_void;
        event.code_len = BytecodeArray::length(from.op_arrow()) as usize;
        *event.new_code_start() = BytecodeArray::GetFirstBytecodeAddress(to.op_arrow()) as *mut rt::c_void;
        event.isolate = (*this).base.isolate_ as *mut crate::include::v8_isolate::Isolate;
        rt::known((*this).code_event_handler_)(&raw const event);
    }

    pub unsafe fn AddCodeLinePosInfoEvent(
        this: *mut Self,
        jit_handler_data: *mut rt::c_void,
        pc_offset: i32,
        position: i32,
        position_type: JitCodeEvent_PositionType,
        code_type: JitCodeEvent_CodeType,
    ) {
        let mut event = JitCodeEvent::new();
        event.type_ = JitCodeEvent::CODE_ADD_LINE_POS_INFO;
        event.code_type = code_type;
        event.user_data = jit_handler_data;
        event.line_info.offset = pc_offset as usize;
        event.line_info.pos = position as usize;
        event.line_info.position_type = position_type;
        event.isolate = (*this).base.isolate_ as *mut crate::include::v8_isolate::Isolate;
        rt::known((*this).code_event_handler_)(&raw const event);
    }

    pub unsafe fn StartCodePosInfoEvent(this: *mut Self, code_type: JitCodeEvent_CodeType) -> *mut rt::c_void {
        let mut event = JitCodeEvent::new();
        event.type_ = JitCodeEvent::CODE_START_LINE_INFO_RECORDING;
        event.code_type = code_type;
        event.isolate = (*this).base.isolate_ as *mut crate::include::v8_isolate::Isolate;
        rt::known((*this).code_event_handler_)(&raw const event);
        event.user_data
    }

    pub unsafe fn EndCodePosInfoEvent(
        this: *mut Self,
        start_address: usize,
        jit_handler_data: *mut rt::c_void,
        code_type: JitCodeEvent_CodeType,
    ) {
        let mut event = JitCodeEvent::new();
        event.type_ = JitCodeEvent::CODE_END_LINE_INFO_RECORDING;
        event.code_type = code_type;
        event.code_start = start_address as *mut rt::c_void;
        event.user_data = jit_handler_data;
        event.isolate = (*this).base.isolate_ as *mut crate::include::v8_isolate::Isolate;
        rt::known((*this).code_event_handler_)(&raw const event);
    }
}

/// TODO(lpy): Keeping sampling thread inside V8 is a workaround currently,
/// the reason is to reduce code duplication during migration to sampler library,
/// sampling thread, as well as the sampler, will be moved to D8 eventually.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingThread {
    pub base: Thread,
    pub sampler_: *mut Sampler,
    pub interval_microseconds_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingThread_vtable {
    pub destroy: unsafe fn(*mut SamplingThread),
    pub delete: unsafe fn(*mut SamplingThread),
    pub Run: unsafe fn(*mut SamplingThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut SamplingThread),
    pub Dispatch: unsafe fn(*mut SamplingThread),
}

pub static SamplingThread_VTABLE: rt::Const<(rt::VTable<SamplingThread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SamplingThread_vtable {
        destroy: SamplingThread::dtor,
        delete: |p0| unsafe {
            SamplingThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: SamplingThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl SamplingThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    pub const kSamplingThreadStackSize: i32 = 64 * KB;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, sampler: *mut Sampler, interval_microseconds: i32) {
        Thread::ctor(
            this as *mut Thread,
            &Thread_Options::new_i8_ptr_i32(c"SamplingThread".as_ptr(), Self::kSamplingThreadStackSize),
        );
        (*this).base.vptr = &raw const SamplingThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).sampler_ = sampler;
        (*this).interval_microseconds_ = interval_microseconds;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        while Sampler::IsActive((*this).sampler_) {
            Sampler::DoSample((*this).sampler_);
            OS::Sleep(TimeDelta::FromMicroseconds((*this).interval_microseconds_ as isize));
        }
    }
}

/// The Profiler samples pc and sp values for the main thread.
/// Each sample is appended to a circular buffer.
/// An independent thread removes data and writes it to the log.
/// This design minimizes the time spent in the sampler.
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Profiler {
    pub base: Thread,
    pub isolate_: *mut Isolate,
    /// Buffer storage.
    pub buffer_: [TickSample; Profiler::kBufferSize as usize],
    /// Index to the buffer head.
    pub head_: i32,
    /// Index to the buffer tail.
    pub tail_: i32,
    /// Tell whether a buffer overflow has occurred.
    pub overflow_: i32,
    /// Semaphore used for buffer synchronization.
    pub buffer_semaphore_: Semaphore,
    /// Tells whether worker thread should continue running.
    pub running_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Profiler_vtable {
    pub destroy: unsafe fn(*mut Profiler),
    pub delete: unsafe fn(*mut Profiler),
    pub Run: unsafe fn(*mut Profiler),
    pub NotifyStartedAndDispatch: unsafe fn(*mut Profiler),
    pub Dispatch: unsafe fn(*mut Profiler),
}

pub static Profiler_VTABLE: rt::Const<(rt::VTable<Profiler_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Profiler_vtable {
        destroy: Profiler::dtor,
        delete: |p0| unsafe {
            Profiler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: Profiler::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl Profiler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const Profiler_VTABLE.0.0.slots as *const rt::Table;
        Semaphore::dtor(&raw mut (*this).buffer_semaphore_);
        Thread::dtor(this as *mut Thread);
    }

    /// Inserts collected profiling data into buffer.
    #[inline]
    pub unsafe fn Insert(this: *mut Self, sample: *mut TickSample) {
        if Self::Succ(this, (*this).head_) == Acquire_Load_i32(&raw const (*this).tail_) {
            Relaxed_Store_i32(&raw mut (*this).overflow_, true as i32);
        } else {
            *(&raw mut (*this).buffer_ as *mut TickSample).offset((*this).head_ as isize) = *sample;
            (*this).head_ = Self::Succ(this, (*this).head_);
            Semaphore::Signal(&raw mut (*this).buffer_semaphore_); // Tell we have an element.
        }
    }

    /// Waits for a signal and removes profiling data.
    #[inline]
    pub unsafe fn Remove(this: *mut Self, sample: *mut TickSample) -> bool {
        Semaphore::Wait(&raw mut (*this).buffer_semaphore_); // Wait for an element.
        *sample =
            *(&raw mut (*this).buffer_ as *mut TickSample).offset(Relaxed_Load_i32(&raw const (*this).tail_) as isize);
        let result = Relaxed_Load_i32(&raw const (*this).overflow_) != 0;
        Release_Store_i32(&raw mut (*this).tail_, Self::Succ(this, Relaxed_Load_i32(&raw const (*this).tail_)));
        Relaxed_Store_i32(&raw mut (*this).overflow_, false as i32);
        result
    }

    /// Returns the next index in the cyclic buffer.
    #[inline]
    pub unsafe fn Succ(this: *mut Self, index: i32) -> i32 { index.wrapping_add(1) % Self::kBufferSize }

    /// Cyclic buffer for communicating profiling samples
    /// between the signal handler and the worker thread.
    pub const kBufferSize: i32 = 128;
}

///
/// Ticker used to provide ticks to the profiler and the sliding state
/// window.
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ticker {
    pub base: Sampler,
    pub profiler_: *mut Profiler,
    pub sampling_thread_: unique_ptr_SamplingThread,
    pub perThreadData_: *mut Isolate_PerIsolateThreadData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ticker_vtable {
    pub destroy: unsafe fn(*mut Ticker),
    pub delete: unsafe fn(*mut Ticker),
    pub SampleStack: unsafe fn(*mut Ticker, *const RegisterState),
}

pub static Ticker_VTABLE: rt::Const<(rt::VTable<Ticker_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Ticker_vtable {
        destroy: Ticker::dtor,
        delete: |p0| unsafe {
            Ticker::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SampleStack: Ticker::SampleStack,
    },
},));

impl Ticker {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, interval_microseconds: i32) {
        Sampler::ctor(this as *mut Sampler, isolate as *mut crate::include::v8_isolate::Isolate);
        (*this).base.vptr = &raw const Ticker_VTABLE.0.0.slots as *const rt::Table;
        (*this).profiler_ = std::ptr::null_mut::<Profiler>();
        (*this).sampling_thread_ = make_unique_SamplingThread_0(this as *mut Sampler, interval_microseconds);
        (*this).perThreadData_ = Isolate::FindPerThreadDataForThisThread(isolate);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const Ticker_VTABLE.0.0.slots as *const rt::Table;
        if Sampler::IsActive(this as *const Sampler) {
            Sampler::Stop(this as *mut Sampler);
        }
        unique_ptr_SamplingThread::__Cr_dtor_d4ba9(&raw mut (*this).sampling_thread_);
        Sampler::dtor(this as *mut Sampler);
    }

    #[inline]
    pub unsafe fn Start(this: *mut Self) {
        // Check whether the sampler can be used. If this fails on test bots, the
        // corresponding test probably needs to be disabled in the sandbox +
        // hardware support configuration until crbug.com/429173713 is resolved.
        rt::check!(
            HardwareSandboxingDisabledOrSupportsSignalDeliveryInSandbox(),
            V8_Fatal,
            c"HardwareSandboxingDisabledOrSupportsSignalDeliveryInSandbox()"
        );
        Sampler::Start(this as *mut Sampler);
    }

    #[inline]
    pub unsafe fn SetProfiler(this: *mut Self, profiler: *mut Profiler) {
        (*this).profiler_ = profiler;
        if !Sampler::IsActive(this as *const Sampler) {
            Self::Start(this);
        }
        Thread::StartSynchronously((*this).sampling_thread_.op_arrow() as *mut Thread);
    }

    #[inline]
    pub unsafe fn ClearProfiler(this: *mut Self) {
        (*this).profiler_ = std::ptr::null_mut::<Profiler>();
        if Sampler::IsActive(this as *const Sampler) {
            Sampler::Stop(this as *mut Sampler);
        }
        Thread::Join((*this).sampling_thread_.op_arrow() as *mut Thread);
    }

    #[inline]
    pub unsafe fn SampleStack(this: *mut Self, state: *const RegisterState) {
        if (*this).profiler_.is_null() {
            return;
        }
        let isolate = Sampler::isolate(this as *const Sampler) as *mut Isolate;
        if Isolate::was_locker_ever_used(isolate)
            && (!ThreadManager::IsLockedByThread(
                Isolate::thread_manager(isolate),
                Isolate_PerIsolateThreadData::thread_id((*this).perThreadData_),
            ) || !Isolate_PerIsolateThreadData::thread_state((*this).perThreadData_).is_null())
        {
            return;
        }
        if Isolate::current_vm_state(isolate) == LOGGING {
            return;
        }
        if !(*v8_flags.p()).prof_include_idle.to_bool() && IsIdle(Isolate::current_vm_state(isolate)) {
            return;
        }
        rt::local!(sample, TickSample);
        TickSample::ctor(sample);
        TickSample::Init(
            sample,
            isolate,
            state,
            TickSample::kIncludeCEntryFrame,
            true,
            true,
            TimeDelta::new(),
            __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt),
            std::ptr::null_mut::<rt::c_void>(),
        );
        Profiler::Insert((*this).profiler_, sample);
    }
}

impl Profiler {
    ///
    /// Profiler implementation when invoking with --prof.
    ///
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"v8:Profiler".as_ptr(), 0));
        (*this).base.vptr = &raw const Profiler_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        rt::construct_array(&raw mut (*this).buffer_ as *mut TickSample, rt::len(&raw const (*this).buffer_), |e_1| {
            TickSample::ctor(e_1)
        });
        (*this).head_ = 0;
        Semaphore::ctor(&raw mut (*this).buffer_semaphore_, 0);
        Relaxed_Store_i32(&raw mut (*this).tail_, 0);
        Relaxed_Store_i32(&raw mut (*this).overflow_, false as i32);
        Relaxed_Store_i32(&raw mut (*this).running_, 0);
    }

    pub unsafe fn Engage(this: *mut Self) {
        rt::local!(addresses, vector_SharedLibraryAddress);
        OS::GetSharedLibraryAddresses(addresses);
        let _addresses = rt::guard(addresses);
        for address in rt::each(
            vector_SharedLibraryAddress::begin(addresses).__i_,
            vector_SharedLibraryAddress::end(addresses).__i_,
        ) {
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::SharedLibraryEvent(
                    Isolate::v8_file_logger((*this).isolate_),
                    &raw const (*address).library_path,
                    (*address).start,
                    (*address).end,
                    (*address).aslr_slide,
                );
            }
        }
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::SharedLibraryEnd(Isolate::v8_file_logger((*this).isolate_));
        }
        // Start thread processing the profiler buffer.
        Relaxed_Store_i32(&raw mut (*this).running_, 1);
        rt::check!(Thread::Start(this as *mut Thread), V8_Fatal, c"Start()");
        // Register to get ticks.
        let logger = Isolate::v8_file_logger((*this).isolate_);
        Ticker::SetProfiler((*logger).ticker_.op_arrow(), this);
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::ProfilerBeginEvent(Isolate::v8_file_logger((*this).isolate_));
        }
    }

    pub unsafe fn Disengage(this: *mut Self) {
        // Stop receiving ticks.
        Ticker::ClearProfiler((*Isolate::v8_file_logger((*this).isolate_)).ticker_.op_arrow());
        // Terminate the worker thread by setting running_ to false,
        // inserting a fake element in the queue and then wait for
        // the thread to terminate.
        Relaxed_Store_i32(&raw mut (*this).running_, 0);
        rt::local!(sample, TickSample);
        TickSample::ctor(sample);
        Self::Insert(this, sample);
        Thread::Join(this as *mut Thread);
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::UncheckedStringEvent(
                Isolate::v8_file_logger((*this).isolate_),
                c"profiler".as_ptr(),
                c"end".as_ptr(),
            );
        }
    }

    pub unsafe fn Run(this: *mut Self) {
        rt::local!(sample, TickSample);
        TickSample::ctor(sample);
        let mut overflow = Self::Remove(this, sample);
        while Relaxed_Load_i32(&raw const (*this).running_) != 0 {
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::TickEvent(Isolate::v8_file_logger((*this).isolate_), sample, overflow);
            }
            overflow = Self::Remove(this, sample);
        }
    }
}

impl V8FileLogger {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        *(this as *mut LogEventListener) = LogEventListener::new();
        (*this).base.vptr = &raw const V8FileLogger_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).ticker_ = unique_ptr_Ticker::new_157();
        (*this).profiler_ = unique_ptr_Profiler::new_157();
        (*this).is_logging_ = __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false);
        (*this).log_file_ = unique_ptr_LogFile::new_157();
        (*this).perf_basic_logger_ = unique_ptr_PerfBasicLogger::new_157();
        (*this).perf_jit_logger_ = unique_ptr_PerfJitLogger::new_157();
        (*this).ll_logger_ = unique_ptr_LowLevelLogger::new_157();
        (*this).jit_logger_ = unique_ptr_JitLogger::new_157();
        set_i32::ctor(&raw mut (*this).logged_source_code_);
        (*this).next_source_info_id_ = 0;
        (*this).is_initialized_ = false;
        (*this).existing_code_logger_ = ExistingCodeLogger::new(isolate, std::ptr::null_mut::<LogEventListener>());
        (*this).timer_ = ElapsedTimer::new();
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const V8FileLogger_VTABLE.0.0.slots as *const rt::Table;
        set_i32::__Cr_dtor_92975(&raw mut (*this).logged_source_code_);
        unique_ptr_JitLogger::__Cr_dtor_d77a7(&raw mut (*this).jit_logger_);
        unique_ptr_LowLevelLogger::__Cr_dtor_bd7ca(&raw mut (*this).ll_logger_);
        unique_ptr_PerfJitLogger::__Cr_dtor_69fd2(&raw mut (*this).perf_jit_logger_);
        unique_ptr_PerfBasicLogger::__Cr_dtor_a91d3(&raw mut (*this).perf_basic_logger_);
        unique_ptr_LogFile::__Cr_dtor_2df4e(&raw mut (*this).log_file_);
        unique_ptr_Profiler::__Cr_dtor_f968a(&raw mut (*this).profiler_);
        unique_ptr_Ticker::__Cr_dtor_25b5c(&raw mut (*this).ticker_);
        LogEventListener::dtor(this as *mut LogEventListener);
    }
}

pub static V8FileLogger_kNext: rt::Const<LogSeparator> = rt::Const::new(log_separator::kSeparator);

impl V8FileLogger {
    pub unsafe fn Time(this: *mut Self) -> isize {
        if FlagValues::verify_predictable.to_bool() {
            return rt::f64_to_isize(Heap::MonotonicallyIncreasingTimeInMs(Isolate::heap((*this).isolate_)) * 1e03);
        }
        TimeDelta::InMicroseconds(&ElapsedTimer::Elapsed(&raw const (*this).timer_))
    }
}

/// These logger can be called concurrently, so only update the VMState if
/// the call is from the main thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VMStateIfMainThread_9 {
    pub vm_state_: optional_VMState_9,
}

impl rt::Destroy for VMStateIfMainThread_9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VMStateIfMainThread_9) { VMStateIfMainThread_9::dtor(this) }
}

impl VMStateIfMainThread_9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { optional_VMState_9::__Cr_dtor_6dfd3(&raw mut (*this).vm_state_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut isolate: *mut Isolate) {
        (*this).vm_state_ = optional_VMState_9::__Cr_new_5e35f();
        if ThreadId::Current().op_eq(Isolate::thread_id(isolate)) {
            optional_VMState_9::__Cr_emplace_Isolate_ptr_ref_467_47113(&raw mut (*this).vm_state_, &raw mut isolate);
        }
    }
}

impl V8FileLogger {
    /// Emits the profiler's first message.
    pub unsafe fn ProfilerBeginEvent(this: *mut Self) {
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_FlagValue_i32(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_const_i8_ptr(
                    LogFile_MessageBuilder::op_shl_LogSeparator(
                        LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"profiler".as_ptr()),
                        *V8FileLogger_kNext.p(),
                    ),
                    c"begin".as_ptr(),
                ),
                *V8FileLogger_kNext.p(),
            ),
            (*v8_flags.p()).prof_sampling_interval,
        );
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    pub unsafe fn StringEvent(this: *mut Self, name: *const i8, value: *const i8) {
        if (*v8_flags.p()).log.to_bool() {
            Self::UncheckedStringEvent(this, name, value);
        }
    }

    /// Logs a StringEvent regardless of whether v8_flags.log is true.
    pub unsafe fn UncheckedStringEvent(this: *mut Self, name: *const i8, value: *const i8) {
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_const_i8_ptr(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, name),
                *V8FileLogger_kNext.p(),
            ),
            value,
        );
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    /// Emits an event with an int value -> (name, value).
    pub unsafe fn IntPtrTEvent(this: *mut Self, name: *const i8, value: isize) {
        if !(*v8_flags.p()).log.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_LogSeparator(
            LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, name),
            *V8FileLogger_kNext.p(),
        );
        LogFile_MessageBuilder::AppendFormatString(msg, c"%ld".as_ptr(), rt::va!(value));
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    pub unsafe fn SharedLibraryEvent(
        this: *mut Self,
        library_path: *const string,
        start: usize,
        end: usize,
        aslr_slide: isize,
    ) {
        if !(*v8_flags.p()).prof_cpp.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_isize(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_void_ptr(
                    LogFile_MessageBuilder::op_shl_LogSeparator(
                        LogFile_MessageBuilder::op_shl_void_ptr(
                            LogFile_MessageBuilder::op_shl_LogSeparator(
                                LogFile_MessageBuilder::op_shl_const_i8_ptr(
                                    LogFile_MessageBuilder::op_shl_LogSeparator(
                                        LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"shared-library".as_ptr()),
                                        *V8FileLogger_kNext.p(),
                                    ),
                                    string::__Cr_c_str_const_e0295(library_path),
                                ),
                                *V8FileLogger_kNext.p(),
                            ),
                            start as *mut rt::c_void,
                        ),
                        *V8FileLogger_kNext.p(),
                    ),
                    end as *mut rt::c_void,
                ),
                *V8FileLogger_kNext.p(),
            ),
            aslr_slide,
        );
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    pub unsafe fn SharedLibraryEnd(this: *mut Self) {
        if !(*v8_flags.p()).prof_cpp.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"shared-library-end".as_ptr());
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    pub unsafe fn CurrentTimeEvent(this: *mut Self) {
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_isize(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"current-time".as_ptr()),
                *V8FileLogger_kNext.p(),
            ),
            Self::Time(this),
        );
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    pub unsafe fn TimerEvent(this: *mut Self, se: LogEventStatus, name: *const i8) {
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        match se {
            kStart => {
                LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"timer-event-start".as_ptr());
            }
            kEnd => {
                LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"timer-event-end".as_ptr());
            }
            kLog => {
                LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"timer-event".as_ptr());
            }
            _ => {}
        }
        LogFile_MessageBuilder::op_shl_isize(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_const_i8_ptr(
                    LogFile_MessageBuilder::op_shl_LogSeparator(msg, *V8FileLogger_kNext.p()),
                    name,
                ),
                *V8FileLogger_kNext.p(),
            ),
            Self::Time(this),
        );
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    pub unsafe fn is_logging(this: *mut Self) -> bool {
        // Disable logging while the CPU profiler is running.
        if Isolate::is_profiling((*this).isolate_) {
            return false;
        }
        __atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).is_logging_.base,
            memory_order_relaxed,
        )
    }

    /// Emits memory management events for C allocated structures.
    pub unsafe fn NewEvent(this: *mut Self, name: *const i8, object: *mut rt::c_void, size: usize) {
        if !(*v8_flags.p()).log.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_u32(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_void_ptr(
                    LogFile_MessageBuilder::op_shl_LogSeparator(
                        LogFile_MessageBuilder::op_shl_const_i8_ptr(
                            LogFile_MessageBuilder::op_shl_LogSeparator(
                                LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"new".as_ptr()),
                                *V8FileLogger_kNext.p(),
                            ),
                            name,
                        ),
                        *V8FileLogger_kNext.p(),
                    ),
                    object,
                ),
                *V8FileLogger_kNext.p(),
            ),
            size as u32,
        );
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    pub unsafe fn DeleteEvent(this: *mut Self, name: *const i8, object: *mut rt::c_void) {
        if !(*v8_flags.p()).log.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_void_ptr(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_const_i8_ptr(
                    LogFile_MessageBuilder::op_shl_LogSeparator(
                        LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"delete".as_ptr()),
                        *V8FileLogger_kNext.p(),
                    ),
                    name,
                ),
                *V8FileLogger_kNext.p(),
            ),
            object,
        );
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }
}

pub unsafe fn AppendCodeCreateHeader_MessageBuilder_ref(
    msg: *mut LogFile_MessageBuilder,
    tag: LogEventListener_CodeTag,
    kind: CodeKind,
    address: *mut u8,
    size: i32,
    time: usize,
) {
    LogFile_MessageBuilder::op_shl_LogSeparator(
        LogFile_MessageBuilder::op_shl_i32(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_void_ptr(
                    LogFile_MessageBuilder::op_shl_LogSeparator(
                        LogFile_MessageBuilder::op_shl_usize(
                            LogFile_MessageBuilder::op_shl_LogSeparator(
                                LogFile_MessageBuilder::op_shl_i32(
                                    LogFile_MessageBuilder::op_shl_LogSeparator(
                                        LogFile_MessageBuilder::op_shl_CodeTag(
                                            LogFile_MessageBuilder::op_shl_LogSeparator(
                                                LogFile_MessageBuilder::op_shl_Event(
                                                    msg,
                                                    log_event_listener_event::kCodeCreation,
                                                ),
                                                *V8FileLogger_kNext.p(),
                                            ),
                                            tag,
                                        ),
                                        *V8FileLogger_kNext.p(),
                                    ),
                                    kind as i32,
                                ),
                                *V8FileLogger_kNext.p(),
                            ),
                            time,
                        ),
                        *V8FileLogger_kNext.p(),
                    ),
                    address as *mut rt::c_void,
                ),
                *V8FileLogger_kNext.p(),
            ),
            size,
        ),
        *V8FileLogger_kNext.p(),
    );
}

pub unsafe fn AppendCodeCreateHeader(
    isolate: *mut Isolate,
    msg: *mut LogFile_MessageBuilder,
    tag: LogEventListener_CodeTag,
    code: internal_Tagged_c3d49<AbstractCode, Tagged_HeapObject>,
    time: usize,
) {
    AppendCodeCreateHeader_MessageBuilder_ref(
        msg,
        tag,
        AbstractCode::kind(code.op_arrow()),
        AbstractCode::InstructionStart(code.op_arrow()) as *mut u8,
        AbstractCode::InstructionSize(code.op_arrow()),
        time,
    );
}

impl V8FileLogger {
    // We log source code information in the form:
    //
    // code-source-info <addr>,<script>,<start>,<end>,<pos>,<inline-pos>,<fns>
    //
    // where
    //   <addr> is code object address
    //   <script> is script id
    //   <start> is the starting position inside the script
    //   <end> is the end position inside the script
    //   <pos> is source position table encoded in the string,
    //      it is a sequence of C<code-offset>O<script-offset>[I<inlining-id>]
    //      where
    //        <code-offset> is the offset within the code object
    //        <script-offset> is the position within the script
    //        <inlining-id> is the offset in the <inlining> table
    //   <inlining> table is a sequence of strings of the form
    //      F<function-id>O<script-offset>[I<inlining-id>]
    //      where
    //         <function-id> is an index into the <fns> function table
    //   <fns> is the function table encoded as a sequence of strings
    //      S<shared-function-info-address>

    pub unsafe fn LogSourceCodeInformation(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
        let script_object = Tagged_Object::new_TaggedImpl_1_usize(
            SharedFunctionInfo::script(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        );
        if !IsScript(script_object) {
            return;
        }
        let script = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Script>(
            script_object,
            SourceLocation::CurrentIfDebug(),
        );
        Self::EnsureLogScriptSource(this, script);
        if !(*v8_flags.p()).log_source_position.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_LogSeparator(
            LogFile_MessageBuilder::op_shl_i32(
                LogFile_MessageBuilder::op_shl_LogSeparator(
                    LogFile_MessageBuilder::op_shl_i32(
                        LogFile_MessageBuilder::op_shl_LogSeparator(
                            LogFile_MessageBuilder::op_shl_i32(
                                LogFile_MessageBuilder::op_shl_LogSeparator(
                                    LogFile_MessageBuilder::op_shl_void_ptr(
                                        LogFile_MessageBuilder::op_shl_LogSeparator(
                                            LogFile_MessageBuilder::op_shl_const_i8_ptr(
                                                msg,
                                                c"code-source-info".as_ptr(),
                                            ),
                                            *V8FileLogger_kNext.p(),
                                        ),
                                        AbstractCode::InstructionStart(
                                            code.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                        ) as *mut rt::c_void,
                                    ),
                                    *V8FileLogger_kNext.p(),
                                ),
                                Script::id(script.op_arrow()),
                            ),
                            *V8FileLogger_kNext.p(),
                        ),
                        SharedFunctionInfo::StartPosition(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    ),
                    *V8FileLogger_kNext.p(),
                ),
                SharedFunctionInfo::EndPosition(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            ),
            *V8FileLogger_kNext.p(),
        );
        let mut hasInlined = false;
        let isBaseline =
            AbstractCode::kind(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == code_kind::BASELINE;
        let mut baseline_iterator = __Cr_optional_695cf::<
            BytecodeOffsetIterator,
            __optional_move_base_BytecodeOffsetIterator_0,
        >::__Cr_new_5e35f();
        let _baseline_iterator = rt::guard(&raw mut baseline_iterator);
        if isBaseline {
            let mut bytecodes = Handle::<BytecodeArray>::internal_new_T_Isolate_ptr_8d6f3(
                SharedFunctionInfo::GetBytecodeArray_Isolate(
                    shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    (*this).isolate_,
                ),
                (*this).isolate_,
            );
            let mut bytecode_offsets = Handle::<TrustedByteArray>::internal_new_T_Isolate_ptr_8d6f3(
                Code::bytecode_offset_table(
                    AbstractCode::GetCode(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ),
                (*this).isolate_,
            );
            __Cr_optional_695cf::<BytecodeOffsetIterator, __optional_move_base_BytecodeOffsetIterator_0>::emplace_c945(
                &raw mut baseline_iterator,
                &raw mut bytecode_offsets,
                &raw mut bytecodes,
            );
        }
        let source_position_table = Handle::<TrustedByteArray>::internal_new_T_Isolate_ptr_8d6f3(
            AbstractCode::SourcePositionTable(
                code.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                (*this).isolate_,
                shared.internal_op_deref_const_6bcd5(),
            ),
            (*this).isolate_,
        );
        rt::local!(iterator, SourcePositionTableIterator);
        SourcePositionTableIterator::ctor_Handle_TrustedByteArray(
            iterator,
            source_position_table,
            SourcePositionTableIterator::kJavaScriptOnly,
            SourcePositionTableIterator::kSkipFunctionEntry,
        );
        while !SourcePositionTableIterator::done(iterator) {
            let pos = SourcePositionTableIterator::source_position(iterator);
            let mut code_offset = SourcePositionTableIterator::code_offset(iterator);
            if isBaseline {
                // Use the bytecode offset to calculate pc offset for baseline code.
                BytecodeOffsetIterator::AdvanceToBytecodeOffset(__Cr_optional_695cf::<BytecodeOffsetIterator, __optional_move_base_BytecodeOffsetIterator_0>::__Cr_op_arrow_f3827(&raw mut baseline_iterator), code_offset);
                code_offset = BytecodeOffsetIterator::current_pc_start_offset(__Cr_optional_695cf::<
                    BytecodeOffsetIterator,
                    __optional_move_base_BytecodeOffsetIterator_0,
                >::__Cr_op_arrow_f3827(
                    &raw mut baseline_iterator
                )) as i32;
            }
            LogFile_MessageBuilder::op_shl_i32(
                LogFile_MessageBuilder::op_shl_const_i8_ptr(
                    LogFile_MessageBuilder::op_shl_i32(
                        LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"C".as_ptr()),
                        code_offset,
                    ),
                    c"O".as_ptr(),
                ),
                pos.ScriptOffset(),
            );
            if pos.isInlined() {
                LogFile_MessageBuilder::op_shl_i32(
                    LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"I".as_ptr()),
                    pos.InliningId(),
                );
                hasInlined = true;
            }
            SourcePositionTableIterator::Advance(iterator);
        }
        LogFile_MessageBuilder::op_shl_LogSeparator(msg, *V8FileLogger_kNext.p());
        let mut maxInlinedId: i32 = -1;
        if hasInlined {
            let inlining_positions = DeoptimizationData::InliningPositions(
                Code::deoptimization_data(
                    CheckedCast_Code_AbstractCode_Tagged(
                        code.internal_op_deref_const_6bcd5(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
                .op_arrow(),
            );
            let inlining_positions_len =
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut PodArrayBase::<
                    InliningPosition,
                    TrustedByteArray,
                >::internal_length_const_dd151(
                    inlining_positions.op_arrow() as *const PodArrayBase<InliningPosition, TrustedByteArray>
                ));
            for i in 0..inlining_positions_len {
                let inlining_pos = PodArrayBase::<InliningPosition, TrustedByteArray>::internal_get_u32_61371(
                    inlining_positions.op_arrow() as *mut PodArrayBase<InliningPosition, TrustedByteArray>,
                    i,
                );
                LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"F".as_ptr());
                if inlining_pos.inlined_function_id != -1 {
                    LogFile_MessageBuilder::op_shl_i32(msg, inlining_pos.inlined_function_id);
                    if inlining_pos.inlined_function_id > maxInlinedId {
                        maxInlinedId = inlining_pos.inlined_function_id;
                    }
                }
                let pos = inlining_pos.position;
                LogFile_MessageBuilder::op_shl_i32(
                    LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"O".as_ptr()),
                    pos.ScriptOffset(),
                );
                if pos.isInlined() {
                    LogFile_MessageBuilder::op_shl_i32(
                        LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"I".as_ptr()),
                        pos.InliningId(),
                    );
                }
            }
        }
        LogFile_MessageBuilder::op_shl_LogSeparator(msg, *V8FileLogger_kNext.p());
        if hasInlined {
            let deopt_data = Code::deoptimization_data(
                CheckedCast_Code_AbstractCode_Tagged(
                    code.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
            LogFile_MessageBuilder::op_shl_fn(msg, Some(hex));
            let mut i: i32 = 0;
            while i <= maxInlinedId {
                LogFile_MessageBuilder::op_shl_void_ptr(
                    LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"S".as_ptr()),
                    DeoptimizationData::GetInlinedFunction(deopt_data.op_arrow(), i).base.address() as *mut rt::c_void,
                );
                i = i.wrapping_add(1);
            }
            LogFile_MessageBuilder::op_shl_fn(msg, Some(dec));
        }
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    pub unsafe fn LogCodeDisassemble(this: *mut Self, code: DirectHandle<AbstractCode>) {
        if !(*v8_flags.p()).log_code_disassemble.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_LogSeparator(
            LogFile_MessageBuilder::op_shl_const_i8_ptr(
                LogFile_MessageBuilder::op_shl_LogSeparator(
                    LogFile_MessageBuilder::op_shl_void_ptr(
                        LogFile_MessageBuilder::op_shl_LogSeparator(
                            LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"code-disassemble".as_ptr()),
                            *V8FileLogger_kNext.p(),
                        ),
                        AbstractCode::InstructionStart(code.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                            as *mut rt::c_void,
                    ),
                    *V8FileLogger_kNext.p(),
                ),
                CodeKindToString(AbstractCode::kind(code.op_arrow().internal_op_arrow_const_e867b().op_arrow())),
            ),
            *V8FileLogger_kNext.p(),
        );
        {
            rt::local!(stream, ostringstream);
            ostringstream::ctor(stream);
            let _stream = rt::guard(stream);
            if !IsCode_Tagged_HeapObject(code.internal_op_deref_const_6bcd5().base) {
                BytecodeArray::Disassemble(
                    AbstractCode::GetBytecodeArray(code.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .op_arrow(),
                    stream as *mut ostream,
                );
            }
            let mut string = rt::room!(string);
            ostringstream::str__const(&raw mut string, stream);
            let _string = rt::guard(&raw mut string);
            LogFile_MessageBuilder::AppendString_usize(
                msg,
                string::__Cr_c_str_const_e0295(&raw const string),
                string::__Cr_length_const_f9999(&raw const string),
                true,
            );
        }
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    /// LogEventListener implementation.
    /// Builtins and Bytecode handlers
    pub unsafe fn CodeCreateEvent(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle<AbstractCode>,
        name: *const i8,
    ) {
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        if !(*v8_flags.p()).log_code.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        {
            let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
            let _msg_ptr = rt::guard(&raw mut msg_ptr);
            if !msg_ptr.to_bool() {
                return;
            }
            let msg = msg_ptr.get();
            AppendCodeCreateHeader(
                (*this).isolate_,
                msg,
                tag,
                code.internal_op_deref_const_6bcd5(),
                Self::Time(this) as usize,
            );
            LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, name);
            LogFile_MessageBuilder::WriteToLogFile(msg);
        }
        Self::LogCodeDisassemble(this, code);
    }

    pub unsafe fn CodeCreateEvent_DirectHandle_Name(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle<AbstractCode>,
        name: DirectHandle<Name>,
    ) {
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        if !(*v8_flags.p()).log_code.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        {
            let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
            let _msg_ptr = rt::guard(&raw mut msg_ptr);
            if !msg_ptr.to_bool() {
                return;
            }
            let msg = msg_ptr.get();
            AppendCodeCreateHeader(
                (*this).isolate_,
                msg,
                tag,
                code.internal_op_deref_const_6bcd5(),
                Self::Time(this) as usize,
            );
            LogFile_MessageBuilder::op_shl_Tagged_Name(msg, name.internal_op_deref_const_6bcd5());
            LogFile_MessageBuilder::WriteToLogFile(msg);
        }
        Self::LogCodeDisassemble(this, code);
    }

    /// Scripts
    pub unsafe fn internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__eea7d(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<Name>,
    ) {
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        if !(*v8_flags.p()).log_code.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        if op_eq(
            code.internal_op_deref_const_6bcd5(),
            internal_Cast_T_SourceLocation_520_d1ea1::<Code, AbstractCode>(
                Builtins::code(Isolate::builtins((*this).isolate_), builtin::CompileLazy),
                SourceLocation::CurrentIfDebug(),
            ),
        ) {
            return;
        }
        {
            let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
            let _msg_ptr = rt::guard(&raw mut msg_ptr);
            if !msg_ptr.to_bool() {
                return;
            }
            let msg = msg_ptr.get();
            AppendCodeCreateHeader(
                (*this).isolate_,
                msg,
                tag,
                code.internal_op_deref_const_6bcd5(),
                Self::Time(this) as usize,
            );
            LogFile_MessageBuilder::op_shl_const_i8_ptr(
                LogFile_MessageBuilder::op_shl_LogSeparator(
                    LogFile_MessageBuilder::op_shl_void_ptr(
                        LogFile_MessageBuilder::op_shl_LogSeparator(
                            LogFile_MessageBuilder::op_shl_Tagged_Name(
                                msg,
                                script_name.internal_op_deref_const_6bcd5(),
                            ),
                            *V8FileLogger_kNext.p(),
                        ),
                        HeapObject::address(
                            shared.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                        ) as *mut rt::c_void,
                    ),
                    *V8FileLogger_kNext.p(),
                ),
                ComputeMarker_Tagged_SharedFunctionInfo(
                    shared.internal_op_deref_const_6bcd5(),
                    code.internal_op_deref_const_6bcd5(),
                ),
            );
            LogFile_MessageBuilder::WriteToLogFile(msg);
        }
        Self::LogSourceCodeInformation(this, code, shared);
        Self::LogCodeDisassemble(this, code);
    }

    pub unsafe fn FeedbackVectorEvent(
        this: *mut Self,
        vector: internal_Tagged_c3d49<FeedbackVector, Tagged_HeapObject>,
        code: internal_Tagged_c3d49<AbstractCode, Tagged_HeapObject>,
    ) {
        if !(*v8_flags.p()).log_feedback_vector.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_isize(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"feedback-vector".as_ptr()),
                *V8FileLogger_kNext.p(),
            ),
            Self::Time(this),
        );
        LogFile_MessageBuilder::op_shl_SafeHeapObjectSize(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_void_ptr(
                    LogFile_MessageBuilder::op_shl_LogSeparator(msg, *V8FileLogger_kNext.p()),
                    vector.base.address() as *mut rt::c_void,
                ),
                *V8FileLogger_kNext.p(),
            ),
            FeedbackVector::length(vector.op_arrow()),
        );
        LogFile_MessageBuilder::op_shl_void_ptr(
            LogFile_MessageBuilder::op_shl_LogSeparator(msg, *V8FileLogger_kNext.p()),
            AbstractCode::InstructionStart(code.op_arrow()) as *mut rt::c_void,
        );
        LogFile_MessageBuilder::op_shl_i32(
            LogFile_MessageBuilder::op_shl_LogSeparator(msg, *V8FileLogger_kNext.p()),
            FeedbackVector::invocation_count(vector.op_arrow()),
        );
        LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"object-printing-disabled".as_ptr());
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    /// Functions
    /// Although, it is possible to extract source and line from
    /// the SharedFunctionInfo object, we left it to caller
    /// to leave logging functions free from heap allocations.
    pub unsafe fn internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__5cd4f(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<Name>,
        line: i32,
        column: i32,
    ) {
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        if !(*v8_flags.p()).log_code.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        {
            let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
            let _msg_ptr = rt::guard(&raw mut msg_ptr);
            if !msg_ptr.to_bool() {
                return;
            }
            let msg = msg_ptr.get();
            AppendCodeCreateHeader(
                (*this).isolate_,
                msg,
                tag,
                code.internal_op_deref_const_6bcd5(),
                Self::Time(this) as usize,
            );
            LogFile_MessageBuilder::op_shl_const_i8_ptr(
                LogFile_MessageBuilder::op_shl_LogSeparator(
                    LogFile_MessageBuilder::op_shl_void_ptr(
                        LogFile_MessageBuilder::op_shl_LogSeparator(
                            LogFile_MessageBuilder::op_shl_i32(
                                LogFile_MessageBuilder::op_shl_const_i8_ptr(
                                    LogFile_MessageBuilder::op_shl_i32(
                                        LogFile_MessageBuilder::op_shl_const_i8_ptr(
                                            LogFile_MessageBuilder::op_shl_Tagged_Name(
                                                LogFile_MessageBuilder::op_shl_const_i8_ptr(
                                                    LogFile_MessageBuilder::op_shl_i8_ptr(
                                                        msg,
                                                        rt::scoped(SharedFunctionInfo::DebugNameCStr(
                                                            shared
                                                                .op_arrow()
                                                                .internal_op_arrow_const_e867b()
                                                                .op_arrow(),
                                                        ))
                                                        .0
                                                        .get(),
                                                    ),
                                                    c" ".as_ptr(),
                                                ),
                                                script_name.internal_op_deref_const_6bcd5(),
                                            ),
                                            c":".as_ptr(),
                                        ),
                                        line,
                                    ),
                                    c":".as_ptr(),
                                ),
                                column,
                            ),
                            *V8FileLogger_kNext.p(),
                        ),
                        HeapObject::address(
                            shared.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                        ) as *mut rt::c_void,
                    ),
                    *V8FileLogger_kNext.p(),
                ),
                ComputeMarker_Tagged_SharedFunctionInfo(
                    shared.internal_op_deref_const_6bcd5(),
                    code.internal_op_deref_const_6bcd5(),
                ),
            );
            LogFile_MessageBuilder::WriteToLogFile(msg);
        }
        Self::LogSourceCodeInformation(this, code, shared);
        Self::LogCodeDisassemble(this, code);
    }

    pub unsafe fn CodeCreateEvent_WasmCode_ptr(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: *const WasmCode,
        name: base_Vector_d161b<i8>,
        p4: basic_string_view<i8, char_traits_i8>,
        p5: i32,
        p6: i32,
    ) {
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        if !(*v8_flags.p()).log_code.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        AppendCodeCreateHeader_MessageBuilder_ref(
            msg,
            tag,
            code_kind::WASM_FUNCTION,
            WasmCode::instructions(code).begin(),
            WasmCode::instructions(code).length(),
            Self::Time(this) as usize,
        );
        LogFile_MessageBuilder::AppendString_Vector_const_i8(msg, name);
        // We have to add two extra fields that allow the tick processor to group
        // events for the same wasm function, even if it gets compiled again. For
        // normal JS functions, we use the shared function info. For wasm, the pointer
        // to the native module + function index works well enough. For Wasm wrappers,
        // just use the address of the WasmCode.
        // TODO(herhut) Clean up the tick processor code instead.
        let tag_ptr = if !WasmCode::native_module(code).is_null() {
            (WasmCode::native_module(code) as *mut u8).offset(WasmCode::index(code) as isize) as *const u8
        } else {
            code as *const u8
        } as *const rt::c_void;
        LogFile_MessageBuilder::op_shl_const_i8_ptr(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_const_void_ptr(
                    LogFile_MessageBuilder::op_shl_LogSeparator(msg, *V8FileLogger_kNext.p()),
                    tag_ptr,
                ),
                *V8FileLogger_kNext.p(),
            ),
            ComputeMarker(code),
        );
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    /// Emits callback event messages.
    pub unsafe fn CallbackEventInternal(
        this: *mut Self,
        prefix: *const i8,
        name: DirectHandle<Name>,
        entry_point: usize,
    ) {
        if !(*v8_flags.p()).log_code.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_Tagged_Name(
            LogFile_MessageBuilder::op_shl_const_i8_ptr(
                LogFile_MessageBuilder::op_shl_LogSeparator(
                    LogFile_MessageBuilder::op_shl_i32(
                        LogFile_MessageBuilder::op_shl_LogSeparator(
                            LogFile_MessageBuilder::op_shl_void_ptr(
                                LogFile_MessageBuilder::op_shl_LogSeparator(
                                    LogFile_MessageBuilder::op_shl_isize(
                                        LogFile_MessageBuilder::op_shl_LogSeparator(
                                            LogFile_MessageBuilder::op_shl_i32(
                                                LogFile_MessageBuilder::op_shl_LogSeparator(
                                                    LogFile_MessageBuilder::op_shl_CodeTag(
                                                        LogFile_MessageBuilder::op_shl_LogSeparator(
                                                            LogFile_MessageBuilder::op_shl_Event(
                                                                msg,
                                                                log_event_listener_event::kCodeCreation,
                                                            ),
                                                            *V8FileLogger_kNext.p(),
                                                        ),
                                                        log_event_listener_code_tag::kCallback,
                                                    ),
                                                    *V8FileLogger_kNext.p(),
                                                ),
                                                -2,
                                            ),
                                            *V8FileLogger_kNext.p(),
                                        ),
                                        Self::Time(this),
                                    ),
                                    *V8FileLogger_kNext.p(),
                                ),
                                entry_point as *mut rt::c_void,
                            ),
                            *V8FileLogger_kNext.p(),
                        ),
                        1,
                    ),
                    *V8FileLogger_kNext.p(),
                ),
                prefix,
            ),
            name.internal_op_deref_const_6bcd5(),
        );
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    pub unsafe fn CallbackEvent(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {
        Self::CallbackEventInternal(this, rt::EMPTY.as_ptr(), name, entry_point);
    }

    pub unsafe fn GetterCallbackEvent(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {
        Self::CallbackEventInternal(this, c"get ".as_ptr(), name, entry_point);
    }

    pub unsafe fn SetterCallbackEvent(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {
        Self::CallbackEventInternal(this, c"set ".as_ptr(), name, entry_point);
    }

    pub unsafe fn RegExpCodeCreateEvent(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        escaped_source: DirectHandle<String_>,
        flags: Flags<i32, i32>,
    ) {
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        if !(*v8_flags.p()).log_code.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        AppendCodeCreateHeader(
            (*this).isolate_,
            msg,
            log_event_listener_code_tag::kRegExp,
            code.internal_op_deref_const_6bcd5(),
            Self::Time(this) as usize,
        );
        LogFile_MessageBuilder::op_shl_Tagged_String_(msg, escaped_source.internal_op_deref_const_6bcd5());
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    pub unsafe fn CodeMoveEvent(
        this: *mut Self,
        from: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        to: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
    ) {
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        Self::MoveEventInternal(
            this,
            log_event_listener_event::kCodeMove,
            InstructionStream::instruction_start(from.op_arrow()),
            InstructionStream::instruction_start(to.op_arrow()),
        );
    }

    pub unsafe fn BytecodeMoveEvent(
        this: *mut Self,
        from: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
        to: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
    ) {
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        Self::MoveEventInternal(
            this,
            log_event_listener_event::kCodeMove,
            BytecodeArray::GetFirstBytecodeAddress(from.op_arrow()),
            BytecodeArray::GetFirstBytecodeAddress(to.op_arrow()),
        );
    }

    pub unsafe fn SharedFunctionInfoMoveEvent(this: *mut Self, from: usize, to: usize) {
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        Self::MoveEventInternal(this, log_event_listener_event::kSharedFuncMove, from, to);
    }

    pub unsafe fn CodeMovingGCEvent(this: *mut Self) {
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        if !(*v8_flags.p()).ll_prof.to_bool() {
            return;
        }
        OS::SignalCodeMovingGC();
    }

    pub unsafe fn CodeDisableOptEvent(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        if !(*v8_flags.p()).log_code.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_const_i8_ptr(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_i8_ptr(
                    LogFile_MessageBuilder::op_shl_LogSeparator(
                        LogFile_MessageBuilder::op_shl_Event(msg, log_event_listener_event::kCodeDisableOpt),
                        *V8FileLogger_kNext.p(),
                    ),
                    rt::scoped(SharedFunctionInfo::DebugNameCStr(
                        shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ))
                    .0
                    .get(),
                ),
                *V8FileLogger_kNext.p(),
            ),
            GetBailoutReason(SharedFunctionInfo::disabled_optimization_reason(
                shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )),
        );
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    pub unsafe fn ProcessDeoptEvent(
        this: *mut Self,
        code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        position: SourcePosition,
        kind: *const i8,
        reason: *const i8,
    ) {
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_void_ptr(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_i32(
                    LogFile_MessageBuilder::op_shl_LogSeparator(
                        LogFile_MessageBuilder::op_shl_isize(
                            LogFile_MessageBuilder::op_shl_LogSeparator(
                                LogFile_MessageBuilder::op_shl_Event(msg, log_event_listener_event::kCodeDeopt),
                                *V8FileLogger_kNext.p(),
                            ),
                            Self::Time(this),
                        ),
                        *V8FileLogger_kNext.p(),
                    ),
                    Code::InstructionStreamObjectSize(code.op_arrow()),
                ),
                *V8FileLogger_kNext.p(),
            ),
            Code::instruction_start(code.op_arrow()) as *mut rt::c_void,
        );
        rt::local!(deopt_location, ostringstream);
        ostringstream::ctor(deopt_location);
        let _deopt_location = rt::guard(deopt_location);
        let mut inlining_id: i32 = -1;
        let mut script_offset: i32 = -1;
        if position.IsKnown() {
            SourcePosition::Print(&raw const position, deopt_location as *mut ostream, code);
            inlining_id = position.InliningId();
            script_offset = position.ScriptOffset();
        } else {
            op_shl_char_traits_i8_i8_ptr(deopt_location as *mut ostream, c"<unknown>".as_ptr());
        }
        LogFile_MessageBuilder::op_shl_LogSeparator(
            LogFile_MessageBuilder::op_shl_i32(
                LogFile_MessageBuilder::op_shl_LogSeparator(
                    LogFile_MessageBuilder::op_shl_i32(
                        LogFile_MessageBuilder::op_shl_LogSeparator(msg, *V8FileLogger_kNext.p()),
                        inlining_id,
                    ),
                    *V8FileLogger_kNext.p(),
                ),
                script_offset,
            ),
            *V8FileLogger_kNext.p(),
        );
        LogFile_MessageBuilder::op_shl_LogSeparator(
            LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, kind),
            *V8FileLogger_kNext.p(),
        );
        {
            rt::temp!(t_1, string);
            ostringstream::str__const(t_1.p(), deopt_location);
            LogFile_MessageBuilder::op_shl_const_i8_ptr(
                LogFile_MessageBuilder::op_shl_LogSeparator(
                    LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, string::__Cr_c_str_const_e0295(t_1.live())),
                    *V8FileLogger_kNext.p(),
                ),
                reason,
            );
        }
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    pub unsafe fn CodeDeoptEvent(
        this: *mut Self,
        code: DirectHandle<Code>,
        kind: DeoptimizeKind,
        pc: usize,
        fp_to_sp_delta: i32,
    ) {
        if !Self::is_logging(this) || !(*v8_flags.p()).log_deopt.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let info = Deoptimizer::ComputeDeoptInfo(code.internal_op_deref_const_6bcd5(), pc);
        Self::ProcessDeoptEvent(
            this,
            code.internal_op_deref_const_6bcd5(),
            info.position,
            Deoptimizer::MessageFor(kind),
            DeoptimizeReasonToString(info.deopt_reason),
        );
    }

    pub unsafe fn CodeDependencyChangeEvent(
        this: *mut Self,
        code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        sfi: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
        reason: *const i8,
    ) {
        if !Self::is_logging(this) || !(*v8_flags.p()).log_deopt.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let position = SourcePosition::new(SharedFunctionInfo::StartPosition(sfi.op_arrow()), -1);
        Self::ProcessDeoptEvent(this, code, position, c"dependency-change".as_ptr(), reason);
    }
}

pub unsafe fn CodeLinePosEvent(
    jit_logger: *mut JitLogger,
    code_start: usize,
    iter: *mut SourcePositionTableIterator,
    code_type: JitCodeEvent_CodeType,
) {
    let jit_handler_data = JitLogger::StartCodePosInfoEvent(jit_logger, code_type);
    while !SourcePositionTableIterator::done(iter) {
        let position: i32 = if SourcePositionTableIterator::source_position(iter).IsExternal() {
            SourcePositionTableIterator::source_position(iter).ExternalLine()
        } else {
            SourcePositionTableIterator::source_position(iter).ScriptOffset()
        };
        if SourcePositionTableIterator::is_statement(iter) {
            JitLogger::AddCodeLinePosInfoEvent(
                jit_logger,
                jit_handler_data,
                SourcePositionTableIterator::code_offset(iter),
                position,
                JitCodeEvent::STATEMENT_POSITION,
                code_type,
            );
        }
        JitLogger::AddCodeLinePosInfoEvent(
            jit_logger,
            jit_handler_data,
            SourcePositionTableIterator::code_offset(iter),
            position,
            JitCodeEvent::POSITION,
            code_type,
        );
        SourcePositionTableIterator::Advance(iter);
    }
    JitLogger::EndCodePosInfoEvent(jit_logger, code_start, jit_handler_data, code_type);
}

pub unsafe fn CodeLinePosInfoRecordEventHelper_Vector_const_u8(
    isolate: *mut Isolate,
    jit_logger: *mut JitLogger,
    gdb_jit_logger: *mut JitLogger,
    code_start: usize,
    source_position_table: base_Vector_d161b<u8>,
    code_type: JitCodeEvent_CodeType,
    filter: SourcePositionTableIterator_IterationFilter,
) {
    if jit_logger.is_null() {
        return;
    }
    rt::local!(state, VMStateIfMainThread_9);
    VMStateIfMainThread_9::ctor(state, isolate);
    let _state = rt::guard(state);
    if !jit_logger.is_null() {
        rt::local!(iter, SourcePositionTableIterator);
        SourcePositionTableIterator::ctor(
            iter,
            source_position_table,
            filter,
            SourcePositionTableIterator::kSkipFunctionEntry,
        );
        CodeLinePosEvent(jit_logger, code_start, iter, code_type);
    }
}

pub unsafe fn CodeLinePosInfoRecordEventHelper_Tagged_TrustedByteArray(
    isolate: *mut Isolate,
    jit_logger: *mut JitLogger,
    gdb_jit_logger: *mut JitLogger,
    code_start: usize,
    source_position_table: internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
    code_type: JitCodeEvent_CodeType,
    filter: SourcePositionTableIterator_IterationFilter,
) {
    if jit_logger.is_null() {
        return;
    }
    rt::local!(state, VMStateIfMainThread_9);
    VMStateIfMainThread_9::ctor(state, isolate);
    let _state = rt::guard(state);
    if !jit_logger.is_null() {
        rt::local!(iter, SourcePositionTableIterator);
        SourcePositionTableIterator::ctor_Tagged_TrustedByteArray(
            iter,
            source_position_table,
            filter,
            SourcePositionTableIterator::kSkipFunctionEntry,
        );
        CodeLinePosEvent(jit_logger, code_start, iter, code_type);
    }
}

impl V8FileLogger {
    /// Emits a code line info record event.
    pub unsafe fn CodeLinePosInfoRecordEvent(
        this: *mut Self,
        code_start: usize,
        source_position_table: internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
        code_type: JitCodeEvent_CodeType,
    ) {
        let gdb_jit_logger: *mut JitLogger = std::ptr::null_mut::<JitLogger>();
        CodeLinePosInfoRecordEventHelper_Tagged_TrustedByteArray(
            (*this).isolate_,
            (*this).jit_logger_.get(),
            gdb_jit_logger,
            code_start,
            source_position_table,
            code_type,
            SourcePositionTableIterator::kAll,
        );
    }

    pub unsafe fn WasmCodeLinePosInfoRecordEvent(
        this: *mut Self,
        code_start: usize,
        source_position_table: base_Vector_d161b<u8>,
    ) {
        let gdb_jit_logger: *mut JitLogger = std::ptr::null_mut::<JitLogger>();
        CodeLinePosInfoRecordEventHelper_Vector_const_u8(
            (*this).isolate_,
            (*this).jit_logger_.get(),
            gdb_jit_logger,
            code_start,
            source_position_table,
            JitCodeEvent::WASM_CODE,
            SourcePositionTableIterator::kJavaScriptOnly,
        );
    }

    pub unsafe fn CodeNameEvent(this: *mut Self, addr: usize, pos: i32, code_name: *const i8) {
        if code_name.is_null() {
            // Not a code object.
            return;
        }
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_const_i8_ptr(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_i32(
                    LogFile_MessageBuilder::op_shl_LogSeparator(
                        LogFile_MessageBuilder::op_shl_Event(msg, log_event_listener_event::kSnapshotCodeName),
                        *V8FileLogger_kNext.p(),
                    ),
                    pos,
                ),
                *V8FileLogger_kNext.p(),
            ),
            code_name,
        );
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    /// Internal configurable move event.
    pub unsafe fn MoveEventInternal(this: *mut Self, event: LogEventListener_Event, from: usize, to: usize) {
        if !(*v8_flags.p()).log_code.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_void_ptr(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_void_ptr(
                    LogFile_MessageBuilder::op_shl_LogSeparator(
                        LogFile_MessageBuilder::op_shl_Event(msg, event),
                        *V8FileLogger_kNext.p(),
                    ),
                    from as *mut rt::c_void,
                ),
                *V8FileLogger_kNext.p(),
            ),
            to as *mut rt::c_void,
        );
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }
}

pub unsafe fn AppendFunctionMessage(
    msg: *mut LogFile_MessageBuilder,
    reason: *const i8,
    script_id: i32,
    time_delta: f64,
    start_position: i32,
    end_position: i32,
    time: usize,
) {
    LogFile_MessageBuilder::op_shl_LogSeparator(
        LogFile_MessageBuilder::op_shl_i32(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_i32(
                    LogFile_MessageBuilder::op_shl_LogSeparator(
                        LogFile_MessageBuilder::op_shl_i32(
                            LogFile_MessageBuilder::op_shl_LogSeparator(
                                LogFile_MessageBuilder::op_shl_const_i8_ptr(
                                    LogFile_MessageBuilder::op_shl_LogSeparator(
                                        LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"function".as_ptr()),
                                        *V8FileLogger_kNext.p(),
                                    ),
                                    reason,
                                ),
                                *V8FileLogger_kNext.p(),
                            ),
                            script_id,
                        ),
                        *V8FileLogger_kNext.p(),
                    ),
                    start_position,
                ),
                *V8FileLogger_kNext.p(),
            ),
            end_position,
        ),
        *V8FileLogger_kNext.p(),
    );
    if (*v8_flags.p()).predictable.to_bool() {
        LogFile_MessageBuilder::op_shl_f64(msg, 0.1);
    } else {
        LogFile_MessageBuilder::op_shl_f64(msg, time_delta);
    }
    LogFile_MessageBuilder::op_shl_LogSeparator(
        LogFile_MessageBuilder::op_shl_usize(
            LogFile_MessageBuilder::op_shl_LogSeparator(msg, *V8FileLogger_kNext.p()),
            time,
        ),
        *V8FileLogger_kNext.p(),
    );
}

impl V8FileLogger {
    /// ==== Events logged by --log-function-events ====
    pub unsafe fn FunctionEvent(
        this: *mut Self,
        reason: *const i8,
        script_id: i32,
        time_delta: f64,
        start_position: i32,
        end_position: i32,
        function_name: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    ) {
        if !(*v8_flags.p()).log_function_events.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        AppendFunctionMessage(
            msg,
            reason,
            script_id,
            time_delta,
            start_position,
            end_position,
            Self::Time(this) as usize,
        );
        if !function_name.base.is_null() {
            LogFile_MessageBuilder::op_shl_Tagged_String_(msg, function_name);
        }
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    pub unsafe fn FunctionEvent_i8_ptr(
        this: *mut Self,
        reason: *const i8,
        script_id: i32,
        time_delta: f64,
        start_position: i32,
        end_position: i32,
        function_name: *const i8,
        function_name_length: usize,
        is_one_byte: bool,
    ) {
        if !(*v8_flags.p()).log_function_events.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        AppendFunctionMessage(
            msg,
            reason,
            script_id,
            time_delta,
            start_position,
            end_position,
            Self::Time(this) as usize,
        );
        if function_name_length > 0 {
            LogFile_MessageBuilder::AppendString_usize(msg, function_name, function_name_length, is_one_byte);
        }
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    pub unsafe fn CompilationCacheEvent(
        this: *mut Self,
        action: *const i8,
        cache_type: *const i8,
        sfi: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        if !(*v8_flags.p()).log_function_events.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        let mut script_id: i32 = -1;
        if IsScript_Tagged_HeapObject(SharedFunctionInfo::script(sfi.op_arrow())) {
            script_id = Script::id(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                    SharedFunctionInfo::script(sfi.op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
        }
        LogFile_MessageBuilder::op_shl_isize(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_i32(
                    LogFile_MessageBuilder::op_shl_LogSeparator(
                        LogFile_MessageBuilder::op_shl_i32(
                            LogFile_MessageBuilder::op_shl_LogSeparator(
                                LogFile_MessageBuilder::op_shl_i32(
                                    LogFile_MessageBuilder::op_shl_LogSeparator(
                                        LogFile_MessageBuilder::op_shl_const_i8_ptr(
                                            LogFile_MessageBuilder::op_shl_LogSeparator(
                                                LogFile_MessageBuilder::op_shl_const_i8_ptr(
                                                    LogFile_MessageBuilder::op_shl_LogSeparator(
                                                        LogFile_MessageBuilder::op_shl_const_i8_ptr(
                                                            msg,
                                                            c"compilation-cache".as_ptr(),
                                                        ),
                                                        *V8FileLogger_kNext.p(),
                                                    ),
                                                    action,
                                                ),
                                                *V8FileLogger_kNext.p(),
                                            ),
                                            cache_type,
                                        ),
                                        *V8FileLogger_kNext.p(),
                                    ),
                                    script_id,
                                ),
                                *V8FileLogger_kNext.p(),
                            ),
                            SharedFunctionInfo::StartPosition(sfi.op_arrow()),
                        ),
                        *V8FileLogger_kNext.p(),
                    ),
                    SharedFunctionInfo::EndPosition(sfi.op_arrow()),
                ),
                *V8FileLogger_kNext.p(),
            ),
            Self::Time(this),
        );
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    pub unsafe fn ScriptEvent(this: *mut Self, type_: ScriptEventType, script_id: i32) {
        if !(*v8_flags.p()).log_function_events.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_LogSeparator(
            LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"script".as_ptr()),
            *V8FileLogger_kNext.p(),
        );
        match type_ {
            script_event_type::kReserveId => {
                LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"reserve-id".as_ptr());
            }
            script_event_type::kCreate => {
                LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"create".as_ptr());
            }
            script_event_type::kDeserialize => {
                LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"deserialize".as_ptr());
            }
            script_event_type::kBackgroundCompile => {
                LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"background-compile".as_ptr());
            }
            script_event_type::kStreamingCompileBackground => {
                LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"streaming-compile".as_ptr());
            }
            script_event_type::kStreamingCompileForeground => {
                LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"streaming-compile-foreground".as_ptr());
            }
            _ => {}
        }
        LogFile_MessageBuilder::op_shl_isize(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_i32(
                    LogFile_MessageBuilder::op_shl_LogSeparator(msg, *V8FileLogger_kNext.p()),
                    script_id,
                ),
                *V8FileLogger_kNext.p(),
            ),
            Self::Time(this),
        );
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    pub unsafe fn ScriptDetails(this: *mut Self, script: internal_Tagged_c3d49<Script, Tagged_HeapObject>) {
        if !(*v8_flags.p()).log_function_events.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        {
            let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
            let _msg_ptr = rt::guard(&raw mut msg_ptr);
            if !msg_ptr.to_bool() {
                return;
            }
            let msg = msg_ptr.get();
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_i32(
                    LogFile_MessageBuilder::op_shl_LogSeparator(
                        LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"script-details".as_ptr()),
                        *V8FileLogger_kNext.p(),
                    ),
                    Script::id(script.op_arrow()),
                ),
                *V8FileLogger_kNext.p(),
            );
            if IsString(Script::name(script.op_arrow())) {
                LogFile_MessageBuilder::op_shl_Tagged_String_(
                    msg,
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                        Script::name(script.op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
            }
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_i32(
                    LogFile_MessageBuilder::op_shl_LogSeparator(
                        LogFile_MessageBuilder::op_shl_i32(
                            LogFile_MessageBuilder::op_shl_LogSeparator(msg, *V8FileLogger_kNext.p()),
                            Script::line_offset(script.op_arrow()),
                        ),
                        *V8FileLogger_kNext.p(),
                    ),
                    Script::column_offset(script.op_arrow()),
                ),
                *V8FileLogger_kNext.p(),
            );
            if IsString(Script::source_mapping_url(script.op_arrow())) {
                LogFile_MessageBuilder::op_shl_Tagged_String_(
                    msg,
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                        Script::source_mapping_url(script.op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
            }
            LogFile_MessageBuilder::WriteToLogFile(msg);
        }
        Self::EnsureLogScriptSource(this, script);
    }

    /// Logs a scripts sources. Keeps track of all logged scripts to ensure that
    /// each script is logged only once.
    pub unsafe fn EnsureLogScriptSource(
        this: *mut Self,
        script: internal_Tagged_c3d49<Script, Tagged_HeapObject>,
    ) -> bool {
        if !(*v8_flags.p()).log_source_code.to_bool() {
            return true;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        // Make sure the script is written to the log file.
        let script_id = Script::id(script.op_arrow());
        if __Cr_op_ne_T_T_76893::<i32, __Cr___tree_node_51565<i32, i32>>(
            set_i32::find_i32_ref(&raw mut (*this).logged_source_code_, &raw const script_id),
            set_i32::__Cr_end_f4c17::<__Cr___tree_node_51565<i32, i32>>(&raw mut (*this).logged_source_code_),
        ) {
            return true;
        }
        // This script has not been logged yet.
        set_i32::__Cr_insert_i32_ref_4ba5f(&raw mut (*this).logged_source_code_, &raw const script_id);
        let source_object = Tagged_Object::new_TaggedImpl_1_usize(Script::source(script.op_arrow()).base.base);
        if !IsString(source_object) {
            return false;
        }
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return false;
        }
        let msg = msg_ptr.get();
        let source_code = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
            source_object,
            SourceLocation::CurrentIfDebug(),
        );
        LogFile_MessageBuilder::op_shl_LogSeparator(
            LogFile_MessageBuilder::op_shl_i32(
                LogFile_MessageBuilder::op_shl_LogSeparator(
                    LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"script-source".as_ptr()),
                    *V8FileLogger_kNext.p(),
                ),
                script_id,
            ),
            *V8FileLogger_kNext.p(),
        );
        // Log the script name.
        if IsString(Script::name(script.op_arrow())) {
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_Tagged_String_(
                    msg,
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                        Script::name(script.op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                ),
                *V8FileLogger_kNext.p(),
            );
        } else {
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"<unknown>".as_ptr()),
                *V8FileLogger_kNext.p(),
            );
        }
        // Log the source code.
        LogFile_MessageBuilder::op_shl_Tagged_String_(msg, source_code);
        LogFile_MessageBuilder::WriteToLogFile(msg);
        true
    }

    pub unsafe fn RuntimeCallTimerEvent(this: *mut Self) {}

    /// Emits a profiler tick event. Used by the profiler thread.
    pub unsafe fn TickEvent(this: *mut Self, sample: *mut TickSample, overflow: bool) {
        if !(*v8_flags.p()).prof_cpp.to_bool() {
            return;
        }
        if (*sample).state == LOGGING {
            return;
        }
        if !(*v8_flags.p()).prof_include_idle.to_bool() && IsIdle((*sample).state) {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        if __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*TracingFlags_runtime_stats.p()).base.base,
            memory_order_relaxed,
        ) == TracingCategoryObserver::ENABLED_BY_NATIVE
        {
            Self::RuntimeCallTimerEvent(this);
        }
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_isize(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_void_ptr(
                    LogFile_MessageBuilder::op_shl_LogSeparator(
                        LogFile_MessageBuilder::op_shl_Event(msg, log_event_listener_event::kTick),
                        *V8FileLogger_kNext.p(),
                    ),
                    (*sample).pc,
                ),
                *V8FileLogger_kNext.p(),
            ),
            Self::Time(this),
        );
        if (*sample).has_external_callback {
            LogFile_MessageBuilder::op_shl_void_ptr(
                LogFile_MessageBuilder::op_shl_LogSeparator(
                    LogFile_MessageBuilder::op_shl_i32(
                        LogFile_MessageBuilder::op_shl_LogSeparator(msg, *V8FileLogger_kNext.p()),
                        1,
                    ),
                    *V8FileLogger_kNext.p(),
                ),
                ExternalReference::EntrypointOf(*(*sample).external_callback_entry() as usize) as *mut rt::c_void,
            );
        } else {
            LogFile_MessageBuilder::op_shl_void_ptr(
                LogFile_MessageBuilder::op_shl_LogSeparator(
                    LogFile_MessageBuilder::op_shl_i32(
                        LogFile_MessageBuilder::op_shl_LogSeparator(msg, *V8FileLogger_kNext.p()),
                        0,
                    ),
                    *V8FileLogger_kNext.p(),
                ),
                (*sample).tos,
            );
        }
        LogFile_MessageBuilder::op_shl_i32(
            LogFile_MessageBuilder::op_shl_LogSeparator(msg, *V8FileLogger_kNext.p()),
            (*sample).state as i32,
        );
        if overflow {
            LogFile_MessageBuilder::op_shl_const_i8_ptr(
                LogFile_MessageBuilder::op_shl_LogSeparator(msg, *V8FileLogger_kNext.p()),
                c"overflow".as_ptr(),
            );
        }
        let mut i: u32 = 0;
        while i < (*sample).frames_count as u32 {
            LogFile_MessageBuilder::op_shl_void_ptr(
                LogFile_MessageBuilder::op_shl_LogSeparator(msg, *V8FileLogger_kNext.p()),
                *(&raw mut (*sample).stack as *mut *mut rt::c_void).offset(i as isize),
            );
            i = i.wrapping_add(1);
        }
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    pub unsafe fn ICEvent(
        this: *mut Self,
        type_: *const i8,
        keyed: bool,
        map: DirectHandle<Map>,
        key: DirectHandle<Object>,
        old_state: i8,
        new_state: i8,
        modifier: *const i8,
        slow_stub_reason: *const i8,
    ) {
        if !(*v8_flags.p()).log_ic.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut line: i32 = 0;
        let mut column: i32 = 0;
        // GetAbstractPC must come before MSG_BUILDER(), as it can GC, which might
        // attempt to get the log lock again and result in a deadlock.
        let pc = Isolate::GetAbstractPC((*this).isolate_, &raw mut line, &raw mut column);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        if keyed {
            LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"Keyed".as_ptr());
        }
        LogFile_MessageBuilder::op_shl_LogSeparator(
            LogFile_MessageBuilder::op_shl_AsHex(
                LogFile_MessageBuilder::op_shl_LogSeparator(
                    LogFile_MessageBuilder::op_shl_i8(
                        LogFile_MessageBuilder::op_shl_LogSeparator(
                            LogFile_MessageBuilder::op_shl_i8(
                                LogFile_MessageBuilder::op_shl_LogSeparator(
                                    LogFile_MessageBuilder::op_shl_i32(
                                        LogFile_MessageBuilder::op_shl_LogSeparator(
                                            LogFile_MessageBuilder::op_shl_i32(
                                                LogFile_MessageBuilder::op_shl_LogSeparator(
                                                    LogFile_MessageBuilder::op_shl_isize(
                                                        LogFile_MessageBuilder::op_shl_LogSeparator(
                                                            LogFile_MessageBuilder::op_shl_void_ptr(
                                                                LogFile_MessageBuilder::op_shl_LogSeparator(
                                                                    LogFile_MessageBuilder::op_shl_const_i8_ptr(
                                                                        msg, type_,
                                                                    ),
                                                                    *V8FileLogger_kNext.p(),
                                                                ),
                                                                pc as *mut rt::c_void,
                                                            ),
                                                            *V8FileLogger_kNext.p(),
                                                        ),
                                                        Self::Time(this),
                                                    ),
                                                    *V8FileLogger_kNext.p(),
                                                ),
                                                line,
                                            ),
                                            *V8FileLogger_kNext.p(),
                                        ),
                                        column,
                                    ),
                                    *V8FileLogger_kNext.p(),
                                ),
                                old_state,
                            ),
                            *V8FileLogger_kNext.p(),
                        ),
                        new_state,
                    ),
                    *V8FileLogger_kNext.p(),
                ),
                AsHex::Address(if map.is_null() {
                    kNullAddress
                } else {
                    HeapObject::ptr(map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                }),
            ),
            *V8FileLogger_kNext.p(),
        );
        if IsSmi_Tagged_Object(key.internal_op_deref_const_1a7e3()) {
            LogFile_MessageBuilder::op_shl_i32(msg, Smi::ToInt(key.internal_op_deref_const_1a7e3()));
        } else if IsNumber(key.internal_op_deref_const_1a7e3()) {
            LogFile_MessageBuilder::op_shl_f64(
                msg,
                Object::NumberValue_Tagged_Object(key.internal_op_deref_const_1a7e3()),
            );
        } else if IsName(key.internal_op_deref_const_1a7e3()) {
            LogFile_MessageBuilder::op_shl_Tagged_Name(
                msg,
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(
                    key.internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
        LogFile_MessageBuilder::op_shl_LogSeparator(
            LogFile_MessageBuilder::op_shl_const_i8_ptr(
                LogFile_MessageBuilder::op_shl_LogSeparator(msg, *V8FileLogger_kNext.p()),
                modifier,
            ),
            *V8FileLogger_kNext.p(),
        );
        if !slow_stub_reason.is_null() {
            LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, slow_stub_reason);
        }
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    pub unsafe fn MapEvent(
        this: *mut Self,
        type_: *const i8,
        from: DirectHandle<Map>,
        to: DirectHandle<Map>,
        reason: *const i8,
        name_or_sfi: DirectHandle<HeapObject>,
    ) {
        if !(*v8_flags.p()).log_maps.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        if !to.is_null() {
            Self::MapDetails(this, to.internal_op_deref_const_6bcd5());
        }
        let mut line: i32 = -1;
        let mut column: i32 = -1;
        let mut pc: usize = 0;
        if !Bootstrapper::IsActive(Isolate::bootstrapper((*this).isolate_)) {
            pc = Isolate::GetAbstractPC((*this).isolate_, &raw mut line, &raw mut column);
        }
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_LogSeparator(
            LogFile_MessageBuilder::op_shl_const_i8_ptr(
                LogFile_MessageBuilder::op_shl_LogSeparator(
                    LogFile_MessageBuilder::op_shl_i32(
                        LogFile_MessageBuilder::op_shl_LogSeparator(
                            LogFile_MessageBuilder::op_shl_i32(
                                LogFile_MessageBuilder::op_shl_LogSeparator(
                                    LogFile_MessageBuilder::op_shl_AsHex(
                                        LogFile_MessageBuilder::op_shl_LogSeparator(
                                            LogFile_MessageBuilder::op_shl_AsHex(
                                                LogFile_MessageBuilder::op_shl_LogSeparator(
                                                    LogFile_MessageBuilder::op_shl_AsHex(
                                                        LogFile_MessageBuilder::op_shl_LogSeparator(
                                                            LogFile_MessageBuilder::op_shl_isize(
                                                                LogFile_MessageBuilder::op_shl_LogSeparator(
                                                                    LogFile_MessageBuilder::op_shl_const_i8_ptr(
                                                                        LogFile_MessageBuilder::op_shl_LogSeparator(
                                                                            LogFile_MessageBuilder::op_shl_const_i8_ptr(
                                                                                msg,
                                                                                c"map".as_ptr(),
                                                                            ),
                                                                            *V8FileLogger_kNext.p(),
                                                                        ),
                                                                        type_,
                                                                    ),
                                                                    *V8FileLogger_kNext.p(),
                                                                ),
                                                                Self::Time(this),
                                                            ),
                                                            *V8FileLogger_kNext.p(),
                                                        ),
                                                        AsHex::Address(if from.is_null() {
                                                            kNullAddress
                                                        } else {
                                                            HeapObject::ptr(
                                                                from.op_arrow()
                                                                    .internal_op_arrow_const_e867b()
                                                                    .op_arrow()
                                                                    as *const HeapObject,
                                                            )
                                                        }),
                                                    ),
                                                    *V8FileLogger_kNext.p(),
                                                ),
                                                AsHex::Address(if to.is_null() {
                                                    kNullAddress
                                                } else {
                                                    HeapObject::ptr(
                                                        to.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                                            as *const HeapObject,
                                                    )
                                                }),
                                            ),
                                            *V8FileLogger_kNext.p(),
                                        ),
                                        AsHex::Address(pc),
                                    ),
                                    *V8FileLogger_kNext.p(),
                                ),
                                line,
                            ),
                            *V8FileLogger_kNext.p(),
                        ),
                        column,
                    ),
                    *V8FileLogger_kNext.p(),
                ),
                reason,
            ),
            *V8FileLogger_kNext.p(),
        );
        if !name_or_sfi.is_null() {
            let mut name = internal_Tagged_c3d49::<Name, Tagged_HeapObject>::new();
            if TryCast_Name_HeapObject_Tagged(name_or_sfi.internal_op_deref_const_e170f(), &raw mut name) {
                LogFile_MessageBuilder::op_shl_Tagged_Name(msg, name);
            } else {
                let mut sfi = internal_Tagged_c3d49::<SharedFunctionInfo, Tagged_HeapObject>::new();
                if TryCast_5d64(name_or_sfi.internal_op_deref_const_e170f(), &raw mut sfi) {
                    LogFile_MessageBuilder::op_shl_i8_ptr(
                        msg,
                        rt::scoped(SharedFunctionInfo::DebugNameCStr(sfi.op_arrow())).0.get(),
                    );
                    LogFile_MessageBuilder::op_shl_i32(
                        LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c" ".as_ptr()),
                        SharedFunctionInfo::unique_id(sfi.op_arrow()),
                    );
                }
            }
        }
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    pub unsafe fn MapEvent_DisallowGarbageCollection_ref(
        this: *mut Self,
        no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
        type_: *const i8,
        from: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        to: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        reason: *const i8,
        name_or_sfi: Tagged_HeapObject,
    ) {
        if !(*v8_flags.p()).log_maps.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        if !to.base.is_null() {
            Self::MapDetails(this, to);
        }
        let mut line: i32 = -1;
        let mut column: i32 = -1;
        let mut pc: usize = 0;
        if !Bootstrapper::IsActive(Isolate::bootstrapper((*this).isolate_)) {
            pc = Isolate::GetAbstractPCNoGC((*this).isolate_, &raw mut line, &raw mut column, no_gc);
        }
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_LogSeparator(
            LogFile_MessageBuilder::op_shl_const_i8_ptr(
                LogFile_MessageBuilder::op_shl_LogSeparator(
                    LogFile_MessageBuilder::op_shl_i32(
                        LogFile_MessageBuilder::op_shl_LogSeparator(
                            LogFile_MessageBuilder::op_shl_i32(
                                LogFile_MessageBuilder::op_shl_LogSeparator(
                                    LogFile_MessageBuilder::op_shl_AsHex(
                                        LogFile_MessageBuilder::op_shl_LogSeparator(
                                            LogFile_MessageBuilder::op_shl_AsHex(
                                                LogFile_MessageBuilder::op_shl_LogSeparator(
                                                    LogFile_MessageBuilder::op_shl_AsHex(
                                                        LogFile_MessageBuilder::op_shl_LogSeparator(
                                                            LogFile_MessageBuilder::op_shl_isize(
                                                                LogFile_MessageBuilder::op_shl_LogSeparator(
                                                                    LogFile_MessageBuilder::op_shl_const_i8_ptr(
                                                                        LogFile_MessageBuilder::op_shl_LogSeparator(
                                                                            LogFile_MessageBuilder::op_shl_const_i8_ptr(
                                                                                msg,
                                                                                c"map".as_ptr(),
                                                                            ),
                                                                            *V8FileLogger_kNext.p(),
                                                                        ),
                                                                        type_,
                                                                    ),
                                                                    *V8FileLogger_kNext.p(),
                                                                ),
                                                                Self::Time(this),
                                                            ),
                                                            *V8FileLogger_kNext.p(),
                                                        ),
                                                        AsHex::Address(if from.base.is_null() {
                                                            kNullAddress
                                                        } else {
                                                            HeapObject::ptr(from.op_arrow() as *const HeapObject)
                                                        }),
                                                    ),
                                                    *V8FileLogger_kNext.p(),
                                                ),
                                                AsHex::Address(if to.base.is_null() {
                                                    kNullAddress
                                                } else {
                                                    HeapObject::ptr(to.op_arrow() as *const HeapObject)
                                                }),
                                            ),
                                            *V8FileLogger_kNext.p(),
                                        ),
                                        AsHex::Address(pc),
                                    ),
                                    *V8FileLogger_kNext.p(),
                                ),
                                line,
                            ),
                            *V8FileLogger_kNext.p(),
                        ),
                        column,
                    ),
                    *V8FileLogger_kNext.p(),
                ),
                reason,
            ),
            *V8FileLogger_kNext.p(),
        );
        if !name_or_sfi.is_null() {
            let mut name = internal_Tagged_c3d49::<Name, Tagged_HeapObject>::new();
            if TryCast_Name_HeapObject_Tagged(name_or_sfi, &raw mut name) {
                LogFile_MessageBuilder::op_shl_Tagged_Name(msg, name);
            } else {
                let mut sfi = internal_Tagged_c3d49::<SharedFunctionInfo, Tagged_HeapObject>::new();
                if TryCast_5d64(name_or_sfi, &raw mut sfi) {
                    LogFile_MessageBuilder::op_shl_i8_ptr(
                        msg,
                        rt::scoped(SharedFunctionInfo::DebugNameCStr(sfi.op_arrow())).0.get(),
                    );
                    LogFile_MessageBuilder::op_shl_i32(
                        LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c" ".as_ptr()),
                        SharedFunctionInfo::unique_id(sfi.op_arrow()),
                    );
                }
            }
        }
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    pub unsafe fn MapCreate(this: *mut Self, map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        if !(*v8_flags.p()).log_maps.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_AsHex(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_isize(
                    LogFile_MessageBuilder::op_shl_LogSeparator(
                        LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"map-create".as_ptr()),
                        *V8FileLogger_kNext.p(),
                    ),
                    Self::Time(this),
                ),
                *V8FileLogger_kNext.p(),
            ),
            AsHex::Address(map.base.base.ptr()),
        );
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    pub unsafe fn MapDetails(this: *mut Self, map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        if !(*v8_flags.p()).log_maps.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_LogSeparator(
            LogFile_MessageBuilder::op_shl_AsHex(
                LogFile_MessageBuilder::op_shl_LogSeparator(
                    LogFile_MessageBuilder::op_shl_isize(
                        LogFile_MessageBuilder::op_shl_LogSeparator(
                            LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"map-details".as_ptr()),
                            *V8FileLogger_kNext.p(),
                        ),
                        Self::Time(this),
                    ),
                    *V8FileLogger_kNext.p(),
                ),
                AsHex::Address(map.base.base.ptr()),
            ),
            *V8FileLogger_kNext.p(),
        );
        if (*v8_flags.p()).log_maps_details.to_bool() {
            rt::local!(buffer, ostringstream);
            ostringstream::ctor(buffer);
            let _buffer = rt::guard(buffer);
            Map::PrintMapDetails(map.op_arrow(), buffer as *mut ostream);
            {
                rt::temp!(t_1, string);
                ostringstream::str__const(t_1.p(), buffer);
                LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, string::__Cr_c_str_const_e0295(t_1.live()));
            }
        }
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    pub unsafe fn MapMoveEvent(
        this: *mut Self,
        from: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        to: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        if !(*v8_flags.p()).log_maps.to_bool() {
            return;
        }
        rt::local!(state, VMStateIfMainThread_9);
        VMStateIfMainThread_9::ctor(state, (*this).isolate_);
        let _state = rt::guard(state);
        let mut msg_ptr = LogFile::NewMessageBuilder((*this).log_file_.op_arrow());
        let _msg_ptr = rt::guard(&raw mut msg_ptr);
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFile_MessageBuilder::op_shl_AsHex(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_AsHex(
                    LogFile_MessageBuilder::op_shl_LogSeparator(
                        LogFile_MessageBuilder::op_shl_isize(
                            LogFile_MessageBuilder::op_shl_LogSeparator(
                                LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"map-move".as_ptr()),
                                *V8FileLogger_kNext.p(),
                            ),
                            Self::Time(this),
                        ),
                        *V8FileLogger_kNext.p(),
                    ),
                    AsHex::Address(from.base.base.ptr()),
                ),
                *V8FileLogger_kNext.p(),
            ),
            AsHex::Address(to.base.base.ptr()),
        );
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }
}

pub unsafe fn EnumerateCompiledFunctions(ret: *mut vector_61ba, heap: *mut Heap) {
    rt::local!(iterator, HeapObjectIterator);
    HeapObjectIterator::ctor(iterator, heap, HeapObjectIterator::kNoFiltering);
    let _iterator = rt::guard(iterator);
    *ret = vector_61ba::new();
    let _compiled_funcs = rt::guard(ret);
    let mut isolate = Heap::isolate(heap);
    let hash = EnumerateCompiledFunctions_Lambda_2173 { _empty: 0 };
    rt::local!(seen, unordered_set_b965);
    unordered_set_b965::ctor_usize_Lambda_ref_equal_to_18ea_ref(
        seen,
        8,
        &raw const hash,
        &rt::zeroed!(__Cr_equal_to_7c429<pair_d290>),
    );
    let _seen = rt::guard(seen);
    let record = EnumerateCompiledFunctions_Lambda_2181 { seen, compiled_funcs: ret, isolate: &raw mut isolate };
    // Iterate the heap to find JSFunctions and record their optimized code.
    let mut obj = HeapObjectIterator::Next(iterator);
    while !obj.is_null() {
        'next: {
            if IsSharedFunctionInfo_Tagged_HeapObject(obj) {
                let mut sfi = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
                    obj,
                    SourceLocation::CurrentIfDebug(),
                );
                // We have to skip over a special case here: Wasm functions created by
                // instantiation attempts that failed to complete have inaccessible
                // WasmFunctionData. They are also unreachable, but since we're walking
                // the entire heap here, we may still find them if no GC has cleaned them
                // up yet. See crbug.com/385341243 and the associated fix for context.
                if SharedFunctionInfo::HasUnpublishedTrustedData(
                    sfi.op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                ) {
                    break 'next;
                }
                // Wasm functions don't store wrapper code on the SFI; exported Wasm
                // functions are recorded via their JSFunction below.
                if SharedFunctionInfo::HasWasmFunctionData(sfi.op_arrow(), IsolateForSandbox::new_Isolate(isolate)) {
                    break 'next;
                }
                if SharedFunctionInfo::is_compiled(sfi.op_arrow())
                    && !SharedFunctionInfo::HasBytecodeArray(sfi.op_arrow())
                {
                    EnumerateCompiledFunctions_Lambda_2181::call(
                        &raw const record,
                        sfi,
                        internal_Cast_T_SourceLocation_520_d1ea1::<AbstractCode, AbstractCode>(
                            SharedFunctionInfo::abstract_code(sfi.op_arrow(), isolate),
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                }
            } else if IsJSFunction_Tagged_HeapObject(obj) {
                // Given that we no longer iterate over all optimized JSFunctions, we need
                // to take care of this here.
                let function = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSFunction>(
                    obj,
                    SourceLocation::CurrentIfDebug(),
                );
                let mut sfi = JSFunction::shared(function.op_arrow());
                // TODO(jarin) This leaves out deoptimized code that might still be on the
                // stack. Also note that we will not log optimized code objects that are
                // only on a type feedback vector. We should make this more precise.
                // V8_ENABLE_WEBASSEMBLY
                if (JSFunction::HasAttachedOptimizedCode(function.op_arrow(), IsolateForSandbox::new_Isolate(isolate))
                    && Script::HasValidSource(
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                            SharedFunctionInfo::script(sfi.op_arrow()),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    ))
                    || SharedFunctionInfo::HasWasmExportedFunctionData(
                        sfi.op_arrow(),
                        IsolateForSandbox::new_Isolate(isolate),
                    )
                {
                    EnumerateCompiledFunctions_Lambda_2181::call(
                        &raw const record,
                        sfi,
                        internal_Cast_T_SourceLocation_520_d1ea1::<Code, AbstractCode>(
                            JSFunction::code(function.op_arrow(), IsolateForSandbox::new_Isolate(isolate)),
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                }
            }
        }
        obj = HeapObjectIterator::Next(iterator);
    }
    rt::local!(script_iterator, Script_Iterator_);
    Script_Iterator_::ctor(script_iterator, Heap::isolate(heap));
    let mut script = Script_Iterator_::Next(script_iterator);
    while !script.base.is_null() {
        'next: {
            if !Script::HasValidSource(script.op_arrow()) {
                break 'next;
            }
            rt::local!(sfi_iterator, SharedFunctionInfo_ScriptIterator);
            SharedFunctionInfo_ScriptIterator::ctor_Isolate_ptr(sfi_iterator, Heap::isolate(heap), script);
            let mut sfi = SharedFunctionInfo_ScriptIterator::Next(sfi_iterator);
            while !sfi.base.is_null() {
                if SharedFunctionInfo::is_compiled(sfi.op_arrow()) {
                    EnumerateCompiledFunctions_Lambda_2181::call(
                        &raw const record,
                        sfi,
                        internal_Cast_T_SourceLocation_520_d1ea1::<AbstractCode, AbstractCode>(
                            SharedFunctionInfo::abstract_code(sfi.op_arrow(), isolate),
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                }
                sfi = SharedFunctionInfo_ScriptIterator::Next(sfi_iterator);
            }
        }
        script = Script_Iterator_::Next(script_iterator);
    }
    core::mem::forget(_compiled_funcs);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumerateCompiledFunctions_Lambda_2173 {
    pub _empty: u8,
}

impl EnumerateCompiledFunctions_Lambda_2173 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: pair_d290) -> usize {
        hash_combine(p.first.base.address(), p.second.base.address())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumerateCompiledFunctions_Lambda_2181 {
    pub seen: *mut unordered_set_b965,
    pub compiled_funcs: *mut vector_61ba,
    pub isolate: *mut *mut Isolate,
}

impl EnumerateCompiledFunctions_Lambda_2181 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mut sfi: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
        mut c: internal_Tagged_c3d49<AbstractCode, Tagged_HeapObject>,
    ) {
        let mut parts = unordered_set_b965::emplace_e766((*this).seen, &raw mut sfi, &raw mut c);
        let inserted = __Cr_get_T_610_04e97::<__hash_const_iterator_0cb0, bool>(&raw mut parts);
        if *inserted {
            vector_61ba::__Cr_emplace_back_T_T_1091_e37cb(
                (*this).compiled_funcs,
                internal_handle_T_Isolate_ptr_72_3c72b::<SharedFunctionInfo>(sfi, *(*this).isolate),
                internal_handle_T_Isolate_ptr_72_3c72b::<AbstractCode>(c, *(*this).isolate),
            );
        }
    }
}

impl V8FileLogger {
    pub unsafe fn LogCodeObjects(this: *mut Self) {
        ExistingCodeLogger::LogCodeObjects(&raw mut (*this).existing_code_logger_);
    }

    pub unsafe fn LogExistingFunction(
        this: *mut Self,
        shared: DirectHandle<SharedFunctionInfo>,
        code: DirectHandle<AbstractCode>,
    ) {
        ExistingCodeLogger::LogExistingFunction(
            &raw mut (*this).existing_code_logger_,
            shared,
            code,
            log_event_listener_code_tag::kFunction,
        );
    }

    pub unsafe fn LogCompiledFunctions(this: *mut Self, ensure_source_positions_available: bool) {
        ExistingCodeLogger::LogCompiledFunctions(
            &raw mut (*this).existing_code_logger_,
            ensure_source_positions_available,
        );
    }

    pub unsafe fn LogBuiltins(this: *mut Self) {
        ExistingCodeLogger::LogBuiltins(&raw mut (*this).existing_code_logger_);
    }

    pub unsafe fn LogAccessorCallbacks(this: *mut Self) {
        let heap = Isolate::heap((*this).isolate_);
        rt::local!(iterator, HeapObjectIterator);
        HeapObjectIterator::ctor(iterator, heap, HeapObjectIterator::kNoFiltering);
        let _iterator = rt::guard(iterator);
        let mut obj = HeapObjectIterator::Next(iterator);
        while !obj.is_null() {
            'next: {
                if !IsAccessorInfo_Tagged_HeapObject(obj) {
                    break 'next;
                }
                let ai = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<AccessorInfo>(
                    obj,
                    SourceLocation::CurrentIfDebug(),
                );
                if !IsName_Tagged_HeapObject(AccessorInfo::name(ai.op_arrow()).base) {
                    break 'next;
                }
                let getter_entry =
                    AccessorInfo::getter(ai.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_));
                let _scope = rt::scoped(HandleScope::new((*this).isolate_));
                let name = DirectHandle::<Name>::internal_new_T_Isolate_ptr_439a9(
                    internal_Cast_T_SourceLocation_520_d1ea1::<Name, Name>(
                        AccessorInfo::name(ai.op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    (*this).isolate_,
                );
                if getter_entry != kNullAddress {
                    Logger::GetterCallbackEvent(Isolate::logger((*this).isolate_), name, getter_entry);
                }
                let setter_entry =
                    AccessorInfo::setter(ai.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_));
                if setter_entry != kNullAddress {
                    Logger::SetterCallbackEvent(Isolate::logger((*this).isolate_), name, setter_entry);
                }
            }
            obj = HeapObjectIterator::Next(iterator);
        }
    }

    /// Logs all Maps found on the heap.
    pub unsafe fn LogAllMaps(this: *mut Self) {
        let heap = Isolate::heap((*this).isolate_);
        rt::local!(iterator, CombinedHeapObjectIterator);
        CombinedHeapObjectIterator::ctor(iterator, heap, HeapObjectIterator::kNoFiltering);
        let _iterator = rt::guard(iterator);
        let mut obj = CombinedHeapObjectIterator::Next(iterator);
        while !obj.is_null() {
            'next: {
                if IsInaccessible(obj) {
                    break 'next;
                }
                if !IsMap_Tagged_HeapObject(obj) {
                    break 'next;
                }
                let map = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                    obj,
                    SourceLocation::CurrentIfDebug(),
                );
                Self::MapCreate(this, map);
                Self::MapDetails(this, map);
            }
            obj = CombinedHeapObjectIterator::Next(iterator);
        }
    }
}

pub unsafe fn AddIsolateIdIfNeeded(os: *mut ostream, isolate: *mut Isolate) {
    if !(*v8_flags.p()).logfile_per_isolate.to_bool() {
        return;
    }
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_void_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"isolate-".as_ptr()),
                    isolate as *const rt::c_void,
                ),
                c"-".as_ptr(),
            ),
            OS::GetCurrentProcessId(),
        ),
        c"-".as_ptr(),
    );
}

pub unsafe fn PrepareLogFileName(os: *mut ostream, isolate: *mut Isolate, file_name: *const i8) {
    let mut dir_separator_count: i32 = 0;
    let mut p = file_name;
    while *p != 0 {
        if OS::isDirectorySeparator(*p) {
            dir_separator_count = dir_separator_count.wrapping_add(1);
        }
        p = p.add(1);
    }
    let mut p = file_name;
    while *p != 0 {
        if dir_separator_count == 0 {
            AddIsolateIdIfNeeded(os, isolate);
            dir_separator_count = dir_separator_count.wrapping_sub(1);
        }
        if *p as u8 == b'%' {
            p = p.add(1);
            match *p as u8 {
                0 => {
                    // If there's a % at the end of the string we back up
                    // one character so we can escape the loop properly.
                    p = p.sub(1);
                }
                b'p' => {
                    ostream::op_shl_i32(os, OS::GetCurrentProcessId());
                }
                b't' => {
                    // %t expands to the current time in milliseconds.
                    let this_1 = V8::GetCurrentPlatform();
                    ostream::op_shl_isize(os, Platform::CurrentClockTimeMilliseconds(this_1));
                }
                b'%' => {
                    // %% expands (contracts really) to %.
                    op_shl_char_traits_i8(os, b'%' as i8);
                }
                _ => {
                    // All other %'s expand to themselves.
                    op_shl_char_traits_i8(op_shl_char_traits_i8(os, b'%' as i8), *p);
                }
            }
        } else {
            if OS::isDirectorySeparator(*p) {
                dir_separator_count = dir_separator_count.wrapping_sub(1);
            }
            op_shl_char_traits_i8(os, *p);
        }
        p = p.add(1);
    }
}

impl V8FileLogger {
    /// Acquires resources for logging if the right flags are set.
    pub unsafe fn SetUp(this: *mut Self, isolate: *mut Isolate) -> bool {
        // Tests and EnsureInitialize() can call this twice in a row. It's harmless.
        if (*this).is_initialized_ {
            return true;
        }
        (*this).is_initialized_ = true;
        rt::local!(log_file_name, ostringstream);
        ostringstream::ctor(log_file_name);
        let _log_file_name = rt::guard(log_file_name);
        PrepareLogFileName(log_file_name as *mut ostream, isolate, (*v8_flags.p()).logfile.to_i8_ptr());
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, unique_ptr_LogFile);
            ostringstream::str__const(t_1.p(), log_file_name);
            *t_2.p() = make_unique_LogFile_41ad(this, t_1.live());
            unique_ptr_LogFile::op_assign_unique_ptr_LogFile_ref(&raw mut (*this).log_file_, t_2.live());
        }
        if (*v8_flags.p()).perf_basic_prof.to_bool() {
            unique_ptr_PerfBasicLogger::op_assign_unique_ptr_PerfBasicLogger_ref(
                &raw mut (*this).perf_basic_logger_,
                &mut rt::scoped(make_unique_PerfBasicLogger_0(isolate)).0,
            );
            rt::check!(
                Logger::AddListener(Self::logger(this), &raw mut (*(*this).perf_basic_logger_.get()).base.base),
                V8_Fatal,
                c"logger()->AddListener(perf_basic_logger_.get())"
            );
        }
        if (*v8_flags.p()).perf_prof.to_bool() {
            unique_ptr_PerfJitLogger::op_assign_unique_ptr_PerfJitLogger_ref(
                &raw mut (*this).perf_jit_logger_,
                &mut rt::scoped(make_unique_PerfJitLogger_0(isolate)).0,
            );
            rt::check!(
                Logger::AddListener(Self::logger(this), &raw mut (*(*this).perf_jit_logger_.get()).base.base),
                V8_Fatal,
                c"logger()->AddListener(perf_jit_logger_.get())"
            );
        }
        if (*v8_flags.p()).ll_prof.to_bool() {
            {
                rt::temp!(t_3, string);
                rt::temp!(t_4, unique_ptr_LowLevelLogger);
                ostringstream::str__const(t_3.p(), log_file_name);
                *t_4.p() = make_unique_LowLevelLogger_0(isolate, string::__Cr_c_str_const_e0295(t_3.live()));
                unique_ptr_LowLevelLogger::op_assign_unique_ptr_LowLevelLogger_ref(
                    &raw mut (*this).ll_logger_,
                    t_4.live(),
                );
            }
            rt::check!(
                Logger::AddListener(Self::logger(this), &raw mut (*(*this).ll_logger_.get()).base.base),
                V8_Fatal,
                c"logger()->AddListener(ll_logger_.get())"
            );
        }
        unique_ptr_Ticker::op_assign_unique_ptr_Ticker_ref(
            &raw mut (*this).ticker_,
            &mut rt::scoped(make_unique_Ticker_0(isolate, (*v8_flags.p()).prof_sampling_interval.to_i32())).0,
        );
        if (*v8_flags.p()).log.to_bool() {
            Self::UpdateIsLogging(this, true);
        }
        ElapsedTimer::Start(&raw mut (*this).timer_);
        if (*v8_flags.p()).prof_cpp.to_bool() {
            rt::check!((*v8_flags.p()).log.to_bool(), V8_Fatal, c"v8_flags.log");
            rt::check!(Self::is_logging(this), V8_Fatal, c"is_logging()");
            unique_ptr_Profiler::op_assign_unique_ptr_Profiler_ref(
                &raw mut (*this).profiler_,
                &mut rt::scoped(make_unique_Profiler_0(isolate)).0,
            );
            Profiler::Engage((*this).profiler_.op_arrow());
        }
        if __atomic_base_bool_0::to_bool(&raw const (*this).is_logging_.base) {
            rt::check!(
                Logger::AddListener(Self::logger(this), this as *mut LogEventListener),
                V8_Fatal,
                c"logger()->AddListener(this)"
            );
        }
        true
    }

    /// Additional steps taken after the logger has been set up.
    pub unsafe fn LateSetup(this: *mut Self, isolate: *mut Isolate) {
        if !Logger::is_listening_to_code_events(Isolate::logger(isolate)) {
            return;
        }
        Builtins::EmitCodeCreateEvents(isolate);
        WasmEngine::EnableCodeLogging(GetWasmEngine(), isolate);
    }

    /// Sets the current code event handler.
    pub unsafe fn SetCodeEventHandler(
        this: *mut Self,
        options: u32,
        event_handler: Option<unsafe fn(*const JitCodeEvent)>,
    ) {
        if (*this).jit_logger_.to_bool() {
            rt::check!(
                Logger::RemoveListener(Self::logger(this), &raw mut (*(*this).jit_logger_.get()).base.base),
                V8_Fatal,
                c"logger()->RemoveListener(jit_logger_.get())"
            );
            unique_ptr_JitLogger::reset_JitLogger_ptr(&raw mut (*this).jit_logger_, std::ptr::null_mut::<JitLogger>());
            Isolate::UpdateLogObjectRelocation((*this).isolate_);
        }
        if event_handler.is_some() {
            WasmEngine::EnableCodeLogging(GetWasmEngine(), (*this).isolate_);
            unique_ptr_JitLogger::op_assign_unique_ptr_JitLogger_ref(
                &raw mut (*this).jit_logger_,
                &mut rt::scoped(make_unique_JitLogger_0((*this).isolate_, event_handler)).0,
            );
            Isolate::UpdateLogObjectRelocation((*this).isolate_);
            rt::check!(
                Logger::AddListener(Self::logger(this), &raw mut (*(*this).jit_logger_.get()).base.base),
                V8_Fatal,
                c"logger()->AddListener(jit_logger_.get())"
            );
            if (options & kJitCodeEventEnumExisting) != 0 {
                let _scope = rt::scoped(HandleScope::new((*this).isolate_));
                Self::LogBuiltins(this);
                Self::LogCodeObjects(this);
                Self::LogCompiledFunctions(this, true);
            }
        }
    }

    pub unsafe fn sampler(this: *mut Self) -> *mut Sampler { (*this).ticker_.get() as *mut Sampler }

    pub unsafe fn file_name(ret: *mut string, this: *const Self) { LogFile::file_name(ret, (*this).log_file_.get()); }

    pub unsafe fn StopProfilerThread(this: *mut Self) {
        if !crate::lib::__memory::unique_ptr::op_eq::<Profiler, __Cr_default_delete_b7b17<Profiler>>(
            (*this).profiler_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            Profiler::Disengage((*this).profiler_.op_arrow());
            unique_ptr_Profiler::reset_Profiler_ptr(&raw mut (*this).profiler_, std::ptr::null_mut::<Profiler>());
        }
    }

    pub unsafe fn TearDownAndGetLogFile(this: *mut Self) -> *mut _IO_FILE {
        if !(*this).is_initialized_ {
            return std::ptr::null_mut::<_IO_FILE>();
        }
        (*this).is_initialized_ = false;
        Self::UpdateIsLogging(this, false);
        // Stop the profiler thread before closing the file.
        Self::StopProfilerThread(this);
        unique_ptr_Ticker::reset_Ticker_ptr(&raw mut (*this).ticker_, std::ptr::null_mut::<Ticker>());
        ElapsedTimer::Stop(&raw mut (*this).timer_);
        if (*this).perf_basic_logger_.to_bool() {
            rt::check!(
                Logger::RemoveListener(Self::logger(this), &raw mut (*(*this).perf_basic_logger_.get()).base.base),
                V8_Fatal,
                c"logger()->RemoveListener(perf_basic_logger_.get())"
            );
            unique_ptr_PerfBasicLogger::reset_PerfBasicLogger_ptr(
                &raw mut (*this).perf_basic_logger_,
                std::ptr::null_mut::<PerfBasicLogger>(),
            );
        }
        if (*this).perf_jit_logger_.to_bool() {
            rt::check!(
                Logger::RemoveListener(Self::logger(this), &raw mut (*(*this).perf_jit_logger_.get()).base.base),
                V8_Fatal,
                c"logger()->RemoveListener(perf_jit_logger_.get())"
            );
            unique_ptr_PerfJitLogger::reset_PerfJitLogger_ptr(
                &raw mut (*this).perf_jit_logger_,
                std::ptr::null_mut::<PerfJitLogger>(),
            );
        }
        if (*this).ll_logger_.to_bool() {
            rt::check!(
                Logger::RemoveListener(Self::logger(this), &raw mut (*(*this).ll_logger_.get()).base.base),
                V8_Fatal,
                c"logger()->RemoveListener(ll_logger_.get())"
            );
            unique_ptr_LowLevelLogger::reset_LowLevelLogger_ptr(
                &raw mut (*this).ll_logger_,
                std::ptr::null_mut::<LowLevelLogger>(),
            );
        }
        if (*this).jit_logger_.to_bool() {
            rt::check!(
                Logger::RemoveListener(Self::logger(this), &raw mut (*(*this).jit_logger_.get()).base.base),
                V8_Fatal,
                c"logger()->RemoveListener(jit_logger_.get())"
            );
            unique_ptr_JitLogger::reset_JitLogger_ptr(&raw mut (*this).jit_logger_, std::ptr::null_mut::<JitLogger>());
            Isolate::UpdateLogObjectRelocation((*this).isolate_);
        }
        LogFile::Close((*this).log_file_.op_arrow())
    }

    pub unsafe fn logger(this: *const Self) -> *mut Logger { Isolate::logger((*this).isolate_) }

    pub unsafe fn UpdateIsLogging(this: *mut Self, value: bool) {
        if value {
            Isolate::CollectSourcePositionsForAllBytecodeArrays((*this).isolate_);
        }
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(LogFile::mutex((*this).log_file_.op_arrow())));
            // Relaxed atomic to avoid locking the mutex for the most common case: when
            // logging is disabled.
            __atomic_base_bool_0::store(&raw mut (*this).is_logging_.base, value, memory_order_relaxed);
        }
        Isolate::UpdateLogObjectRelocation((*this).isolate_);
    }
}

impl ExistingCodeLogger {
    pub unsafe fn LogCodeObject(this: *mut Self, object: internal_Tagged_c3d49<AbstractCode, Tagged_HeapObject>) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let abstract_code = DirectHandle::<AbstractCode>::internal_new_T_Isolate_ptr_439a9(object, (*this).isolate_);
        let mut tag = log_event_listener_code_tag::kStub;
        let mut description: *const i8 = c"Unknown code from before profiling".as_ptr();
        match AbstractCode::kind(abstract_code.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            code_kind::INTERPRETED_FUNCTION | code_kind::TURBOFAN_JS | code_kind::BASELINE | code_kind::MAGLEV => {
                // We log this later using LogCompiledFunctions.
                return;
            }
            code_kind::FOR_TESTING => {
                description = c"Test Code with stub linkage".as_ptr();
                tag = log_event_listener_code_tag::kStub;
            }
            code_kind::FOR_TESTING_JS => {
                description = c"Test Code with JS linkage".as_ptr();
                tag = log_event_listener_code_tag::kStub;
            }
            code_kind::REGEXP => {
                description = c"Regular expression code".as_ptr();
                tag = log_event_listener_code_tag::kRegExp;
            }
            code_kind::BYTECODE_HANDLER => {
                description = Builtins::name(AbstractCode::builtin_id(
                    abstract_code.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ));
                tag = log_event_listener_code_tag::kBytecodeHandler;
            }
            code_kind::BUILTIN => {
                if AbstractCode::has_instruction_stream(
                    abstract_code.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ) {
                    // We treat interpreter trampoline builtin copies as
                    // INTERPRETED_FUNCTION, which are logged using LogCompiledFunctions.
                    return;
                }
                description = Builtins::name(AbstractCode::builtin_id(
                    abstract_code.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ));
                tag = log_event_listener_code_tag::kBuiltin;
            }
            code_kind::WASM_FUNCTION => {
                description = c"A Wasm function".as_ptr();
                tag = log_event_listener_code_tag::kFunction;
            }
            code_kind::JS_TO_WASM_FUNCTION => {
                description = c"A JavaScript to Wasm adapter".as_ptr();
                tag = log_event_listener_code_tag::kStub;
            }
            code_kind::WASM_TO_CAPI_FUNCTION => {
                description = c"A Wasm to C-API adapter".as_ptr();
                tag = log_event_listener_code_tag::kStub;
            }
            code_kind::WASM_TO_JS_FUNCTION => {
                description = c"A Wasm to JavaScript adapter".as_ptr();
                tag = log_event_listener_code_tag::kStub;
            }
            code_kind::WASM_STACK_ENTRY => {
                description = c"A Wasm continuation adapter".as_ptr();
                tag = log_event_listener_code_tag::kStub;
            }
            code_kind::C_WASM_ENTRY => {
                description = c"A C to Wasm entry stub".as_ptr();
                tag = log_event_listener_code_tag::kStub;
            }
            _ => {}
        }
        if !(*this).listener_.is_null() {
            ((**((*this).listener_ as *const *const LogEventListener_vtable)).CodeCreateEvent)(
                (*this).listener_,
                tag,
                rt::same_bytes(abstract_code),
                description,
            );
        } else {
            Logger::CodeCreateEvent(Isolate::logger((*this).isolate_), tag, abstract_code, description);
        }
    }

    pub unsafe fn LogCodeObjects(this: *mut Self) {
        let heap = Isolate::heap((*this).isolate_);
        rt::local!(iterator, CombinedHeapObjectIterator);
        CombinedHeapObjectIterator::ctor(iterator, heap, HeapObjectIterator::kNoFiltering);
        let _iterator = rt::guard(iterator);
        let mut obj = CombinedHeapObjectIterator::Next(iterator);
        while !obj.is_null() {
            'next: {
                if IsInaccessible(obj) {
                    break 'next;
                }
                let instance_type = Map::instance_type(HeapObject::map(obj.op_arrow()).op_arrow());
                if IsCode_InstanceType(instance_type) || IsBytecodeArray_InstanceType(instance_type) {
                    Self::LogCodeObject(
                        this,
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<AbstractCode>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                }
            }
            obj = CombinedHeapObjectIterator::Next(iterator);
        }
    }

    pub unsafe fn LogBuiltins(this: *mut Self) {
        // The main "copy" of used builtins are logged by LogCodeObjects() while
        // iterating Code objects.
        // TODO(v8:11880): Log other copies of remapped builtins once we
        // decide to remap them multiple times into the code range (for example
        // for arm64).
    }

    pub unsafe fn LogCompiledFunctions(this: *mut Self, ensure_source_positions_available: bool) {
        let heap = Isolate::heap((*this).isolate_);
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        rt::local!(compiled_funcs, vector_61ba);
        EnumerateCompiledFunctions(compiled_funcs, heap);
        let _compiled_funcs = rt::guard(compiled_funcs);
        // During iteration, there can be heap allocation due to
        // GetScriptLineNumber call.
        for pair in rt::each(vector_61ba::begin(compiled_funcs).__i_, vector_61ba::end(compiled_funcs).__i_) {
            let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef((*pair).first);
            // If the script is a Smi, then the SharedFunctionInfo is in
            // the process of being deserialized.
            let script = SharedFunctionInfo::raw_script(
                shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                kAcquireLoad,
            );
            if IsSmi_Tagged_Object(script) {
                continue;
            }
            if ensure_source_positions_available {
                SharedFunctionInfo::EnsureSourcePositionsAvailable((*this).isolate_, shared);
            }
            if SharedFunctionInfo::HasInterpreterData(
                shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate((*this).isolate_),
            ) {
                Self::LogExistingFunction(
                    this,
                    shared,
                    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<AbstractCode>(
                        internal_Cast_T_SourceLocation_520_d1ea1::<Code, AbstractCode>(
                            SharedFunctionInfo::InterpreterTrampoline(
                                shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                IsolateForSandbox::new_Isolate((*this).isolate_),
                            ),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        (*this).isolate_,
                    ),
                    log_event_listener_code_tag::kFunction,
                );
            }
            if SharedFunctionInfo::HasBaselineCode(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                Self::LogExistingFunction(
                    this,
                    shared,
                    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<AbstractCode>(
                        internal_Cast_T_SourceLocation_520_d1ea1::<Code, AbstractCode>(
                            SharedFunctionInfo::baseline_code(
                                shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                kAcquireLoad,
                            ),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        (*this).isolate_,
                    ),
                    log_event_listener_code_tag::kFunction,
                );
            }
            // TODO(saelo): remove the "!IsTrustedSpaceObject" once builtin Code
            // objects are also in trusted space. Currently this breaks because we must
            // not compare objects in trusted space with ones inside the sandbox.
            if !TrustedHeapLayout::InTrustedSpace((*pair).second.internal_op_deref_const_a21ff().base) && {
                let a_1 = Builtins::code_handle(Isolate::builtins((*this).isolate_), builtin::CompileLazy).base;
                (*pair).second.base.is_identical_to(a_1)
            } {
                continue;
            }
            Self::LogExistingFunction(
                this,
                DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef((*pair).first),
                DirectHandle::<AbstractCode>::internal_new_T_674_f08ef((*pair).second),
                log_event_listener_code_tag::kFunction,
            );
        }
        let mut module_objects = DirectHandleVector::<WasmModuleObject>::new_T::<Isolate>((*this).isolate_);
        let _module_objects = rt::guard(&raw mut module_objects);
        {
            rt::local!(iterator, HeapObjectIterator);
            HeapObjectIterator::ctor(iterator, heap, HeapObjectIterator::kNoFiltering);
            let _iterator = rt::guard(iterator);
            let mut obj = HeapObjectIterator::Next(iterator);
            while !obj.is_null() {
                'next: {
                    if !IsWasmModuleObject_Tagged_HeapObject(obj) {
                        break 'next;
                    }
                    DirectHandleVector::<WasmModuleObject>::emplace_back(
                        &raw mut module_objects,
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WasmModuleObject>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        (*this).isolate_,
                    );
                }
                obj = HeapObjectIterator::Next(iterator);
            }
        }
        let mut begin_2 = DirectHandleVector::<WasmModuleObject>::begin(&raw mut module_objects);
        let end_2 = DirectHandleVector::<WasmModuleObject>::end(&raw mut module_objects);
        while !WrappedIterator_cab9::internal_op_eq_T_const_1692_250b7(&raw const begin_2, &raw const end_2) {
            let module_object = *begin_2.internal_op_deref_const_f1dff();
            NativeModule::LogWasmCodes(
                CppGCManaged_Ptr::<NativeModule>::op_arrow(
                    &mut rt::scoped(WasmModuleObject::native_module(
                        module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ))
                    .0,
                ),
                (*this).isolate_,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Script>(
                    WasmModuleObject::script(module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    (*this).isolate_,
                ),
            );
            WrappedIterator_cab9::internal_op_inc_44c09(&raw mut begin_2);
        }
        WasmWrapperCache::<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>::LogForIsolate(
            GetWasmImportWrapperCache() as *mut WasmWrapperCache<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>,
            (*this).isolate_,
        );
        WasmWrapperCache::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash>::LogForIsolate(
            GetWasmStackEntryWrapperCache()
                as *mut WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash>,
            (*this).isolate_,
        );
    }

    pub unsafe fn LogExistingFunction(
        this: *mut Self,
        shared: DirectHandle<SharedFunctionInfo>,
        code: DirectHandle<AbstractCode>,
        tag: LogEventListener_CodeTag,
    ) {
        if IsScript_Tagged_HeapObject(SharedFunctionInfo::script(
            shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )) {
            let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                    SharedFunctionInfo::script(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                (*this).isolate_,
            );
            let mut info = Script_PositionInfo::new();
            Script::GetPositionInfo_DirectHandle_Script(
                script,
                SharedFunctionInfo::StartPosition(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                &raw mut info,
                script_offset_flag::kWithOffset,
            );
            let line_num = info.line.wrapping_add(1);
            let column_num = info.column.wrapping_add(1);
            if IsString(Script::name(script.op_arrow().internal_op_arrow_const_e867b().op_arrow())) {
                let script_name = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                        Script::name(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    (*this).isolate_,
                );
                if !SharedFunctionInfo::is_toplevel(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                    if !(*this).listener_.is_null() {
                        ((**((*this).listener_ as *const *const LogEventListener_vtable)).CodeCreateEvent_4)(
                            (*this).listener_,
                            V8FileLogger::ToNativeByScript(tag, script.internal_op_deref_const_6bcd5()),
                            rt::same_bytes(code),
                            rt::same_bytes(shared),
                            rt::same_bytes(DirectHandle::<Name>::new_T_669::<String_>(script_name)),
                            line_num,
                            column_num,
                        );
                    } else {
                        Logger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__f2958(
                            Isolate::logger((*this).isolate_),
                            V8FileLogger::ToNativeByScript(tag, script.internal_op_deref_const_6bcd5()),
                            code,
                            shared,
                            DirectHandle::<Name>::new_T_669::<String_>(script_name),
                            line_num,
                            column_num,
                        );
                    }
                } else {
                    // Can't distinguish eval and script here, so always use Script.
                    if !(*this).listener_.is_null() {
                        ((**((*this).listener_ as *const *const LogEventListener_vtable)).CodeCreateEvent_3)(
                            (*this).listener_,
                            V8FileLogger::ToNativeByScript(
                                log_event_listener_code_tag::kScript,
                                script.internal_op_deref_const_6bcd5(),
                            ),
                            rt::same_bytes(code),
                            rt::same_bytes(shared),
                            rt::same_bytes(DirectHandle::<Name>::new_T_669::<String_>(script_name)),
                        );
                    } else {
                        Logger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__b6472(
                            Isolate::logger((*this).isolate_),
                            V8FileLogger::ToNativeByScript(
                                log_event_listener_code_tag::kScript,
                                script.internal_op_deref_const_6bcd5(),
                            ),
                            code,
                            shared,
                            DirectHandle::<Name>::new_T_669::<String_>(script_name),
                        );
                    }
                }
            } else if !(*this).listener_.is_null() {
                ((**((*this).listener_ as *const *const LogEventListener_vtable)).CodeCreateEvent_4)(
                    (*this).listener_,
                    V8FileLogger::ToNativeByScript(tag, script.internal_op_deref_const_6bcd5()),
                    rt::same_bytes(code),
                    rt::same_bytes(shared),
                    rt::same_bytes(DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                        FactoryBase::<Factory>::internal_empty_string_2ea47(
                            Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                        ),
                    )),
                    line_num,
                    column_num,
                );
            } else {
                Logger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__f2958(
                    Isolate::logger((*this).isolate_),
                    V8FileLogger::ToNativeByScript(tag, script.internal_op_deref_const_6bcd5()),
                    code,
                    shared,
                    DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                        FactoryBase::<Factory>::internal_empty_string_2ea47(
                            Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                        ),
                    ),
                    line_num,
                    column_num,
                );
            }
        } else if SharedFunctionInfo::IsApiFunction(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            // API function.
            let fun_data = DirectHandle::<FunctionTemplateInfo>::internal_new_T_Isolate_ptr_439a9(
                SharedFunctionInfo::api_func_data(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                (*this).isolate_,
            );
            if FunctionTemplateInfo::has_callback::<Isolate>(
                fun_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                (*this).isolate_,
            ) {
                let entry_point = FunctionTemplateInfo::callback(
                    fun_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_Isolate((*this).isolate_),
                );
                let fun_name = DirectHandle::<String_>::internal_new_T_674_f08ef(SharedFunctionInfo::DebugName(
                    (*this).isolate_,
                    shared,
                    StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
                ));
                if !(*this).listener_.is_null() {
                    ((**((*this).listener_ as *const *const LogEventListener_vtable)).CallbackEvent)(
                        (*this).listener_,
                        rt::same_bytes(DirectHandle::<Name>::new_T_669::<String_>(fun_name)),
                        entry_point,
                    );
                } else {
                    Logger::CallbackEvent(
                        Isolate::logger((*this).isolate_),
                        DirectHandle::<Name>::new_T_669::<String_>(fun_name),
                        entry_point,
                    );
                }
                // Fast API function.
                let c_functions_count = FunctionTemplateInfo::GetCFunctionsCount(
                    fun_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                );
                for i in 0..c_functions_count {
                    if !(*this).listener_.is_null() {
                        ((**((*this).listener_ as *const *const LogEventListener_vtable)).CallbackEvent)(
                            (*this).listener_,
                            rt::same_bytes(DirectHandle::<Name>::new_T_669::<String_>(fun_name)),
                            FunctionTemplateInfo::GetCFunction(
                                fun_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                i,
                            )
                            .address,
                        );
                    } else {
                        Logger::CallbackEvent(
                            Isolate::logger((*this).isolate_),
                            DirectHandle::<Name>::new_T_669::<String_>(fun_name),
                            FunctionTemplateInfo::GetCFunction(
                                fun_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                i,
                            )
                            .address,
                        );
                    }
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExistingCodeLogger {
    pub isolate_: *mut Isolate,
    pub listener_: *mut LogEventListener,
}

impl ExistingCodeLogger {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, listener: *mut LogEventListener) -> Self {
        Self { isolate_: isolate, listener_: listener }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8FileLogger {
    pub base: LogEventListener,
    pub isolate_: *mut Isolate,
    /// The sampler used by the profiler and the sliding state window.
    pub ticker_: unique_ptr_Ticker,
    /// When the statistical profile is active, profiler_
    /// points to a Profiler, that handles collection
    /// of samples.
    pub profiler_: unique_ptr_Profiler,
    pub is_logging_: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
    pub log_file_: unique_ptr_LogFile,
    pub perf_basic_logger_: unique_ptr_PerfBasicLogger,
    pub perf_jit_logger_: unique_ptr_PerfJitLogger,
    pub ll_logger_: unique_ptr_LowLevelLogger,
    pub jit_logger_: unique_ptr_JitLogger,
    pub logged_source_code_: set_i32,
    pub next_source_info_id_: u32,
    /// Guards against multiple calls to TearDown() that can happen in some tests.
    /// 'true' between SetUp() and TearDown().
    pub is_initialized_: bool,
    pub existing_code_logger_: ExistingCodeLogger,
    pub timer_: ElapsedTimer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8FileLogger_vtable {
    pub destroy: unsafe fn(*mut V8FileLogger),
    pub delete: unsafe fn(*mut V8FileLogger),
    pub CodeCreateEvent: unsafe fn(*mut V8FileLogger, LogEventListener_CodeTag, usize, *const i8),
    pub CodeCreateEvent_2: unsafe fn(*mut V8FileLogger, LogEventListener_CodeTag, usize, usize),
    pub CodeCreateEvent_3: unsafe fn(*mut V8FileLogger, LogEventListener_CodeTag, usize, usize, usize),
    pub CodeCreateEvent_4: unsafe fn(*mut V8FileLogger, LogEventListener_CodeTag, usize, usize, usize, i32, i32),
    pub CodeCreateEvent_5: unsafe fn(
        *mut V8FileLogger,
        LogEventListener_CodeTag,
        *const WasmCode,
        base_Vector_d161b<i8>,
        basic_string_view<i8, char_traits_i8>,
        i32,
        i32,
    ),
    pub CallbackEvent: unsafe fn(*mut V8FileLogger, usize, usize),
    pub GetterCallbackEvent: unsafe fn(*mut V8FileLogger, usize, usize),
    pub SetterCallbackEvent: unsafe fn(*mut V8FileLogger, usize, usize),
    pub RegExpCodeCreateEvent: unsafe fn(*mut V8FileLogger, usize, usize, u32),
    pub CodeMoveEvent: unsafe fn(*mut V8FileLogger, usize, usize),
    pub BytecodeMoveEvent: unsafe fn(*mut V8FileLogger, usize, usize),
    pub SharedFunctionInfoMoveEvent: unsafe fn(*mut V8FileLogger, usize, usize),
    pub NativeContextMoveEvent: unsafe fn(*mut V8FileLogger, usize, usize),
    pub CodeMovingGCEvent: unsafe fn(*mut V8FileLogger),
    pub CodeDisableOptEvent: unsafe fn(*mut V8FileLogger, usize, usize),
    pub CodeDeoptEvent: unsafe fn(*mut V8FileLogger, usize, DeoptimizeKind, usize, i32),
    pub CodeDependencyChangeEvent: unsafe fn(*mut V8FileLogger, usize, usize, *const i8),
    pub WeakCodeClearEvent: unsafe fn(*mut V8FileLogger),
    pub is_listening_to_code_events: unsafe fn(*mut V8FileLogger) -> bool,
    pub allows_code_compaction: unsafe fn(*mut V8FileLogger) -> bool,
}

pub static V8FileLogger_VTABLE: rt::Const<(rt::VTable<V8FileLogger_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: V8FileLogger_vtable {
        destroy: V8FileLogger::dtor,
        delete: |p0| unsafe {
            V8FileLogger::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CodeCreateEvent: |p0, p1, p2, p3| unsafe { V8FileLogger::CodeCreateEvent(p0, p1, rt::same_bytes(p2), p3) },
        CodeCreateEvent_2: |p0, p1, p2, p3| unsafe {
            V8FileLogger::CodeCreateEvent_DirectHandle_Name(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3))
        },
        CodeCreateEvent_3: |p0, p1, p2, p3, p4| unsafe {
            V8FileLogger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__eea7d(
                p0,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        CodeCreateEvent_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            V8FileLogger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__5cd4f(
                p0,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        CodeCreateEvent_5: V8FileLogger::CodeCreateEvent_WasmCode_ptr,
        CallbackEvent: |p0, p1, p2| unsafe { V8FileLogger::CallbackEvent(p0, rt::same_bytes(p1), p2) },
        GetterCallbackEvent: |p0, p1, p2| unsafe { V8FileLogger::GetterCallbackEvent(p0, rt::same_bytes(p1), p2) },
        SetterCallbackEvent: |p0, p1, p2| unsafe { V8FileLogger::SetterCallbackEvent(p0, rt::same_bytes(p1), p2) },
        RegExpCodeCreateEvent: |p0, p1, p2, p3| unsafe {
            V8FileLogger::RegExpCodeCreateEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        CodeMoveEvent: |p0, p1, p2| unsafe { V8FileLogger::CodeMoveEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2)) },
        BytecodeMoveEvent: |p0, p1, p2| unsafe {
            V8FileLogger::BytecodeMoveEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        SharedFunctionInfoMoveEvent: V8FileLogger::SharedFunctionInfoMoveEvent,
        NativeContextMoveEvent: V8FileLogger::NativeContextMoveEvent,
        CodeMovingGCEvent: V8FileLogger::CodeMovingGCEvent,
        CodeDisableOptEvent: |p0, p1, p2| unsafe {
            V8FileLogger::CodeDisableOptEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        CodeDeoptEvent: |p0, p1, p2, p3, p4| unsafe {
            V8FileLogger::CodeDeoptEvent(p0, rt::same_bytes(p1), p2, p3, p4)
        },
        CodeDependencyChangeEvent: |p0, p1, p2, p3| unsafe {
            V8FileLogger::CodeDependencyChangeEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
        },
        WeakCodeClearEvent: V8FileLogger::WeakCodeClearEvent,
        is_listening_to_code_events: V8FileLogger::is_listening_to_code_events,
        allows_code_compaction: V8FileLogger::allows_code_compaction,
    },
},));

impl V8FileLogger {
    #[inline]
    pub unsafe fn NativeContextMoveEvent(this: *mut Self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn WeakCodeClearEvent(this: *mut Self) {}

    #[inline(never)]
    pub unsafe fn CallEventLoggerInternal(
        isolate: *mut Isolate,
        name: *const i8,
        se: LogEventStatus,
        expose_to_api: bool,
    ) {
        if (*v8_flags.p()).log.to_bool() {
            Self::TimerEvent(Isolate::v8_file_logger(isolate), se, name);
        }
        if Isolate::event_logger(isolate).is_some() {
            rt::known(Isolate::event_logger(isolate))(name, se);
        }
    }

    #[inline(always)]
    pub unsafe fn CallEventLogger(isolate: *mut Isolate, name: *const i8, se: LogEventStatus, expose_to_api: bool) {
        if (*v8_flags.p()).log_timer_events.to_bool() {
            Self::CallEventLoggerInternal(isolate, name, se, expose_to_api);
        }
    }

    #[inline]
    pub unsafe fn is_listening_to_code_events(this: *mut Self) -> bool {
        // V8_ENABLE_ETW_STACK_WALKING
        Self::is_logging(this)
            || !crate::lib::__memory::unique_ptr::op_eq::<JitLogger, __Cr_default_delete_b7b17<JitLogger>>(
                (*this).jit_logger_,
                std::ptr::null_mut::<rt::c_void>(),
            )
    }

    #[inline]
    pub unsafe fn allows_code_compaction(this: *mut Self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimerEventCompileCode {
    pub _empty: u8,
}

impl TimerEventCompileCode {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name(unused: *mut rt::c_void) -> *const i8 { c"V8.CompileCode".as_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimerEventCompileCodeBackground {
    pub _empty: u8,
}

impl TimerEventCompileCodeBackground {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name(unused: *mut rt::c_void) -> *const i8 { c"V8.CompileCodeBackground".as_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimerEventCompileFullCode {
    pub _empty: u8,
}

impl TimerEventCompileFullCode {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name(unused: *mut rt::c_void) -> *const i8 { c"V8.CompileFullCode".as_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimerEventCompileIgnition {
    pub _empty: u8,
}

impl TimerEventCompileIgnition {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name(unused: *mut rt::c_void) -> *const i8 { c"V8.CompileIgnition".as_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimerEventDeoptimizeCode {
    pub _empty: u8,
}

impl TimerEventDeoptimizeCode {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name(unused: *mut rt::c_void) -> *const i8 { c"V8.DeoptimizeCode".as_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimerEventExecute {
    pub _empty: u8,
}

impl TimerEventExecute {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name(unused: *mut rt::c_void) -> *const i8 { c"V8.Execute".as_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimerEventOptimizeCode {
    pub _empty: u8,
}

impl TimerEventOptimizeCode {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name(unused: *mut rt::c_void) -> *const i8 { c"V8.OptimizeCode".as_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimerEventRecompileConcurrent {
    pub _empty: u8,
}

impl TimerEventRecompileConcurrent {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name(unused: *mut rt::c_void) -> *const i8 { c"V8.RecompileConcurrent".as_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimerEventRecompileSynchronous {
    pub _empty: u8,
}

impl TimerEventRecompileSynchronous {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name(unused: *mut rt::c_void) -> *const i8 { c"V8.RecompileSynchronous".as_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimerEventScope<TimerEvent> {
    pub isolate_: *mut Isolate,
    pub _of: std::marker::PhantomData<TimerEvent>,
}

impl rt::Destroy for TimerEventScope<TimerEventCompileCode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TimerEventScope<TimerEventCompileCode>) {
        TimerEventScope::<TimerEventCompileCode>::internal_dtor_71458(this)
    }
}

impl rt::Destroy for TimerEventScope<TimerEventDeoptimizeCode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TimerEventScope<TimerEventDeoptimizeCode>) {
        TimerEventScope::<TimerEventDeoptimizeCode>::internal_dtor_0db84(this)
    }
}

impl rt::Destroy for TimerEventScope<TimerEventExecute> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TimerEventScope<TimerEventExecute>) {
        TimerEventScope::<TimerEventExecute>::internal_dtor_0178a(this)
    }
}

impl rt::Destroy for TimerEventScope<TimerEventOptimizeCode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TimerEventScope<TimerEventOptimizeCode>) {
        TimerEventScope::<TimerEventOptimizeCode>::internal_dtor_8e6fe(this)
    }
}

impl rt::Destroy for TimerEventScope<TimerEventRecompileConcurrent> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TimerEventScope<TimerEventRecompileConcurrent>) {
        TimerEventScope::<TimerEventRecompileConcurrent>::internal_dtor_9a409(this)
    }
}

impl rt::Destroy for TimerEventScope<TimerEventRecompileSynchronous> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TimerEventScope<TimerEventRecompileSynchronous>) {
        TimerEventScope::<TimerEventRecompileSynchronous>::internal_dtor_71526(this)
    }
}

/// Abstract
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventLogger {
    pub base: LogEventListener,
    pub isolate_: *mut Isolate,
    pub name_buffer_: unique_ptr_NameBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventLogger_vtable {
    pub destroy: unsafe fn(*mut CodeEventLogger),
    pub delete: unsafe fn(*mut CodeEventLogger),
    pub CodeCreateEvent: unsafe fn(*mut CodeEventLogger, LogEventListener_CodeTag, usize, *const i8),
    pub CodeCreateEvent_2: unsafe fn(*mut CodeEventLogger, LogEventListener_CodeTag, usize, usize),
    pub CodeCreateEvent_3: unsafe fn(*mut CodeEventLogger, LogEventListener_CodeTag, usize, usize, usize),
    pub CodeCreateEvent_4: unsafe fn(*mut CodeEventLogger, LogEventListener_CodeTag, usize, usize, usize, i32, i32),
    pub CodeCreateEvent_5: unsafe fn(
        *mut CodeEventLogger,
        LogEventListener_CodeTag,
        *const WasmCode,
        base_Vector_d161b<i8>,
        basic_string_view<i8, char_traits_i8>,
        i32,
        i32,
    ),
    pub CallbackEvent: unsafe fn(*mut CodeEventLogger, usize, usize),
    pub GetterCallbackEvent: unsafe fn(*mut CodeEventLogger, usize, usize),
    pub SetterCallbackEvent: unsafe fn(*mut CodeEventLogger, usize, usize),
    pub RegExpCodeCreateEvent: unsafe fn(*mut CodeEventLogger, usize, usize, u32),
    pub CodeMoveEvent: unsafe fn(*mut CodeEventLogger, usize, usize),
    pub BytecodeMoveEvent: unsafe fn(*mut CodeEventLogger, usize, usize),
    pub SharedFunctionInfoMoveEvent: unsafe fn(*mut CodeEventLogger, usize, usize),
    pub NativeContextMoveEvent: unsafe fn(*mut CodeEventLogger, usize, usize),
    pub CodeMovingGCEvent: unsafe fn(*mut CodeEventLogger),
    pub CodeDisableOptEvent: unsafe fn(*mut CodeEventLogger, usize, usize),
    pub CodeDeoptEvent: unsafe fn(*mut CodeEventLogger, usize, DeoptimizeKind, usize, i32),
    pub CodeDependencyChangeEvent: unsafe fn(*mut CodeEventLogger, usize, usize, *const i8),
    pub WeakCodeClearEvent: unsafe fn(*mut CodeEventLogger),
    pub is_listening_to_code_events: unsafe fn(*mut CodeEventLogger) -> bool,
    pub allows_code_compaction: unsafe fn(*mut CodeEventLogger) -> bool,
    pub LogRecordedBuffer: unsafe fn(*mut CodeEventLogger, usize, usize, *const i8, usize),
    pub LogRecordedBuffer_2: unsafe fn(*mut CodeEventLogger, *const WasmCode, *const i8, usize),
}

pub static CodeEventLogger_VTABLE: rt::Const<(rt::VTable<CodeEventLogger_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeEventLogger_vtable {
        destroy: CodeEventLogger::dtor,
        delete: |p0| unsafe {
            CodeEventLogger::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CodeCreateEvent: |p0, p1, p2, p3| unsafe { CodeEventLogger::CodeCreateEvent(p0, p1, rt::same_bytes(p2), p3) },
        CodeCreateEvent_2: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::CodeCreateEvent_DirectHandle_Name(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3))
        },
        CodeCreateEvent_3: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__dbead(
                p0,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        CodeCreateEvent_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__ae25f(
                p0,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        CodeCreateEvent_5: CodeEventLogger::CodeCreateEvent_WasmCode_ptr,
        CallbackEvent: |p0, p1, p2| unsafe { CodeEventLogger::CallbackEvent(p0, rt::same_bytes(p1), p2) },
        GetterCallbackEvent: |p0, p1, p2| unsafe { CodeEventLogger::GetterCallbackEvent(p0, rt::same_bytes(p1), p2) },
        SetterCallbackEvent: |p0, p1, p2| unsafe { CodeEventLogger::SetterCallbackEvent(p0, rt::same_bytes(p1), p2) },
        RegExpCodeCreateEvent: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::RegExpCodeCreateEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        CodeMoveEvent: |p0, p1, p2| rt::pure_virtual(),
        BytecodeMoveEvent: |p0, p1, p2| rt::pure_virtual(),
        SharedFunctionInfoMoveEvent: CodeEventLogger::SharedFunctionInfoMoveEvent,
        NativeContextMoveEvent: CodeEventLogger::NativeContextMoveEvent,
        CodeMovingGCEvent: CodeEventLogger::CodeMovingGCEvent,
        CodeDisableOptEvent: |p0, p1, p2| rt::pure_virtual(),
        CodeDeoptEvent: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::CodeDeoptEvent(p0, rt::same_bytes(p1), p2, p3, p4)
        },
        CodeDependencyChangeEvent: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::CodeDependencyChangeEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
        },
        WeakCodeClearEvent: CodeEventLogger::WeakCodeClearEvent,
        is_listening_to_code_events: CodeEventLogger::is_listening_to_code_events,
        allows_code_compaction: |p0| unsafe { LogEventListener::allows_code_compaction(p0 as *mut LogEventListener) },
        LogRecordedBuffer: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        LogRecordedBuffer_2: |p0, p1, p2, p3| rt::pure_virtual(),
    },
},));

impl CodeEventLogger {
    #[inline]
    pub unsafe fn CallbackEvent(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn GetterCallbackEvent(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn SetterCallbackEvent(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn SharedFunctionInfoMoveEvent(this: *mut Self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn NativeContextMoveEvent(this: *mut Self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn CodeMovingGCEvent(this: *mut Self) {}

    #[inline]
    pub unsafe fn CodeDeoptEvent(
        this: *mut Self,
        code: DirectHandle<Code>,
        kind: DeoptimizeKind,
        pc: usize,
        fp_to_sp_delta: i32,
    ) {
    }

    #[inline]
    pub unsafe fn CodeDependencyChangeEvent(
        this: *mut Self,
        code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        sfi: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
        reason: *const i8,
    ) {
    }

    #[inline]
    pub unsafe fn WeakCodeClearEvent(this: *mut Self) {}

    #[inline]
    pub unsafe fn is_listening_to_code_events(this: *mut Self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEvent {
    pub isolate_: *mut Isolate,
    pub code_start_address: usize,
    pub code_size: usize,
    pub function_name: DirectHandle<String_>,
    pub script_name: DirectHandle<String_>,
    pub script_line: i32,
    pub script_column: i32,
    pub code_type: CodeEventType,
    pub comment: *const i8,
    pub previous_code_start_address: usize,
}

impl CodeEvent {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            isolate_: std::ptr::null_mut::<Isolate>(),
            code_start_address: 0,
            code_size: 0,
            function_name: DirectHandle::<String_>::new(),
            script_name: DirectHandle::<String_>::new(),
            script_line: 0,
            script_column: 0,
            code_type: 0,
            comment: std::ptr::null::<i8>(),
            previous_code_start_address: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalLogEventListener {
    pub base: LogEventListener,
    pub is_listening_: bool,
    pub isolate_: *mut Isolate,
    pub code_event_handler_: *mut CodeEventHandler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalLogEventListener_vtable {
    pub destroy: unsafe fn(*mut ExternalLogEventListener),
    pub delete: unsafe fn(*mut ExternalLogEventListener),
    pub CodeCreateEvent: unsafe fn(*mut ExternalLogEventListener, LogEventListener_CodeTag, usize, *const i8),
    pub CodeCreateEvent_2: unsafe fn(*mut ExternalLogEventListener, LogEventListener_CodeTag, usize, usize),
    pub CodeCreateEvent_3: unsafe fn(*mut ExternalLogEventListener, LogEventListener_CodeTag, usize, usize, usize),
    pub CodeCreateEvent_4:
        unsafe fn(*mut ExternalLogEventListener, LogEventListener_CodeTag, usize, usize, usize, i32, i32),
    pub CodeCreateEvent_5: unsafe fn(
        *mut ExternalLogEventListener,
        LogEventListener_CodeTag,
        *const WasmCode,
        base_Vector_d161b<i8>,
        basic_string_view<i8, char_traits_i8>,
        i32,
        i32,
    ),
    pub CallbackEvent: unsafe fn(*mut ExternalLogEventListener, usize, usize),
    pub GetterCallbackEvent: unsafe fn(*mut ExternalLogEventListener, usize, usize),
    pub SetterCallbackEvent: unsafe fn(*mut ExternalLogEventListener, usize, usize),
    pub RegExpCodeCreateEvent: unsafe fn(*mut ExternalLogEventListener, usize, usize, u32),
    pub CodeMoveEvent: unsafe fn(*mut ExternalLogEventListener, usize, usize),
    pub BytecodeMoveEvent: unsafe fn(*mut ExternalLogEventListener, usize, usize),
    pub SharedFunctionInfoMoveEvent: unsafe fn(*mut ExternalLogEventListener, usize, usize),
    pub NativeContextMoveEvent: unsafe fn(*mut ExternalLogEventListener, usize, usize),
    pub CodeMovingGCEvent: unsafe fn(*mut ExternalLogEventListener),
    pub CodeDisableOptEvent: unsafe fn(*mut ExternalLogEventListener, usize, usize),
    pub CodeDeoptEvent: unsafe fn(*mut ExternalLogEventListener, usize, DeoptimizeKind, usize, i32),
    pub CodeDependencyChangeEvent: unsafe fn(*mut ExternalLogEventListener, usize, usize, *const i8),
    pub WeakCodeClearEvent: unsafe fn(*mut ExternalLogEventListener),
    pub is_listening_to_code_events: unsafe fn(*mut ExternalLogEventListener) -> bool,
    pub allows_code_compaction: unsafe fn(*mut ExternalLogEventListener) -> bool,
}

pub static ExternalLogEventListener_VTABLE: rt::Const<(rt::VTable<ExternalLogEventListener_vtable>,)> = rt::Const::new(
    (rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExternalLogEventListener_vtable {
            destroy: ExternalLogEventListener::dtor,
            delete: |p0| unsafe {
                ExternalLogEventListener::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CodeCreateEvent: |p0, p1, p2, p3| unsafe {
                ExternalLogEventListener::CodeCreateEvent(p0, p1, rt::same_bytes(p2), p3)
            },
            CodeCreateEvent_2: |p0, p1, p2, p3| unsafe {
                ExternalLogEventListener::CodeCreateEvent_DirectHandle_Name(
                    p0,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            CodeCreateEvent_3: |p0, p1, p2, p3, p4| unsafe {
                ExternalLogEventListener::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__e4f38(
                    p0,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            CodeCreateEvent_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                ExternalLogEventListener::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__6149c(
                    p0,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    p5,
                    p6,
                )
            },
            CodeCreateEvent_5: ExternalLogEventListener::CodeCreateEvent_WasmCode_ptr,
            CallbackEvent: |p0, p1, p2| unsafe { ExternalLogEventListener::CallbackEvent(p0, rt::same_bytes(p1), p2) },
            GetterCallbackEvent: |p0, p1, p2| unsafe {
                ExternalLogEventListener::GetterCallbackEvent(p0, rt::same_bytes(p1), p2)
            },
            SetterCallbackEvent: |p0, p1, p2| unsafe {
                ExternalLogEventListener::SetterCallbackEvent(p0, rt::same_bytes(p1), p2)
            },
            RegExpCodeCreateEvent: |p0, p1, p2, p3| unsafe {
                ExternalLogEventListener::RegExpCodeCreateEvent(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            CodeMoveEvent: |p0, p1, p2| unsafe {
                ExternalLogEventListener::CodeMoveEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            BytecodeMoveEvent: |p0, p1, p2| unsafe {
                ExternalLogEventListener::BytecodeMoveEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            SharedFunctionInfoMoveEvent: ExternalLogEventListener::SharedFunctionInfoMoveEvent,
            NativeContextMoveEvent: ExternalLogEventListener::NativeContextMoveEvent,
            CodeMovingGCEvent: ExternalLogEventListener::CodeMovingGCEvent,
            CodeDisableOptEvent: |p0, p1, p2| unsafe {
                ExternalLogEventListener::CodeDisableOptEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            CodeDeoptEvent: |p0, p1, p2, p3, p4| unsafe {
                ExternalLogEventListener::CodeDeoptEvent(p0, rt::same_bytes(p1), p2, p3, p4)
            },
            CodeDependencyChangeEvent: |p0, p1, p2, p3| unsafe {
                ExternalLogEventListener::CodeDependencyChangeEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
            },
            WeakCodeClearEvent: ExternalLogEventListener::WeakCodeClearEvent,
            is_listening_to_code_events: ExternalLogEventListener::is_listening_to_code_events,
            allows_code_compaction: |p0| unsafe {
                LogEventListener::allows_code_compaction(p0 as *mut LogEventListener)
            },
        },
    },),
);

impl ExternalLogEventListener {
    #[inline]
    pub unsafe fn CallbackEvent(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn GetterCallbackEvent(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn SetterCallbackEvent(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn SharedFunctionInfoMoveEvent(this: *mut Self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn NativeContextMoveEvent(this: *mut Self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn CodeDisableOptEvent(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
    }

    #[inline]
    pub unsafe fn CodeMovingGCEvent(this: *mut Self) {}

    #[inline]
    pub unsafe fn CodeDeoptEvent(
        this: *mut Self,
        code: DirectHandle<Code>,
        kind: DeoptimizeKind,
        pc: usize,
        fp_to_sp_delta: i32,
    ) {
    }

    #[inline]
    pub unsafe fn CodeDependencyChangeEvent(
        this: *mut Self,
        code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        sfi: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
        reason: *const i8,
    ) {
    }

    #[inline]
    pub unsafe fn WeakCodeClearEvent(this: *mut Self) {}

    #[inline]
    pub unsafe fn is_listening_to_code_events(this: *mut Self) -> bool { true }
}
