// Copyright 2006-2009 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/log-inl.h, src/logging/log.cc, src/logging/log.h

use std::marker::PhantomData;
use std::ptr;
use crate::builtin_definitions::builtin;
use crate::imports::{fwrite, setvbuf};
use crate::include::v8_callbacks::{
    JitCodeEvent, JitCodeEventCodeType, JitCodeEventEventType, JitCodeEventOptions, JitCodeEventPositionType,
    LogEventStatus, line_info_t, wasm_source_info_t,
};
use crate::include::v8_internal::{KB, NULL_ADDRESS};
use crate::include::v8_local_handle::Local;
use crate::include::v8_profiler::{CodeEventHandler, CodeEventType};
use crate::include::v8_script::UnboundScript;
use crate::include::v8_unwinder::{RegisterState, StateTag, is_idle};
use crate::lib::atomic::{AtomicBaseFalse, AtomicBool, MEMORY_ORDER_RELAXED, __cxx_atomic_base_impl};
use crate::lib::functional::EqualToSharedFunctionInfo;
use crate::lib::ios::{dec_plain, hex_plain, ios_base};
use crate::lib::memory::{
    DefaultDeleteArray, UniquePtrArray, allocator, default_delete, eq_unique_ptr, make_unique, unique_ptr,
};
use crate::lib::optional::{NULLOPT, OptionalBytecodeOffsetIterator, OptionalMoveBaseVMStateLOGGING, optional, optional_2};
use crate::lib::ostream::{ostream, print_i8, print_str};
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::span::span;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::ne_tree_const_iterator;
use crate::lib::unordered_set::UnorderedSetSharedFunctionInfo;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorSharedFunctionInfoPair, vector};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::api::api::to_api_handle;
use crate::src::base::atomicops::{acquire_load_i32, relaxed_load_i32, relaxed_store_i32, release_store_i32};
use crate::src::base::flags::Flags;
use crate::src::base::hashing::hash_combine_usize_2;
use crate::src::base::lazy_instance::LazyRecursiveMutex;
use crate::src::base::logging::{check, check_3, check_ne, check_not_null, check_null, fatal_no_security_impact, v8_fatal};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::mutex::{Mutex, MutexGuard, RecursiveMutexGuard};
use crate::src::base::platform::platform::{OS, SharedLibraryAddress, Thread, ThreadOptions};
use crate::src::base::platform::platform_posix::LOG_FILE_OPEN_MODE;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::platform::wrappers::fclose;
use crate::src::base::strings::snprintf;
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::base::thread_id::ThreadId;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::bailout_reason::get_bailout_reason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::source_position_table::{FunctionEntryFilter, IterationFilter, SourcePositionTableIterator};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{ACQUIRE_LOAD, DeoptimizeKind, ScriptEventType};
use crate::src::copies::lib::memory::{
    make_unique_jit_logger, make_unique_low_level_logger, make_unique_name_buffer, make_unique_perf_basic_logger,
    make_unique_perf_jit_logger, make_unique_profiler, make_unique_sampling_thread, make_unique_ticker,
    make_unique_with_args_log_file,
};
use crate::src::deoptimizer::deoptimize_reason::deoptimize_reason_to_string;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::diagnostics::perf_jit::PerfJitLogger;
use crate::src::execution::isolate::{Isolate, PerIsolateThreadData};
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleVector, Handle, HandleScope, Handle_2, direct_handle_tagged, handle,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::combined_heap::CombinedHeapObjectIterator;
use crate::src::heap::heap::{Heap, HeapObjectIterator, HeapObjectsFiltering};
use crate::src::heap::heap_layout::TrustedHeapLayout;
use crate::src::init::v8::V8;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::{CodeTag, LogEventListener, LogEventListenerEvent, Logger};
use crate::src::logging::log_file::{LogFile, LogFileMessageBuilder, LogSeparator, OpShl};
use crate::src::logging::tracing_flags::RUNTIME_STATS;
use crate::src::objects::name;
use crate::src::objects::abstract_code::{AbstractCode, eq};
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{CastTraitsImpl, cast, checked_cast_tagged, try_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{
    CodeKind, code_kind_is_builtin_or_js_function, code_kind_to_marker, code_kind_to_string,
};
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::{
    CastTraitsName, HeapObject, is_accessor_info_heap_object, is_code_heap_object, is_js_function_heap_object,
    is_map_heap_object, is_name, is_name_heap_object, is_script, is_script_heap_object,
    is_shared_function_info_heap_object, is_string, is_string_heap_object, is_wasm_module_object_heap_object,
};
use crate::src::objects::instance_type::{is_bytecode_array, is_code};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::map::Map;
use crate::src::objects::name::Symbol;
use crate::src::objects::object_predicates::{is_number, is_smi_object};
use crate::src::objects::objects::{CastTraitsCode, CastTraitsSharedFunctionInfo, Object};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_inaccessible, is_undefined};
use crate::src::objects::script::{OffsetFlag, Script, ScriptIterator, ScriptPositionInfo, ScriptType};
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfoScriptIterator};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::Union;
use crate::src::profiler::tick_sample::{RecordCEntryFrame, TickSample};
use crate::src::sandbox::hardware_support::hardware_sandboxing_disabled_or_supports_signal_delivery_in_sandbox;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::tracing::tracing_category_observer::TracingCategoryObserver;
use crate::src::utils::memcopy::mem_copy;
use crate::src::utils::ostreams::AsHex;
use crate::src::wasm::wasm_code_manager::{WasmCode, WasmCodeKind};
use crate::src::wasm::wasm_engine::{get_wasm_engine, get_wasm_import_wrapper_cache, get_wasm_stack_entry_wrapper_cache};
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::wasm::wasm_tier::execution_tier_to_string;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::MAX_INT};

macro_rules! log {
    ($isolate:expr, $call:ident($a:expr)) => {
        if crate::src::flags::flags::V8_FLAGS.log.to_value() {
            $isolate.v8_file_logger().$call($a);
        }
    };
    ($isolate:expr, $call:ident($a:expr, $b:expr)) => {
        if crate::src::flags::flags::V8_FLAGS.log.to_value() {
            $isolate.v8_file_logger().$call($a, $b);
        }
    };
    ($isolate:expr, $call:ident($a:expr, $b:expr, $c:expr, $d:expr)) => {
        if crate::src::flags::flags::V8_FLAGS.log.to_value() {
            $isolate.v8_file_logger().$call(
                $a,
                $b,
                $c,
                $d,
                <crate::src::handles::handles::DirectHandle<crate::src::objects::heap_object::HeapObject>>::new(),
            );
        }
    };
    ($isolate:expr, $call:ident()) => {
        if crate::src::flags::flags::V8_FLAGS.log.to_value() {
            $isolate.v8_file_logger().$call();
        }
    };
}
pub(crate) use log;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExistingCodeLogger {
    pub isolate: Ptr<Isolate>,
    pub listener: Ptr<LogEventListener>,
}

impl ExistingCodeLogger {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, listener: Ptr<LogEventListener>) -> Self { Self { isolate, listener } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8FileLogger {
    pub base: LogEventListener,
    pub isolate: Ptr<Isolate>,
    /// The sampler used by the profiler and the sliding state window.
    pub ticker: unique_ptr<Ticker, default_delete<Ticker>>,
    /// When the statistical profile is active, profiler
    /// points to a Profiler, that handles collection
    /// of samples.
    pub profiler: unique_ptr<Profiler, default_delete<Profiler>>,
    pub is_logging: AtomicBool,
    pub log_file: unique_ptr<LogFile, default_delete<LogFile>>,
    pub perf_basic_logger: unique_ptr<PerfBasicLogger, default_delete<PerfBasicLogger>>,
    pub perf_jit_logger: unique_ptr<PerfJitLogger, default_delete<PerfJitLogger>>,
    pub ll_logger: unique_ptr<LowLevelLogger, default_delete<LowLevelLogger>>,
    pub jit_logger: unique_ptr<JitLogger, default_delete<JitLogger>>,
    pub logged_source_code: SetI32AllocatorI32,
    pub next_source_info_id: u32,
    /// Guards against multiple calls to tear_down() that can happen in some tests.
    /// 'true' between set_up() and tear_down().
    pub is_initialized: bool,
    pub existing_code_logger: ExistingCodeLogger,
    pub timer: ElapsedTimer,
}

rt::derives!(V8FileLogger, base: LogEventListener);

impl V8FileLogger {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<V8FileLoggerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn native_context_move_event(&self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn weak_code_clear_event(&self) {}

    #[inline(never)]
    pub unsafe fn call_event_logger_internal(
        isolate: Ptr<Isolate>,
        name: Ptr<i8>,
        se: LogEventStatus,
        expose_to_api: bool,
    ) {
        log!(isolate, timer_event(se, name));
        if isolate.event_logger().is_some() {
            rt::known(isolate.event_logger())(name.raw(), se as i32);
        }
    }

    #[inline(always)]
    pub unsafe fn call_event_logger(isolate: Ptr<Isolate>, name: Ptr<i8>, se: LogEventStatus, expose_to_api: bool) {
        if V8_FLAGS.log_timer_events.to_value() {
            Self::call_event_logger_internal(isolate, name, se, expose_to_api);
        }
    }

    #[inline]
    pub unsafe fn is_listening_to_code_events(&self) -> bool {
        // V8_ENABLE_ETW_STACK_WALKING
        self.is_logging() || !eq_unique_ptr(self.jit_logger, Ptr::null())
    }

    #[inline]
    pub unsafe fn allows_code_compaction(&self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8FileLoggerVtable {
    pub destroy: unsafe fn(*mut V8FileLogger),
    pub delete: unsafe fn(*mut V8FileLogger),
    pub code_create_event: unsafe fn(*mut V8FileLogger, u8, usize, *const i8),
    pub code_create_event_2: unsafe fn(*mut V8FileLogger, u8, usize, usize),
    pub code_create_event_3: unsafe fn(*mut V8FileLogger, u8, usize, usize, usize),
    pub code_create_event_4: unsafe fn(*mut V8FileLogger, u8, usize, usize, usize, i32, i32),
    pub code_create_event_5: unsafe fn(*mut V8FileLogger, u8, *const WasmCode, Vector<i8>, string_view, i32, i32),
    pub callback_event: unsafe fn(*mut V8FileLogger, usize, usize),
    pub getter_callback_event: unsafe fn(*mut V8FileLogger, usize, usize),
    pub setter_callback_event: unsafe fn(*mut V8FileLogger, usize, usize),
    pub regexp_code_create_event: unsafe fn(*mut V8FileLogger, usize, usize, u32),
    pub code_move_event: unsafe fn(*mut V8FileLogger, usize, usize),
    pub bytecode_move_event: unsafe fn(*mut V8FileLogger, usize, usize),
    pub shared_function_info_move_event: unsafe fn(*mut V8FileLogger, usize, usize),
    pub native_context_move_event: unsafe fn(*mut V8FileLogger, usize, usize),
    pub code_moving_gc_event: unsafe fn(*mut V8FileLogger),
    pub code_disable_opt_event: unsafe fn(*mut V8FileLogger, usize, usize),
    pub code_deopt_event: unsafe fn(*mut V8FileLogger, usize, u8, usize, i32),
    pub code_dependency_change_event: unsafe fn(*mut V8FileLogger, usize, usize, *const i8),
    pub weak_code_clear_event: unsafe fn(*mut V8FileLogger),
    pub is_listening_to_code_events: unsafe fn(*mut V8FileLogger) -> bool,
    pub allows_code_compaction: unsafe fn(*mut V8FileLogger) -> bool,
}

pub static V8_FILE_LOGGER_VTABLE: rt::Const<(rt::VTable<V8FileLoggerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: V8FileLoggerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        code_create_event: |p0, p1, p2, p3| unsafe {
            (*p0).code_create_event(CodeTag::from_raw(p1), rt::same_bytes(p2), Ptr::new(p3))
        },
        code_create_event_2: |p0, p1, p2, p3| unsafe {
            (*p0).code_create_event_name(CodeTag::from_raw(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
            (*p0).code_create_event_shared_function_info(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            (*p0).code_create_event_shared_function_info_with_line(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            (*p0).code_create_event_wasm_code(CodeTag::from_raw(p1), Ptr::new(p2), p3, p4, p5, p6)
        },
        callback_event: |p0, p1, p2| unsafe { (*p0).callback_event(rt::same_bytes(p1), p2) },
        getter_callback_event: |p0, p1, p2| unsafe { (*p0).getter_callback_event(rt::same_bytes(p1), p2) },
        setter_callback_event: |p0, p1, p2| unsafe { (*p0).setter_callback_event(rt::same_bytes(p1), p2) },
        regexp_code_create_event: |p0, p1, p2, p3| unsafe {
            (*p0).regexp_code_create_event(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        code_move_event: |p0, p1, p2| unsafe { (*p0).code_move_event(rt::same_bytes(p1), rt::same_bytes(p2)) },
        bytecode_move_event: |p0, p1, p2| unsafe { (*p0).bytecode_move_event(rt::same_bytes(p1), rt::same_bytes(p2)) },
        shared_function_info_move_event: |p0, p1, p2| unsafe { (*p0).shared_function_info_move_event(p1, p2) },
        native_context_move_event: |p0, p1, p2| unsafe { (*p0).native_context_move_event(p1, p2) },
        code_moving_gc_event: |p0| unsafe { (*p0).code_moving_gc_event() },
        code_disable_opt_event: |p0, p1, p2| unsafe {
            (*p0).code_disable_opt_event(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        code_deopt_event: |p0, p1, p2, p3, p4| unsafe {
            (*p0).code_deopt_event(rt::same_bytes(p1), DeoptimizeKind::from_raw(p2), p3, p4)
        },
        code_dependency_change_event: |p0, p1, p2, p3| unsafe {
            (*p0).code_dependency_change_event(rt::same_bytes(p1), rt::same_bytes(p2), Ptr::new(p3))
        },
        weak_code_clear_event: |p0| unsafe { (*p0).weak_code_clear_event() },
        is_listening_to_code_events: |p0| unsafe { (*p0).is_listening_to_code_events() },
        allows_code_compaction: |p0| unsafe { (*p0).allows_code_compaction() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimerEventCompileCode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimerEventCompileCodeBackground {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimerEventCompileFullCode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimerEventCompileIgnition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimerEventDeoptimizeCode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimerEventExecute {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimerEventOptimizeCode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimerEventRecompileConcurrent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimerEventRecompileSynchronous {
    pub _empty: u8,
}

rt::forward!(TimerEventCompileCode as ExposeToApi: expose_to_api() -> bool = Self::expose_to_api);
rt::forward!(TimerEventCompileCode as Name: name() -> Ptr<i8> = Self::name);
rt::forward!(TimerEventCompileCodeBackground as ExposeToApi: expose_to_api() -> bool = Self::expose_to_api);
rt::forward!(TimerEventCompileCodeBackground as Name: name() -> Ptr<i8> = Self::name);
rt::forward!(TimerEventCompileFullCode as ExposeToApi: expose_to_api() -> bool = Self::expose_to_api);
rt::forward!(TimerEventCompileFullCode as Name: name() -> Ptr<i8> = Self::name);
rt::forward!(TimerEventCompileIgnition as ExposeToApi: expose_to_api() -> bool = Self::expose_to_api);
rt::forward!(TimerEventCompileIgnition as Name: name() -> Ptr<i8> = Self::name);
rt::forward!(TimerEventDeoptimizeCode as ExposeToApi: expose_to_api() -> bool = Self::expose_to_api);
rt::forward!(TimerEventDeoptimizeCode as Name: name() -> Ptr<i8> = Self::name);
rt::forward!(TimerEventExecute as ExposeToApi: expose_to_api() -> bool = Self::expose_to_api);
rt::forward!(TimerEventExecute as Name: name() -> Ptr<i8> = Self::name);
rt::forward!(TimerEventOptimizeCode as ExposeToApi: expose_to_api() -> bool = Self::expose_to_api);
rt::forward!(TimerEventOptimizeCode as Name: name() -> Ptr<i8> = Self::name);
rt::forward!(TimerEventRecompileConcurrent as ExposeToApi: expose_to_api() -> bool = Self::expose_to_api);
rt::forward!(TimerEventRecompileConcurrent as Name: name() -> Ptr<i8> = Self::name);
rt::forward!(TimerEventRecompileSynchronous as ExposeToApi: expose_to_api() -> bool = Self::expose_to_api);
rt::forward!(TimerEventRecompileSynchronous as Name: name() -> Ptr<i8> = Self::name);

impl TimerEventCompileCode {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name() -> Ptr<i8> { c"V8.CompileCode".p() }
}

impl TimerEventCompileCodeBackground {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name() -> Ptr<i8> { c"V8.CompileCodeBackground".p() }
}

impl TimerEventCompileFullCode {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name() -> Ptr<i8> { c"V8.CompileFullCode".p() }
}

impl TimerEventCompileIgnition {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name() -> Ptr<i8> { c"V8.CompileIgnition".p() }
}

impl TimerEventDeoptimizeCode {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name() -> Ptr<i8> { c"V8.DeoptimizeCode".p() }
}

impl TimerEventExecute {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name() -> Ptr<i8> { c"V8.Execute".p() }
}

impl TimerEventOptimizeCode {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name() -> Ptr<i8> { c"V8.OptimizeCode".p() }
}

impl TimerEventRecompileConcurrent {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name() -> Ptr<i8> { c"V8.RecompileConcurrent".p() }
}

impl TimerEventRecompileSynchronous {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name() -> Ptr<i8> { c"V8.RecompileSynchronous".p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimerEventScope<TimerEvent> {
    pub isolate: Ptr<Isolate>,
    pub _of: PhantomData<TimerEvent>,
}

impl<TimerEvent: Copy> TimerEventScope<TimerEvent> {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self
    where
        TimerEvent: Name + ExposeToApi,
    {
        let this = Self { isolate, _of: PhantomData };
        this.log_timer_event(LogEventStatus::Start);
        this
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>)
    where
        TimerEvent: Name + ExposeToApi,
    {
        self.m().isolate = isolate;
        self.log_timer_event(LogEventStatus::Start);
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        TimerEvent: Name + ExposeToApi,
    {
        self.log_timer_event(LogEventStatus::End);
    }

    pub unsafe fn log_timer_event(&self, se: LogEventStatus)
    where
        TimerEvent: Name + ExposeToApi,
    {
        V8FileLogger::call_event_logger(
            self.isolate,
            <TimerEvent as Name>::name(),
            se,
            <TimerEvent as ExposeToApi>::expose_to_api(),
        );
    }
}

impl<TimerEvent: Copy> rt::Destroy for TimerEventScope<TimerEvent>
where
    TimerEvent: Name + ExposeToApi,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut TimerEventScope<TimerEvent>) { TimerEventScope::<TimerEvent>::destroy(&*this) }
}

/// Abstract
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventLogger {
    pub base: LogEventListener,
    pub isolate: Ptr<Isolate>,
    pub name_buffer: unique_ptr<CodeEventLoggerNameBuffer, default_delete<CodeEventLoggerNameBuffer>>,
}

rt::derives!(CodeEventLogger, base: LogEventListener);

impl CodeEventLogger {
    #[inline]
    pub unsafe fn callback_event(&self, name: DirectHandle<name::Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn getter_callback_event(&self, name: DirectHandle<name::Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn setter_callback_event(&self, name: DirectHandle<name::Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn shared_function_info_move_event(&self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn native_context_move_event(&self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn code_moving_gc_event(&self) {}

    #[inline]
    pub unsafe fn code_deopt_event(
        &self,
        code: DirectHandle<Code>,
        kind: DeoptimizeKind,
        pc: usize,
        fp_to_sp_delta: i32,
    ) {
    }

    #[inline]
    pub unsafe fn code_dependency_change_event(
        &self,
        code: Tagged<Code>,
        sfi: Tagged<SharedFunctionInfo>,
        reason: Ptr<i8>,
    ) {
    }

    #[inline]
    pub unsafe fn weak_code_clear_event(&self) {}

    #[inline]
    pub unsafe fn is_listening_to_code_events(&self) -> bool { true }

    #[inline(always)]
    pub unsafe fn log_recorded_buffer_abstract_code(
        &self,
        code: Tagged<AbstractCode>,
        maybe_shared: MaybeDirectHandle<SharedFunctionInfo>,
        name: Ptr<i8>,
        length: usize,
    ) {
        ((*self.p().cast::<Ptr<CodeEventLoggerVtable>>()).log_recorded_buffer)(
            self.p().raw(),
            rt::same_bytes(code),
            rt::same_bytes(maybe_shared),
            name.raw(),
            length,
        )
    }

    #[inline(always)]
    pub unsafe fn log_recorded_buffer(&self, code: Ptr<WasmCode>, name: Ptr<i8>, length: usize) {
        ((*self.p().cast::<Ptr<CodeEventLoggerVtable>>()).log_recorded_buffer_2)(
            self.p().raw(),
            code.raw(),
            name.raw(),
            length,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventLoggerVtable {
    pub destroy: unsafe fn(*mut CodeEventLogger),
    pub delete: unsafe fn(*mut CodeEventLogger),
    pub code_create_event: unsafe fn(*mut CodeEventLogger, u8, usize, *const i8),
    pub code_create_event_2: unsafe fn(*mut CodeEventLogger, u8, usize, usize),
    pub code_create_event_3: unsafe fn(*mut CodeEventLogger, u8, usize, usize, usize),
    pub code_create_event_4: unsafe fn(*mut CodeEventLogger, u8, usize, usize, usize, i32, i32),
    pub code_create_event_5: unsafe fn(*mut CodeEventLogger, u8, *const WasmCode, Vector<i8>, string_view, i32, i32),
    pub callback_event: unsafe fn(*mut CodeEventLogger, usize, usize),
    pub getter_callback_event: unsafe fn(*mut CodeEventLogger, usize, usize),
    pub setter_callback_event: unsafe fn(*mut CodeEventLogger, usize, usize),
    pub regexp_code_create_event: unsafe fn(*mut CodeEventLogger, usize, usize, u32),
    pub code_move_event: unsafe fn(*mut CodeEventLogger, usize, usize),
    pub bytecode_move_event: unsafe fn(*mut CodeEventLogger, usize, usize),
    pub shared_function_info_move_event: unsafe fn(*mut CodeEventLogger, usize, usize),
    pub native_context_move_event: unsafe fn(*mut CodeEventLogger, usize, usize),
    pub code_moving_gc_event: unsafe fn(*mut CodeEventLogger),
    pub code_disable_opt_event: unsafe fn(*mut CodeEventLogger, usize, usize),
    pub code_deopt_event: unsafe fn(*mut CodeEventLogger, usize, u8, usize, i32),
    pub code_dependency_change_event: unsafe fn(*mut CodeEventLogger, usize, usize, *const i8),
    pub weak_code_clear_event: unsafe fn(*mut CodeEventLogger),
    pub is_listening_to_code_events: unsafe fn(*mut CodeEventLogger) -> bool,
    pub allows_code_compaction: unsafe fn(*mut CodeEventLogger) -> bool,
    pub log_recorded_buffer: unsafe fn(*mut CodeEventLogger, usize, usize, *const i8, usize),
    pub log_recorded_buffer_2: unsafe fn(*mut CodeEventLogger, *const WasmCode, *const i8, usize),
}

pub static CODE_EVENT_LOGGER_VTABLE: rt::Const<(rt::VTable<CodeEventLoggerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CodeEventLoggerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        code_create_event: |p0, p1, p2, p3| unsafe {
            (*p0).code_create_event(CodeTag::from_raw(p1), rt::same_bytes(p2), Ptr::new(p3))
        },
        code_create_event_2: |p0, p1, p2, p3| unsafe {
            (*p0).code_create_event_name(CodeTag::from_raw(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
            (*p0).code_create_event_shared_function_info(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            (*p0).code_create_event_shared_function_info_with_line(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            (*p0).code_create_event_wasm_code(CodeTag::from_raw(p1), Ptr::new(p2), p3, p4, p5, p6)
        },
        callback_event: |p0, p1, p2| unsafe { (*p0).callback_event(rt::same_bytes(p1), p2) },
        getter_callback_event: |p0, p1, p2| unsafe { (*p0).getter_callback_event(rt::same_bytes(p1), p2) },
        setter_callback_event: |p0, p1, p2| unsafe { (*p0).setter_callback_event(rt::same_bytes(p1), p2) },
        regexp_code_create_event: |p0, p1, p2, p3| unsafe {
            (*p0).regexp_code_create_event(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        code_move_event: |p0, p1, p2| rt::pure_virtual(),
        bytecode_move_event: |p0, p1, p2| rt::pure_virtual(),
        shared_function_info_move_event: |p0, p1, p2| unsafe { (*p0).shared_function_info_move_event(p1, p2) },
        native_context_move_event: |p0, p1, p2| unsafe { (*p0).native_context_move_event(p1, p2) },
        code_moving_gc_event: |p0| unsafe { (*p0).code_moving_gc_event() },
        code_disable_opt_event: |p0, p1, p2| rt::pure_virtual(),
        code_deopt_event: |p0, p1, p2, p3, p4| unsafe {
            (*p0).code_deopt_event(rt::same_bytes(p1), DeoptimizeKind::from_raw(p2), p3, p4)
        },
        code_dependency_change_event: |p0, p1, p2, p3| unsafe {
            (*p0).code_dependency_change_event(rt::same_bytes(p1), rt::same_bytes(p2), Ptr::new(p3))
        },
        weak_code_clear_event: |p0| unsafe { (*p0).weak_code_clear_event() },
        is_listening_to_code_events: |p0| unsafe { (*p0).is_listening_to_code_events() },
        allows_code_compaction: |p0| unsafe { Ptr::new(p0 as *mut LogEventListener).allows_code_compaction() },
        log_recorded_buffer: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        log_recorded_buffer_2: |p0, p1, p2, p3| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEvent {
    pub isolate: Ptr<Isolate>,
    pub code_start_address: usize,
    pub code_size: usize,
    pub function_name: DirectHandle<String>,
    pub script_name: DirectHandle<String>,
    pub script_line: i32,
    pub script_column: i32,
    pub code_type: CodeEventType,
    pub comment: Ptr<i8>,
    pub previous_code_start_address: usize,
}

impl CodeEvent {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            isolate: Ptr::null(),
            code_start_address: 0,
            code_size: 0,
            function_name: DirectHandle::new(),
            script_name: DirectHandle::new(),
            script_line: 0,
            script_column: 0,
            code_type: CodeEventType::UnknownType,
            comment: Ptr::null(),
            previous_code_start_address: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalLogEventListener {
    pub base: LogEventListener,
    pub is_listening: bool,
    pub isolate: Ptr<Isolate>,
    pub code_event_handler: Ptr<CodeEventHandler>,
}

rt::derives!(ExternalLogEventListener, base: LogEventListener);

impl ExternalLogEventListener {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ExternalLogEventListenerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn callback_event(&self, name: DirectHandle<name::Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn getter_callback_event(&self, name: DirectHandle<name::Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn setter_callback_event(&self, name: DirectHandle<name::Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn shared_function_info_move_event(&self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn native_context_move_event(&self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn code_disable_opt_event(
        &self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
    }

    #[inline]
    pub unsafe fn code_moving_gc_event(&self) {}

    #[inline]
    pub unsafe fn code_deopt_event(
        &self,
        code: DirectHandle<Code>,
        kind: DeoptimizeKind,
        pc: usize,
        fp_to_sp_delta: i32,
    ) {
    }

    #[inline]
    pub unsafe fn code_dependency_change_event(
        &self,
        code: Tagged<Code>,
        sfi: Tagged<SharedFunctionInfo>,
        reason: Ptr<i8>,
    ) {
    }

    #[inline]
    pub unsafe fn weak_code_clear_event(&self) {}

    #[inline]
    pub unsafe fn is_listening_to_code_events(&self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalLogEventListenerVtable {
    pub destroy: unsafe fn(*mut ExternalLogEventListener),
    pub delete: unsafe fn(*mut ExternalLogEventListener),
    pub code_create_event: unsafe fn(*mut ExternalLogEventListener, u8, usize, *const i8),
    pub code_create_event_2: unsafe fn(*mut ExternalLogEventListener, u8, usize, usize),
    pub code_create_event_3: unsafe fn(*mut ExternalLogEventListener, u8, usize, usize, usize),
    pub code_create_event_4: unsafe fn(*mut ExternalLogEventListener, u8, usize, usize, usize, i32, i32),
    pub code_create_event_5:
        unsafe fn(*mut ExternalLogEventListener, u8, *const WasmCode, Vector<i8>, string_view, i32, i32),
    pub callback_event: unsafe fn(*mut ExternalLogEventListener, usize, usize),
    pub getter_callback_event: unsafe fn(*mut ExternalLogEventListener, usize, usize),
    pub setter_callback_event: unsafe fn(*mut ExternalLogEventListener, usize, usize),
    pub regexp_code_create_event: unsafe fn(*mut ExternalLogEventListener, usize, usize, u32),
    pub code_move_event: unsafe fn(*mut ExternalLogEventListener, usize, usize),
    pub bytecode_move_event: unsafe fn(*mut ExternalLogEventListener, usize, usize),
    pub shared_function_info_move_event: unsafe fn(*mut ExternalLogEventListener, usize, usize),
    pub native_context_move_event: unsafe fn(*mut ExternalLogEventListener, usize, usize),
    pub code_moving_gc_event: unsafe fn(*mut ExternalLogEventListener),
    pub code_disable_opt_event: unsafe fn(*mut ExternalLogEventListener, usize, usize),
    pub code_deopt_event: unsafe fn(*mut ExternalLogEventListener, usize, u8, usize, i32),
    pub code_dependency_change_event: unsafe fn(*mut ExternalLogEventListener, usize, usize, *const i8),
    pub weak_code_clear_event: unsafe fn(*mut ExternalLogEventListener),
    pub is_listening_to_code_events: unsafe fn(*mut ExternalLogEventListener) -> bool,
    pub allows_code_compaction: unsafe fn(*mut ExternalLogEventListener) -> bool,
}

pub static EXTERNAL_LOG_EVENT_LISTENER_VTABLE: rt::Const<(rt::VTable<ExternalLogEventListenerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ExternalLogEventListenerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            code_create_event: |p0, p1, p2, p3| unsafe {
                (*p0).code_create_event(CodeTag::from_raw(p1), rt::same_bytes(p2), Ptr::new(p3))
            },
            code_create_event_2: |p0, p1, p2, p3| unsafe {
                (*p0).code_create_event_name(CodeTag::from_raw(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
                (*p0).code_create_event_shared_function_info(
                    CodeTag::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                (*p0).code_create_event_shared_function_info_with_line(
                    CodeTag::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    p5,
                    p6,
                )
            },
            code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                (*p0).code_create_event_wasm_code(CodeTag::from_raw(p1), Ptr::new(p2), p3, p4, p5, p6)
            },
            callback_event: |p0, p1, p2| unsafe { (*p0).callback_event(rt::same_bytes(p1), p2) },
            getter_callback_event: |p0, p1, p2| unsafe { (*p0).getter_callback_event(rt::same_bytes(p1), p2) },
            setter_callback_event: |p0, p1, p2| unsafe { (*p0).setter_callback_event(rt::same_bytes(p1), p2) },
            regexp_code_create_event: |p0, p1, p2, p3| unsafe {
                (*p0).regexp_code_create_event(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            code_move_event: |p0, p1, p2| unsafe { (*p0).code_move_event(rt::same_bytes(p1), rt::same_bytes(p2)) },
            bytecode_move_event: |p0, p1, p2| unsafe {
                (*p0).bytecode_move_event(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            shared_function_info_move_event: |p0, p1, p2| unsafe { (*p0).shared_function_info_move_event(p1, p2) },
            native_context_move_event: |p0, p1, p2| unsafe { (*p0).native_context_move_event(p1, p2) },
            code_moving_gc_event: |p0| unsafe { (*p0).code_moving_gc_event() },
            code_disable_opt_event: |p0, p1, p2| unsafe {
                (*p0).code_disable_opt_event(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            code_deopt_event: |p0, p1, p2, p3, p4| unsafe {
                (*p0).code_deopt_event(rt::same_bytes(p1), DeoptimizeKind::from_raw(p2), p3, p4)
            },
            code_dependency_change_event: |p0, p1, p2, p3| unsafe {
                (*p0).code_dependency_change_event(rt::same_bytes(p1), rt::same_bytes(p2), Ptr::new(p3))
            },
            weak_code_clear_event: |p0| unsafe { (*p0).weak_code_clear_event() },
            is_listening_to_code_events: |p0| unsafe { (*p0).is_listening_to_code_events() },
            allows_code_compaction: |p0| unsafe { Ptr::new(p0 as *mut LogEventListener).allows_code_compaction() },
        },
    },));

impl V8FileLogger {
    // Include the non-inl header before the rest of the headers.

    /// Converts tag to a corresponding NATIVE_... if the script is native.
    #[inline(always)]
    pub unsafe fn to_native_by_script(tag: CodeTag, script: Tagged<Script>) -> CodeTag {
        if !matches!(script.type_(), ScriptType::Native) {
            return tag;
        }
        match tag {
            CodeTag::Function => CodeTag::NativeFunction,
            CodeTag::Script => CodeTag::NativeScript,
            _ => tag,
        }
    }
}

pub trait ExposeToApi: Sized {
    unsafe fn expose_to_api() -> bool;
}

pub trait Name: Sized {
    unsafe fn name() -> Ptr<i8>;
}

pub static LOG_EVENTS_NAMES: rt::Global<[Ptr<i8>; 9]> = rt::Global::new([
    Ptr::new(c"code-creation".as_ptr()),
    Ptr::new(c"code-disable-optimization".as_ptr()),
    Ptr::new(c"code-move".as_ptr()),
    Ptr::new(c"code-deopt".as_ptr()),
    Ptr::new(c"code-delete".as_ptr()),
    Ptr::new(c"code-moving-gc".as_ptr()),
    Ptr::new(c"sfi-move".as_ptr()),
    Ptr::new(c"snapshot-code-name".as_ptr()),
    Ptr::new(c"tick".as_ptr()),
]);

pub static CODE_TAG_NAMES: rt::Global<[Ptr<i8>; 11]> = rt::Global::new([
    Ptr::new(c"Builtin".as_ptr()),
    Ptr::new(c"Callback".as_ptr()),
    Ptr::new(c"Eval".as_ptr()),
    Ptr::new(c"JS".as_ptr()),
    Ptr::new(c"Handler".as_ptr()),
    Ptr::new(c"BytecodeHandler".as_ptr()),
    Ptr::new(c"RegExp".as_ptr()),
    Ptr::new(c"Script".as_ptr()),
    Ptr::new(c"Stub".as_ptr()),
    Ptr::new(c"JS".as_ptr()),
    Ptr::new(c"Script".as_ptr()),
]);

pub unsafe fn print_code_tag(os: Ptr<ostream>, tag: CodeTag) -> Ptr<ostream> {
    print_str(os, *CODE_TAG_NAMES.p().cast::<Ptr<i8>>().offset(tag as isize));
    os
}

rt::forward!(Ptr<ostream> as OpShl<CodeTag>: op_shl(os: Self, tag: CodeTag) -> Self = print_code_tag);

pub unsafe fn print_log_event_listener_event(os: Ptr<ostream>, event: LogEventListenerEvent) -> Ptr<ostream> {
    print_str(os, *LOG_EVENTS_NAMES.p().cast::<Ptr<i8>>().offset(event as isize));
    os
}

rt::forward!(Ptr<ostream> as OpShl<LogEventListenerEvent>: op_shl(os: Self, event: LogEventListenerEvent) -> Self = print_log_event_listener_event);

pub unsafe fn get_code_event_type_for_tag(tag: CodeTag) -> CodeEventType {
    match tag {
        // Manually create this switch, since v8::CodeEventType is API expose and
        // cannot be easily modified.
        CodeTag::Length | CodeTag::Builtin => CodeEventType::BuiltinType,
        CodeTag::Callback => CodeEventType::CallbackType,
        CodeTag::Eval => CodeEventType::EvalType,
        CodeTag::NativeFunction | CodeTag::Function => CodeEventType::FunctionType,
        CodeTag::Handler => CodeEventType::HandlerType,
        CodeTag::BytecodeHandler => CodeEventType::BytecodeHandlerType,
        CodeTag::RegExp => CodeEventType::RegExpType,
        CodeTag::NativeScript | CodeTag::Script => CodeEventType::ScriptType,
        CodeTag::Stub => CodeEventType::StubType,
    }
}

pub unsafe fn compute_marker_shared_function_info(
    shared: Tagged<SharedFunctionInfo>,
    code: Tagged<AbstractCode>,
) -> Ptr<i8> {
    let mut kind = code.kind();
    // We record interpreter trampoline builtin copies as having the
    // "interpreted" marker.
    if V8_FLAGS.interpreted_frames_native_stack.to_value()
        && matches!(kind, CodeKind::BUILTIN)
        && code.has_instruction_stream()
        && code.builtin_id() == builtin::InterpreterEntryTrampoline
    {
        kind = CodeKind::INTERPRETED_FUNCTION;
    }
    if shared.all_optimization_disabled() && matches!(kind, CodeKind::INTERPRETED_FUNCTION) {
        return Ptr::new(rt::EMPTY.as_ptr());
    }
    code_kind_to_marker(kind, code.is_context_specialized(), code.osr_offset())
}

pub unsafe fn compute_marker(code: Ptr<WasmCode>) -> Ptr<i8> {
    match code.kind() {
        WasmCodeKind::WasmFunction => {
            if code.is_liftoff() {
                Ptr::new(rt::EMPTY.as_ptr())
            } else {
                c"*".p()
            }
        }
        _ => Ptr::new(rt::EMPTY.as_ptr()),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventLoggerNameBuffer {
    pub utf8_pos: usize,
    pub utf8_buffer: [i8; CodeEventLoggerNameBuffer::UTF8_BUFFER_SIZE],
}

impl CodeEventLoggerNameBuffer {
    #[inline]
    pub unsafe fn construct(&self) { self.reset(); }

    #[inline]
    pub unsafe fn reset(&self) { self.m().utf8_pos = 0; }

    #[inline]
    pub unsafe fn init(&self, tag: CodeTag) {
        self.reset();
        self.append_bytes(*CODE_TAG_NAMES.p().cast::<Ptr<i8>>().offset(tag as isize));
        self.append_byte(b':' as i8);
    }

    #[inline]
    pub unsafe fn append_name(&self, name: Tagged<name::Name>) {
        if is_string_heap_object(name.base) {
            self.append_string(cast::<String, name::Name, _, _>(name));
        } else {
            let symbol = cast::<Symbol, name::Name, _, Tagged<Symbol>>(name);
            self.append_bytes(c"symbol(".p());
            if !is_undefined(symbol.description().base) {
                self.append_bytes(c"\"".p());
                self.append_string(cast::<String, Union<String, Undefined>, _, _>(symbol.description()));
                self.append_bytes(c"\" ".p());
            }
            self.append_bytes(c"hash ".p());
            self.append_hex(symbol.hash());
            self.append_byte(b')' as i8);
        }
    }

    #[inline]
    pub unsafe fn append_string(&self, str_: Tagged<String>) {
        if str_.base.is_null() {
            return;
        }
        let mut length: usize = 0;
        rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, c_str = str_.to_c_string(length.p()));
        self.append_bytes_with_size(c_str.get(), length);
    }

    #[inline]
    pub unsafe fn append_bytes_with_size(&self, bytes: Ptr<i8>, mut size: usize) {
        size = size.min(Self::UTF8_BUFFER_SIZE.wrapping_sub(self.utf8_pos));
        mem_copy(self.utf8_buffer.p().cast::<i8>().add(self.utf8_pos).cast(), bytes.cast(), size);
        self.m().utf8_pos = self.utf8_pos.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn append_bytes(&self, bytes: Ptr<i8>) {
        let len: usize = rt::strlen(bytes);
        rt::dcheck!(MAX_INT as usize >= len);
        self.append_bytes_with_size(bytes, len as i32 as usize);
    }

    #[inline]
    pub unsafe fn append_byte(&self, c: i8) {
        if self.utf8_pos >= Self::UTF8_BUFFER_SIZE {
            return;
        }
        let v = self.utf8_pos;
        self.m().utf8_pos = v.wrapping_add(1);
        *self.utf8_buffer.p().cast::<i8>().add(v).m() = c;
    }

    #[inline]
    pub unsafe fn append_int(&self, n: i32) {
        if self.utf8_pos >= Self::UTF8_BUFFER_SIZE {
            return;
        }
        let space = Self::UTF8_BUFFER_SIZE.wrapping_sub(self.utf8_pos);
        let buffer = Vector::with_data(self.utf8_buffer.p().cast::<i8>().add(self.utf8_pos), space);
        let size = snprintf(span::from_value(buffer), c"%d".p(), rt::va!(n));
        if size > 0 && self.utf8_pos.wrapping_add(size as usize) <= Self::UTF8_BUFFER_SIZE {
            self.m().utf8_pos = self.utf8_pos.wrapping_add(size as usize);
        }
    }

    #[inline]
    pub unsafe fn append_hex(&self, n: u32) {
        if self.utf8_pos >= Self::UTF8_BUFFER_SIZE {
            return;
        }
        let space = Self::UTF8_BUFFER_SIZE.wrapping_sub(self.utf8_pos);
        let buffer = Vector::with_data(self.utf8_buffer.p().cast::<i8>().add(self.utf8_pos), space);
        let size = snprintf(span::from_value(buffer), c"%x".p(), rt::va!(n));
        if size > 0 && self.utf8_pos.wrapping_add(size as usize) <= Self::UTF8_BUFFER_SIZE {
            self.m().utf8_pos = self.utf8_pos.wrapping_add(size as usize);
        }
    }

    #[inline]
    pub unsafe fn get(&self) -> Ptr<i8> { self.utf8_buffer.p().cast() }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.utf8_pos }

    pub const UTF8_BUFFER_SIZE: usize = 4096;
}

impl CodeEventLogger {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        *self.p().cast::<LogEventListener>().m() = LogEventListener::new();
        self.m().vptr = Ptr::new(rt::table!(CODE_EVENT_LOGGER_VTABLE));
        self.m().isolate = isolate;
        self.m().name_buffer = make_unique_name_buffer();
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CODE_EVENT_LOGGER_VTABLE));
        self.name_buffer.destroy_2();
        LogEventListener::destroy(self);
    }

    pub unsafe fn code_create_event(&self, tag: CodeTag, code: DirectHandle<AbstractCode>, comment: Ptr<i8>) {
        rt::dcheck!(self.is_listening_to_code_events());
        self.name_buffer.init(tag);
        self.name_buffer.append_bytes(comment);
        self.log_recorded_buffer_abstract_code(
            code.deref(),
            MaybeDirectHandle::new(),
            self.name_buffer.arrow().get(),
            self.name_buffer.size(),
        );
    }

    pub unsafe fn code_create_event_name(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        name: DirectHandle<name::Name>,
    ) {
        rt::dcheck!(self.is_listening_to_code_events());
        self.name_buffer.init(tag);
        self.name_buffer.append_name(name.deref());
        self.log_recorded_buffer_abstract_code(
            code.deref(),
            MaybeDirectHandle::new(),
            self.name_buffer.arrow().get(),
            self.name_buffer.size(),
        );
    }

    pub unsafe fn code_create_event_shared_function_info(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<name::Name>,
    ) {
        rt::dcheck!(self.is_listening_to_code_events());
        self.name_buffer.init(tag);
        self.name_buffer.append_bytes(compute_marker_shared_function_info(shared.deref(), code.deref()));
        self.name_buffer.append_byte(b' ' as i8);
        self.name_buffer.append_name(script_name.deref());
        self.log_recorded_buffer_abstract_code(
            code.deref(),
            MaybeDirectHandle::from_direct_handle(shared),
            self.name_buffer.arrow().get(),
            self.name_buffer.size(),
        );
    }

    pub unsafe fn code_create_event_shared_function_info_with_line(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<name::Name>,
        line: i32,
        column: i32,
    ) {
        rt::dcheck!(self.is_listening_to_code_events());
        self.name_buffer.init(tag);
        self.name_buffer.append_bytes(compute_marker_shared_function_info(shared.deref(), code.deref()));
        self.name_buffer.append_bytes(rt::scoped(shared.debug_name_c_str()).0.get());
        self.name_buffer.append_byte(b' ' as i8);
        if is_string_heap_object(script_name.deref().base) {
            self.name_buffer.append_string(cast::<String, name::Name, _, _>(script_name.deref()));
        } else {
            self.name_buffer.append_bytes(c"symbol(hash ".p());
            self.name_buffer
                .append_hex(cast::<name::Name, name::Name, _, Tagged<name::Name>>(script_name.deref()).hash());
            self.name_buffer.append_byte(b')' as i8);
        }
        self.name_buffer.append_byte(b':' as i8);
        self.name_buffer.append_int(line);
        self.name_buffer.append_byte(b':' as i8);
        self.name_buffer.append_int(column);
        self.log_recorded_buffer_abstract_code(
            code.deref(),
            MaybeDirectHandle::from_direct_handle(shared),
            self.name_buffer.arrow().get(),
            self.name_buffer.size(),
        );
    }

    pub unsafe fn code_create_event_wasm_code(
        &self,
        tag: CodeTag,
        code: Ptr<WasmCode>,
        name: Vector<i8>,
        source_url: string_view,
        p5: i32,
        p6: i32,
    ) {
        rt::dcheck!(self.is_listening_to_code_events());
        self.name_buffer.init(tag);
        // DCHECK(!name.empty());
        self.name_buffer.append_bytes_with_size(name.begin(), name.length() as usize);
        self.name_buffer.append_byte(b'-' as i8);
        if code.is_anonymous() {
            self.name_buffer.append_bytes(c"<anonymous>".p());
        } else {
            self.name_buffer.append_int(code.index());
        }
        self.name_buffer.append_byte(b'-' as i8);
        self.name_buffer.append_bytes(execution_tier_to_string(code.tier()));
        self.log_recorded_buffer(code, self.name_buffer.arrow().get(), self.name_buffer.size());
    }

    pub unsafe fn regexp_code_create_event(
        &self,
        code: DirectHandle<AbstractCode>,
        escaped_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
    ) {
        rt::dcheck!(self.is_listening_to_code_events());
        // Note we don't call Init due to the required pprof demangling hack for
        // regexp patterns.
        self.name_buffer.arrow().reset();
        // https://github.com/google/pprof/blob/4cf4322d492d108a9d6526d10844e04792982cbb/internal/symbolizer/symbolizer.go#L312.
        self.name_buffer.append_bytes(c"RegExp.<".p());
        self.name_buffer.append_bytes(c" src: '".p());
        self.name_buffer.append_string(escaped_source.deref());
        self.name_buffer.append_bytes(c"' flags: '".p());
        let flags_str = JSRegExp::string_from_flags(self.isolate, JSRegExp::as_js_regexp_flags(flags));
        self.name_buffer.append_string(flags_str.deref());
        self.name_buffer.append_bytes(c"'".p());
        self.log_recorded_buffer_abstract_code(
            code.deref(),
            MaybeDirectHandle::new(),
            self.name_buffer.arrow().get(),
            self.name_buffer.size(),
        );
    }
}

// Linux & Darwin perf tool logging support.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfBasicLogger {
    pub base: CodeEventLogger,
}

rt::derives!(PerfBasicLogger, base: CodeEventLogger);

impl PerfBasicLogger {
    #[inline]
    pub unsafe fn code_move_event(&self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {}

    #[inline]
    pub unsafe fn bytecode_move_event(&self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {}

    #[inline]
    pub unsafe fn code_disable_opt_event(
        &self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfBasicLoggerVtable {
    pub destroy: unsafe fn(*mut PerfBasicLogger),
    pub delete: unsafe fn(*mut PerfBasicLogger),
    pub code_create_event: unsafe fn(*mut PerfBasicLogger, u8, usize, *const i8),
    pub code_create_event_2: unsafe fn(*mut PerfBasicLogger, u8, usize, usize),
    pub code_create_event_3: unsafe fn(*mut PerfBasicLogger, u8, usize, usize, usize),
    pub code_create_event_4: unsafe fn(*mut PerfBasicLogger, u8, usize, usize, usize, i32, i32),
    pub code_create_event_5: unsafe fn(*mut PerfBasicLogger, u8, *const WasmCode, Vector<i8>, string_view, i32, i32),
    pub callback_event: unsafe fn(*mut PerfBasicLogger, usize, usize),
    pub getter_callback_event: unsafe fn(*mut PerfBasicLogger, usize, usize),
    pub setter_callback_event: unsafe fn(*mut PerfBasicLogger, usize, usize),
    pub regexp_code_create_event: unsafe fn(*mut PerfBasicLogger, usize, usize, u32),
    pub code_move_event: unsafe fn(*mut PerfBasicLogger, usize, usize),
    pub bytecode_move_event: unsafe fn(*mut PerfBasicLogger, usize, usize),
    pub shared_function_info_move_event: unsafe fn(*mut PerfBasicLogger, usize, usize),
    pub native_context_move_event: unsafe fn(*mut PerfBasicLogger, usize, usize),
    pub code_moving_gc_event: unsafe fn(*mut PerfBasicLogger),
    pub code_disable_opt_event: unsafe fn(*mut PerfBasicLogger, usize, usize),
    pub code_deopt_event: unsafe fn(*mut PerfBasicLogger, usize, u8, usize, i32),
    pub code_dependency_change_event: unsafe fn(*mut PerfBasicLogger, usize, usize, *const i8),
    pub weak_code_clear_event: unsafe fn(*mut PerfBasicLogger),
    pub is_listening_to_code_events: unsafe fn(*mut PerfBasicLogger) -> bool,
    pub allows_code_compaction: unsafe fn(*mut PerfBasicLogger) -> bool,
    pub log_recorded_buffer: unsafe fn(*mut PerfBasicLogger, usize, usize, *const i8, usize),
    pub log_recorded_buffer_2: unsafe fn(*mut PerfBasicLogger, *const WasmCode, *const i8, usize),
}

pub static PERF_BASIC_LOGGER_VTABLE: rt::Const<(rt::VTable<PerfBasicLoggerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PerfBasicLoggerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        code_create_event: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                Ptr::new(p3),
            )
        },
        code_create_event_2: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event_name(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event_shared_function_info(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event_shared_function_info_with_line(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event_wasm_code(
                CodeTag::from_raw(p1),
                Ptr::new(p2),
                p3,
                p4,
                p5,
                p6,
            )
        },
        callback_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).callback_event(rt::same_bytes(p1), p2)
        },
        getter_callback_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).getter_callback_event(rt::same_bytes(p1), p2)
        },
        setter_callback_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).setter_callback_event(rt::same_bytes(p1), p2)
        },
        regexp_code_create_event: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).regexp_code_create_event(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        code_move_event: |p0, p1, p2| unsafe { (*p0).code_move_event(rt::same_bytes(p1), rt::same_bytes(p2)) },
        bytecode_move_event: |p0, p1, p2| unsafe { (*p0).bytecode_move_event(rt::same_bytes(p1), rt::same_bytes(p2)) },
        shared_function_info_move_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).shared_function_info_move_event(p1, p2)
        },
        native_context_move_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).native_context_move_event(p1, p2)
        },
        code_moving_gc_event: |p0| unsafe { Ptr::new(p0 as *mut CodeEventLogger).code_moving_gc_event() },
        code_disable_opt_event: |p0, p1, p2| unsafe {
            (*p0).code_disable_opt_event(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        code_deopt_event: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_deopt_event(
                rt::same_bytes(p1),
                DeoptimizeKind::from_raw(p2),
                p3,
                p4,
            )
        },
        code_dependency_change_event: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_dependency_change_event(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                Ptr::new(p3),
            )
        },
        weak_code_clear_event: |p0| unsafe { Ptr::new(p0 as *mut CodeEventLogger).weak_code_clear_event() },
        is_listening_to_code_events: |p0| unsafe { Ptr::new(p0 as *mut CodeEventLogger).is_listening_to_code_events() },
        allows_code_compaction: |p0| unsafe { Ptr::new(p0 as *mut LogEventListener).allows_code_compaction() },
        log_recorded_buffer: |p0, p1, p2, p3, p4| unsafe {
            (*p0).log_recorded_buffer_abstract_code(rt::same_bytes(p1), rt::same_bytes(p2), Ptr::new(p3), p4)
        },
        log_recorded_buffer_2: |p0, p1, p2, p3| unsafe { (*p0).log_recorded_buffer(Ptr::new(p1), Ptr::new(p2), p3) },
    },
},));

impl PerfBasicLogger {
    /// Extra space for the "perf-%d.map" filename, including the PID.
    pub const FILENAME_BUFFER_PADDING: i32 = 32;

    pub unsafe fn get_file_mutex() -> Ptr<LazyRecursiveMutex> { FILE_MUTEX.p() }
}

pub static FILE_MUTEX: rt::Global<LazyRecursiveMutex> = rt::Global::zeroed();

/// The following static variables are protected by
/// PerfBasicLogger::get_file_mutex().
pub static REFERENCE_COUNT: rt::Global<usize> = rt::Global::new(0);

pub static PERF_OUTPUT_HANDLE: rt::Global<Ptr<IOFILE>> = rt::Global::new(Ptr::null());

impl PerfBasicLogger {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        CodeEventLogger::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(PERF_BASIC_LOGGER_VTABLE));
        let _guard_file = rt::scoped(RecursiveMutexGuard::new(Self::get_file_mutex().pointer::<16>()));
        let process_id_ = OS::get_current_process_id();
        *REFERENCE_COUNT.p().m() = (*REFERENCE_COUNT.p()).wrapping_add(1);
        // If this is the first logger, open the file.
        if *REFERENCE_COUNT.p() == 1 {
            check_null!(*PERF_OUTPUT_HANDLE.p(), c"(perf_output_handle_) == nullptr");
            rt::check!(
                !V8_FLAGS.perf_basic_prof_path.to_value().is_null(),
                v8_fatal,
                c"(v8_flags.perf_basic_prof_path) != nullptr"
            );
            let base_dir = V8_FLAGS.perf_basic_prof_path.to_value();
            // Open the perf JIT dump file.
            rt::object!(mut perf_dump_name = UniqueArray::<i8>::new_for_overwrite(rt::strlen(base_dir).wrapping_add(Self::FILENAME_BUFFER_PADDING as usize)));
            let size = snprintf(perf_dump_name.as_span(), c"%s/perf-%d.map".p(), rt::va!(base_dir, process_id_));
            check_ne!(size, -1, c"size != -1");
            *PERF_OUTPUT_HANDLE.p().m() = OS::f_open(perf_dump_name.begin(), *LOG_FILE_OPEN_MODE.p());
            if !!(*PERF_OUTPUT_HANDLE.p()).is_null() {
                fatal_no_security_impact(c"perf_output_handle_ != nullptr".p(), rt::va!());
            }
            setvbuf((*PERF_OUTPUT_HANDLE.p()).raw(), ptr::null_mut(), 1, 0);
        }
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PerfBasicLoggerVtable>>()).delete)(self.p().raw()) }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PERF_BASIC_LOGGER_VTABLE));
        {
            let _guard_file = rt::scoped(RecursiveMutexGuard::new(Self::get_file_mutex().pointer::<16>()));
            *REFERENCE_COUNT.p().m() = (*REFERENCE_COUNT.p()).wrapping_sub(1);
            // If this was the last logger, close the file.
            if *REFERENCE_COUNT.p() == 0 {
                check_not_null!(*PERF_OUTPUT_HANDLE.p(), c"(perf_output_handle_) != nullptr");
                fclose(*PERF_OUTPUT_HANDLE.p());
                *PERF_OUTPUT_HANDLE.p().m() = Ptr::null();
            }
        }
        CodeEventLogger::destroy(self);
    }

    pub unsafe fn write_log_recorded_buffer(&self, address: usize, size: usize, name: Ptr<i8>, name_length: usize) {
        // Linux perf expects hex literals without a leading 0x, while some
        // implementations of printf might prepend one when using the %p format
        // for pointers, leading to wrongly formatted JIT symbols maps. On the other
        // hand, Android's simpleperf does expect a leading 0x.
        //
        // Instead, we use V8PRIxPTR format string and cast pointer to uintpr_t,
        // so that we have control over the exact output format.
        let int_name_length = name_length as i32;
        OS::f_print(*PERF_OUTPUT_HANDLE.p(), c"%lx %zx %.*s\n".p(), rt::va!(address, size, int_name_length, name));
    }

    pub unsafe fn log_recorded_buffer_abstract_code(
        &self,
        code: Tagged<AbstractCode>,
        p2: MaybeDirectHandle<SharedFunctionInfo>,
        name: Ptr<i8>,
        length: usize,
    ) {
        if V8_FLAGS.perf_basic_prof_only_functions.to_value() && !code_kind_is_builtin_or_js_function(code.kind()) {
            return;
        }
        self.write_log_recorded_buffer(code.instruction_start(), code.instruction_size() as usize, name, length);
    }

    pub unsafe fn log_recorded_buffer(&self, code: Ptr<WasmCode>, name: Ptr<i8>, length: usize) {
        self.write_log_recorded_buffer(code.instruction_start(), code.instructions().length() as usize, name, length);
    }
}

impl ExternalLogEventListener {
    /// External LogEventListener
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        *self.p().cast::<LogEventListener>().m() = LogEventListener::new();
        self.m().vptr = Ptr::new(rt::table!(EXTERNAL_LOG_EVENT_LISTENER_VTABLE));
        self.m().is_listening = false;
        self.m().isolate = isolate;
        self.m().code_event_handler = Ptr::null();
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(EXTERNAL_LOG_EVENT_LISTENER_VTABLE));
        if self.is_listening {
            self.stop_listening();
        }
        LogEventListener::destroy(self);
    }

    pub unsafe fn log_existing_code(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let logger = ExistingCodeLogger::new(self.isolate, self.p().cast());
        logger.log_builtins();
        logger.log_code_objects();
        logger.log_compiled_functions(true);
    }

    pub unsafe fn start_listening(&self, code_event_handler: Ptr<CodeEventHandler>) {
        if self.is_listening || code_event_handler.is_null() {
            return;
        }
        self.m().code_event_handler = code_event_handler;
        self.m().is_listening = self.isolate.logger().add_listener(self.p().cast());
        if self.is_listening {
            self.log_existing_code();
        }
    }

    pub unsafe fn stop_listening(&self) {
        if !self.is_listening {
            return;
        }
        self.isolate.logger().remove_listener(self.p().cast());
        self.m().is_listening = false;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn code_create_event(&self, tag: CodeTag, code: DirectHandle<AbstractCode>, comment: Ptr<i8>) {
        let mut code_event = CodeEvent::new();
        code_event.code_start_address = code.instruction_start();
        code_event.code_size = code.instruction_size() as usize;
        code_event.function_name =
            <DirectHandle<String>>::from_handle_internalized_string(self.isolate.factory().empty_string());
        code_event.script_name =
            <DirectHandle<String>>::from_handle_internalized_string(self.isolate.factory().empty_string());
        code_event.script_line = 0;
        code_event.script_column = 0;
        code_event.code_type = get_code_event_type_for_tag(tag);
        code_event.comment = comment;
        self.code_event_handler.handle(code_event.p().cast());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn code_create_event_name(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        name: DirectHandle<name::Name>,
    ) {
        let name_string = name::Name::to_function_name(self.isolate, name).to_handle_checked();
        let mut code_event = CodeEvent::new();
        code_event.code_start_address = code.instruction_start();
        code_event.code_size = code.instruction_size() as usize;
        code_event.function_name = name_string;
        code_event.script_name =
            <DirectHandle<String>>::from_handle_internalized_string(self.isolate.factory().empty_string());
        code_event.script_line = 0;
        code_event.script_column = 0;
        code_event.code_type = get_code_event_type_for_tag(tag);
        code_event.comment = Ptr::new(rt::EMPTY.as_ptr());
        self.code_event_handler.handle(code_event.p().cast());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn code_create_event_shared_function_info(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        name: DirectHandle<name::Name>,
    ) {
        let name_string = name::Name::to_function_name(self.isolate, name).to_handle_checked();
        let mut code_event = CodeEvent::new();
        code_event.code_start_address = code.instruction_start();
        code_event.code_size = code.instruction_size() as usize;
        code_event.function_name = name_string;
        code_event.script_name =
            <DirectHandle<String>>::from_handle_internalized_string(self.isolate.factory().empty_string());
        code_event.script_line = 0;
        code_event.script_column = 0;
        code_event.code_type = get_code_event_type_for_tag(tag);
        code_event.comment = Ptr::new(rt::EMPTY.as_ptr());
        self.code_event_handler.handle(code_event.p().cast());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn code_create_event_shared_function_info_with_line(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        source: DirectHandle<name::Name>,
        line: i32,
        column: i32,
    ) {
        let name_string = name::Name::to_function_name(
            self.isolate,
            DirectHandle::from_direct_handle(direct_handle_tagged(shared.name(), self.isolate)),
        )
        .to_handle_checked();
        let source_string = name::Name::to_function_name(self.isolate, source).to_handle_checked();
        let mut code_event = CodeEvent::new();
        code_event.code_start_address = code.instruction_start();
        code_event.code_size = code.instruction_size() as usize;
        code_event.function_name = name_string;
        code_event.script_name = source_string;
        code_event.script_line = line;
        code_event.script_column = column;
        code_event.code_type = get_code_event_type_for_tag(tag);
        code_event.comment = Ptr::new(rt::EMPTY.as_ptr());
        self.code_event_handler.handle(code_event.p().cast());
    }

    pub unsafe fn code_create_event_wasm_code(
        &self,
        tag: CodeTag,
        code: Ptr<WasmCode>,
        name: Vector<i8>,
        source_url: string_view,
        code_offset: i32,
        script_id: i32,
    ) {
        // TODO(mmarchini): handle later
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn regexp_code_create_event(
        &self,
        code: DirectHandle<AbstractCode>,
        escaped_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
    ) {
        let mut code_event = CodeEvent::new();
        code_event.code_start_address = code.instruction_start();
        code_event.code_size = code.instruction_size() as usize;
        code_event.function_name = escaped_source;
        code_event.script_name =
            <DirectHandle<String>>::from_handle_internalized_string(self.isolate.factory().empty_string());
        code_event.script_line = 0;
        code_event.script_column = 0;
        code_event.code_type = get_code_event_type_for_tag(CodeTag::RegExp);
        code_event.comment = Ptr::new(rt::EMPTY.as_ptr());
        self.code_event_handler.handle(code_event.p().cast());
    }
}

pub unsafe fn initialize_code_event(
    isolate: Ptr<Isolate>,
    event: Ptr<CodeEvent>,
    previous_code_start_address: usize,
    code_start_address: usize,
    code_size: i32,
) {
    event.m().previous_code_start_address = previous_code_start_address;
    event.m().code_start_address = code_start_address;
    event.m().code_size = code_size as usize;
    event.m().function_name = <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().empty_string());
    event.m().script_name = <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().empty_string());
    event.m().script_line = 0;
    event.m().script_column = 0;
    event.m().code_type = CodeEventType::RelocationType;
    event.m().comment = Ptr::new(rt::EMPTY.as_ptr());
}

#[cfg(not(feature = "libv8.so"))]
impl ExternalLogEventListener {
    pub unsafe fn code_move_event(&self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {
        let mut code_event = CodeEvent::new();
        initialize_code_event(
            self.isolate,
            code_event.p(),
            from.instruction_start(),
            to.instruction_start(),
            to.code(ACQUIRE_LOAD).instruction_size(),
        );
        self.code_event_handler.handle(code_event.p().cast());
    }

    pub unsafe fn bytecode_move_event(&self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {
        let mut code_event = CodeEvent::new();
        initialize_code_event(
            self.isolate,
            code_event.p(),
            from.get_first_bytecode_address(),
            to.get_first_bytecode_address(),
            to.length(),
        );
        self.code_event_handler.handle(code_event.p().cast());
    }
}

/// Low-level logging support.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LowLevelLogger {
    pub base: CodeEventLogger,
    pub ll_output_handle: Ptr<IOFILE>,
}

rt::derives!(LowLevelLogger, base: CodeEventLogger);

/// Low-level profiling event structures.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCreateStruct {
    pub name_size: i32,
    pub code_address: usize,
    pub code_size: i32,
}

impl CodeCreateStruct {
    pub const TAG: i8 = b'C' as i8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeMoveStruct {
    pub from_address: usize,
    pub to_address: usize,
}

impl CodeMoveStruct {
    pub const TAG: i8 = b'M' as i8;
}

impl LowLevelLogger {
    #[inline]
    pub unsafe fn code_disable_opt_event(
        &self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
    }

    pub const CODE_MOVING_GC_TAG: i8 = b'G' as i8;

    #[inline]
    pub unsafe fn log_write_struct<T: Copy, const N: i8>(&self, s: Ptr<T>) {
        let mut tag = N;
        self.log_write_bytes(tag.p(), size_of::<i8>());
        self.log_write_bytes(s.cast(), size_of::<T>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LowLevelLoggerVtable {
    pub destroy: unsafe fn(*mut LowLevelLogger),
    pub delete: unsafe fn(*mut LowLevelLogger),
    pub code_create_event: unsafe fn(*mut LowLevelLogger, u8, usize, *const i8),
    pub code_create_event_2: unsafe fn(*mut LowLevelLogger, u8, usize, usize),
    pub code_create_event_3: unsafe fn(*mut LowLevelLogger, u8, usize, usize, usize),
    pub code_create_event_4: unsafe fn(*mut LowLevelLogger, u8, usize, usize, usize, i32, i32),
    pub code_create_event_5: unsafe fn(*mut LowLevelLogger, u8, *const WasmCode, Vector<i8>, string_view, i32, i32),
    pub callback_event: unsafe fn(*mut LowLevelLogger, usize, usize),
    pub getter_callback_event: unsafe fn(*mut LowLevelLogger, usize, usize),
    pub setter_callback_event: unsafe fn(*mut LowLevelLogger, usize, usize),
    pub regexp_code_create_event: unsafe fn(*mut LowLevelLogger, usize, usize, u32),
    pub code_move_event: unsafe fn(*mut LowLevelLogger, usize, usize),
    pub bytecode_move_event: unsafe fn(*mut LowLevelLogger, usize, usize),
    pub shared_function_info_move_event: unsafe fn(*mut LowLevelLogger, usize, usize),
    pub native_context_move_event: unsafe fn(*mut LowLevelLogger, usize, usize),
    pub code_moving_gc_event: unsafe fn(*mut LowLevelLogger),
    pub code_disable_opt_event: unsafe fn(*mut LowLevelLogger, usize, usize),
    pub code_deopt_event: unsafe fn(*mut LowLevelLogger, usize, u8, usize, i32),
    pub code_dependency_change_event: unsafe fn(*mut LowLevelLogger, usize, usize, *const i8),
    pub weak_code_clear_event: unsafe fn(*mut LowLevelLogger),
    pub is_listening_to_code_events: unsafe fn(*mut LowLevelLogger) -> bool,
    pub allows_code_compaction: unsafe fn(*mut LowLevelLogger) -> bool,
    pub log_recorded_buffer: unsafe fn(*mut LowLevelLogger, usize, usize, *const i8, usize),
    pub log_recorded_buffer_2: unsafe fn(*mut LowLevelLogger, *const WasmCode, *const i8, usize),
}

pub static LOW_LEVEL_LOGGER_VTABLE: rt::Const<(rt::VTable<LowLevelLoggerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LowLevelLoggerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        code_create_event: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                Ptr::new(p3),
            )
        },
        code_create_event_2: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event_name(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event_shared_function_info(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event_shared_function_info_with_line(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event_wasm_code(
                CodeTag::from_raw(p1),
                Ptr::new(p2),
                p3,
                p4,
                p5,
                p6,
            )
        },
        callback_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).callback_event(rt::same_bytes(p1), p2)
        },
        getter_callback_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).getter_callback_event(rt::same_bytes(p1), p2)
        },
        setter_callback_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).setter_callback_event(rt::same_bytes(p1), p2)
        },
        regexp_code_create_event: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).regexp_code_create_event(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        code_move_event: |p0, p1, p2| unsafe { (*p0).code_move_event(rt::same_bytes(p1), rt::same_bytes(p2)) },
        bytecode_move_event: |p0, p1, p2| unsafe { (*p0).bytecode_move_event(rt::same_bytes(p1), rt::same_bytes(p2)) },
        shared_function_info_move_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).shared_function_info_move_event(p1, p2)
        },
        native_context_move_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).native_context_move_event(p1, p2)
        },
        code_moving_gc_event: |p0| unsafe { (*p0).code_moving_gc_event() },
        code_disable_opt_event: |p0, p1, p2| unsafe {
            (*p0).code_disable_opt_event(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        code_deopt_event: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_deopt_event(
                rt::same_bytes(p1),
                DeoptimizeKind::from_raw(p2),
                p3,
                p4,
            )
        },
        code_dependency_change_event: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_dependency_change_event(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                Ptr::new(p3),
            )
        },
        weak_code_clear_event: |p0| unsafe { Ptr::new(p0 as *mut CodeEventLogger).weak_code_clear_event() },
        is_listening_to_code_events: |p0| unsafe { Ptr::new(p0 as *mut CodeEventLogger).is_listening_to_code_events() },
        allows_code_compaction: |p0| unsafe { Ptr::new(p0 as *mut LogEventListener).allows_code_compaction() },
        log_recorded_buffer: |p0, p1, p2, p3, p4| unsafe {
            (*p0).log_recorded_buffer_abstract_code(rt::same_bytes(p1), rt::same_bytes(p2), Ptr::new(p3), p4)
        },
        log_recorded_buffer_2: |p0, p1, p2, p3| unsafe { (*p0).log_recorded_buffer(Ptr::new(p1), Ptr::new(p2), p3) },
    },
},));

pub static LOG_EXT: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b".ll"));

impl LowLevelLogger {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, name: Ptr<i8>) {
        CodeEventLogger::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(LOW_LEVEL_LOGGER_VTABLE));
        self.m().ll_output_handle = Ptr::null();
        // Open the low-level log file.
        let len: usize = rt::strlen(name);
        rt::object!(mut ll_name = UniqueArray::<i8>::new_for_overwrite(len.wrapping_add(rt::len(LOG_EXT.p()))));
        mem_copy(ll_name.begin().cast(), name.cast(), len);
        mem_copy(ll_name.begin().add(len).cast(), LOG_EXT.p().cast(), rt::len(LOG_EXT.p()));
        self.m().ll_output_handle = OS::f_open(ll_name.begin(), *LOG_FILE_OPEN_MODE.p());
        setvbuf(self.ll_output_handle.raw(), ptr::null_mut(), 1, 0);
        self.log_code_info();
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<LowLevelLoggerVtable>>()).delete)(self.p().raw()) }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(LOW_LEVEL_LOGGER_VTABLE));
        fclose(self.ll_output_handle);
        self.m().ll_output_handle = Ptr::null();
        CodeEventLogger::destroy(self);
    }

    pub unsafe fn log_code_info(&self) {
        self.log_write_bytes(LOG_CODE_INFO_ARCH.p().cast(), rt::len(LOG_CODE_INFO_ARCH.p()));
    }
}

pub static LOG_CODE_INFO_ARCH: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"x64"));

impl LowLevelLogger {
    pub unsafe fn log_recorded_buffer_abstract_code(
        &self,
        code: Tagged<AbstractCode>,
        p2: MaybeDirectHandle<SharedFunctionInfo>,
        name: Ptr<i8>,
        length: usize,
    ) {
        let mut event = rt::room!(CodeCreateStruct);
        event.name_size = length as i32;
        event.code_address = code.instruction_start();
        event.code_size = code.instruction_size();
        self.log_write_struct::<_, { CodeCreateStruct::TAG }>(event.p());
        self.log_write_bytes(name, length);
        self.log_write_bytes(Ptr::new(code.instruction_start() as *mut i8), code.instruction_size() as usize);
    }

    pub unsafe fn log_recorded_buffer(&self, code: Ptr<WasmCode>, name: Ptr<i8>, length: usize) {
        let mut event = rt::room!(CodeCreateStruct);
        event.name_size = length as i32;
        event.code_address = code.instruction_start();
        event.code_size = code.instructions().length();
        self.log_write_struct::<_, { CodeCreateStruct::TAG }>(event.p());
        self.log_write_bytes(name, length);
        self.log_write_bytes(Ptr::new(code.instruction_start() as *mut i8), code.instructions().length() as usize);
    }

    pub unsafe fn code_move_event(&self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {
        let mut event = rt::room!(CodeMoveStruct);
        event.from_address = from.instruction_start();
        event.to_address = to.instruction_start();
        self.log_write_struct::<_, { CodeMoveStruct::TAG }>(event.p());
    }

    pub unsafe fn bytecode_move_event(&self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {
        let mut event = rt::room!(CodeMoveStruct);
        event.from_address = from.get_first_bytecode_address();
        event.to_address = to.get_first_bytecode_address();
        self.log_write_struct::<_, { CodeMoveStruct::TAG }>(event.p());
    }

    pub unsafe fn log_write_bytes(&self, bytes: Ptr<i8>, size: usize) {
        fwrite(bytes.raw() as *const rt::c_void, 1, size, self.ll_output_handle.raw());
        // DCHECK_EQ(size, rv);
    }

    pub unsafe fn code_moving_gc_event(&self) {
        let tag = Self::CODE_MOVING_GC_TAG;
        self.log_write_bytes(tag.p(), size_of::<i8>());
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JitLogger {
    pub base: CodeEventLogger,
    pub code_event_handler: Option<unsafe fn(*const JitCodeEvent)>,
    pub logger_mutex: Mutex,
}

rt::derives!(JitLogger, base: CodeEventLogger);

impl JitLogger {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<JitLoggerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(JIT_LOGGER_VTABLE));
        self.logger_mutex.destroy();
        CodeEventLogger::destroy(self);
    }

    #[inline]
    pub unsafe fn code_disable_opt_event(
        &self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JitLoggerVtable {
    pub destroy: unsafe fn(*mut JitLogger),
    pub delete: unsafe fn(*mut JitLogger),
    pub code_create_event: unsafe fn(*mut JitLogger, u8, usize, *const i8),
    pub code_create_event_2: unsafe fn(*mut JitLogger, u8, usize, usize),
    pub code_create_event_3: unsafe fn(*mut JitLogger, u8, usize, usize, usize),
    pub code_create_event_4: unsafe fn(*mut JitLogger, u8, usize, usize, usize, i32, i32),
    pub code_create_event_5: unsafe fn(*mut JitLogger, u8, *const WasmCode, Vector<i8>, string_view, i32, i32),
    pub callback_event: unsafe fn(*mut JitLogger, usize, usize),
    pub getter_callback_event: unsafe fn(*mut JitLogger, usize, usize),
    pub setter_callback_event: unsafe fn(*mut JitLogger, usize, usize),
    pub regexp_code_create_event: unsafe fn(*mut JitLogger, usize, usize, u32),
    pub code_move_event: unsafe fn(*mut JitLogger, usize, usize),
    pub bytecode_move_event: unsafe fn(*mut JitLogger, usize, usize),
    pub shared_function_info_move_event: unsafe fn(*mut JitLogger, usize, usize),
    pub native_context_move_event: unsafe fn(*mut JitLogger, usize, usize),
    pub code_moving_gc_event: unsafe fn(*mut JitLogger),
    pub code_disable_opt_event: unsafe fn(*mut JitLogger, usize, usize),
    pub code_deopt_event: unsafe fn(*mut JitLogger, usize, u8, usize, i32),
    pub code_dependency_change_event: unsafe fn(*mut JitLogger, usize, usize, *const i8),
    pub weak_code_clear_event: unsafe fn(*mut JitLogger),
    pub is_listening_to_code_events: unsafe fn(*mut JitLogger) -> bool,
    pub allows_code_compaction: unsafe fn(*mut JitLogger) -> bool,
    pub log_recorded_buffer: unsafe fn(*mut JitLogger, usize, usize, *const i8, usize),
    pub log_recorded_buffer_2: unsafe fn(*mut JitLogger, *const WasmCode, *const i8, usize),
}

pub static JIT_LOGGER_VTABLE: rt::Const<(rt::VTable<JitLoggerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JitLoggerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        code_create_event: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                Ptr::new(p3),
            )
        },
        code_create_event_2: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event_name(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event_shared_function_info(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event_shared_function_info_with_line(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event_wasm_code(
                CodeTag::from_raw(p1),
                Ptr::new(p2),
                p3,
                p4,
                p5,
                p6,
            )
        },
        callback_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).callback_event(rt::same_bytes(p1), p2)
        },
        getter_callback_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).getter_callback_event(rt::same_bytes(p1), p2)
        },
        setter_callback_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).setter_callback_event(rt::same_bytes(p1), p2)
        },
        regexp_code_create_event: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).regexp_code_create_event(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        code_move_event: |p0, p1, p2| unsafe { (*p0).code_move_event(rt::same_bytes(p1), rt::same_bytes(p2)) },
        bytecode_move_event: |p0, p1, p2| unsafe { (*p0).bytecode_move_event(rt::same_bytes(p1), rt::same_bytes(p2)) },
        shared_function_info_move_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).shared_function_info_move_event(p1, p2)
        },
        native_context_move_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).native_context_move_event(p1, p2)
        },
        code_moving_gc_event: |p0| unsafe { Ptr::new(p0 as *mut CodeEventLogger).code_moving_gc_event() },
        code_disable_opt_event: |p0, p1, p2| unsafe {
            (*p0).code_disable_opt_event(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        code_deopt_event: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_deopt_event(
                rt::same_bytes(p1),
                DeoptimizeKind::from_raw(p2),
                p3,
                p4,
            )
        },
        code_dependency_change_event: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_dependency_change_event(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                Ptr::new(p3),
            )
        },
        weak_code_clear_event: |p0| unsafe { Ptr::new(p0 as *mut CodeEventLogger).weak_code_clear_event() },
        is_listening_to_code_events: |p0| unsafe { Ptr::new(p0 as *mut CodeEventLogger).is_listening_to_code_events() },
        allows_code_compaction: |p0| unsafe { Ptr::new(p0 as *mut LogEventListener).allows_code_compaction() },
        log_recorded_buffer: |p0, p1, p2, p3, p4| unsafe {
            (*p0).log_recorded_buffer_abstract_code(rt::same_bytes(p1), rt::same_bytes(p2), Ptr::new(p3), p4)
        },
        log_recorded_buffer_2: |p0, p1, p2, p3| unsafe { (*p0).log_recorded_buffer(Ptr::new(p1), Ptr::new(p2), p3) },
    },
},));

impl JitLogger {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, code_event_handler: Option<unsafe fn(*const JitCodeEvent)>) {
        CodeEventLogger::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(JIT_LOGGER_VTABLE));
        self.m().code_event_handler = code_event_handler;
        self.logger_mutex.construct();
        rt::dcheck!(code_event_handler.is_some());
    }

    pub unsafe fn log_recorded_buffer_abstract_code(
        &self,
        code: Tagged<AbstractCode>,
        maybe_shared: MaybeDirectHandle<SharedFunctionInfo>,
        name: Ptr<i8>,
        length: usize,
    ) {
        let mut event = JitCodeEvent::new();
        event.type_ = JitCodeEventEventType::CODE_ADDED;
        event.code_start = Ptr::new(code.instruction_start() as *mut rt::c_void);
        event.code_type = if is_code_heap_object(code.base) {
            JitCodeEventCodeType::JIT_CODE
        } else {
            JitCodeEventCodeType::BYTE_CODE
        };
        event.code_len = code.instruction_size() as usize;
        let mut shared = <DirectHandle<SharedFunctionInfo>>::new();
        if maybe_shared.to_handle(shared.p()) && is_script_heap_object(shared.script()) {
            event.script =
                to_api_handle::<UnboundScript>(DirectHandle::from_direct_handle_shared_function_info(shared));
        } else {
            event.script = Local::<UnboundScript>::new();
        }
        event.name().m().str_ = name;
        event.name().m().len = length;
        event.isolate = self.isolate.cast();
        rt::known(self.code_event_handler)(event.p().raw());
    }

    pub unsafe fn log_recorded_buffer(&self, code: Ptr<WasmCode>, name: Ptr<i8>, length: usize) {
        let mut event = JitCodeEvent::new();
        event.type_ = JitCodeEventEventType::CODE_ADDED;
        event.code_type = JitCodeEventCodeType::WASM_CODE;
        event.code_start = code.instructions().begin().cast();
        event.code_len = code.instructions().length() as usize;
        event.name().m().str_ = name;
        event.name().m().len = length;
        event.isolate = self.isolate.cast();
        if !code.is_anonymous() {
            // Skip for WasmCode::Kind::WasmToJsWrapper.
            let source_map = code.native_module().get_wasm_source_map();
            let code_ref = code.native_module().module().functions.index(code.index() as usize).code;
            let code_offset = code_ref.offset();
            let code_end_offset = code_ref.end_offset();
            rt::scoped!(vector<line_info_t, allocator<line_info_t>>, mapping_info = vector::<line_info_t, allocator<line_info_t>>::new());
            rt::scoped!(string, filename = string::new());
            rt::scoped!(unique_ptr<wasm_source_info_t, default_delete<wasm_source_info_t>>, wasm_source_info = unique_ptr::<wasm_source_info_t, default_delete<wasm_source_info_t>>::new());
            if !source_map.is_null()
                && source_map.is_valid()
                && source_map.has_source(code_offset as usize, code_end_offset as usize)
            {
                let mut last_line_number: usize = 0;
                {
                    rt::local!(
                        iterator = SourcePositionTableIterator::construct_with_bytes(
                            code.source_positions(),
                            IterationFilter::JavaScriptOnly,
                            FunctionEntryFilter::SkipFunctionEntry
                        )
                    );
                    while !iterator.done() {
                        'next: {
                            let offset = (iterator.source_position().script_offset() as u32).wrapping_add(code_offset);
                            if !source_map.has_valid_entry(code_offset as usize, offset as usize) {
                                break 'next;
                            }
                            if filename.empty() {
                                rt::object!(string, t = source_map.get_filename(offset as usize));
                                filename.assign_move(t);
                            }
                            mapping_info.push_back(Ptr::to(&mut line_info_t {
                                offset: iterator.code_offset() as usize,
                                pos: last_line_number,
                                position_type: JitCodeEventPositionType::POSITION,
                            }));
                            last_line_number = source_map.get_source_line(offset as usize).wrapping_add(1);
                        }
                        iterator.advance();
                    }
                }
                wasm_source_info.assign_move_unique_ptr_move(Ptr::to(
                    &mut rt::scoped(make_unique::<
                        wasm_source_info_t,
                        unique_ptr<wasm_source_info_t, default_delete<wasm_source_info_t>>,
                    >(rt::zeroed!(wasm_source_info_t)))
                    .0,
                ));
                wasm_source_info.m().filename = filename.c_str();
                wasm_source_info.m().filename_size = filename.size();
                wasm_source_info.m().line_number_table_size = mapping_info.size();
                wasm_source_info.m().line_number_table = mapping_info.data_mut();
                event.wasm_source_info = wasm_source_info.get();
            }
        }
        rt::known(self.code_event_handler)(event.p().raw());
    }

    pub unsafe fn code_move_event(&self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {
        let _guard = rt::scoped(MutexGuard::new(self.logger_mutex.p()));
        let mut code = <Tagged<Code>>::new();
        if !from.try_get_code_unchecked(code.p(), ACQUIRE_LOAD) {
            // Not yet fully initialized and no code_create_event has been emitted yet.
            return;
        }
        let mut event = JitCodeEvent::new();
        event.type_ = JitCodeEventEventType::CODE_MOVED;
        event.code_type = JitCodeEventCodeType::JIT_CODE;
        event.code_start = Ptr::new(from.instruction_start() as *mut rt::c_void);
        event.code_len = code.instruction_size() as usize;
        *event.new_code_start().m() = Ptr::new(to.instruction_start() as *mut rt::c_void);
        event.isolate = self.isolate.cast();
        rt::known(self.code_event_handler)(event.p().raw());
    }

    pub unsafe fn bytecode_move_event(&self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {
        let _guard = rt::scoped(MutexGuard::new(self.logger_mutex.p()));
        let mut event = JitCodeEvent::new();
        event.type_ = JitCodeEventEventType::CODE_MOVED;
        event.code_type = JitCodeEventCodeType::BYTE_CODE;
        event.code_start = Ptr::new(from.get_first_bytecode_address() as *mut rt::c_void);
        event.code_len = from.length() as usize;
        *event.new_code_start().m() = Ptr::new(to.get_first_bytecode_address() as *mut rt::c_void);
        event.isolate = self.isolate.cast();
        rt::known(self.code_event_handler)(event.p().raw());
    }

    pub unsafe fn add_code_line_pos_info_event(
        &self,
        jit_handler_data: Ptr<rt::c_void>,
        pc_offset: i32,
        position: i32,
        position_type: JitCodeEventPositionType,
        code_type: JitCodeEventCodeType,
    ) {
        let mut event = JitCodeEvent::new();
        event.type_ = JitCodeEventEventType::CODE_ADD_LINE_POS_INFO;
        event.code_type = code_type;
        event.user_data = jit_handler_data;
        event.line_info.offset = pc_offset as usize;
        event.line_info.pos = position as usize;
        event.line_info.position_type = position_type;
        event.isolate = self.isolate.cast();
        rt::known(self.code_event_handler)(event.p().raw());
    }

    pub unsafe fn start_code_pos_info_event(&self, code_type: JitCodeEventCodeType) -> Ptr<rt::c_void> {
        let mut event = JitCodeEvent::new();
        event.type_ = JitCodeEventEventType::CODE_START_LINE_INFO_RECORDING;
        event.code_type = code_type;
        event.isolate = self.isolate.cast();
        rt::known(self.code_event_handler)(event.p().raw());
        event.user_data
    }

    pub unsafe fn end_code_pos_info_event(
        &self,
        start_address: usize,
        jit_handler_data: Ptr<rt::c_void>,
        code_type: JitCodeEventCodeType,
    ) {
        let mut event = JitCodeEvent::new();
        event.type_ = JitCodeEventEventType::CODE_END_LINE_INFO_RECORDING;
        event.code_type = code_type;
        event.code_start = Ptr::new(start_address as *mut rt::c_void);
        event.user_data = jit_handler_data;
        event.isolate = self.isolate.cast();
        rt::known(self.code_event_handler)(event.p().raw());
    }
}

/// TODO(lpy): Keeping sampling thread inside V8 is a workaround currently,
/// the reason is to reduce code duplication during migration to sampler library,
/// sampling thread, as well as the sampler, will be moved to D8 eventually.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingThread {
    pub base: Thread,
    pub sampler: Ptr<Sampler>,
    pub interval_microseconds: i32,
}

rt::derives!(SamplingThread, base: Thread);

impl SamplingThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SamplingThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    pub const SAMPLING_THREAD_STACK_SIZE: i32 = 64 * KB;

    #[inline]
    pub unsafe fn construct(&self, sampler: Ptr<Sampler>, interval_microseconds: i32) {
        Thread::construct(
            self,
            Ptr::to(&mut ThreadOptions::with_name(c"SamplingThread".p(), Self::SAMPLING_THREAD_STACK_SIZE)),
        );
        self.m().vptr = Ptr::new(rt::table!(SAMPLING_THREAD_VTABLE));
        self.m().sampler = sampler;
        self.m().interval_microseconds = interval_microseconds;
    }

    #[inline]
    pub unsafe fn run(&self) {
        while self.sampler.is_active() {
            self.sampler.do_sample();
            OS::sleep(TimeDelta::from_microseconds(self.interval_microseconds as isize));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingThreadVtable {
    pub destroy: unsafe fn(*mut SamplingThread),
    pub delete: unsafe fn(*mut SamplingThread),
    pub run: unsafe fn(*mut SamplingThread),
    pub notify_started_and_dispatch: unsafe fn(*mut SamplingThread),
    pub dispatch: unsafe fn(*mut SamplingThread),
}

pub static SAMPLING_THREAD_VTABLE: rt::Const<(rt::VTable<SamplingThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SamplingThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
    },
},));

/// The Profiler samples pc and sp values for the main thread.
/// Each sample is appended to a circular buffer.
/// An independent thread removes data and writes it to the log.
/// This design minimizes the time spent in the sampler.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Profiler {
    pub base: Thread,
    pub isolate: Ptr<Isolate>,
    /// Buffer storage.
    pub buffer: [TickSample; Profiler::BUFFER_SIZE as usize],
    /// Index to the buffer head.
    pub head: i32,
    /// Index to the buffer tail.
    pub tail: i32,
    /// Tell whether a buffer overflow has occurred.
    pub overflow: i32,
    /// Semaphore used for buffer synchronization.
    pub buffer_semaphore: Semaphore,
    /// Tells whether worker thread should continue running.
    pub running: i32,
}

rt::derives!(Profiler, base: Thread);

impl Profiler {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ProfilerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PROFILER_VTABLE));
        self.buffer_semaphore.destroy();
        Thread::destroy(self);
    }

    /// Inserts collected profiling data into buffer.
    #[inline]
    pub unsafe fn insert(&self, sample: Ptr<TickSample>) {
        if self.succ(self.head) == acquire_load_i32(self.tail.p().raw()) {
            relaxed_store_i32(self.overflow.p().raw(), true as i32);
        } else {
            *self.buffer.p().cast::<TickSample>().offset(self.head as isize).m() = *sample;
            self.m().head = self.succ(self.head);
            self.buffer_semaphore.signal(); // Tell we have an element.
        }
    }

    /// Waits for a signal and removes profiling data.
    #[inline]
    pub unsafe fn remove(&self, sample: Ptr<TickSample>) -> bool {
        self.buffer_semaphore.wait(); // Wait for an element.
        *sample.m() = *self.buffer.p().cast::<TickSample>().offset(relaxed_load_i32(self.tail.p().raw()) as isize);
        let result = relaxed_load_i32(self.overflow.p().raw()) != 0;
        release_store_i32(self.tail.p().raw(), self.succ(relaxed_load_i32(self.tail.p().raw())));
        relaxed_store_i32(self.overflow.p().raw(), false as i32);
        result
    }

    /// Returns the next index in the cyclic buffer.
    #[inline]
    pub unsafe fn succ(&self, index: i32) -> i32 { index.wrapping_add(1) % Self::BUFFER_SIZE }

    /// Cyclic buffer for communicating profiling samples
    /// between the signal handler and the worker thread.
    pub const BUFFER_SIZE: i32 = 128;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerVtable {
    pub destroy: unsafe fn(*mut Profiler),
    pub delete: unsafe fn(*mut Profiler),
    pub run: unsafe fn(*mut Profiler),
    pub notify_started_and_dispatch: unsafe fn(*mut Profiler),
    pub dispatch: unsafe fn(*mut Profiler),
}

pub static PROFILER_VTABLE: rt::Const<(rt::VTable<ProfilerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ProfilerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
    },
},));

///
/// Ticker used to provide ticks to the profiler and the sliding state
/// window.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ticker {
    pub base: Sampler,
    pub profiler: Ptr<Profiler>,
    pub sampling_thread: unique_ptr<SamplingThread, default_delete<SamplingThread>>,
    pub per_thread_data: Ptr<PerIsolateThreadData>,
}

rt::derives!(Ticker, base: Sampler);

impl Ticker {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, interval_microseconds: i32) {
        Sampler::construct(self, isolate.cast());
        self.m().vptr = Ptr::new(rt::table!(TICKER_VTABLE));
        self.m().profiler = Ptr::null();
        self.m().sampling_thread = make_unique_sampling_thread(self.p().cast(), interval_microseconds);
        self.m().per_thread_data = isolate.find_per_thread_data_for_this_thread();
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TickerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TICKER_VTABLE));
        if self.is_active() {
            self.stop();
        }
        self.sampling_thread.destroy::<(), (), (), ()>();
        Sampler::destroy(self);
    }

    #[inline]
    pub unsafe fn start(&self) {
        // Check whether the sampler can be used. If this fails on test bots, the
        // corresponding test probably needs to be disabled in the sandbox +
        // hardware support configuration until crbug.com/429173713 is resolved.
        check!(
            hardware_sandboxing_disabled_or_supports_signal_delivery_in_sandbox(),
            c"HardwareSandboxingDisabledOrSupportsSignalDeliveryInSandbox()"
        );
        Sampler::start(self);
    }

    #[inline]
    pub unsafe fn set_profiler(&self, profiler: Ptr<Profiler>) {
        rt::dcheck!(self.profiler.is_null());
        self.m().profiler = profiler;
        if !self.is_active() {
            self.start();
        }
        self.sampling_thread.start_synchronously();
    }

    #[inline]
    pub unsafe fn clear_profiler(&self) {
        self.m().profiler = Ptr::null();
        if self.is_active() {
            self.stop();
        }
        self.sampling_thread.join();
    }

    #[inline]
    pub unsafe fn sample_stack(&self, state: Ptr<RegisterState>) {
        if self.profiler.is_null() {
            return;
        }
        let isolate = self.isolate().cast::<Isolate>();
        if isolate.was_locker_ever_used()
            && (!isolate.thread_manager().is_locked_by_thread(self.per_thread_data.thread_id())
                || !self.per_thread_data.thread_state().is_null())
        {
            return;
        }
        if matches!(isolate.current_vm_state(), StateTag::LOGGING) {
            return;
        }
        if !V8_FLAGS.prof_include_idle.to_value() && is_idle(isolate.current_vm_state()) {
            return;
        }
        rt::local!(sample = TickSample::construct());
        sample.init(
            isolate,
            state,
            RecordCEntryFrame::IncludeCEntryFrame,
            true,
            true,
            TimeDelta::new(),
            optional_2::from_nullopt_t(NULLOPT),
            Ptr::null(),
        );
        self.profiler.insert(sample);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TickerVtable {
    pub destroy: unsafe fn(*mut Ticker),
    pub delete: unsafe fn(*mut Ticker),
    pub sample_stack: unsafe fn(*mut Ticker, *const RegisterState),
}

pub static TICKER_VTABLE: rt::Const<(rt::VTable<TickerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TickerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        sample_stack: |p0, p1| unsafe { (*p0).sample_stack(Ptr::new(p1)) },
    },
},));

impl Profiler {
    ///
    /// Profiler implementation when invoking with --prof.
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"v8:Profiler".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(PROFILER_VTABLE));
        self.m().isolate = isolate;
        rt::construct_array(self.buffer.p().cast::<TickSample>(), rt::len(self.buffer.p()), |e_1| e_1.construct());
        self.m().head = 0;
        self.buffer_semaphore.construct(0);
        relaxed_store_i32(self.tail.p().raw(), 0);
        relaxed_store_i32(self.overflow.p().raw(), false as i32);
        relaxed_store_i32(self.running.p().raw(), 0);
    }

    pub unsafe fn engage(&self) {
        rt::object!(vector<SharedLibraryAddress, allocator<SharedLibraryAddress>>, addresses = OS::get_shared_library_addresses());
        for address in rt::each(addresses.begin_mut().__i, addresses.end_mut().__i) {
            if V8_FLAGS.log.to_value() {
                self.isolate.v8_file_logger().shared_library_event(
                    address.library_path.p(),
                    address.start,
                    address.end,
                    address.aslr_slide,
                );
            }
        }
        log!(self.isolate, shared_library_end());
        // Start thread processing the profiler buffer.
        relaxed_store_i32(self.running.p().raw(), 1);
        check!(self.start(), c"Start()");
        // Register to get ticks.
        let logger = self.isolate.v8_file_logger();
        logger.ticker.set_profiler(self.p());
        log!(self.isolate, profiler_begin_event());
    }

    pub unsafe fn disengage(&self) {
        // Stop receiving ticks.
        self.isolate.v8_file_logger().ticker.clear_profiler();
        // Terminate the worker thread by setting running to false,
        // inserting a fake element in the queue and then wait for
        // the thread to terminate.
        relaxed_store_i32(self.running.p().raw(), 0);
        rt::local!(sample = TickSample::construct());
        self.insert(sample);
        self.join();
        log!(self.isolate, unchecked_string_event(c"profiler".p(), c"end".p()));
    }

    pub unsafe fn run(&self) {
        rt::local!(sample = TickSample::construct());
        let mut overflow = self.remove(sample);
        while relaxed_load_i32(self.running.p().raw()) != 0 {
            log!(self.isolate, tick_event(sample, overflow));
            overflow = self.remove(sample);
        }
    }
}

impl V8FileLogger {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        *self.p().cast::<LogEventListener>().m() = LogEventListener::new();
        self.m().vptr = Ptr::new(rt::table!(V8_FILE_LOGGER_VTABLE));
        self.m().isolate = isolate;
        self.m().ticker = unique_ptr::<Ticker, default_delete<Ticker>>::new();
        self.m().profiler = unique_ptr::<Profiler, default_delete<Profiler>>::new();
        self.m().is_logging = AtomicBool::from_value(false);
        self.m().log_file = unique_ptr::<LogFile, default_delete<LogFile>>::new();
        self.m().perf_basic_logger = unique_ptr::<PerfBasicLogger, default_delete<PerfBasicLogger>>::new();
        self.m().perf_jit_logger = unique_ptr::<PerfJitLogger, default_delete<PerfJitLogger>>::new();
        self.m().ll_logger = unique_ptr::<LowLevelLogger, default_delete<LowLevelLogger>>::new();
        self.m().jit_logger = unique_ptr::<JitLogger, default_delete<JitLogger>>::new();
        self.logged_source_code.construct();
        self.m().next_source_info_id = 0;
        self.m().is_initialized = false;
        self.m().existing_code_logger = ExistingCodeLogger::new(isolate, Ptr::null());
        self.m().timer = ElapsedTimer::new();
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(V8_FILE_LOGGER_VTABLE));
        self.logged_source_code.destroy_2();
        self.jit_logger.destroy::<(), (), (), ()>();
        self.ll_logger.destroy::<(), (), (), ()>();
        self.perf_jit_logger.destroy::<(), (), (), ()>();
        self.perf_basic_logger.destroy::<(), (), (), ()>();
        self.log_file.destroy::<(), (), (), ()>();
        self.profiler.destroy::<(), (), (), ()>();
        self.ticker.destroy::<(), (), (), ()>();
        LogEventListener::destroy(self);
    }
}

pub static V8_FILE_LOGGER_NEXT: rt::Const<LogSeparator> = rt::Const::new(LogSeparator::Separator);

impl V8FileLogger {
    pub unsafe fn time(&self) -> isize {
        if FlagValues::VERIFY_PREDICTABLE.to_value() {
            return rt::f64_to_isize(self.isolate.heap_mut().monotonically_increasing_time_in_ms() * 1e03);
        }
        self.timer.elapsed().in_microseconds()
    }
}

/// These logger can be called concurrently, so only update the VMState if
/// the call is from the main thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VMStateIfMainThread {
    pub vm_state: optional<VMState<{ StateTag::LOGGING as u16 }>, OptionalMoveBaseVMStateLOGGING>,
}

impl VMStateIfMainThread {
    #[inline]
    pub unsafe fn destroy(&self) { self.vm_state.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, mut isolate: Ptr<Isolate>) {
        self.m().vm_state = optional::<VMState<{ StateTag::LOGGING as u16 }>, OptionalMoveBaseVMStateLOGGING>::new();
        if ThreadId::current().eq(isolate.thread_id()) {
            self.vm_state.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
        }
    }
}

impl rt::Destroy for VMStateIfMainThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VMStateIfMainThread) { VMStateIfMainThread::destroy(&*this) }
}

impl V8FileLogger {
    /// Emits the profiler's first message.
    pub unsafe fn profiler_begin_event(&self) {
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_str(c"profiler".p())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_str(c"begin".p())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_i32(V8_FLAGS.prof_sampling_interval);
        msg.write_to_log_file();
    }

    pub unsafe fn string_event(&self, name: Ptr<i8>, value: Ptr<i8>) {
        if V8_FLAGS.log.to_value() {
            self.unchecked_string_event(name, value);
        }
    }

    /// Logs a string_event regardless of whether v8_flags.log is true.
    pub unsafe fn unchecked_string_event(&self, name: Ptr<i8>, value: Ptr<i8>) {
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_str(name).shl_log_separator(*V8_FILE_LOGGER_NEXT.p()).shl_str(value);
        msg.write_to_log_file();
    }

    /// Emits an event with an int value -> (name, value).
    pub unsafe fn int_ptr_t_event(&self, name: Ptr<i8>, value: isize) {
        if !V8_FLAGS.log.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_str(name).shl_log_separator(*V8_FILE_LOGGER_NEXT.p());
        msg.append_format_string(c"%ld".p(), rt::va!(value));
        msg.write_to_log_file();
    }

    pub unsafe fn shared_library_event(&self, library_path: Ptr<string>, start: usize, end: usize, aslr_slide: isize) {
        if !V8_FLAGS.prof_cpp.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_str(c"shared-library".p())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_str(library_path.c_str())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_void(Ptr::new(start as *mut rt::c_void))
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_void(Ptr::new(end as *mut rt::c_void))
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(aslr_slide);
        msg.write_to_log_file();
    }

    pub unsafe fn shared_library_end(&self) {
        if !V8_FLAGS.prof_cpp.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_str(c"shared-library-end".p());
        msg.write_to_log_file();
    }

    pub unsafe fn current_time_event(&self) {
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        // DCHECK(v8_flags.log_timer_events);
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_str(c"current-time".p()).shl_log_separator(*V8_FILE_LOGGER_NEXT.p()).shl(self.time());
        msg.write_to_log_file();
    }

    pub unsafe fn timer_event(&self, se: LogEventStatus, name: Ptr<i8>) {
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        // DCHECK(v8_flags.log_timer_events);
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        match se {
            LogEventStatus::Start => {
                msg.shl_str(c"timer-event-start".p());
            }
            LogEventStatus::End => {
                msg.shl_str(c"timer-event-end".p());
            }
            LogEventStatus::Log => {
                msg.shl_str(c"timer-event".p());
            }
        }
        msg.shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_str(name)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(self.time());
        msg.write_to_log_file();
    }

    pub unsafe fn is_logging(&self) -> bool {
        // Disable logging while the CPU profiler is running.
        if self.isolate.is_profiling() {
            return false;
        }
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.is_logging, MEMORY_ORDER_RELAXED)
    }

    /// Emits memory management events for C allocated structures.
    pub unsafe fn new_event(&self, name: Ptr<i8>, object: Ptr<rt::c_void>, size: usize) {
        if !V8_FLAGS.log.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_str(c"new".p())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_str(name)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_void(object)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(size as u32);
        msg.write_to_log_file();
    }

    pub unsafe fn delete_event(&self, name: Ptr<i8>, object: Ptr<rt::c_void>) {
        if !V8_FLAGS.log.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_str(c"delete".p())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_str(name)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_void(object);
        msg.write_to_log_file();
    }
}

pub unsafe fn append_code_create_header_message_builder(
    msg: Ptr<LogFileMessageBuilder>,
    tag: CodeTag,
    kind: CodeKind,
    address: Ptr<u8>,
    size: i32,
    time: usize,
) {
    msg.shl_2(LogEventListenerEvent::CodeCreation)
        .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
        .shl_2(tag)
        .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
        .shl(kind as i32)
        .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
        .shl(time)
        .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
        .shl_void(address.cast())
        .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
        .shl(size)
        .shl_log_separator(*V8_FILE_LOGGER_NEXT.p());
}

pub unsafe fn append_code_create_header(
    isolate: Ptr<Isolate>,
    msg: Ptr<LogFileMessageBuilder>,
    tag: CodeTag,
    code: Tagged<AbstractCode>,
    time: usize,
) {
    append_code_create_header_message_builder(
        msg,
        tag,
        code.kind(),
        Ptr::new(code.instruction_start() as *mut u8),
        code.instruction_size(),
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

    pub unsafe fn log_source_code_information(
        &self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
        let script_object = TaggedObject::from_tagged_impl(shared.script().base);
        if !is_script(script_object) {
            return;
        }
        let script = cast::<Script, Object, _, Tagged<Script>>(script_object);
        self.ensure_log_script_source(script);
        if !V8_FLAGS.log_source_position.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_str(c"code-source-info".p())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_void(Ptr::new(code.instruction_start() as *mut rt::c_void))
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(script.id())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(shared.start_position())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(shared.end_position())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p());
        let mut has_inlined = false;
        let is_baseline = matches!(code.kind(), CodeKind::BASELINE);
        rt::scoped!(OptionalBytecodeOffsetIterator, baseline_iterator = OptionalBytecodeOffsetIterator::new());
        if is_baseline {
            let mut bytecodes = Handle_2::with_object(shared.get_bytecode_array_isolate(self.isolate), self.isolate);
            let mut bytecode_offsets = Handle_2::with_object(code.get_code().bytecode_offset_table(), self.isolate);
            baseline_iterator.emplace_with_2_args_3(bytecode_offsets.p(), bytecodes.p());
        }
        let source_position_table =
            Handle_2::with_object(code.source_position_table(self.isolate, shared.deref()), self.isolate);
        rt::local!(
            iterator = SourcePositionTableIterator::construct_handle(
                source_position_table,
                IterationFilter::JavaScriptOnly,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        while !iterator.done() {
            let pos = iterator.source_position();
            let mut code_offset = iterator.code_offset();
            if is_baseline {
                // Use the bytecode offset to calculate pc offset for baseline code.
                baseline_iterator.arrow_mut().advance_to_bytecode_offset(code_offset);
                code_offset = baseline_iterator.arrow_mut().current_pc_start_offset() as i32;
            }
            msg.shl_str(c"C".p()).shl(code_offset).shl_str(c"O".p()).shl(pos.script_offset());
            if pos.is_inlined() {
                msg.shl_str(c"I".p()).shl(pos.inlining_id());
                has_inlined = true;
            }
            iterator.advance();
        }
        msg.shl_log_separator(*V8_FILE_LOGGER_NEXT.p());
        let mut max_inlined_id: i32 = -1;
        if has_inlined {
            let inlining_positions = checked_cast_tagged::<Code, _, Tagged<Code>, CastTraitsCode, _>(code.deref())
                .deoptimization_data()
                .inlining_positions();
            let inlining_positions_len = *Ptr::to(&mut inlining_positions.length()).value_move();
            for i in 0..inlining_positions_len {
                let inlining_pos = inlining_positions.get(i);
                msg.shl_str(c"F".p());
                if inlining_pos.inlined_function_id != -1 {
                    msg.shl(inlining_pos.inlined_function_id);
                    if inlining_pos.inlined_function_id > max_inlined_id {
                        max_inlined_id = inlining_pos.inlined_function_id;
                    }
                }
                let pos = inlining_pos.position;
                msg.shl_str(c"O".p()).shl(pos.script_offset());
                if pos.is_inlined() {
                    msg.shl_str(c"I".p()).shl(pos.inlining_id());
                }
            }
        }
        msg.shl_log_separator(*V8_FILE_LOGGER_NEXT.p());
        if has_inlined {
            let deopt_data =
                checked_cast_tagged::<Code, _, Tagged<Code>, CastTraitsCode, _>(code.deref()).deoptimization_data();
            msg.shl::<Option<unsafe fn(*mut ios_base) -> *mut ios_base>>(Some(hex_plain));
            let mut i: i32 = 0;
            while i <= max_inlined_id {
                msg.shl_str(c"S".p())
                    .shl_void(Ptr::new(deopt_data.get_inlined_function(i).base.address() as *mut rt::c_void));
                i = i.wrapping_add(1);
            }
            msg.shl::<Option<unsafe fn(*mut ios_base) -> *mut ios_base>>(Some(dec_plain));
        }
        msg.write_to_log_file();
    }

    pub unsafe fn log_code_disassemble(&self, code: DirectHandle<AbstractCode>) {
        if !V8_FLAGS.log_code_disassemble.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_str(c"code-disassemble".p())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_void(Ptr::new(code.instruction_start() as *mut rt::c_void))
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_str(code_kind_to_string(code.kind()))
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p());
        {
            rt::object!(stream = ostringstream::construct());
            if !is_code_heap_object(code.deref().base) {
                code.get_bytecode_array().disassemble(stream.cast());
            }
            rt::object!(string, mut string = stream.str());
            msg.append_string_str_with_length(string.c_str(), string.length(), true);
        }
        msg.write_to_log_file();
    }

    /// LogEventListener implementation.
    /// Builtins and Bytecode handlers
    pub unsafe fn code_create_event(&self, tag: CodeTag, code: DirectHandle<AbstractCode>, name: Ptr<i8>) {
        if !self.is_listening_to_code_events() {
            return;
        }
        if !V8_FLAGS.log_code.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        {
            rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
            if !msg_ptr.to_bool() {
                return;
            }
            let msg = msg_ptr.get();
            append_code_create_header(self.isolate, msg, tag, code.deref(), self.time() as usize);
            msg.shl_str(name);
            msg.write_to_log_file();
        }
        self.log_code_disassemble(code);
    }

    pub unsafe fn code_create_event_name(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        name: DirectHandle<name::Name>,
    ) {
        if !self.is_listening_to_code_events() {
            return;
        }
        if !V8_FLAGS.log_code.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        {
            rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
            if !msg_ptr.to_bool() {
                return;
            }
            let msg = msg_ptr.get();
            append_code_create_header(self.isolate, msg, tag, code.deref(), self.time() as usize);
            msg.shl_name(name.deref());
            msg.write_to_log_file();
        }
        self.log_code_disassemble(code);
    }

    /// Scripts
    pub unsafe fn code_create_event_shared_function_info(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<name::Name>,
    ) {
        if !self.is_listening_to_code_events() {
            return;
        }
        if !V8_FLAGS.log_code.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        if eq(code.deref(), cast::<AbstractCode, Code, _, _>(self.isolate.builtins().code(builtin::CompileLazy))) {
            return;
        }
        {
            rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
            if !msg_ptr.to_bool() {
                return;
            }
            let msg = msg_ptr.get();
            append_code_create_header(self.isolate, msg, tag, code.deref(), self.time() as usize);
            msg.shl_name(script_name.deref())
                .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
                .shl_void(Ptr::new(HeapObject::address(&shared) as *mut rt::c_void))
                .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
                .shl_str(compute_marker_shared_function_info(shared.deref(), code.deref()));
            msg.write_to_log_file();
        }
        self.log_source_code_information(code, shared);
        self.log_code_disassemble(code);
    }

    pub unsafe fn feedback_vector_event(&self, vector: Tagged<FeedbackVector>, code: Tagged<AbstractCode>) {
        if !V8_FLAGS.log_feedback_vector.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_str(c"feedback-vector".p()).shl_log_separator(*V8_FILE_LOGGER_NEXT.p()).shl(self.time());
        msg.shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_void(Ptr::new(vector.base.address() as *mut rt::c_void))
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_safe_heap_object_size(vector.length());
        msg.shl_log_separator(*V8_FILE_LOGGER_NEXT.p()).shl_void(Ptr::new(code.instruction_start() as *mut rt::c_void));
        msg.shl_log_separator(*V8_FILE_LOGGER_NEXT.p()).shl(vector.invocation_count());
        msg.shl_str(c"object-printing-disabled".p());
        msg.write_to_log_file();
    }

    /// Functions
    /// Although, it is possible to extract source and line from
    /// the SharedFunctionInfo object, we left it to caller
    /// to leave logging functions free from heap allocations.
    pub unsafe fn code_create_event_shared_function_info_with_line(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<name::Name>,
        line: i32,
        column: i32,
    ) {
        if !self.is_listening_to_code_events() {
            return;
        }
        if !V8_FLAGS.log_code.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        {
            rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
            if !msg_ptr.to_bool() {
                return;
            }
            let msg = msg_ptr.get();
            append_code_create_header(self.isolate, msg, tag, code.deref(), self.time() as usize);
            msg.shl_i8(rt::scoped(shared.debug_name_c_str()).0.get())
                .shl_str(c" ".p())
                .shl_name(script_name.deref())
                .shl_str(c":".p())
                .shl(line)
                .shl_str(c":".p())
                .shl(column)
                .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
                .shl_void(Ptr::new(HeapObject::address(&shared) as *mut rt::c_void))
                .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
                .shl_str(compute_marker_shared_function_info(shared.deref(), code.deref()));
            msg.write_to_log_file();
        }
        self.log_source_code_information(code, shared);
        self.log_code_disassemble(code);
    }

    pub unsafe fn code_create_event_wasm_code(
        &self,
        tag: CodeTag,
        code: Ptr<WasmCode>,
        name: Vector<i8>,
        p4: string_view,
        p5: i32,
        p6: i32,
    ) {
        if !self.is_listening_to_code_events() {
            return;
        }
        if !V8_FLAGS.log_code.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        append_code_create_header_message_builder(
            msg,
            tag,
            CodeKind::WASM_FUNCTION,
            code.instructions().begin(),
            code.instructions().length(),
            self.time() as usize,
        );
        // DCHECK(!name.empty());
        msg.append_string(name);
        // We have to add two extra fields that allow the tick processor to group
        // events for the same wasm function, even if it gets compiled again. For
        // normal JS functions, we use the shared function info. For wasm, the pointer
        // to the native module + function index works well enough. For Wasm wrappers,
        // just use the address of the WasmCode.
        // TODO(herhut) Clean up the tick processor code instead.
        let tag_ptr = (if !code.native_module().is_null() {
            code.native_module().cast::<u8>().offset(code.index() as isize)
        } else {
            code.cast::<u8>()
        })
        .cast::<rt::c_void>();
        msg.shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(tag_ptr)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_str(compute_marker(code));
        msg.write_to_log_file();
    }

    /// Emits callback event messages.
    pub unsafe fn callback_event_internal(&self, prefix: Ptr<i8>, name: DirectHandle<name::Name>, entry_point: usize) {
        if !V8_FLAGS.log_code.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_2(LogEventListenerEvent::CodeCreation)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_2(CodeTag::Callback)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(-2)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(self.time())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_void(Ptr::new(entry_point as *mut rt::c_void))
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(1)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_str(prefix)
            .shl_name(name.deref());
        msg.write_to_log_file();
    }

    pub unsafe fn callback_event(&self, name: DirectHandle<name::Name>, entry_point: usize) {
        self.callback_event_internal(Ptr::new(rt::EMPTY.as_ptr()), name, entry_point);
    }

    pub unsafe fn getter_callback_event(&self, name: DirectHandle<name::Name>, entry_point: usize) {
        self.callback_event_internal(c"get ".p(), name, entry_point);
    }

    pub unsafe fn setter_callback_event(&self, name: DirectHandle<name::Name>, entry_point: usize) {
        self.callback_event_internal(c"set ".p(), name, entry_point);
    }

    pub unsafe fn regexp_code_create_event(
        &self,
        code: DirectHandle<AbstractCode>,
        escaped_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
    ) {
        if !self.is_listening_to_code_events() {
            return;
        }
        if !V8_FLAGS.log_code.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        append_code_create_header(self.isolate, msg, CodeTag::RegExp, code.deref(), self.time() as usize);
        msg.shl_string(escaped_source.deref());
        msg.write_to_log_file();
    }

    pub unsafe fn code_move_event(&self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {
        if !self.is_listening_to_code_events() {
            return;
        }
        self.move_event_internal(LogEventListenerEvent::CodeMove, from.instruction_start(), to.instruction_start());
    }

    pub unsafe fn bytecode_move_event(&self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {
        if !self.is_listening_to_code_events() {
            return;
        }
        self.move_event_internal(
            LogEventListenerEvent::CodeMove,
            from.get_first_bytecode_address(),
            to.get_first_bytecode_address(),
        );
    }

    pub unsafe fn shared_function_info_move_event(&self, from: usize, to: usize) {
        if !self.is_listening_to_code_events() {
            return;
        }
        self.move_event_internal(LogEventListenerEvent::SharedFuncMove, from, to);
    }

    pub unsafe fn code_moving_gc_event(&self) {
        if !self.is_listening_to_code_events() {
            return;
        }
        if !V8_FLAGS.ll_prof.to_value() {
            return;
        }
        OS::signal_code_moving_gc();
    }

    pub unsafe fn code_disable_opt_event(
        &self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
        if !self.is_listening_to_code_events() {
            return;
        }
        if !V8_FLAGS.log_code.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_2(LogEventListenerEvent::CodeDisableOpt)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_i8(rt::scoped(shared.debug_name_c_str()).0.get())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_str(get_bailout_reason(shared.disabled_optimization_reason()));
        msg.write_to_log_file();
    }

    pub unsafe fn process_deopt_event(
        &self,
        code: Tagged<Code>,
        position: SourcePosition,
        kind: Ptr<i8>,
        reason: Ptr<i8>,
    ) {
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_2(LogEventListenerEvent::CodeDeopt)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(self.time())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(code.instruction_stream_object_size())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_void(Ptr::new(code.instruction_start() as *mut rt::c_void));
        rt::object!(deopt_location = ostringstream::construct());
        let mut inlining_id: i32 = -1;
        let mut script_offset: i32 = -1;
        if position.is_known() {
            position.print_code(deopt_location.cast(), code);
            inlining_id = position.inlining_id();
            script_offset = position.script_offset();
        } else {
            print_str(deopt_location.cast(), c"<unknown>".p());
        }
        msg.shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(inlining_id)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(script_offset)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p());
        msg.shl_str(kind).shl_log_separator(*V8_FILE_LOGGER_NEXT.p());
        {
            rt::object!(string, t = deopt_location.str());
            msg.shl_str(t.c_str()).shl_log_separator(*V8_FILE_LOGGER_NEXT.p()).shl_str(reason);
        }
        msg.write_to_log_file();
    }

    pub unsafe fn code_deopt_event(
        &self,
        code: DirectHandle<Code>,
        kind: DeoptimizeKind,
        pc: usize,
        fp_to_sp_delta: i32,
    ) {
        if !self.is_logging() || !V8_FLAGS.log_deopt.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        let info = Deoptimizer::compute_deopt_info(code.deref(), pc);
        self.process_deopt_event(
            code.deref(),
            info.position,
            Deoptimizer::message_for(kind),
            deoptimize_reason_to_string(info.deopt_reason),
        );
    }

    pub unsafe fn code_dependency_change_event(
        &self,
        code: Tagged<Code>,
        sfi: Tagged<SharedFunctionInfo>,
        reason: Ptr<i8>,
    ) {
        if !self.is_logging() || !V8_FLAGS.log_deopt.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        let position = SourcePosition::new(sfi.start_position(), -1);
        self.process_deopt_event(code, position, c"dependency-change".p(), reason);
    }
}

pub unsafe fn code_line_pos_event(
    jit_logger: Ptr<JitLogger>,
    code_start: usize,
    iter: Ptr<SourcePositionTableIterator>,
    code_type: JitCodeEventCodeType,
) {
    let jit_handler_data = jit_logger.start_code_pos_info_event(code_type);
    while !iter.done() {
        let position: i32 = if iter.source_position().is_external() {
            iter.source_position().external_line()
        } else {
            iter.source_position().script_offset()
        };
        if iter.is_statement() {
            jit_logger.add_code_line_pos_info_event(
                jit_handler_data,
                iter.code_offset(),
                position,
                JitCodeEventPositionType::STATEMENT_POSITION,
                code_type,
            );
        }
        jit_logger.add_code_line_pos_info_event(
            jit_handler_data,
            iter.code_offset(),
            position,
            JitCodeEventPositionType::POSITION,
            code_type,
        );
        iter.advance();
    }
    jit_logger.end_code_pos_info_event(code_start, jit_handler_data, code_type);
}

pub trait Construct<T>: Sized {
    unsafe fn construct(
        &self,
        byte_array: T,
        iteration_filter: IterationFilter,
        function_entry_filter: FunctionEntryFilter,
    );
}

pub unsafe fn code_line_pos_info_record_event_helper<T: Copy>(
    isolate: Ptr<Isolate>,
    jit_logger: Ptr<JitLogger>,
    gdb_jit_logger: Ptr<JitLogger>,
    code_start: usize,
    source_position_table: T,
    code_type: JitCodeEventCodeType,
    filter: IterationFilter,
) where
    SourcePositionTableIterator: Construct<T>,
{
    if jit_logger.is_null() {
        return;
    }
    rt::object!(state = VMStateIfMainThread::construct(isolate));
    if !jit_logger.is_null() {
        rt::local!(
            SourcePositionTableIterator,
            iter = <SourcePositionTableIterator as Construct<T>>::construct(
                source_position_table,
                filter,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        code_line_pos_event(jit_logger, code_start, iter, code_type);
    }
}

impl V8FileLogger {
    /// Emits a code line info record event.
    pub unsafe fn code_line_pos_info_record_event(
        &self,
        code_start: usize,
        source_position_table: Tagged<TrustedByteArray>,
        code_type: JitCodeEventCodeType,
    ) {
        let gdb_jit_logger: Ptr<JitLogger> = Ptr::null();
        code_line_pos_info_record_event_helper(
            self.isolate,
            self.jit_logger.get(),
            gdb_jit_logger,
            code_start,
            source_position_table,
            code_type,
            IterationFilter::All,
        );
    }

    pub unsafe fn wasm_code_line_pos_info_record_event(&self, code_start: usize, source_position_table: Vector<u8>) {
        let gdb_jit_logger: Ptr<JitLogger> = Ptr::null();
        code_line_pos_info_record_event_helper(
            self.isolate,
            self.jit_logger.get(),
            gdb_jit_logger,
            code_start,
            source_position_table,
            JitCodeEventCodeType::WASM_CODE,
            IterationFilter::JavaScriptOnly,
        );
    }

    pub unsafe fn code_name_event(&self, addr: usize, pos: i32, code_name: Ptr<i8>) {
        if code_name.is_null() {
            // Not a code object.
            return;
        }
        if !self.is_listening_to_code_events() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_2(LogEventListenerEvent::SnapshotCodeName)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(pos)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_str(code_name);
        msg.write_to_log_file();
    }

    /// Internal configurable move event.
    pub unsafe fn move_event_internal(&self, event: LogEventListenerEvent, from: usize, to: usize) {
        if !V8_FLAGS.log_code.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_2(event)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_void(Ptr::new(from as *mut rt::c_void))
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_void(Ptr::new(to as *mut rt::c_void));
        msg.write_to_log_file();
    }
}

pub unsafe fn append_function_message(
    msg: Ptr<LogFileMessageBuilder>,
    reason: Ptr<i8>,
    script_id: i32,
    time_delta: f64,
    start_position: i32,
    end_position: i32,
    time: usize,
) {
    msg.shl_str(c"function".p())
        .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
        .shl_str(reason)
        .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
        .shl(script_id)
        .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
        .shl(start_position)
        .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
        .shl(end_position)
        .shl_log_separator(*V8_FILE_LOGGER_NEXT.p());
    if V8_FLAGS.predictable.to_value() {
        msg.shl(0.1);
    } else {
        msg.shl(time_delta);
    }
    msg.shl_log_separator(*V8_FILE_LOGGER_NEXT.p()).shl(time).shl_log_separator(*V8_FILE_LOGGER_NEXT.p());
}

impl V8FileLogger {
    /// ==== Events logged by --log-function-events ====
    pub unsafe fn function_event(
        &self,
        reason: Ptr<i8>,
        script_id: i32,
        time_delta: f64,
        start_position: i32,
        end_position: i32,
        function_name: Tagged<String>,
    ) {
        if !V8_FLAGS.log_function_events.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        append_function_message(msg, reason, script_id, time_delta, start_position, end_position, self.time() as usize);
        if !function_name.base.is_null() {
            msg.shl_string(function_name);
        }
        msg.write_to_log_file();
    }

    pub unsafe fn function_event_str(
        &self,
        reason: Ptr<i8>,
        script_id: i32,
        time_delta: f64,
        start_position: i32,
        end_position: i32,
        function_name: Ptr<i8>,
        function_name_length: usize,
        is_one_byte: bool,
    ) {
        if !V8_FLAGS.log_function_events.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        append_function_message(msg, reason, script_id, time_delta, start_position, end_position, self.time() as usize);
        if function_name_length > 0 {
            msg.append_string_str_with_length(function_name, function_name_length, is_one_byte);
        }
        msg.write_to_log_file();
    }

    pub unsafe fn compilation_cache_event(
        &self,
        action: Ptr<i8>,
        cache_type: Ptr<i8>,
        sfi: Tagged<SharedFunctionInfo>,
    ) {
        if !V8_FLAGS.log_function_events.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        let mut script_id: i32 = -1;
        if is_script_heap_object(sfi.script()) {
            script_id = cast::<Script, HeapObject, _, Tagged<Script>>(sfi.script()).id();
        }
        msg.shl_str(c"compilation-cache".p())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_str(action)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_str(cache_type)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(script_id)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(sfi.start_position())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(sfi.end_position())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(self.time());
        msg.write_to_log_file();
    }

    pub unsafe fn script_event(&self, type_: ScriptEventType, script_id: i32) {
        if !V8_FLAGS.log_function_events.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_str(c"script".p()).shl_log_separator(*V8_FILE_LOGGER_NEXT.p());
        match type_ {
            ScriptEventType::ReserveId => {
                msg.shl_str(c"reserve-id".p());
            }
            ScriptEventType::Create => {
                msg.shl_str(c"create".p());
            }
            ScriptEventType::Deserialize => {
                msg.shl_str(c"deserialize".p());
            }
            ScriptEventType::BackgroundCompile => {
                msg.shl_str(c"background-compile".p());
            }
            ScriptEventType::StreamingCompileBackground => {
                msg.shl_str(c"streaming-compile".p());
            }
            ScriptEventType::StreamingCompileForeground => {
                msg.shl_str(c"streaming-compile-foreground".p());
            }
        }
        msg.shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(script_id)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(self.time());
        msg.write_to_log_file();
    }

    pub unsafe fn script_details(&self, script: Tagged<Script>) {
        if !V8_FLAGS.log_function_events.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        {
            rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
            if !msg_ptr.to_bool() {
                return;
            }
            let msg = msg_ptr.get();
            msg.shl_str(c"script-details".p())
                .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
                .shl(script.id())
                .shl_log_separator(*V8_FILE_LOGGER_NEXT.p());
            if is_string(script.name()) {
                msg.shl_string(cast::<String, Object, _, _>(script.name()));
            }
            msg.shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
                .shl(script.line_offset())
                .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
                .shl(script.column_offset())
                .shl_log_separator(*V8_FILE_LOGGER_NEXT.p());
            if is_string(script.source_mapping_url()) {
                msg.shl_string(cast::<String, Object, _, _>(script.source_mapping_url()));
            }
            msg.write_to_log_file();
        }
        self.ensure_log_script_source(script);
    }

    /// Logs a scripts sources. Keeps track of all logged scripts to ensure that
    /// each script is logged only once.
    pub unsafe fn ensure_log_script_source(&self, script: Tagged<Script>) -> bool {
        if !V8_FLAGS.log_source_code.to_value() {
            return true;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        // Make sure the script is written to the log file.
        let script_id = script.id();
        if ne_tree_const_iterator(
            self.logged_source_code.find_mut_2(script_id.p()),
            self.logged_source_code.end_mut_2(),
        ) {
            return true;
        }
        // This script has not been logged yet.
        self.logged_source_code.insert_copy(script_id.p());
        let source_object = TaggedObject::from_tagged_impl(script.source().base.base);
        if !is_string(source_object) {
            return false;
        }
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return false;
        }
        let msg = msg_ptr.get();
        let source_code = cast::<String, Object, _, Tagged<String>>(source_object);
        msg.shl_str(c"script-source".p())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(script_id)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p());
        // Log the script name.
        if is_string(script.name()) {
            msg.shl_string(cast::<String, Object, _, _>(script.name())).shl_log_separator(*V8_FILE_LOGGER_NEXT.p());
        } else {
            msg.shl_str(c"<unknown>".p()).shl_log_separator(*V8_FILE_LOGGER_NEXT.p());
        }
        // Log the source code.
        msg.shl_string(source_code);
        msg.write_to_log_file();
        true
    }

    pub unsafe fn runtime_call_timer_event(&self) {}

    /// Emits a profiler tick event. Used by the profiler thread.
    pub unsafe fn tick_event(&self, sample: Ptr<TickSample>, overflow: bool) {
        if !V8_FLAGS.prof_cpp.to_value() {
            return;
        }
        if matches!(sample.state, StateTag::LOGGING) {
            return;
        }
        if !V8_FLAGS.prof_include_idle.to_value() && is_idle(sample.state) {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        if RUNTIME_STATS.p().load(MEMORY_ORDER_RELAXED) == TracingCategoryObserver::ENABLED_BY_NATIVE {
            self.runtime_call_timer_event();
        }
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_2(LogEventListenerEvent::Tick)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_void(sample.pc)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(self.time());
        if sample.has_external_callback {
            msg.shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
                .shl(1)
                .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
                .shl_void(Ptr::new(
                    ExternalReference::entrypoint_of((*sample.external_callback_entry()).raw() as usize)
                        as *mut rt::c_void,
                ));
        } else {
            msg.shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
                .shl(0)
                .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
                .shl_void(sample.tos);
        }
        msg.shl_log_separator(*V8_FILE_LOGGER_NEXT.p()).shl(sample.state as i32);
        if overflow {
            msg.shl_log_separator(*V8_FILE_LOGGER_NEXT.p()).shl_str(c"overflow".p());
        }
        let mut i: u32 = 0;
        while i < sample.frames_count as u32 {
            msg.shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
                .shl_void(*sample.stack.p().cast::<Ptr<rt::c_void>>().offset(i as isize));
            i += 1;
        }
        msg.write_to_log_file();
    }

    pub unsafe fn ic_event(
        &self,
        type_: Ptr<i8>,
        keyed: bool,
        map: DirectHandle<Map>,
        key: DirectHandle<Object, Handle<Object>>,
        old_state: i8,
        new_state: i8,
        modifier: Ptr<i8>,
        slow_stub_reason: Ptr<i8>,
    ) {
        if !V8_FLAGS.log_ic.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        let mut line: i32 = 0;
        let mut column: i32 = 0;
        // get_abstract_pc must come before MSG_BUILDER(), as it can GC, which might
        // attempt to get the log lock again and result in a deadlock.
        let pc = self.isolate.get_abstract_pc(line.p(), column.p());
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        if keyed {
            msg.shl_str(c"Keyed".p());
        }
        msg.shl_str(type_)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_void(Ptr::new(pc as *mut rt::c_void))
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(self.time())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(line)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(column)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_i8_2(old_state)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_i8_2(new_state)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_as_hex(AsHex::address(if map.is_null() { NULL_ADDRESS } else { map.ptr() }))
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p());
        if is_smi_object(key.deref_object()) {
            msg.shl(Smi::to_int(key.deref_object()));
        } else if is_number(key.deref_object()) {
            msg.shl(Object::number_value_object(key.deref_object()));
        } else if is_name(key.deref_object()) {
            msg.shl_name(cast::<name::Name, Object, _, _>(key.deref_object()));
        }
        msg.shl_log_separator(*V8_FILE_LOGGER_NEXT.p()).shl_str(modifier).shl_log_separator(*V8_FILE_LOGGER_NEXT.p());
        if !slow_stub_reason.is_null() {
            msg.shl_str(slow_stub_reason);
        }
        msg.write_to_log_file();
    }

    pub unsafe fn map_event(
        &self,
        type_: Ptr<i8>,
        from: DirectHandle<Map>,
        to: DirectHandle<Map>,
        reason: Ptr<i8>,
        name_or_sfi: DirectHandle<HeapObject>,
    ) {
        if !V8_FLAGS.log_maps.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        if !to.is_null() {
            self.map_details(to.deref());
        }
        let mut line: i32 = -1;
        let mut column: i32 = -1;
        let mut pc: usize = 0;
        if !self.isolate.bootstrapper().is_active() {
            pc = self.isolate.get_abstract_pc(line.p(), column.p());
        }
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_str(c"map".p())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_str(type_)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(self.time())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_as_hex(AsHex::address(if from.is_null() { NULL_ADDRESS } else { from.ptr() }))
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_as_hex(AsHex::address(if to.is_null() { NULL_ADDRESS } else { to.ptr() }))
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_as_hex(AsHex::address(pc))
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(line)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(column)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_str(reason)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p());
        if !name_or_sfi.is_null() {
            let mut name = <Tagged<name::Name>>::new();
            if try_cast::<
                name::Name,
                HeapObject,
                _,
                _,
                CastTraitsImpl<name::Name>,
                CastTraitsName,
                (),
                _,
                CastTraitsName,
                (),
                _,
                _,
                _,
                _,
            >(name_or_sfi.deref_heap_object(), name.p())
            {
                msg.shl_name(name);
            } else {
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
                >(name_or_sfi.deref_heap_object(), sfi.p())
                {
                    msg.shl_i8(rt::scoped(sfi.debug_name_c_str()).0.get());
                    msg.shl_str(c" ".p()).shl(sfi.unique_id());
                }
            }
        }
        msg.write_to_log_file();
    }

    pub unsafe fn map_event_disallow_garbage_collection(
        &self,
        no_gc: Ptr<DisallowGarbageCollection>,
        type_: Ptr<i8>,
        from: Tagged<Map>,
        to: Tagged<Map>,
        reason: Ptr<i8>,
        name_or_sfi: TaggedHeapObject,
    ) {
        if !V8_FLAGS.log_maps.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        if !to.base.is_null() {
            self.map_details(to);
        }
        let mut line: i32 = -1;
        let mut column: i32 = -1;
        let mut pc: usize = 0;
        if !self.isolate.bootstrapper().is_active() {
            pc = self.isolate.get_abstract_pc_no_gc(line.p(), column.p(), no_gc);
        }
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_str(c"map".p())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_str(type_)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(self.time())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_as_hex(AsHex::address(if from.base.is_null() { NULL_ADDRESS } else { from.ptr() }))
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_as_hex(AsHex::address(if to.base.is_null() { NULL_ADDRESS } else { to.ptr() }))
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_as_hex(AsHex::address(pc))
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(line)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(column)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_str(reason)
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p());
        if !name_or_sfi.is_null() {
            let mut name = <Tagged<name::Name>>::new();
            if try_cast::<
                name::Name,
                HeapObject,
                _,
                _,
                CastTraitsImpl<name::Name>,
                CastTraitsName,
                (),
                _,
                CastTraitsName,
                (),
                _,
                _,
                _,
                _,
            >(name_or_sfi, name.p())
            {
                msg.shl_name(name);
            } else {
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
                >(name_or_sfi, sfi.p())
                {
                    msg.shl_i8(rt::scoped(sfi.debug_name_c_str()).0.get());
                    msg.shl_str(c" ".p()).shl(sfi.unique_id());
                }
            }
        }
        msg.write_to_log_file();
    }

    pub unsafe fn map_create(&self, map: Tagged<Map>) {
        if !V8_FLAGS.log_maps.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_str(c"map-create".p())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(self.time())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_as_hex(AsHex::address(map.base.base.ptr()));
        msg.write_to_log_file();
    }

    pub unsafe fn map_details(&self, map: Tagged<Map>) {
        if !V8_FLAGS.log_maps.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_str(c"map-details".p())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(self.time())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_as_hex(AsHex::address(map.base.base.ptr()))
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p());
        if V8_FLAGS.log_maps_details.to_value() {
            rt::object!(buffer = ostringstream::construct());
            map.print_map_details(buffer.cast());
            rt::object!(string, t = buffer.str());
            msg.shl_str(t.c_str());
        }
        msg.write_to_log_file();
    }

    pub unsafe fn map_move_event(&self, from: Tagged<Map>, to: Tagged<Map>) {
        if !V8_FLAGS.log_maps.to_value() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct(self.isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = self.log_file.new_message_builder());
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        msg.shl_str(c"map-move".p())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl(self.time())
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_as_hex(AsHex::address(from.base.base.ptr()))
            .shl_log_separator(*V8_FILE_LOGGER_NEXT.p())
            .shl_as_hex(AsHex::address(to.base.base.ptr()));
        msg.write_to_log_file();
    }
}

pub unsafe fn enumerate_compiled_functions(ret: Ptr<VectorSharedFunctionInfoPair>, heap: Ptr<Heap>) {
    rt::object!(iterator = HeapObjectIterator::construct(heap, HeapObjectsFiltering::NoFiltering));
    *ret.m() = VectorSharedFunctionInfoPair::new();
    let _compiled_funcs = rt::guard(ret);
    let isolate = heap.isolate();
    let hash = EnumerateCompiledFunctionsClosure { _empty: 0 };
    rt::object!(
        seen = UnorderedSetSharedFunctionInfo::construct_with_n(
            8,
            hash.p(),
            Ptr::to(&mut rt::zeroed!(EqualToSharedFunctionInfo))
        )
    );
    let record = move |mut sfi: Tagged<SharedFunctionInfo>, mut c: Tagged<AbstractCode>| {
        let inserted = seen.emplace_shared_function_info(sfi.p(), c.p()).second;
        if inserted {
            ret.emplace_back_with_2_args::<Handle_2<SharedFunctionInfo>, Handle_2<AbstractCode>, _, _>(
                handle::<_, Handle_2<SharedFunctionInfo>>(sfi, isolate),
                handle::<_, Handle_2<AbstractCode>>(c, isolate),
            );
        }
    };
    // Iterate the heap to find JSFunctions and record their optimized code.
    let mut obj = iterator.next();
    while !obj.is_null() {
        'next: {
            if is_shared_function_info_heap_object(obj) {
                let mut sfi = cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(obj);
                // We have to skip over a special case here: Wasm functions created by
                // instantiation attempts that failed to complete have inaccessible
                // WasmFunctionData. They are also unreachable, but since we're walking
                // the entire heap here, we may still find them if no GC has cleaned them
                // up yet. See crbug.com/385341243 and the associated fix for context.
                if sfi.has_unpublished_trusted_data(IsolateForSandbox::from_isolate(isolate)) {
                    break 'next;
                }
                // Wasm functions don't store wrapper code on the SFI; exported Wasm
                // functions are recorded via their JSFunction below.
                if sfi.has_wasm_function_data(IsolateForSandbox::from_isolate(isolate)) {
                    break 'next;
                }
                if sfi.is_compiled() && !sfi.has_bytecode_array() {
                    record(
                        sfi,
                        cast::<AbstractCode, AbstractCode, _, Tagged<AbstractCode>>(sfi.abstract_code(isolate)),
                    );
                }
            } else if is_js_function_heap_object(obj) {
                // Given that we no longer iterate over all optimized JSFunctions, we need
                // to take care of this here.
                let function = cast::<JSFunction, HeapObject, _, Tagged<JSFunction>>(obj);
                let mut sfi = function.shared();
                // TODO(jarin) This leaves out deoptimized code that might still be on the
                // stack. Also note that we will not log optimized code objects that are
                // only on a type feedback vector. We should make this more precise.
                // V8_ENABLE_WEBASSEMBLY
                if (function.has_attached_optimized_code(IsolateForSandbox::from_isolate(isolate))
                    && cast::<Script, HeapObject, _, Tagged<Script>>(sfi.script()).has_valid_source())
                    || sfi.has_wasm_exported_function_data(IsolateForSandbox::from_isolate(isolate))
                {
                    record(
                        sfi,
                        cast::<AbstractCode, Code, _, Tagged<AbstractCode>>(
                            function.code(IsolateForSandbox::from_isolate(isolate)),
                        ),
                    );
                }
            }
        }
        obj = iterator.next();
    }
    rt::local!(script_iterator = ScriptIterator::construct(heap.isolate()));
    let mut script = script_iterator.next();
    while !script.base.is_null() {
        'next: {
            if !script.has_valid_source() {
                break 'next;
            }
            rt::local!(sfi_iterator = SharedFunctionInfoScriptIterator::construct_with_isolate(heap.isolate(), script));
            let mut sfi = sfi_iterator.next();
            while !sfi.base.is_null() {
                if sfi.is_compiled() {
                    record(
                        sfi,
                        cast::<AbstractCode, AbstractCode, _, Tagged<AbstractCode>>(sfi.abstract_code(isolate)),
                    );
                }
                sfi = sfi_iterator.next();
            }
        }
        script = script_iterator.next();
    }
    core::mem::forget(_compiled_funcs);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumerateCompiledFunctionsClosure {
    pub _empty: u8,
}

impl EnumerateCompiledFunctionsClosure {
    #[inline]
    pub unsafe fn call(&self, p: pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>) -> usize {
        hash_combine_usize_2(p.first.base.address(), p.second.base.address())
    }
}

impl V8FileLogger {
    pub unsafe fn log_code_objects(&self) { self.existing_code_logger.log_code_objects(); }

    pub unsafe fn log_existing_function(
        &self,
        shared: DirectHandle<SharedFunctionInfo>,
        code: DirectHandle<AbstractCode>,
    ) {
        self.existing_code_logger.log_existing_function(shared, code, CodeTag::Function);
    }

    pub unsafe fn log_compiled_functions(&self, ensure_source_positions_available: bool) {
        self.existing_code_logger.log_compiled_functions(ensure_source_positions_available);
    }

    pub unsafe fn log_builtins(&self) { self.existing_code_logger.log_builtins(); }

    pub unsafe fn log_accessor_callbacks(&self) {
        let heap = self.isolate.heap_mut();
        rt::object!(iterator = HeapObjectIterator::construct(heap, HeapObjectsFiltering::NoFiltering));
        let mut obj = iterator.next();
        while !obj.is_null() {
            'next: {
                if !is_accessor_info_heap_object(obj) {
                    break 'next;
                }
                let ai = cast::<AccessorInfo, HeapObject, _, Tagged<AccessorInfo>>(obj);
                if !is_name_heap_object(ai.name().base) {
                    break 'next;
                }
                let getter_entry = ai.getter(IsolateForSandbox::from_isolate(self.isolate));
                let _scope = rt::scoped(HandleScope::new(self.isolate));
                let name = <DirectHandle<name::Name>>::with_object(
                    cast::<name::Name, name::Name, _, Tagged<name::Name>>(ai.name()),
                    self.isolate,
                );
                if getter_entry != NULL_ADDRESS {
                    self.isolate.logger().getter_callback_event(name, getter_entry);
                }
                let setter_entry = ai.setter(IsolateForSandbox::from_isolate(self.isolate));
                if setter_entry != NULL_ADDRESS {
                    self.isolate.logger().setter_callback_event(name, setter_entry);
                }
            }
            obj = iterator.next();
        }
    }

    /// Logs all Maps found on the heap.
    pub unsafe fn log_all_maps(&self) {
        let heap = self.isolate.heap_mut();
        rt::object!(iterator = CombinedHeapObjectIterator::construct(heap, HeapObjectsFiltering::NoFiltering));
        let mut obj = iterator.next();
        while !obj.is_null() {
            'next: {
                if is_inaccessible(obj) {
                    break 'next;
                }
                if !is_map_heap_object(obj) {
                    break 'next;
                }
                let map = cast::<Map, HeapObject, _, Tagged<Map>>(obj);
                self.map_create(map);
                self.map_details(map);
            }
            obj = iterator.next();
        }
    }
}

pub unsafe fn add_isolate_id_if_needed(os: Ptr<ostream>, isolate: Ptr<Isolate>) {
    if !V8_FLAGS.logfile_per_isolate.to_value() {
        return;
    }
    print_str(
        print_str(print_str(os, c"isolate-".p()).shl_void(isolate.cast()), c"-".p())
            .shl_i32(OS::get_current_process_id()),
        c"-".p(),
    );
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn prepare_log_file_name(os: Ptr<ostream>, isolate: Ptr<Isolate>, file_name: Ptr<i8>) {
    let mut dir_separator_count: i32 = 0;
    let mut p = file_name;
    while *p != 0 {
        if OS::is_directory_separator(*p) {
            dir_separator_count = dir_separator_count.wrapping_add(1);
        }
        p = p.add(1);
    }
    let mut p = file_name;
    while *p != 0 {
        if dir_separator_count == 0 {
            add_isolate_id_if_needed(os, isolate);
            dir_separator_count -= 1;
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
                    os.shl_i32(OS::get_current_process_id());
                }
                b't' => {
                    // %t expands to the current time in milliseconds.
                    os.shl_isize(V8::get_current_platform().current_clock_time_milliseconds());
                }
                b'%' => {
                    // %% expands (contracts really) to %.
                    print_i8(os, b'%' as i8);
                }
                _ => {
                    // All other %'s expand to themselves.
                    print_i8(print_i8(os, b'%' as i8), *p);
                }
            }
        } else {
            if OS::is_directory_separator(*p) {
                dir_separator_count = dir_separator_count.wrapping_sub(1);
            }
            print_i8(os, *p);
        }
        p = p.add(1);
    }
}

impl V8FileLogger {
    /// Acquires resources for logging if the right flags are set.
    pub unsafe fn set_up(&self, isolate: Ptr<Isolate>) -> bool {
        // Tests and EnsureInitialize() can call this twice in a row. It's harmless.
        if self.is_initialized {
            return true;
        }
        self.m().is_initialized = true;
        rt::object!(log_file_name = ostringstream::construct());
        prepare_log_file_name(log_file_name.cast(), isolate, V8_FLAGS.logfile.to_value());
        {
            rt::object!(string, t = log_file_name.str());
            rt::scoped!(unique_ptr<LogFile, default_delete<LogFile>>, t_2 = make_unique_with_args_log_file(self.p(), t));
            self.log_file.assign_move::<(), (), ()>(t_2.p());
        }
        if V8_FLAGS.perf_basic_prof.to_value() {
            self.perf_basic_logger
                .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_perf_basic_logger(isolate)).0));
            check!(
                self.logger().add_listener(self.perf_basic_logger.get().base.base.p()),
                c"logger()->AddListener(perf_basic_logger_.get())"
            );
        }
        if V8_FLAGS.perf_prof.to_value() {
            self.perf_jit_logger
                .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_perf_jit_logger(isolate)).0));
            check!(
                self.logger().add_listener(self.perf_jit_logger.get().base.base.p()),
                c"logger()->AddListener(perf_jit_logger_.get())"
            );
        }
        if V8_FLAGS.ll_prof.to_value() {
            {
                rt::object!(string, t = log_file_name.str());
                rt::scoped!(unique_ptr<LowLevelLogger, default_delete<LowLevelLogger>>, t_2 = make_unique_low_level_logger(isolate, t.c_str()));
                self.ll_logger.assign_move::<(), (), ()>(t_2.p());
            }
            check!(
                self.logger().add_listener(self.ll_logger.get().base.base.p()),
                c"logger()->AddListener(ll_logger_.get())"
            );
        }
        self.ticker.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique_ticker(isolate, V8_FLAGS.prof_sampling_interval.to_value())).0,
        ));
        if V8_FLAGS.log.to_value() {
            self.update_is_logging(true);
        }
        self.timer.start();
        if V8_FLAGS.prof_cpp.to_value() {
            check_3!(V8_FLAGS.log, c"v8_flags.log");
            check!(self.is_logging(), c"is_logging()");
            self.profiler.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_profiler(isolate)).0));
            self.profiler.engage();
        }
        if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&self.is_logging) {
            check!(self.logger().add_listener(self.p().cast()), c"logger()->AddListener(this)");
        }
        true
    }

    /// Additional steps taken after the logger has been set up.
    pub unsafe fn late_setup(&self, isolate: Ptr<Isolate>) {
        if !isolate.logger().is_listening_to_code_events() {
            return;
        }
        Builtins::EmitCodeCreateEvents(isolate);
        get_wasm_engine().enable_code_logging(isolate);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Sets the current code event handler.
    pub unsafe fn set_code_event_handler(&self, options: u32, event_handler: Option<unsafe fn(*const JitCodeEvent)>) {
        if self.jit_logger.to_bool() {
            check!(
                self.logger().remove_listener(self.jit_logger.get().base.base.p()),
                c"logger()->RemoveListener(jit_logger_.get())"
            );
            self.jit_logger.reset::<(), (), (), ()>(Ptr::null());
            self.isolate.update_log_object_relocation();
        }
        if event_handler.is_some() {
            get_wasm_engine().enable_code_logging(self.isolate);
            self.jit_logger.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique_jit_logger(self.isolate, event_handler)).0,
            ));
            self.isolate.update_log_object_relocation();
            check!(
                self.logger().add_listener(self.jit_logger.get().base.base.p()),
                c"logger()->AddListener(jit_logger_.get())"
            );
            if (options & JitCodeEventOptions::JitCodeEventEnumExisting as u32) != 0 {
                let _scope = rt::scoped(HandleScope::new(self.isolate));
                self.log_builtins();
                self.log_code_objects();
                self.log_compiled_functions(true);
            }
        }
    }

    pub unsafe fn sampler(&self) -> Ptr<Sampler> { self.ticker.get().cast() }

    pub unsafe fn file_name(&self, ret: Ptr<string>) { self.log_file.get().file_name(ret); }

    pub unsafe fn stop_profiler_thread(&self) {
        if !eq_unique_ptr(self.profiler, Ptr::null()) {
            self.profiler.disengage();
            self.profiler.reset::<(), (), (), ()>(Ptr::null());
        }
    }

    pub unsafe fn tear_down_and_get_log_file(&self) -> Ptr<IOFILE> {
        if !self.is_initialized {
            return Ptr::null();
        }
        self.m().is_initialized = false;
        self.update_is_logging(false);
        // Stop the profiler thread before closing the file.
        self.stop_profiler_thread();
        self.ticker.reset::<(), (), (), ()>(Ptr::null());
        self.timer.stop();
        if self.perf_basic_logger.to_bool() {
            check!(
                self.logger().remove_listener(self.perf_basic_logger.get().base.base.p()),
                c"logger()->RemoveListener(perf_basic_logger_.get())"
            );
            self.perf_basic_logger.reset::<(), (), (), ()>(Ptr::null());
        }
        if self.perf_jit_logger.to_bool() {
            check!(
                self.logger().remove_listener(self.perf_jit_logger.get().base.base.p()),
                c"logger()->RemoveListener(perf_jit_logger_.get())"
            );
            self.perf_jit_logger.reset::<(), (), (), ()>(Ptr::null());
        }
        if self.ll_logger.to_bool() {
            check!(
                self.logger().remove_listener(self.ll_logger.get().base.base.p()),
                c"logger()->RemoveListener(ll_logger_.get())"
            );
            self.ll_logger.reset::<(), (), (), ()>(Ptr::null());
        }
        if self.jit_logger.to_bool() {
            check!(
                self.logger().remove_listener(self.jit_logger.get().base.base.p()),
                c"logger()->RemoveListener(jit_logger_.get())"
            );
            self.jit_logger.reset::<(), (), (), ()>(Ptr::null());
            self.isolate.update_log_object_relocation();
        }
        self.log_file.close()
    }

    pub unsafe fn logger(&self) -> Ptr<Logger> { self.isolate.logger() }

    pub unsafe fn update_is_logging(&self, value: bool) {
        if value {
            self.isolate.collect_source_positions_for_all_bytecode_arrays();
        }
        {
            let _guard = rt::scoped(MutexGuard::new(self.log_file.mutex()));
            // Relaxed atomic to avoid locking the mutex for the most common case: when
            // logging is disabled.
            AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.is_logging, value, MEMORY_ORDER_RELAXED);
        }
        self.isolate.update_log_object_relocation();
    }
}

impl ExistingCodeLogger {
    pub unsafe fn log_code_object(&self, object: Tagged<AbstractCode>) {
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let abstract_code = <DirectHandle<AbstractCode>>::with_object(object, self.isolate);
        let tag: CodeTag;
        let description: Ptr<i8>;
        match abstract_code.kind() {
            CodeKind::INTERPRETED_FUNCTION | CodeKind::TURBOFAN_JS | CodeKind::BASELINE | CodeKind::MAGLEV => {
                // We log this later using log_compiled_functions.
                return;
            }
            CodeKind::FOR_TESTING => {
                description = c"Test Code with stub linkage".p();
                tag = CodeTag::Stub;
            }
            CodeKind::FOR_TESTING_JS => {
                description = c"Test Code with JS linkage".p();
                tag = CodeTag::Stub;
            }
            CodeKind::REGEXP => {
                description = c"Regular expression code".p();
                tag = CodeTag::RegExp;
            }
            CodeKind::BYTECODE_HANDLER => {
                description = Builtins::name(abstract_code.builtin_id());
                tag = CodeTag::BytecodeHandler;
            }
            CodeKind::BUILTIN => {
                if abstract_code.has_instruction_stream() {
                    // DCHECK_EQ(abstract_code->builtin_id(), Builtin::kInterpreterEntryTrampoline);
                    // We treat interpreter trampoline builtin copies as
                    // INTERPRETED_FUNCTION, which are logged using log_compiled_functions.
                    return;
                }
                description = Builtins::name(abstract_code.builtin_id());
                tag = CodeTag::Builtin;
            }
            CodeKind::WASM_FUNCTION => {
                description = c"A Wasm function".p();
                tag = CodeTag::Function;
            }
            CodeKind::JS_TO_WASM_FUNCTION => {
                description = c"A JavaScript to Wasm adapter".p();
                tag = CodeTag::Stub;
            }
            CodeKind::WASM_TO_CAPI_FUNCTION => {
                description = c"A Wasm to C-API adapter".p();
                tag = CodeTag::Stub;
            }
            CodeKind::WASM_TO_JS_FUNCTION => {
                description = c"A Wasm to JavaScript adapter".p();
                tag = CodeTag::Stub;
            }
            CodeKind::WASM_STACK_ENTRY => {
                description = c"A Wasm continuation adapter".p();
                tag = CodeTag::Stub;
            }
            CodeKind::C_WASM_ENTRY => {
                description = c"A C to Wasm entry stub".p();
                tag = CodeTag::Stub;
            }
        }
        if !self.listener.is_null() {
            self.listener.code_create_event(tag, abstract_code, description);
        } else {
            self.isolate.logger().code_create_event(tag, abstract_code, description);
        }
    }

    pub unsafe fn log_code_objects(&self) {
        let heap = self.isolate.heap_mut();
        rt::object!(iterator = CombinedHeapObjectIterator::construct(heap, HeapObjectsFiltering::NoFiltering));
        let mut obj = iterator.next();
        while !obj.is_null() {
            'next: {
                if is_inaccessible(obj) {
                    break 'next;
                }
                let instance_type = obj.map().instance_type();
                if is_code(instance_type) || is_bytecode_array(instance_type) {
                    self.log_code_object(cast::<AbstractCode, HeapObject, _, _>(obj));
                }
            }
            obj = iterator.next();
        }
    }

    pub unsafe fn log_builtins(&self) {
        // DCHECK(isolate->builtins()->is_initialized());
        // The main "copy" of used builtins are logged by log_code_objects() while
        // iterating Code objects.
        // TODO(v8:11880): Log other copies of remapped builtins once we
        // decide to remap them multiple times into the code range (for example
        // for arm64).
    }

    pub unsafe fn log_compiled_functions(&self, ensure_source_positions_available: bool) {
        let heap = self.isolate.heap_mut();
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        rt::object!(VectorSharedFunctionInfoPair, compiled_funcs = enumerate_compiled_functions(heap));
        // During iteration, there can be heap allocation due to
        // get_script_line_number call.
        for pair in rt::each(compiled_funcs.begin_mut().__i, compiled_funcs.end_mut().__i) {
            let shared = <DirectHandle<SharedFunctionInfo>>::from_handle(pair.first);
            // If the script is a Smi, then the SharedFunctionInfo is in
            // the process of being deserialized.
            let script = shared.raw_script(ACQUIRE_LOAD);
            if is_smi_object(script) {
                // DCHECK_EQ(script, Smi::uninitialized_deserialization_value());
                continue;
            }
            if ensure_source_positions_available {
                SharedFunctionInfo::ensure_source_positions_available(self.isolate, shared);
            }
            if shared.has_interpreter_data(IsolateForSandbox::from_isolate(self.isolate)) {
                self.log_existing_function(
                    shared,
                    direct_handle_tagged(
                        cast::<AbstractCode, Code, _, Tagged<AbstractCode>>(
                            shared.interpreter_trampoline(IsolateForSandbox::from_isolate(self.isolate)),
                        ),
                        self.isolate,
                    ),
                    CodeTag::Function,
                );
            }
            if shared.has_baseline_code() {
                self.log_existing_function(
                    shared,
                    direct_handle_tagged(
                        cast::<AbstractCode, Code, _, Tagged<AbstractCode>>(shared.baseline_code(ACQUIRE_LOAD)),
                        self.isolate,
                    ),
                    CodeTag::Function,
                );
            }
            // TODO(saelo): remove the "!IsTrustedSpaceObject" once builtin Code
            // objects are also in trusted space. Currently this breaks because we must
            // not compare objects in trusted space with ones inside the sandbox.
            if !TrustedHeapLayout::in_trusted_space(pair.second.deref().base) && {
                let a = self.isolate.builtins().code_handle(builtin::CompileLazy).base;
                pair.second.base.is_identical_to_handle_base(a)
            } {
                continue;
            }
            self.log_existing_function(
                DirectHandle::from_handle(pair.first),
                DirectHandle::from_handle(pair.second),
                CodeTag::Function,
            );
        }
        rt::scoped!(
            DirectHandleVector<WasmModuleObject>,
            module_objects = <DirectHandleVector<WasmModuleObject>>::new(self.isolate)
        );
        {
            rt::object!(iterator = HeapObjectIterator::construct(heap, HeapObjectsFiltering::NoFiltering));
            let mut obj = iterator.next();
            while !obj.is_null() {
                'next: {
                    if !is_wasm_module_object_heap_object(obj) {
                        break 'next;
                    }
                    module_objects.emplace_back(
                        cast::<WasmModuleObject, HeapObject, _, Tagged<WasmModuleObject>>(obj),
                        self.isolate,
                    );
                }
                obj = iterator.next();
            }
        }
        let begin = module_objects.begin();
        let end = module_objects.end();
        while !begin.eq(end.p()) {
            let module_object = *begin.deref();
            Ptr::to(&mut rt::scoped(module_object.native_module()).0)
                .arrow_mut()
                .log_wasm_codes(self.isolate, direct_handle_tagged(module_object.script(), self.isolate));
            begin.inc();
        }
        get_wasm_import_wrapper_cache().log_for_isolate(self.isolate);
        get_wasm_stack_entry_wrapper_cache().log_for_isolate(self.isolate);
    }

    pub unsafe fn log_existing_function(
        &self,
        shared: DirectHandle<SharedFunctionInfo>,
        code: DirectHandle<AbstractCode>,
        tag: CodeTag,
    ) {
        if is_script_heap_object(shared.script()) {
            let script = <DirectHandle<Script>>::with_object(
                cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()),
                self.isolate,
            );
            let mut info = ScriptPositionInfo::new();
            Script::get_position_info_script(script, shared.start_position(), info.p(), OffsetFlag::WithOffset);
            let line_num = info.line.wrapping_add(1);
            let column_num = info.column.wrapping_add(1);
            if is_string(script.name()) {
                let script_name = <DirectHandle<String>>::with_object(
                    cast::<String, Object, _, Tagged<String>>(script.name()),
                    self.isolate,
                );
                if !shared.is_toplevel() {
                    if !self.listener.is_null() {
                        self.listener.code_create_event_shared_function_info_with_line(
                            V8FileLogger::to_native_by_script(tag, script.deref()),
                            code,
                            shared,
                            DirectHandle::from_direct_handle(script_name),
                            line_num,
                            column_num,
                        );
                    } else {
                        self.isolate.logger().code_create_event_shared_function_info_with_line(
                            V8FileLogger::to_native_by_script(tag, script.deref()),
                            code,
                            shared,
                            <DirectHandle<name::Name>>::from_direct_handle(script_name),
                            line_num,
                            column_num,
                        );
                    }
                } else {
                    // Can't distinguish eval and script here, so always use Script.
                    if !self.listener.is_null() {
                        self.listener.code_create_event_shared_function_info(
                            V8FileLogger::to_native_by_script(CodeTag::Script, script.deref()),
                            code,
                            shared,
                            DirectHandle::from_direct_handle(script_name),
                        );
                    } else {
                        self.isolate.logger().code_create_event_shared_function_info(
                            V8FileLogger::to_native_by_script(CodeTag::Script, script.deref()),
                            code,
                            shared,
                            <DirectHandle<name::Name>>::from_direct_handle(script_name),
                        );
                    }
                }
            } else if !self.listener.is_null() {
                self.listener.code_create_event_shared_function_info_with_line(
                    V8FileLogger::to_native_by_script(tag, script.deref()),
                    code,
                    shared,
                    DirectHandle::from_handle_internalized_string(self.isolate.factory().empty_string()),
                    line_num,
                    column_num,
                );
            } else {
                self.isolate.logger().code_create_event_shared_function_info_with_line(
                    V8FileLogger::to_native_by_script(tag, script.deref()),
                    code,
                    shared,
                    <DirectHandle<name::Name>>::from_handle_internalized_string(self.isolate.factory().empty_string()),
                    line_num,
                    column_num,
                );
            }
        } else if shared.is_api_function() {
            // API function.
            let fun_data = <DirectHandle<FunctionTemplateInfo>>::with_object(shared.api_func_data(), self.isolate);
            if fun_data.has_callback(self.isolate) {
                let entry_point = fun_data.callback(IsolateForSandbox::from_isolate(self.isolate));
                let fun_name = <DirectHandle<String>>::from_handle(SharedFunctionInfo::debug_name(
                    self.isolate,
                    shared,
                    AllowAllocation::new(true),
                ));
                if !self.listener.is_null() {
                    self.listener.callback_event(DirectHandle::from_direct_handle(fun_name), entry_point);
                } else {
                    self.isolate
                        .logger()
                        .callback_event(<DirectHandle<name::Name>>::from_direct_handle(fun_name), entry_point);
                }
                // Fast API function.
                let c_functions_count = fun_data.get_c_functions_count();
                for i in 0..c_functions_count {
                    if !self.listener.is_null() {
                        self.listener.callback_event(
                            DirectHandle::from_direct_handle(fun_name),
                            fun_data.get_c_function(i).address,
                        );
                    } else {
                        self.isolate.logger().callback_event(
                            <DirectHandle<name::Name>>::from_direct_handle(fun_name),
                            fun_data.get_c_function(i).address,
                        );
                    }
                }
            }
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/logging/log.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
