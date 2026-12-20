// Copyright 2006-2009 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/log-inl.h, src/logging/log.cc, src/logging/log.h

use crate::builtin_definitions::builtin;
use crate::imports::{fwrite, setvbuf};
use crate::include::{v8_isolate, v8_profiler};
use crate::include::v8_callbacks::{
    JitCodeEvent, JitCodeEventCodeType, JitCodeEventEventType, JitCodeEventOptions, JitCodeEventPositionType,
    LogEventStatus, line_info_t, wasm_source_info_t,
};
use crate::include::v8_internal::{KB, NULL_ADDRESS, WrappedIteratorWasmModuleObject};
use crate::include::v8_local_handle::Local;
use crate::include::v8_profiler::{CodeEventHandler, CodeEventType};
use crate::include::v8_script::UnboundScript;
use crate::include::v8_unwinder::{RegisterState, StateTag, is_idle};
use crate::lib::atomic::{AtomicBool, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl};
use crate::lib::functional::EqualToSharedFunctionInfo;
use crate::lib::ios::{dec, hex, ios_base};
use crate::lib::memory::{
    ConstructWithIsolate, Delete, UniquePtrArray_2, allocator, default_delete, eq_unique_ptr, make_unique,
    make_unique_2, make_unique_isolate, make_unique_with_args_move_4, unique_ptr,
};
use crate::lib::optional::{NULLOPT, OptionalBytecodeOffsetIterator, OptionalMoveBaseVMStateLOGGING, optional, optional_2};
use crate::lib::ostream::{ostream, print_i8, print_str};
use crate::lib::set::SetI32Allocator;
use crate::lib::span::span;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::{__tree_node_2, ne_tree_const_iterator};
use crate::lib::unordered_set::UnorderedSetSharedFunctionInfo;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorSharedFunctionInfoPair, vector};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::api::api::to_api_handle;
use crate::src::base::lazy_instance;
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
use crate::src::base::strings::sn_print_f;
use crate::src::base::strong_alias::{AllowAllocation, SafeHeapObjectSize};
use crate::src::base::thread_id::ThreadId;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::baseline::bytecode_offset_iterator::BytecodeOffsetIterator;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::bailout_reason::get_bailout_reason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::source_position::{InliningPosition, SourcePosition};
use crate::src::codegen::source_position_table::{FunctionEntryFilter, IterationFilter, SourcePositionTableIterator};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{ACQUIRE_LOAD, DeoptimizeKind, ScriptEventType};
use crate::src::copies::lib::memory::{
    make_unique_jit_logger, make_unique_low_level_logger, make_unique_sampling_thread, make_unique_ticker,
};
use crate::src::deoptimizer::deoptimize_reason::deoptimize_reason_to_string;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::diagnostics::perf_jit::PerfJitLogger;
use crate::src::execution::isolate::{Isolate, PerIsolateThreadData};
use crate::src::execution::v8threads::ThreadManager;
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle, HandleScope, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::combined_heap::CombinedHeapObjectIterator;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{Heap, HeapObjectIterator, HeapObjectsFiltering};
use crate::src::heap::heap_layout::TrustedHeapLayout;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::init::v8::V8;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::{CodeTag, LogEventListener, LogEventListenerEvent, Logger};
use crate::src::logging::log_file::{LogFile, LogFileMessageBuilder, LogSeparator, PrintLogEventListenerEvent};
use crate::src::logging::tracing_flags::RUNTIME_STATS;
use crate::src::objects::name;
use crate::src::objects::abstract_code::{AbstractCode, eq};
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, checked_cast_tagged, try_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{
    CodeKind, code_kind_is_builtin_or_js_function, code_kind_to_marker, code_kind_to_string,
};
use crate::src::objects::deoptimization_data::DeoptimizationData;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::{
    HeapObject, is_accessor_info_heap_object, is_code_heap_object, is_js_function_heap_object, is_map_heap_object,
    is_name, is_name_heap_object, is_script, is_script_heap_object, is_shared_function_info_heap_object, is_string,
    is_string_heap_object, is_wasm_module_object_heap_object,
};
use crate::src::objects::instance_type::{is_bytecode_array, is_code};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::map::Map;
use crate::src::objects::name::Symbol;
use crate::src::objects::object_predicates::{is_number, is_smi_object};
use crate::src::objects::objects::{CastTraitsCode, Object};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_inaccessible, is_undefined};
use crate::src::objects::pod_array::PodArrayBase;
use crate::src::objects::script::{OffsetFlag, Script, ScriptIterator, ScriptPositionInfo, ScriptType};
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfoScriptIterator};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::Union;
use crate::src::profiler::tick_sample::{RecordCEntryFrame, TickSample};
use crate::src::sandbox::hardware_support::hardware_sandboxing_disabled_or_supports_signal_delivery_in_sandbox;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::snapshot::deserializer::{MapCreate, MapDetails, ScriptDetails, ScriptEvent};
use crate::src::tracing::tracing_category_observer::TracingCategoryObserver;
use crate::src::utils::memcopy::mem_copy;
use crate::src::utils::ostreams::AsHex;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeKind};
use crate::src::wasm::wasm_engine::{
    WasmEngine, get_wasm_engine, get_wasm_import_wrapper_cache, get_wasm_stack_entry_wrapper_cache,
};
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
use crate::src::wasm::wasm_module::WasmFunction;
use crate::src::wasm::wasm_module_sourcemap::WasmModuleSourceMap;
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::wasm::wasm_stack_wrapper_cache::{StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash};
use crate::src::wasm::wasm_tier::execution_tier_to_string;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperCache;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::Platform;

macro_rules! log {
    ($isolate:expr, $map:expr) => {
        if crate::src::flags::flags::V8_FLAGS.log.to_bool() {
            crate::src::logging::log::V8FileLogger::map_details(crate::src::execution::isolate::Isolate::v8_file_logger($isolate), $map.deref());
        }
    };
    ($isolate:expr, $map:expr, $result:expr, $reason:expr, $maybe_name:expr, $name:expr) => {
        if crate::src::flags::flags::V8_FLAGS.log.to_bool() {
            crate::src::logging::log::V8FileLogger::map_event(crate::src::execution::isolate::Isolate::v8_file_logger($isolate), c"ReplaceDescriptors".as_ptr(), $map, crate::src::handles::handles::DirectHandle::<crate::src::objects::map::Map>::from_handle($result), $reason, if $maybe_name.is_null() { crate::src::handles::handles::DirectHandle::<crate::src::objects::heap_object::HeapObject>::new() } else { crate::src::handles::handles::DirectHandle::<crate::src::objects::heap_object::HeapObject>::from_direct_handle_name($name) });
        }
    };
}
pub(crate) use log;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExistingCodeLogger {
    pub isolate: *mut Isolate,
    pub listener: *mut LogEventListener,
}

impl ExistingCodeLogger {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, listener: *mut LogEventListener) -> Self { Self { isolate, listener } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8FileLogger {
    pub base: LogEventListener,
    pub isolate: *mut Isolate,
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
    pub logged_source_code: SetI32Allocator,
    pub next_source_info_id: u32,
    /// Guards against multiple calls to TearDown() that can happen in some tests.
    /// 'true' between SetUp() and TearDown().
    pub is_initialized: bool,
    pub existing_code_logger: ExistingCodeLogger,
    pub timer: ElapsedTimer,
}

impl V8FileLogger {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const V8FileLoggerVtable)).delete)(this) }

    #[inline]
    pub unsafe fn native_context_move_event(this: *mut Self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn weak_code_clear_event(this: *mut Self) {}

    #[inline(never)]
    pub unsafe fn call_event_logger_internal(
        isolate: *mut Isolate,
        name: *const i8,
        se: LogEventStatus,
        expose_to_api: bool,
    ) {
        if V8_FLAGS.log.to_bool() {
            Self::timer_event(Isolate::v8_file_logger(isolate), se, name);
        }
        if Isolate::event_logger(isolate).is_some() {
            rt::known(Isolate::event_logger(isolate))(name, se as i32);
        }
    }

    #[inline(always)]
    pub unsafe fn call_event_logger(isolate: *mut Isolate, name: *const i8, se: LogEventStatus, expose_to_api: bool) {
        if V8_FLAGS.log_timer_events.to_bool() {
            Self::call_event_logger_internal(isolate, name, se, expose_to_api);
        }
    }

    #[inline]
    pub unsafe fn is_listening_to_code_events(this: *mut Self) -> bool {
        // V8_ENABLE_ETW_STACK_WALKING
        Self::is_logging(this)
            || !eq_unique_ptr::<JitLogger, default_delete<JitLogger>>(
                (*this).jit_logger,
                std::ptr::null_mut::<rt::c_void>(),
            )
    }

    #[inline]
    pub unsafe fn allows_code_compaction(this: *mut Self) -> bool { true }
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
    pub code_create_event_5: unsafe fn(*mut V8FileLogger, u8, *const WasmCode, ConstVector<i8>, string_view, i32, i32),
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
    type_info: std::ptr::null(),
    slots: V8FileLoggerVtable {
        destroy: V8FileLogger::destroy,
        delete: |p0| unsafe {
            V8FileLogger::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        code_create_event: |p0, p1, p2, p3| unsafe {
            V8FileLogger::code_create_event(p0, CodeTag::from_raw(p1), rt::same_bytes(p2), p3)
        },
        code_create_event_2: |p0, p1, p2, p3| unsafe {
            V8FileLogger::code_create_event_name(p0, CodeTag::from_raw(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
            V8FileLogger::code_create_event_shared_function_info(
                p0,
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            V8FileLogger::code_create_event_shared_function_info_with_line(
                p0,
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            V8FileLogger::code_create_event_wasm_code(p0, CodeTag::from_raw(p1), p2, p3, p4, p5, p6)
        },
        callback_event: |p0, p1, p2| unsafe { V8FileLogger::callback_event(p0, rt::same_bytes(p1), p2) },
        getter_callback_event: |p0, p1, p2| unsafe { V8FileLogger::getter_callback_event(p0, rt::same_bytes(p1), p2) },
        setter_callback_event: |p0, p1, p2| unsafe { V8FileLogger::setter_callback_event(p0, rt::same_bytes(p1), p2) },
        regexp_code_create_event: |p0, p1, p2, p3| unsafe {
            V8FileLogger::regexp_code_create_event(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        code_move_event: |p0, p1, p2| unsafe {
            V8FileLogger::code_move_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        bytecode_move_event: |p0, p1, p2| unsafe {
            V8FileLogger::bytecode_move_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        shared_function_info_move_event: V8FileLogger::shared_function_info_move_event,
        native_context_move_event: V8FileLogger::native_context_move_event,
        code_moving_gc_event: V8FileLogger::code_moving_gc_event,
        code_disable_opt_event: |p0, p1, p2| unsafe {
            V8FileLogger::code_disable_opt_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        code_deopt_event: |p0, p1, p2, p3, p4| unsafe {
            V8FileLogger::code_deopt_event(p0, rt::same_bytes(p1), DeoptimizeKind::from_raw(p2), p3, p4)
        },
        code_dependency_change_event: |p0, p1, p2, p3| unsafe {
            V8FileLogger::code_dependency_change_event(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
        },
        weak_code_clear_event: V8FileLogger::weak_code_clear_event,
        is_listening_to_code_events: V8FileLogger::is_listening_to_code_events,
        allows_code_compaction: V8FileLogger::allows_code_compaction,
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
rt::forward!(TimerEventCompileCode as Name: name() -> *const i8 = Self::name);
rt::forward!(TimerEventCompileCodeBackground as ExposeToApi: expose_to_api() -> bool = Self::expose_to_api);
rt::forward!(TimerEventCompileCodeBackground as Name: name() -> *const i8 = Self::name);
rt::forward!(TimerEventCompileFullCode as ExposeToApi: expose_to_api() -> bool = Self::expose_to_api);
rt::forward!(TimerEventCompileFullCode as Name: name() -> *const i8 = Self::name);
rt::forward!(TimerEventCompileIgnition as ExposeToApi: expose_to_api() -> bool = Self::expose_to_api);
rt::forward!(TimerEventCompileIgnition as Name: name() -> *const i8 = Self::name);
rt::forward!(TimerEventDeoptimizeCode as ExposeToApi: expose_to_api() -> bool = Self::expose_to_api);
rt::forward!(TimerEventDeoptimizeCode as Name: name() -> *const i8 = Self::name);
rt::forward!(TimerEventExecute as ExposeToApi: expose_to_api() -> bool = Self::expose_to_api);
rt::forward!(TimerEventExecute as Name: name() -> *const i8 = Self::name);
rt::forward!(TimerEventOptimizeCode as ExposeToApi: expose_to_api() -> bool = Self::expose_to_api);
rt::forward!(TimerEventOptimizeCode as Name: name() -> *const i8 = Self::name);
rt::forward!(TimerEventRecompileConcurrent as ExposeToApi: expose_to_api() -> bool = Self::expose_to_api);
rt::forward!(TimerEventRecompileConcurrent as Name: name() -> *const i8 = Self::name);
rt::forward!(TimerEventRecompileSynchronous as ExposeToApi: expose_to_api() -> bool = Self::expose_to_api);
rt::forward!(TimerEventRecompileSynchronous as Name: name() -> *const i8 = Self::name);

impl TimerEventCompileCode {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name() -> *const i8 { c"V8.CompileCode".as_ptr() }
}

impl TimerEventCompileCodeBackground {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name() -> *const i8 { c"V8.CompileCodeBackground".as_ptr() }
}

impl TimerEventCompileFullCode {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name() -> *const i8 { c"V8.CompileFullCode".as_ptr() }
}

impl TimerEventCompileIgnition {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name() -> *const i8 { c"V8.CompileIgnition".as_ptr() }
}

impl TimerEventDeoptimizeCode {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name() -> *const i8 { c"V8.DeoptimizeCode".as_ptr() }
}

impl TimerEventExecute {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name() -> *const i8 { c"V8.Execute".as_ptr() }
}

impl TimerEventOptimizeCode {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name() -> *const i8 { c"V8.OptimizeCode".as_ptr() }
}

impl TimerEventRecompileConcurrent {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name() -> *const i8 { c"V8.RecompileConcurrent".as_ptr() }
}

impl TimerEventRecompileSynchronous {
    #[inline]
    pub unsafe fn expose_to_api() -> bool { true }

    #[inline]
    pub unsafe fn name() -> *const i8 { c"V8.RecompileSynchronous".as_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimerEventScope<TimerEvent> {
    pub isolate: *mut Isolate,
    pub _of: std::marker::PhantomData<TimerEvent>,
}

impl<TimerEvent: Copy> TimerEventScope<TimerEvent> {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self
    where
        TimerEvent: Name + ExposeToApi,
    {
        let mut this = Self { isolate, _of: std::marker::PhantomData };
        Self::log_timer_event(&raw mut this, LogEventStatus::Start);
        this
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate)
    where
        TimerEvent: Name + ExposeToApi,
    {
        (*this).isolate = isolate;
        Self::log_timer_event(this, LogEventStatus::Start);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        TimerEvent: Name + ExposeToApi,
    {
        Self::log_timer_event(this, LogEventStatus::End);
    }

    pub unsafe fn log_timer_event(this: *mut Self, se: LogEventStatus)
    where
        TimerEvent: Name + ExposeToApi,
    {
        V8FileLogger::call_event_logger(
            (*this).isolate,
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
    unsafe fn destroy(this: *mut TimerEventScope<TimerEvent>) { TimerEventScope::<TimerEvent>::destroy(this) }
}

/// Abstract
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventLogger {
    pub base: LogEventListener,
    pub isolate: *mut Isolate,
    pub name_buffer: unique_ptr<CodeEventLoggerNameBuffer, default_delete<CodeEventLoggerNameBuffer>>,
}

impl CodeEventLogger {
    #[inline]
    pub unsafe fn callback_event(this: *mut Self, name: DirectHandle<name::Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn getter_callback_event(this: *mut Self, name: DirectHandle<name::Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn setter_callback_event(this: *mut Self, name: DirectHandle<name::Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn shared_function_info_move_event(this: *mut Self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn native_context_move_event(this: *mut Self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn code_moving_gc_event(this: *mut Self) {}

    #[inline]
    pub unsafe fn code_deopt_event(
        this: *mut Self,
        code: DirectHandle<Code>,
        kind: DeoptimizeKind,
        pc: usize,
        fp_to_sp_delta: i32,
    ) {
    }

    #[inline]
    pub unsafe fn code_dependency_change_event(
        this: *mut Self,
        code: Tagged<Code>,
        sfi: Tagged<SharedFunctionInfo>,
        reason: *const i8,
    ) {
    }

    #[inline]
    pub unsafe fn weak_code_clear_event(this: *mut Self) {}

    #[inline]
    pub unsafe fn is_listening_to_code_events(this: *mut Self) -> bool { true }

    #[inline(always)]
    pub unsafe fn log_recorded_buffer_abstract_code(
        this: *mut Self,
        code: Tagged<AbstractCode>,
        maybe_shared: MaybeDirectHandle<SharedFunctionInfo>,
        name: *const i8,
        length: usize,
    ) {
        ((**(this as *const *const CodeEventLoggerVtable)).log_recorded_buffer)(
            this,
            rt::same_bytes(code),
            rt::same_bytes(maybe_shared),
            name,
            length,
        )
    }

    #[inline(always)]
    pub unsafe fn log_recorded_buffer(this: *mut Self, code: *const WasmCode, name: *const i8, length: usize) {
        ((**(this as *const *const CodeEventLoggerVtable)).log_recorded_buffer_2)(this, code, name, length)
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
    pub code_create_event_5:
        unsafe fn(*mut CodeEventLogger, u8, *const WasmCode, ConstVector<i8>, string_view, i32, i32),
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
    type_info: std::ptr::null(),
    slots: CodeEventLoggerVtable {
        destroy: CodeEventLogger::destroy,
        delete: |p0| unsafe {
            CodeEventLogger::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        code_create_event: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::code_create_event(p0, CodeTag::from_raw(p1), rt::same_bytes(p2), p3)
        },
        code_create_event_2: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::code_create_event_name(p0, CodeTag::from_raw(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::code_create_event_shared_function_info(
                p0,
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::code_create_event_shared_function_info_with_line(
                p0,
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::code_create_event_wasm_code(p0, CodeTag::from_raw(p1), p2, p3, p4, p5, p6)
        },
        callback_event: |p0, p1, p2| unsafe { CodeEventLogger::callback_event(p0, rt::same_bytes(p1), p2) },
        getter_callback_event: |p0, p1, p2| unsafe {
            CodeEventLogger::getter_callback_event(p0, rt::same_bytes(p1), p2)
        },
        setter_callback_event: |p0, p1, p2| unsafe {
            CodeEventLogger::setter_callback_event(p0, rt::same_bytes(p1), p2)
        },
        regexp_code_create_event: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::regexp_code_create_event(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        code_move_event: |p0, p1, p2| rt::pure_virtual(),
        bytecode_move_event: |p0, p1, p2| rt::pure_virtual(),
        shared_function_info_move_event: CodeEventLogger::shared_function_info_move_event,
        native_context_move_event: CodeEventLogger::native_context_move_event,
        code_moving_gc_event: CodeEventLogger::code_moving_gc_event,
        code_disable_opt_event: |p0, p1, p2| rt::pure_virtual(),
        code_deopt_event: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::code_deopt_event(p0, rt::same_bytes(p1), DeoptimizeKind::from_raw(p2), p3, p4)
        },
        code_dependency_change_event: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::code_dependency_change_event(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
        },
        weak_code_clear_event: CodeEventLogger::weak_code_clear_event,
        is_listening_to_code_events: CodeEventLogger::is_listening_to_code_events,
        allows_code_compaction: |p0| unsafe { LogEventListener::allows_code_compaction(p0 as *mut LogEventListener) },
        log_recorded_buffer: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        log_recorded_buffer_2: |p0, p1, p2, p3| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEvent {
    pub isolate: *mut Isolate,
    pub code_start_address: usize,
    pub code_size: usize,
    pub function_name: DirectHandle<String>,
    pub script_name: DirectHandle<String>,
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
            isolate: std::ptr::null_mut::<Isolate>(),
            code_start_address: 0,
            code_size: 0,
            function_name: DirectHandle::<String>::new(),
            script_name: DirectHandle::<String>::new(),
            script_line: 0,
            script_column: 0,
            code_type: CodeEventType::UnknownType,
            comment: std::ptr::null::<i8>(),
            previous_code_start_address: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalLogEventListener {
    pub base: LogEventListener,
    pub is_listening: bool,
    pub isolate: *mut Isolate,
    pub code_event_handler: *mut CodeEventHandler,
}

impl ExternalLogEventListener {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ExternalLogEventListenerVtable)).delete)(this) }

    #[inline]
    pub unsafe fn callback_event(this: *mut Self, name: DirectHandle<name::Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn getter_callback_event(this: *mut Self, name: DirectHandle<name::Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn setter_callback_event(this: *mut Self, name: DirectHandle<name::Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn shared_function_info_move_event(this: *mut Self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn native_context_move_event(this: *mut Self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn code_disable_opt_event(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
    }

    #[inline]
    pub unsafe fn code_moving_gc_event(this: *mut Self) {}

    #[inline]
    pub unsafe fn code_deopt_event(
        this: *mut Self,
        code: DirectHandle<Code>,
        kind: DeoptimizeKind,
        pc: usize,
        fp_to_sp_delta: i32,
    ) {
    }

    #[inline]
    pub unsafe fn code_dependency_change_event(
        this: *mut Self,
        code: Tagged<Code>,
        sfi: Tagged<SharedFunctionInfo>,
        reason: *const i8,
    ) {
    }

    #[inline]
    pub unsafe fn weak_code_clear_event(this: *mut Self) {}

    #[inline]
    pub unsafe fn is_listening_to_code_events(this: *mut Self) -> bool { true }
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
        unsafe fn(*mut ExternalLogEventListener, u8, *const WasmCode, ConstVector<i8>, string_view, i32, i32),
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
        type_info: std::ptr::null(),
        slots: ExternalLogEventListenerVtable {
            destroy: ExternalLogEventListener::destroy,
            delete: |p0| unsafe {
                ExternalLogEventListener::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            code_create_event: |p0, p1, p2, p3| unsafe {
                ExternalLogEventListener::code_create_event(p0, CodeTag::from_raw(p1), rt::same_bytes(p2), p3)
            },
            code_create_event_2: |p0, p1, p2, p3| unsafe {
                ExternalLogEventListener::code_create_event_name(
                    p0,
                    CodeTag::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
                ExternalLogEventListener::code_create_event_shared_function_info(
                    p0,
                    CodeTag::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                ExternalLogEventListener::code_create_event_shared_function_info_with_line(
                    p0,
                    CodeTag::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    p5,
                    p6,
                )
            },
            code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                ExternalLogEventListener::code_create_event_wasm_code(p0, CodeTag::from_raw(p1), p2, p3, p4, p5, p6)
            },
            callback_event: |p0, p1, p2| unsafe {
                ExternalLogEventListener::callback_event(p0, rt::same_bytes(p1), p2)
            },
            getter_callback_event: |p0, p1, p2| unsafe {
                ExternalLogEventListener::getter_callback_event(p0, rt::same_bytes(p1), p2)
            },
            setter_callback_event: |p0, p1, p2| unsafe {
                ExternalLogEventListener::setter_callback_event(p0, rt::same_bytes(p1), p2)
            },
            regexp_code_create_event: |p0, p1, p2, p3| unsafe {
                ExternalLogEventListener::regexp_code_create_event(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            code_move_event: |p0, p1, p2| unsafe {
                ExternalLogEventListener::code_move_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            bytecode_move_event: |p0, p1, p2| unsafe {
                ExternalLogEventListener::bytecode_move_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            shared_function_info_move_event: ExternalLogEventListener::shared_function_info_move_event,
            native_context_move_event: ExternalLogEventListener::native_context_move_event,
            code_moving_gc_event: ExternalLogEventListener::code_moving_gc_event,
            code_disable_opt_event: |p0, p1, p2| unsafe {
                ExternalLogEventListener::code_disable_opt_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            code_deopt_event: |p0, p1, p2, p3, p4| unsafe {
                ExternalLogEventListener::code_deopt_event(p0, rt::same_bytes(p1), DeoptimizeKind::from_raw(p2), p3, p4)
            },
            code_dependency_change_event: |p0, p1, p2, p3| unsafe {
                ExternalLogEventListener::code_dependency_change_event(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
            },
            weak_code_clear_event: ExternalLogEventListener::weak_code_clear_event,
            is_listening_to_code_events: ExternalLogEventListener::is_listening_to_code_events,
            allows_code_compaction: |p0| unsafe {
                LogEventListener::allows_code_compaction(p0 as *mut LogEventListener)
            },
        },
    },));

impl V8FileLogger {
    // Include the non-inl header before the rest of the headers.

    /// Converts tag to a corresponding NATIVE_... if the script is native.
    #[inline(always)]
    pub unsafe fn to_native_by_script(tag: CodeTag, script: Tagged<Script>) -> CodeTag {
        if !matches!(Script::type_(script.arrow()), ScriptType::Native) {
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
    unsafe fn name() -> *const i8;
}

pub static LOG_EVENTS_NAMES: rt::Global<[*const i8; 9]> = rt::Global::new([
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

pub static CODE_TAG_NAMES: rt::Global<[*const i8; 11]> = rt::Global::new([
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

pub unsafe fn print_code_tag(os: *mut ostream, tag: CodeTag) -> *mut ostream {
    print_str(os, *(CODE_TAG_NAMES.p() as *mut *const i8).offset(tag as isize));
    os
}

rt::forward!(*mut ostream as PrintLogEventListenerEvent<CodeTag>: print_log_event_listener_event(os: Self, tag: CodeTag) -> Self = print_code_tag);

pub unsafe fn print_log_event_listener_event(os: *mut ostream, event: LogEventListenerEvent) -> *mut ostream {
    print_str(os, *(LOG_EVENTS_NAMES.p() as *mut *const i8).offset(event as isize));
    os
}

rt::forward!(*mut ostream as PrintLogEventListenerEvent<LogEventListenerEvent>: print_log_event_listener_event(os: Self, event: LogEventListenerEvent) -> Self = print_log_event_listener_event);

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
) -> *const i8 {
    let mut kind = AbstractCode::kind(code.arrow());
    // We record interpreter trampoline builtin copies as having the
    // "interpreted" marker.
    if V8_FLAGS.interpreted_frames_native_stack.to_bool()
        && matches!(kind, CodeKind::BUILTIN)
        && AbstractCode::has_instruction_stream(code.arrow())
        && AbstractCode::builtin_id(code.arrow()) == builtin::InterpreterEntryTrampoline
    {
        kind = CodeKind::INTERPRETED_FUNCTION;
    }
    if SharedFunctionInfo::all_optimization_disabled(shared.arrow()) && matches!(kind, CodeKind::INTERPRETED_FUNCTION) {
        return rt::EMPTY.as_ptr();
    }
    code_kind_to_marker(
        kind,
        AbstractCode::is_context_specialized(code.arrow()),
        AbstractCode::osr_offset(code.arrow()),
    )
}

pub unsafe fn compute_marker(code: *const WasmCode) -> *const i8 {
    match WasmCode::kind(code) {
        WasmCodeKind::WasmFunction => {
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
pub struct CodeEventLoggerNameBuffer {
    pub utf8_pos: usize,
    pub utf8_buffer: [i8; CodeEventLoggerNameBuffer::UTF8_BUFFER_SIZE],
}

impl CodeEventLoggerNameBuffer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { Self::reset(this); }

    #[inline]
    pub unsafe fn reset(this: *mut Self) { (*this).utf8_pos = 0; }

    #[inline]
    pub unsafe fn init(this: *mut Self, tag: CodeTag) {
        Self::reset(this);
        Self::append_bytes(this, *(CODE_TAG_NAMES.p() as *mut *const i8).offset(tag as isize));
        Self::append_byte(this, b':' as i8);
    }

    #[inline]
    pub unsafe fn append_name(this: *mut Self, name: Tagged<name::Name>) {
        if is_string_heap_object(name.base) {
            Self::append_string(this, cast::<Tagged<name::Name>, Tagged<String>, String, name::Name>(name));
        } else {
            let symbol = cast::<Tagged<name::Name>, Tagged<Symbol>, Symbol, name::Name>(name);
            Self::append_bytes(this, c"symbol(".as_ptr());
            if !is_undefined(Symbol::description(symbol.arrow()).base) {
                Self::append_bytes(this, c"\"".as_ptr());
                Self::append_string(
                    this,
                    cast::<TaggedUnion<Union<String, Undefined>>, Tagged<String>, String, Union<String, Undefined>>(
                        Symbol::description(symbol.arrow()),
                    ),
                );
                Self::append_bytes(this, c"\" ".as_ptr());
            }
            Self::append_bytes(this, c"hash ".as_ptr());
            Self::append_hex(this, name::Name::hash(symbol.arrow() as *const name::Name));
            Self::append_byte(this, b')' as i8);
        }
    }

    #[inline]
    pub unsafe fn append_string(this: *mut Self, str_: Tagged<String>) {
        if str_.base.is_null() {
            return;
        }
        let mut length: usize = 0;
        rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, c_str = String::to_c_string(str_.arrow(), &raw mut length));
        Self::append_bytes_with_size(this, c_str.get(), length);
    }

    #[inline]
    pub unsafe fn append_bytes_with_size(this: *mut Self, bytes: *const i8, mut size: usize) {
        size = size.min(Self::UTF8_BUFFER_SIZE.wrapping_sub((*this).utf8_pos));
        mem_copy(
            (&raw mut (*this).utf8_buffer as *mut i8).add((*this).utf8_pos) as *mut rt::c_void,
            bytes as *const rt::c_void,
            size,
        );
        (*this).utf8_pos = (*this).utf8_pos.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn append_bytes(this: *mut Self, bytes: *const i8) {
        let len: usize = rt::strlen(bytes);
        Self::append_bytes_with_size(this, bytes, len as i32 as usize);
    }

    #[inline]
    pub unsafe fn append_byte(this: *mut Self, c: i8) {
        if (*this).utf8_pos >= Self::UTF8_BUFFER_SIZE {
            return;
        }
        let v = (*this).utf8_pos;
        (*this).utf8_pos = v.wrapping_add(1);
        *(&raw mut (*this).utf8_buffer as *mut i8).add(v) = c;
    }

    #[inline]
    pub unsafe fn append_int(this: *mut Self, n: i32) {
        if (*this).utf8_pos >= Self::UTF8_BUFFER_SIZE {
            return;
        }
        let space = Self::UTF8_BUFFER_SIZE.wrapping_sub((*this).utf8_pos);
        let buffer = Vector::<i8>::with_data((&raw mut (*this).utf8_buffer as *mut i8).add((*this).utf8_pos), space);
        let size = sn_print_f(<span<i8>>::from_r(buffer), c"%d".as_ptr(), rt::va!(n));
        if size > 0 && (*this).utf8_pos.wrapping_add(size as usize) <= Self::UTF8_BUFFER_SIZE {
            (*this).utf8_pos = (*this).utf8_pos.wrapping_add(size as usize);
        }
    }

    #[inline]
    pub unsafe fn append_hex(this: *mut Self, n: u32) {
        if (*this).utf8_pos >= Self::UTF8_BUFFER_SIZE {
            return;
        }
        let space = Self::UTF8_BUFFER_SIZE.wrapping_sub((*this).utf8_pos);
        let buffer = Vector::<i8>::with_data((&raw mut (*this).utf8_buffer as *mut i8).add((*this).utf8_pos), space);
        let size = sn_print_f(<span<i8>>::from_r(buffer), c"%x".as_ptr(), rt::va!(n));
        if size > 0 && (*this).utf8_pos.wrapping_add(size as usize) <= Self::UTF8_BUFFER_SIZE {
            (*this).utf8_pos = (*this).utf8_pos.wrapping_add(size as usize);
        }
    }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> *const i8 { &raw mut (*this).utf8_buffer as *const i8 }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).utf8_pos }

    pub const UTF8_BUFFER_SIZE: usize = 4096;
}

rt::forward!(CodeEventLoggerNameBuffer as lazy_instance::Construct: construct(this: *mut Self) = Self::construct);

impl CodeEventLogger {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        *(this as *mut LogEventListener) = LogEventListener::new();
        (*this).base.vptr = rt::table!(CODE_EVENT_LOGGER_VTABLE);
        (*this).isolate = isolate;
        (*this).name_buffer = make_unique_2::<CodeEventLoggerNameBuffer>();
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(CODE_EVENT_LOGGER_VTABLE);
        unique_ptr::<CodeEventLoggerNameBuffer, default_delete<CodeEventLoggerNameBuffer>>::destroy_3(
            &raw mut (*this).name_buffer,
        );
        LogEventListener::destroy(this as *mut LogEventListener);
    }

    pub unsafe fn code_create_event(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        comment: *const i8,
    ) {
        CodeEventLoggerNameBuffer::init((*this).name_buffer.arrow(), tag);
        CodeEventLoggerNameBuffer::append_bytes((*this).name_buffer.arrow(), comment);
        Self::log_recorded_buffer_abstract_code(
            this,
            code.deref(),
            MaybeDirectHandle::<SharedFunctionInfo>::new(),
            CodeEventLoggerNameBuffer::get((*this).name_buffer.arrow()),
            CodeEventLoggerNameBuffer::size((*this).name_buffer.arrow()),
        );
    }

    pub unsafe fn code_create_event_name(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        name: DirectHandle<name::Name>,
    ) {
        CodeEventLoggerNameBuffer::init((*this).name_buffer.arrow(), tag);
        CodeEventLoggerNameBuffer::append_name((*this).name_buffer.arrow(), name.deref());
        Self::log_recorded_buffer_abstract_code(
            this,
            code.deref(),
            MaybeDirectHandle::<SharedFunctionInfo>::new(),
            CodeEventLoggerNameBuffer::get((*this).name_buffer.arrow()),
            CodeEventLoggerNameBuffer::size((*this).name_buffer.arrow()),
        );
    }

    pub unsafe fn code_create_event_shared_function_info(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<name::Name>,
    ) {
        CodeEventLoggerNameBuffer::init((*this).name_buffer.arrow(), tag);
        CodeEventLoggerNameBuffer::append_bytes(
            (*this).name_buffer.arrow(),
            compute_marker_shared_function_info(shared.deref(), code.deref()),
        );
        CodeEventLoggerNameBuffer::append_byte((*this).name_buffer.arrow(), b' ' as i8);
        CodeEventLoggerNameBuffer::append_name((*this).name_buffer.arrow(), script_name.deref());
        Self::log_recorded_buffer_abstract_code(
            this,
            code.deref(),
            MaybeDirectHandle::<SharedFunctionInfo>::from_direct_handle(shared),
            CodeEventLoggerNameBuffer::get((*this).name_buffer.arrow()),
            CodeEventLoggerNameBuffer::size((*this).name_buffer.arrow()),
        );
    }

    pub unsafe fn code_create_event_shared_function_info_with_line(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<name::Name>,
        line: i32,
        column: i32,
    ) {
        CodeEventLoggerNameBuffer::init((*this).name_buffer.arrow(), tag);
        CodeEventLoggerNameBuffer::append_bytes(
            (*this).name_buffer.arrow(),
            compute_marker_shared_function_info(shared.deref(), code.deref()),
        );
        CodeEventLoggerNameBuffer::append_bytes(
            (*this).name_buffer.arrow(),
            rt::scoped(SharedFunctionInfo::debug_name_c_str(shared.arrow().arrow().arrow())).0.get(),
        );
        CodeEventLoggerNameBuffer::append_byte((*this).name_buffer.arrow(), b' ' as i8);
        if is_string_heap_object(script_name.deref().base) {
            CodeEventLoggerNameBuffer::append_string(
                (*this).name_buffer.arrow(),
                cast::<Tagged<name::Name>, Tagged<String>, String, name::Name>(script_name.deref()),
            );
        } else {
            CodeEventLoggerNameBuffer::append_bytes((*this).name_buffer.arrow(), c"symbol(hash ".as_ptr());
            CodeEventLoggerNameBuffer::append_hex(
                (*this).name_buffer.arrow(),
                name::Name::hash(
                    cast::<Tagged<name::Name>, Tagged<name::Name>, name::Name, name::Name>(script_name.deref()).arrow(),
                ),
            );
            CodeEventLoggerNameBuffer::append_byte((*this).name_buffer.arrow(), b')' as i8);
        }
        CodeEventLoggerNameBuffer::append_byte((*this).name_buffer.arrow(), b':' as i8);
        CodeEventLoggerNameBuffer::append_int((*this).name_buffer.arrow(), line);
        CodeEventLoggerNameBuffer::append_byte((*this).name_buffer.arrow(), b':' as i8);
        CodeEventLoggerNameBuffer::append_int((*this).name_buffer.arrow(), column);
        Self::log_recorded_buffer_abstract_code(
            this,
            code.deref(),
            MaybeDirectHandle::<SharedFunctionInfo>::from_direct_handle(shared),
            CodeEventLoggerNameBuffer::get((*this).name_buffer.arrow()),
            CodeEventLoggerNameBuffer::size((*this).name_buffer.arrow()),
        );
    }

    pub unsafe fn code_create_event_wasm_code(
        this: *mut Self,
        tag: CodeTag,
        code: *const WasmCode,
        name: ConstVector<i8>,
        source_url: string_view,
        p5: i32,
        p6: i32,
    ) {
        CodeEventLoggerNameBuffer::init((*this).name_buffer.arrow(), tag);
        CodeEventLoggerNameBuffer::append_bytes_with_size(
            (*this).name_buffer.arrow(),
            name.begin(),
            name.length() as usize,
        );
        CodeEventLoggerNameBuffer::append_byte((*this).name_buffer.arrow(), b'-' as i8);
        if WasmCode::is_anonymous(code) {
            CodeEventLoggerNameBuffer::append_bytes((*this).name_buffer.arrow(), c"<anonymous>".as_ptr());
        } else {
            CodeEventLoggerNameBuffer::append_int((*this).name_buffer.arrow(), WasmCode::index(code));
        }
        CodeEventLoggerNameBuffer::append_byte((*this).name_buffer.arrow(), b'-' as i8);
        CodeEventLoggerNameBuffer::append_bytes(
            (*this).name_buffer.arrow(),
            execution_tier_to_string(WasmCode::tier(code)),
        );
        Self::log_recorded_buffer(
            this,
            code,
            CodeEventLoggerNameBuffer::get((*this).name_buffer.arrow()),
            CodeEventLoggerNameBuffer::size((*this).name_buffer.arrow()),
        );
    }

    pub unsafe fn regexp_code_create_event(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        escaped_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
    ) {
        // Note we don't call Init due to the required pprof demangling hack for
        // regexp patterns.
        CodeEventLoggerNameBuffer::reset((*this).name_buffer.arrow());
        // https://github.com/google/pprof/blob/4cf4322d492d108a9d6526d10844e04792982cbb/internal/symbolizer/symbolizer.go#L312.
        CodeEventLoggerNameBuffer::append_bytes((*this).name_buffer.arrow(), c"RegExp.<".as_ptr());
        CodeEventLoggerNameBuffer::append_bytes((*this).name_buffer.arrow(), c" src: '".as_ptr());
        CodeEventLoggerNameBuffer::append_string((*this).name_buffer.arrow(), escaped_source.deref());
        CodeEventLoggerNameBuffer::append_bytes((*this).name_buffer.arrow(), c"' flags: '".as_ptr());
        let flags_str = JSRegExp::string_from_flags((*this).isolate, JSRegExp::as_js_regexp_flags(flags));
        CodeEventLoggerNameBuffer::append_string((*this).name_buffer.arrow(), flags_str.deref());
        CodeEventLoggerNameBuffer::append_bytes((*this).name_buffer.arrow(), c"'".as_ptr());
        Self::log_recorded_buffer_abstract_code(
            this,
            code.deref(),
            MaybeDirectHandle::<SharedFunctionInfo>::new(),
            CodeEventLoggerNameBuffer::get((*this).name_buffer.arrow()),
            CodeEventLoggerNameBuffer::size((*this).name_buffer.arrow()),
        );
    }
}

// Linux & Darwin perf tool logging support.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfBasicLogger {
    pub base: CodeEventLogger,
}

impl PerfBasicLogger {
    #[inline]
    pub unsafe fn code_move_event(this: *mut Self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {}

    #[inline]
    pub unsafe fn bytecode_move_event(this: *mut Self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {}

    #[inline]
    pub unsafe fn code_disable_opt_event(
        this: *mut Self,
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
    pub code_create_event_5:
        unsafe fn(*mut PerfBasicLogger, u8, *const WasmCode, ConstVector<i8>, string_view, i32, i32),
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
    type_info: std::ptr::null(),
    slots: PerfBasicLoggerVtable {
        destroy: PerfBasicLogger::destroy,
        delete: |p0| unsafe {
            PerfBasicLogger::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        code_create_event: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::code_create_event(
                p0 as *mut CodeEventLogger,
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                p3,
            )
        },
        code_create_event_2: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::code_create_event_name(
                p0 as *mut CodeEventLogger,
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::code_create_event_shared_function_info(
                p0 as *mut CodeEventLogger,
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::code_create_event_shared_function_info_with_line(
                p0 as *mut CodeEventLogger,
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::code_create_event_wasm_code(
                p0 as *mut CodeEventLogger,
                CodeTag::from_raw(p1),
                p2,
                p3,
                p4,
                p5,
                p6,
            )
        },
        callback_event: |p0, p1, p2| unsafe {
            CodeEventLogger::callback_event(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        getter_callback_event: |p0, p1, p2| unsafe {
            CodeEventLogger::getter_callback_event(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        setter_callback_event: |p0, p1, p2| unsafe {
            CodeEventLogger::setter_callback_event(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        regexp_code_create_event: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::regexp_code_create_event(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        code_move_event: |p0, p1, p2| unsafe {
            PerfBasicLogger::code_move_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        bytecode_move_event: |p0, p1, p2| unsafe {
            PerfBasicLogger::bytecode_move_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        shared_function_info_move_event: |p0, p1, p2| unsafe {
            CodeEventLogger::shared_function_info_move_event(p0 as *mut CodeEventLogger, p1, p2)
        },
        native_context_move_event: |p0, p1, p2| unsafe {
            CodeEventLogger::native_context_move_event(p0 as *mut CodeEventLogger, p1, p2)
        },
        code_moving_gc_event: |p0| unsafe { CodeEventLogger::code_moving_gc_event(p0 as *mut CodeEventLogger) },
        code_disable_opt_event: |p0, p1, p2| unsafe {
            PerfBasicLogger::code_disable_opt_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        code_deopt_event: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::code_deopt_event(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                DeoptimizeKind::from_raw(p2),
                p3,
                p4,
            )
        },
        code_dependency_change_event: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::code_dependency_change_event(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                p3,
            )
        },
        weak_code_clear_event: |p0| unsafe { CodeEventLogger::weak_code_clear_event(p0 as *mut CodeEventLogger) },
        is_listening_to_code_events: |p0| unsafe {
            CodeEventLogger::is_listening_to_code_events(p0 as *mut CodeEventLogger)
        },
        allows_code_compaction: |p0| unsafe { LogEventListener::allows_code_compaction(p0 as *mut LogEventListener) },
        log_recorded_buffer: |p0, p1, p2, p3, p4| unsafe {
            PerfBasicLogger::log_recorded_buffer_abstract_code(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
        },
        log_recorded_buffer_2: PerfBasicLogger::log_recorded_buffer,
    },
},));

impl PerfBasicLogger {
    /// Extra space for the "perf-%d.map" filename, including the PID.
    pub const FILENAME_BUFFER_PADDING: i32 = 32;

    pub unsafe fn get_file_mutex() -> *mut LazyRecursiveMutex { FILE_MUTEX.p() }
}

pub static FILE_MUTEX: rt::Global<LazyRecursiveMutex> = rt::Global::zeroed();

/// The following static variables are protected by
/// PerfBasicLogger::get_file_mutex().
pub static REFERENCE_COUNT: rt::Global<usize> = rt::Global::new(0);

pub static PERF_OUTPUT_HANDLE: rt::Global<*mut IOFILE> = rt::Global::new(std::ptr::null_mut::<IOFILE>());

impl PerfBasicLogger {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        CodeEventLogger::construct(this as *mut CodeEventLogger, isolate);
        (*this).base.base.vptr = rt::table!(PERF_BASIC_LOGGER_VTABLE);
        let _guard_file =
            rt::scoped(RecursiveMutexGuard::new(LazyRecursiveMutex::pointer::<16>(Self::get_file_mutex())));
        let process_id_ = OS::get_current_process_id();
        *REFERENCE_COUNT.p() = (*REFERENCE_COUNT.p()).wrapping_add(1);
        // If this is the first logger, open the file.
        if *REFERENCE_COUNT.p() == 1 {
            check_null!(*PERF_OUTPUT_HANDLE.p(), c"(perf_output_handle_) == nullptr");
            rt::check!(
                !V8_FLAGS.perf_basic_prof_path.to_str().is_null(),
                v8_fatal,
                c"(v8_flags.perf_basic_prof_path) != nullptr"
            );
            let base_dir = V8_FLAGS.perf_basic_prof_path.to_str();
            // Open the perf JIT dump file.
            let mut perf_dump_name = rt::room!(UniqueArray<i8>);
            <UniqueArray<i8>>::new_for_overwrite(
                &raw mut perf_dump_name,
                rt::strlen(base_dir).wrapping_add(Self::FILENAME_BUFFER_PADDING as usize),
            );
            let _perf_dump_name = rt::guard(&raw mut perf_dump_name);
            let size = sn_print_f(
                <UniqueArray<i8>>::as_span(&raw const perf_dump_name),
                c"%s/perf-%d.map".as_ptr(),
                rt::va!(base_dir, process_id_),
            );
            check_ne!(size, -1, c"size != -1");
            *PERF_OUTPUT_HANDLE.p() =
                OS::f_open(<UniqueArray<i8>>::begin(&raw const perf_dump_name), *LOG_FILE_OPEN_MODE.p());
            if !!(*PERF_OUTPUT_HANDLE.p()).is_null() {
                fatal_no_security_impact(c"perf_output_handle_ != nullptr".as_ptr(), rt::va!());
            }
            setvbuf(*PERF_OUTPUT_HANDLE.p(), std::ptr::null_mut::<i8>(), 1, 0);
        }
    }
}

rt::forward!(PerfBasicLogger as ConstructWithIsolate<Isolate>: construct(this: *mut Self, isolate: *mut Isolate) = Self::construct);

impl PerfBasicLogger {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const PerfBasicLoggerVtable)).delete)(this) }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(PERF_BASIC_LOGGER_VTABLE);
        {
            let _guard_file =
                rt::scoped(RecursiveMutexGuard::new(LazyRecursiveMutex::pointer::<16>(Self::get_file_mutex())));
            *REFERENCE_COUNT.p() = (*REFERENCE_COUNT.p()).wrapping_sub(1);
            // If this was the last logger, close the file.
            if *REFERENCE_COUNT.p() == 0 {
                check_not_null!(*PERF_OUTPUT_HANDLE.p(), c"(perf_output_handle_) != nullptr");
                fclose(*PERF_OUTPUT_HANDLE.p());
                *PERF_OUTPUT_HANDLE.p() = std::ptr::null_mut::<IOFILE>();
            }
        }
        CodeEventLogger::destroy(this as *mut CodeEventLogger);
    }
}

rt::forward!(PerfBasicLogger as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl PerfBasicLogger {
    pub unsafe fn write_log_recorded_buffer(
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
        OS::f_print(*PERF_OUTPUT_HANDLE.p(), c"%lx %zx %.*s\n".as_ptr(), rt::va!(address, size, int_name_length, name));
    }

    pub unsafe fn log_recorded_buffer_abstract_code(
        this: *mut Self,
        code: Tagged<AbstractCode>,
        p2: MaybeDirectHandle<SharedFunctionInfo>,
        name: *const i8,
        length: usize,
    ) {
        if V8_FLAGS.perf_basic_prof_only_functions.to_bool()
            && !code_kind_is_builtin_or_js_function(AbstractCode::kind(code.arrow()))
        {
            return;
        }
        Self::write_log_recorded_buffer(
            this,
            AbstractCode::instruction_start(code.arrow()),
            AbstractCode::instruction_size(code.arrow()) as usize,
            name,
            length,
        );
    }

    pub unsafe fn log_recorded_buffer(this: *mut Self, code: *const WasmCode, name: *const i8, length: usize) {
        Self::write_log_recorded_buffer(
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
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        *(this as *mut LogEventListener) = LogEventListener::new();
        (*this).base.vptr = rt::table!(EXTERNAL_LOG_EVENT_LISTENER_VTABLE);
        (*this).is_listening = false;
        (*this).isolate = isolate;
        (*this).code_event_handler = std::ptr::null_mut::<CodeEventHandler>();
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(EXTERNAL_LOG_EVENT_LISTENER_VTABLE);
        if (*this).is_listening {
            Self::stop_listening(this);
        }
        LogEventListener::destroy(this as *mut LogEventListener);
    }

    pub unsafe fn log_existing_code(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let mut logger = ExistingCodeLogger::new((*this).isolate, this as *mut LogEventListener);
        ExistingCodeLogger::log_builtins(&raw mut logger);
        ExistingCodeLogger::log_code_objects(&raw mut logger);
        ExistingCodeLogger::log_compiled_functions(&raw mut logger, true);
    }

    pub unsafe fn start_listening(this: *mut Self, code_event_handler: *mut CodeEventHandler) {
        if (*this).is_listening || code_event_handler.is_null() {
            return;
        }
        (*this).code_event_handler = code_event_handler;
        (*this).is_listening = Logger::add_listener(Isolate::logger((*this).isolate), this as *mut LogEventListener);
        if (*this).is_listening {
            Self::log_existing_code(this);
        }
    }

    pub unsafe fn stop_listening(this: *mut Self) {
        if !(*this).is_listening {
            return;
        }
        Logger::remove_listener(Isolate::logger((*this).isolate), this as *mut LogEventListener);
        (*this).is_listening = false;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn code_create_event(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        comment: *const i8,
    ) {
        let mut code_event = CodeEvent::new();
        code_event.code_start_address = AbstractCode::instruction_start(code.arrow().arrow().arrow());
        code_event.code_size = AbstractCode::instruction_size(code.arrow().arrow().arrow()) as usize;
        code_event.function_name = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::empty_string(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>),
        );
        code_event.script_name = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::empty_string(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>),
        );
        code_event.script_line = 0;
        code_event.script_column = 0;
        code_event.code_type = get_code_event_type_for_tag(tag);
        code_event.comment = comment;
        CodeEventHandler::handle((*this).code_event_handler, &raw mut code_event as *mut v8_profiler::CodeEvent);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn code_create_event_name(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        name: DirectHandle<name::Name>,
    ) {
        let name_string = name::Name::to_function_name((*this).isolate, name).to_handle_checked();
        let mut code_event = CodeEvent::new();
        code_event.code_start_address = AbstractCode::instruction_start(code.arrow().arrow().arrow());
        code_event.code_size = AbstractCode::instruction_size(code.arrow().arrow().arrow()) as usize;
        code_event.function_name = name_string;
        code_event.script_name = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::empty_string(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>),
        );
        code_event.script_line = 0;
        code_event.script_column = 0;
        code_event.code_type = get_code_event_type_for_tag(tag);
        code_event.comment = rt::EMPTY.as_ptr();
        CodeEventHandler::handle((*this).code_event_handler, &raw mut code_event as *mut v8_profiler::CodeEvent);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn code_create_event_shared_function_info(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        name: DirectHandle<name::Name>,
    ) {
        let name_string = name::Name::to_function_name((*this).isolate, name).to_handle_checked();
        let mut code_event = CodeEvent::new();
        code_event.code_start_address = AbstractCode::instruction_start(code.arrow().arrow().arrow());
        code_event.code_size = AbstractCode::instruction_size(code.arrow().arrow().arrow()) as usize;
        code_event.function_name = name_string;
        code_event.script_name = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::empty_string(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>),
        );
        code_event.script_line = 0;
        code_event.script_column = 0;
        code_event.code_type = get_code_event_type_for_tag(tag);
        code_event.comment = rt::EMPTY.as_ptr();
        CodeEventHandler::handle((*this).code_event_handler, &raw mut code_event as *mut v8_profiler::CodeEvent);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn code_create_event_shared_function_info_with_line(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        source: DirectHandle<name::Name>,
        line: i32,
        column: i32,
    ) {
        let name_string = name::Name::to_function_name(
            (*this).isolate,
            DirectHandle::<name::Name>::from_direct_handle(direct_handle_tagged::<Tagged<String>, String>(
                SharedFunctionInfo::name(shared.arrow().arrow().arrow()),
                (*this).isolate,
            )),
        )
        .to_handle_checked();
        let source_string = name::Name::to_function_name((*this).isolate, source).to_handle_checked();
        let mut code_event = CodeEvent::new();
        code_event.code_start_address = AbstractCode::instruction_start(code.arrow().arrow().arrow());
        code_event.code_size = AbstractCode::instruction_size(code.arrow().arrow().arrow()) as usize;
        code_event.function_name = name_string;
        code_event.script_name = source_string;
        code_event.script_line = line;
        code_event.script_column = column;
        code_event.code_type = get_code_event_type_for_tag(tag);
        code_event.comment = rt::EMPTY.as_ptr();
        CodeEventHandler::handle((*this).code_event_handler, &raw mut code_event as *mut v8_profiler::CodeEvent);
    }

    pub unsafe fn code_create_event_wasm_code(
        this: *mut Self,
        tag: CodeTag,
        code: *const WasmCode,
        name: ConstVector<i8>,
        source_url: string_view,
        code_offset: i32,
        script_id: i32,
    ) {
        // TODO(mmarchini): handle later
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn regexp_code_create_event(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        escaped_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
    ) {
        let mut code_event = CodeEvent::new();
        code_event.code_start_address = AbstractCode::instruction_start(code.arrow().arrow().arrow());
        code_event.code_size = AbstractCode::instruction_size(code.arrow().arrow().arrow()) as usize;
        code_event.function_name = escaped_source;
        code_event.script_name = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::empty_string(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>),
        );
        code_event.script_line = 0;
        code_event.script_column = 0;
        code_event.code_type = get_code_event_type_for_tag(CodeTag::RegExp);
        code_event.comment = rt::EMPTY.as_ptr();
        CodeEventHandler::handle((*this).code_event_handler, &raw mut code_event as *mut v8_profiler::CodeEvent);
    }
}

pub unsafe fn initialize_code_event(
    isolate: *mut Isolate,
    event: *mut CodeEvent,
    previous_code_start_address: usize,
    code_start_address: usize,
    code_size: i32,
) {
    (*event).previous_code_start_address = previous_code_start_address;
    (*event).code_start_address = code_start_address;
    (*event).code_size = code_size as usize;
    (*event).function_name = DirectHandle::<String>::from_handle_internalized_string(
        FactoryBase::<Factory>::empty_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    );
    (*event).script_name = DirectHandle::<String>::from_handle_internalized_string(
        FactoryBase::<Factory>::empty_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    );
    (*event).script_line = 0;
    (*event).script_column = 0;
    (*event).code_type = CodeEventType::RelocationType;
    (*event).comment = rt::EMPTY.as_ptr();
}

#[cfg(not(feature = "libv8.so"))]
impl ExternalLogEventListener {
    pub unsafe fn code_move_event(this: *mut Self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {
        let mut code_event = CodeEvent::new();
        initialize_code_event(
            (*this).isolate,
            &raw mut code_event,
            InstructionStream::instruction_start(from.arrow()),
            InstructionStream::instruction_start(to.arrow()),
            Code::instruction_size(InstructionStream::code(to.arrow(), ACQUIRE_LOAD).arrow()),
        );
        CodeEventHandler::handle((*this).code_event_handler, &raw mut code_event as *mut v8_profiler::CodeEvent);
    }

    pub unsafe fn bytecode_move_event(this: *mut Self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {
        let mut code_event = CodeEvent::new();
        initialize_code_event(
            (*this).isolate,
            &raw mut code_event,
            BytecodeArray::get_first_bytecode_address(from.arrow()),
            BytecodeArray::get_first_bytecode_address(to.arrow()),
            BytecodeArray::length(to.arrow()),
        );
        CodeEventHandler::handle((*this).code_event_handler, &raw mut code_event as *mut v8_profiler::CodeEvent);
    }
}

/// Low-level logging support.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LowLevelLogger {
    pub base: CodeEventLogger,
    pub ll_output_handle: *mut IOFILE,
}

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
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
    }

    pub const CODE_MOVING_GC_TAG: i8 = b'G' as i8;

    #[inline]
    pub unsafe fn log_write_struct<T: Copy, const N: i8>(this: *mut Self, s: *const T) {
        let tag = N;
        Self::log_write_bytes(this, &raw const tag, size_of::<i8>());
        Self::log_write_bytes(this, s as *const i8, size_of::<T>());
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
    pub code_create_event_5:
        unsafe fn(*mut LowLevelLogger, u8, *const WasmCode, ConstVector<i8>, string_view, i32, i32),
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
    type_info: std::ptr::null(),
    slots: LowLevelLoggerVtable {
        destroy: LowLevelLogger::destroy,
        delete: |p0| unsafe {
            LowLevelLogger::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        code_create_event: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::code_create_event(
                p0 as *mut CodeEventLogger,
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                p3,
            )
        },
        code_create_event_2: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::code_create_event_name(
                p0 as *mut CodeEventLogger,
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::code_create_event_shared_function_info(
                p0 as *mut CodeEventLogger,
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::code_create_event_shared_function_info_with_line(
                p0 as *mut CodeEventLogger,
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::code_create_event_wasm_code(
                p0 as *mut CodeEventLogger,
                CodeTag::from_raw(p1),
                p2,
                p3,
                p4,
                p5,
                p6,
            )
        },
        callback_event: |p0, p1, p2| unsafe {
            CodeEventLogger::callback_event(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        getter_callback_event: |p0, p1, p2| unsafe {
            CodeEventLogger::getter_callback_event(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        setter_callback_event: |p0, p1, p2| unsafe {
            CodeEventLogger::setter_callback_event(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        regexp_code_create_event: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::regexp_code_create_event(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        code_move_event: |p0, p1, p2| unsafe {
            LowLevelLogger::code_move_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        bytecode_move_event: |p0, p1, p2| unsafe {
            LowLevelLogger::bytecode_move_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        shared_function_info_move_event: |p0, p1, p2| unsafe {
            CodeEventLogger::shared_function_info_move_event(p0 as *mut CodeEventLogger, p1, p2)
        },
        native_context_move_event: |p0, p1, p2| unsafe {
            CodeEventLogger::native_context_move_event(p0 as *mut CodeEventLogger, p1, p2)
        },
        code_moving_gc_event: LowLevelLogger::code_moving_gc_event,
        code_disable_opt_event: |p0, p1, p2| unsafe {
            LowLevelLogger::code_disable_opt_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        code_deopt_event: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::code_deopt_event(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                DeoptimizeKind::from_raw(p2),
                p3,
                p4,
            )
        },
        code_dependency_change_event: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::code_dependency_change_event(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                p3,
            )
        },
        weak_code_clear_event: |p0| unsafe { CodeEventLogger::weak_code_clear_event(p0 as *mut CodeEventLogger) },
        is_listening_to_code_events: |p0| unsafe {
            CodeEventLogger::is_listening_to_code_events(p0 as *mut CodeEventLogger)
        },
        allows_code_compaction: |p0| unsafe { LogEventListener::allows_code_compaction(p0 as *mut LogEventListener) },
        log_recorded_buffer: |p0, p1, p2, p3, p4| unsafe {
            LowLevelLogger::log_recorded_buffer_abstract_code(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
        },
        log_recorded_buffer_2: LowLevelLogger::log_recorded_buffer,
    },
},));

pub static LOG_EXT: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b".ll"));

impl LowLevelLogger {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, name: *const i8) {
        CodeEventLogger::construct(this as *mut CodeEventLogger, isolate);
        (*this).base.base.vptr = rt::table!(LOW_LEVEL_LOGGER_VTABLE);
        (*this).ll_output_handle = std::ptr::null_mut::<IOFILE>();
        // Open the low-level log file.
        let len: usize = rt::strlen(name);
        let mut ll_name = rt::room!(UniqueArray<i8>);
        <UniqueArray<i8>>::new_for_overwrite(&raw mut ll_name, len.wrapping_add(rt::len(LOG_EXT.p())));
        let _ll_name = rt::guard(&raw mut ll_name);
        mem_copy(<UniqueArray<i8>>::begin(&raw const ll_name) as *mut rt::c_void, name as *const rt::c_void, len);
        mem_copy(
            <UniqueArray<i8>>::begin(&raw const ll_name).add(len) as *mut rt::c_void,
            LOG_EXT.p() as *const rt::c_void,
            rt::len(LOG_EXT.p()),
        );
        (*this).ll_output_handle = OS::f_open(<UniqueArray<i8>>::begin(&raw const ll_name), *LOG_FILE_OPEN_MODE.p());
        setvbuf((*this).ll_output_handle, std::ptr::null_mut::<i8>(), 1, 0);
        Self::log_code_info(this);
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const LowLevelLoggerVtable)).delete)(this) }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(LOW_LEVEL_LOGGER_VTABLE);
        fclose((*this).ll_output_handle);
        (*this).ll_output_handle = std::ptr::null_mut::<IOFILE>();
        CodeEventLogger::destroy(this as *mut CodeEventLogger);
    }
}

rt::forward!(LowLevelLogger as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl LowLevelLogger {
    pub unsafe fn log_code_info(this: *mut Self) {
        Self::log_write_bytes(this, LOG_CODE_INFO_ARCH.p() as *const i8, rt::len(LOG_CODE_INFO_ARCH.p()));
    }
}

pub static LOG_CODE_INFO_ARCH: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"x64"));

impl LowLevelLogger {
    pub unsafe fn log_recorded_buffer_abstract_code(
        this: *mut Self,
        code: Tagged<AbstractCode>,
        p2: MaybeDirectHandle<SharedFunctionInfo>,
        name: *const i8,
        length: usize,
    ) {
        let mut event = rt::room!(CodeCreateStruct);
        event.name_size = length as i32;
        event.code_address = AbstractCode::instruction_start(code.arrow());
        event.code_size = AbstractCode::instruction_size(code.arrow());
        Self::log_write_struct::<CodeCreateStruct, { CodeCreateStruct::TAG }>(this, &raw const event);
        Self::log_write_bytes(this, name, length);
        Self::log_write_bytes(
            this,
            AbstractCode::instruction_start(code.arrow()) as *const i8,
            AbstractCode::instruction_size(code.arrow()) as usize,
        );
    }

    pub unsafe fn log_recorded_buffer(this: *mut Self, code: *const WasmCode, name: *const i8, length: usize) {
        let mut event = rt::room!(CodeCreateStruct);
        event.name_size = length as i32;
        event.code_address = WasmCode::instruction_start(code);
        event.code_size = WasmCode::instructions(code).length();
        Self::log_write_struct::<CodeCreateStruct, { CodeCreateStruct::TAG }>(this, &raw const event);
        Self::log_write_bytes(this, name, length);
        Self::log_write_bytes(
            this,
            WasmCode::instruction_start(code) as *const i8,
            WasmCode::instructions(code).length() as usize,
        );
    }

    pub unsafe fn code_move_event(this: *mut Self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {
        let mut event = rt::room!(CodeMoveStruct);
        event.from_address = InstructionStream::instruction_start(from.arrow());
        event.to_address = InstructionStream::instruction_start(to.arrow());
        Self::log_write_struct::<CodeMoveStruct, { CodeMoveStruct::TAG }>(this, &raw const event);
    }

    pub unsafe fn bytecode_move_event(this: *mut Self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {
        let mut event = rt::room!(CodeMoveStruct);
        event.from_address = BytecodeArray::get_first_bytecode_address(from.arrow());
        event.to_address = BytecodeArray::get_first_bytecode_address(to.arrow());
        Self::log_write_struct::<CodeMoveStruct, { CodeMoveStruct::TAG }>(this, &raw const event);
    }

    pub unsafe fn log_write_bytes(this: *mut Self, bytes: *const i8, size: usize) {
        fwrite(bytes as *const rt::c_void, 1, size, (*this).ll_output_handle);
    }

    pub unsafe fn code_moving_gc_event(this: *mut Self) {
        let tag = Self::CODE_MOVING_GC_TAG;
        Self::log_write_bytes(this, &raw const tag, size_of::<i8>());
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

impl JitLogger {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const JitLoggerVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(JIT_LOGGER_VTABLE);
        Mutex::destroy(&raw mut (*this).logger_mutex);
        CodeEventLogger::destroy(this as *mut CodeEventLogger);
    }
}

rt::forward!(JitLogger as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl JitLogger {
    #[inline]
    pub unsafe fn code_disable_opt_event(
        this: *mut Self,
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
    pub code_create_event_5: unsafe fn(*mut JitLogger, u8, *const WasmCode, ConstVector<i8>, string_view, i32, i32),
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
    type_info: std::ptr::null(),
    slots: JitLoggerVtable {
        destroy: JitLogger::destroy,
        delete: |p0| unsafe {
            JitLogger::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        code_create_event: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::code_create_event(
                p0 as *mut CodeEventLogger,
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                p3,
            )
        },
        code_create_event_2: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::code_create_event_name(
                p0 as *mut CodeEventLogger,
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::code_create_event_shared_function_info(
                p0 as *mut CodeEventLogger,
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::code_create_event_shared_function_info_with_line(
                p0 as *mut CodeEventLogger,
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::code_create_event_wasm_code(
                p0 as *mut CodeEventLogger,
                CodeTag::from_raw(p1),
                p2,
                p3,
                p4,
                p5,
                p6,
            )
        },
        callback_event: |p0, p1, p2| unsafe {
            CodeEventLogger::callback_event(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        getter_callback_event: |p0, p1, p2| unsafe {
            CodeEventLogger::getter_callback_event(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        setter_callback_event: |p0, p1, p2| unsafe {
            CodeEventLogger::setter_callback_event(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        regexp_code_create_event: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::regexp_code_create_event(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        code_move_event: |p0, p1, p2| unsafe { JitLogger::code_move_event(p0, rt::same_bytes(p1), rt::same_bytes(p2)) },
        bytecode_move_event: |p0, p1, p2| unsafe {
            JitLogger::bytecode_move_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        shared_function_info_move_event: |p0, p1, p2| unsafe {
            CodeEventLogger::shared_function_info_move_event(p0 as *mut CodeEventLogger, p1, p2)
        },
        native_context_move_event: |p0, p1, p2| unsafe {
            CodeEventLogger::native_context_move_event(p0 as *mut CodeEventLogger, p1, p2)
        },
        code_moving_gc_event: |p0| unsafe { CodeEventLogger::code_moving_gc_event(p0 as *mut CodeEventLogger) },
        code_disable_opt_event: |p0, p1, p2| unsafe {
            JitLogger::code_disable_opt_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        code_deopt_event: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::code_deopt_event(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                DeoptimizeKind::from_raw(p2),
                p3,
                p4,
            )
        },
        code_dependency_change_event: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::code_dependency_change_event(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                p3,
            )
        },
        weak_code_clear_event: |p0| unsafe { CodeEventLogger::weak_code_clear_event(p0 as *mut CodeEventLogger) },
        is_listening_to_code_events: |p0| unsafe {
            CodeEventLogger::is_listening_to_code_events(p0 as *mut CodeEventLogger)
        },
        allows_code_compaction: |p0| unsafe { LogEventListener::allows_code_compaction(p0 as *mut LogEventListener) },
        log_recorded_buffer: |p0, p1, p2, p3, p4| unsafe {
            JitLogger::log_recorded_buffer_abstract_code(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
        },
        log_recorded_buffer_2: JitLogger::log_recorded_buffer,
    },
},));

impl JitLogger {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        code_event_handler: Option<unsafe fn(*const JitCodeEvent)>,
    ) {
        CodeEventLogger::construct(this as *mut CodeEventLogger, isolate);
        (*this).base.base.vptr = rt::table!(JIT_LOGGER_VTABLE);
        (*this).code_event_handler = code_event_handler;
        Mutex::construct(&raw mut (*this).logger_mutex);
    }

    pub unsafe fn log_recorded_buffer_abstract_code(
        this: *mut Self,
        code: Tagged<AbstractCode>,
        maybe_shared: MaybeDirectHandle<SharedFunctionInfo>,
        name: *const i8,
        length: usize,
    ) {
        let mut event = JitCodeEvent::new();
        event.type_ = JitCodeEventEventType::CODE_ADDED;
        event.code_start = AbstractCode::instruction_start(code.arrow()) as *mut rt::c_void;
        event.code_type = if is_code_heap_object(code.base) {
            JitCodeEventCodeType::JIT_CODE
        } else {
            JitCodeEventCodeType::BYTE_CODE
        };
        event.code_len = AbstractCode::instruction_size(code.arrow()) as usize;
        let mut shared = DirectHandle::<SharedFunctionInfo>::new();
        if maybe_shared.to_handle(&raw mut shared)
            && is_script_heap_object(SharedFunctionInfo::script(shared.arrow().arrow().arrow()))
        {
            event.script =
                to_api_handle::<UnboundScript>(DirectHandle::<Object>::from_direct_handle_shared_function_info(shared));
        } else {
            event.script = Local::<UnboundScript>::new();
        }
        (*event.name()).str_ = name;
        (*event.name()).len = length;
        event.isolate = (*this).base.isolate as *mut v8_isolate::Isolate;
        rt::known((*this).code_event_handler)(&raw const event);
    }

    pub unsafe fn log_recorded_buffer(this: *mut Self, code: *const WasmCode, name: *const i8, length: usize) {
        let mut event = JitCodeEvent::new();
        event.type_ = JitCodeEventEventType::CODE_ADDED;
        event.code_type = JitCodeEventCodeType::WASM_CODE;
        event.code_start = WasmCode::instructions(code).begin() as *mut rt::c_void;
        event.code_len = WasmCode::instructions(code).length() as usize;
        (*event.name()).str_ = name;
        (*event.name()).len = length;
        event.isolate = (*this).base.isolate as *mut v8_isolate::Isolate;
        if !WasmCode::is_anonymous(code) {
            // Skip for WasmCode::Kind::WasmToJsWrapper.
            let source_map = NativeModule::get_wasm_source_map(WasmCode::native_module(code));
            let code_ref = (*vector::<WasmFunction, allocator<WasmFunction>>::index(
                &raw const (*NativeModule::module(WasmCode::native_module(code))).functions,
                WasmCode::index(code) as usize,
            ))
            .code;
            let code_offset = code_ref.offset();
            let code_end_offset = code_ref.end_offset();
            rt::scoped!(vector<line_info_t, allocator<line_info_t>>, mapping_info = vector::<line_info_t, allocator<line_info_t>>::new());
            rt::scoped!(string, filename = string::new());
            rt::scoped!(unique_ptr<wasm_source_info_t, default_delete<wasm_source_info_t>>, wasm_source_info = unique_ptr::<wasm_source_info_t, default_delete<wasm_source_info_t>>::new());
            if !source_map.is_null()
                && WasmModuleSourceMap::is_valid(source_map)
                && WasmModuleSourceMap::has_source(source_map, code_offset as usize, code_end_offset as usize)
            {
                let mut last_line_number: usize = 0;
                {
                    rt::local!(
                        iterator = SourcePositionTableIterator::construct_with_bytes(
                            WasmCode::source_positions(code),
                            IterationFilter::JavaScriptOnly,
                            FunctionEntryFilter::SkipFunctionEntry
                        )
                    );
                    while !SourcePositionTableIterator::done(iterator) {
                        'next: {
                            let offset = (SourcePositionTableIterator::source_position(iterator).script_offset()
                                as u32)
                                .wrapping_add(code_offset);
                            if !WasmModuleSourceMap::has_valid_entry(source_map, code_offset as usize, offset as usize)
                            {
                                break 'next;
                            }
                            if string::empty(&raw const filename) {
                                {
                                    rt::temp!(t, string);
                                    WasmModuleSourceMap::get_filename(t.p(), source_map, offset as usize);
                                    string::assign_move(&raw mut filename, t.live());
                                }
                            }
                            vector::<line_info_t, allocator<line_info_t>>::push_back_move_4(
                                &raw mut mapping_info,
                                &mut line_info_t {
                                    offset: SourcePositionTableIterator::code_offset(iterator) as usize,
                                    pos: last_line_number,
                                    position_type: JitCodeEventPositionType::POSITION,
                                },
                            );
                            last_line_number =
                                WasmModuleSourceMap::get_source_line(source_map, offset as usize).wrapping_add(1);
                        }
                        SourcePositionTableIterator::advance(iterator);
                    }
                }
                unique_ptr::<wasm_source_info_t, default_delete<wasm_source_info_t>>::assign_move_unique_ptr_2(
                    &raw mut wasm_source_info,
                    &mut rt::scoped(make_unique::<
                        wasm_source_info_t,
                        unique_ptr<wasm_source_info_t, default_delete<wasm_source_info_t>>,
                    >(rt::zeroed!(wasm_source_info_t)))
                    .0,
                );
                (*wasm_source_info.arrow()).filename = string::c_str(&raw const filename);
                (*wasm_source_info.arrow()).filename_size = string::size(&raw const filename);
                (*wasm_source_info.arrow()).line_number_table_size =
                    vector::<line_info_t, allocator<line_info_t>>::size(&raw const mapping_info);
                (*wasm_source_info.arrow()).line_number_table =
                    vector::<line_info_t, allocator<line_info_t>>::data_mut(&raw mut mapping_info);
                event.wasm_source_info = wasm_source_info.get();
            }
        }
        rt::known((*this).code_event_handler)(&raw const event);
    }

    pub unsafe fn code_move_event(this: *mut Self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).logger_mutex));
        let mut code = <Tagged<Code>>::new();
        if !InstructionStream::try_get_code_unchecked(from.arrow(), &raw mut code, ACQUIRE_LOAD) {
            // Not yet fully initialized and no code_create_event has been emitted yet.
            return;
        }
        let mut event = JitCodeEvent::new();
        event.type_ = JitCodeEventEventType::CODE_MOVED;
        event.code_type = JitCodeEventCodeType::JIT_CODE;
        event.code_start = InstructionStream::instruction_start(from.arrow()) as *mut rt::c_void;
        event.code_len = Code::instruction_size(code.arrow()) as usize;
        *event.new_code_start() = InstructionStream::instruction_start(to.arrow()) as *mut rt::c_void;
        event.isolate = (*this).base.isolate as *mut v8_isolate::Isolate;
        rt::known((*this).code_event_handler)(&raw const event);
    }

    pub unsafe fn bytecode_move_event(this: *mut Self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).logger_mutex));
        let mut event = JitCodeEvent::new();
        event.type_ = JitCodeEventEventType::CODE_MOVED;
        event.code_type = JitCodeEventCodeType::BYTE_CODE;
        event.code_start = BytecodeArray::get_first_bytecode_address(from.arrow()) as *mut rt::c_void;
        event.code_len = BytecodeArray::length(from.arrow()) as usize;
        *event.new_code_start() = BytecodeArray::get_first_bytecode_address(to.arrow()) as *mut rt::c_void;
        event.isolate = (*this).base.isolate as *mut v8_isolate::Isolate;
        rt::known((*this).code_event_handler)(&raw const event);
    }

    pub unsafe fn add_code_line_pos_info_event(
        this: *mut Self,
        jit_handler_data: *mut rt::c_void,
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
        event.isolate = (*this).base.isolate as *mut v8_isolate::Isolate;
        rt::known((*this).code_event_handler)(&raw const event);
    }

    pub unsafe fn start_code_pos_info_event(this: *mut Self, code_type: JitCodeEventCodeType) -> *mut rt::c_void {
        let mut event = JitCodeEvent::new();
        event.type_ = JitCodeEventEventType::CODE_START_LINE_INFO_RECORDING;
        event.code_type = code_type;
        event.isolate = (*this).base.isolate as *mut v8_isolate::Isolate;
        rt::known((*this).code_event_handler)(&raw const event);
        event.user_data
    }

    pub unsafe fn end_code_pos_info_event(
        this: *mut Self,
        start_address: usize,
        jit_handler_data: *mut rt::c_void,
        code_type: JitCodeEventCodeType,
    ) {
        let mut event = JitCodeEvent::new();
        event.type_ = JitCodeEventEventType::CODE_END_LINE_INFO_RECORDING;
        event.code_type = code_type;
        event.code_start = start_address as *mut rt::c_void;
        event.user_data = jit_handler_data;
        event.isolate = (*this).base.isolate as *mut v8_isolate::Isolate;
        rt::known((*this).code_event_handler)(&raw const event);
    }
}

/// TODO(lpy): Keeping sampling thread inside V8 is a workaround currently,
/// the reason is to reduce code duplication during migration to sampler library,
/// sampling thread, as well as the sampler, will be moved to D8 eventually.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingThread {
    pub base: Thread,
    pub sampler: *mut Sampler,
    pub interval_microseconds: i32,
}

impl SamplingThread {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SamplingThreadVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }
}

rt::forward!(SamplingThread as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl SamplingThread {
    pub const SAMPLING_THREAD_STACK_SIZE: i32 = 64 * KB;

    #[inline]
    pub unsafe fn construct(this: *mut Self, sampler: *mut Sampler, interval_microseconds: i32) {
        Thread::construct(
            this as *mut Thread,
            &ThreadOptions::with_name(c"SamplingThread".as_ptr(), Self::SAMPLING_THREAD_STACK_SIZE),
        );
        (*this).base.vptr = rt::table!(SAMPLING_THREAD_VTABLE);
        (*this).sampler = sampler;
        (*this).interval_microseconds = interval_microseconds;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        while Sampler::is_active((*this).sampler) {
            Sampler::do_sample((*this).sampler);
            OS::sleep(TimeDelta::from_microseconds((*this).interval_microseconds as isize));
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
    type_info: std::ptr::null(),
    slots: SamplingThreadVtable {
        destroy: SamplingThread::destroy,
        delete: |p0| unsafe {
            SamplingThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: SamplingThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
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
    pub isolate: *mut Isolate,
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

impl Profiler {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ProfilerVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PROFILER_VTABLE);
        Semaphore::destroy(&raw mut (*this).buffer_semaphore);
        Thread::destroy(this as *mut Thread);
    }
}

rt::forward!(Profiler as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl Profiler {
    /// Inserts collected profiling data into buffer.
    #[inline]
    pub unsafe fn insert(this: *mut Self, sample: *mut TickSample) {
        if Self::succ(this, (*this).head) == acquire_load_i32(&raw const (*this).tail) {
            relaxed_store_i32(&raw mut (*this).overflow, true as i32);
        } else {
            *(&raw mut (*this).buffer as *mut TickSample).offset((*this).head as isize) = *sample;
            (*this).head = Self::succ(this, (*this).head);
            Semaphore::signal(&raw mut (*this).buffer_semaphore); // Tell we have an element.
        }
    }

    /// Waits for a signal and removes profiling data.
    #[inline]
    pub unsafe fn remove(this: *mut Self, sample: *mut TickSample) -> bool {
        Semaphore::wait(&raw mut (*this).buffer_semaphore); // Wait for an element.
        *sample =
            *(&raw mut (*this).buffer as *mut TickSample).offset(relaxed_load_i32(&raw const (*this).tail) as isize);
        let result = relaxed_load_i32(&raw const (*this).overflow) != 0;
        release_store_i32(&raw mut (*this).tail, Self::succ(this, relaxed_load_i32(&raw const (*this).tail)));
        relaxed_store_i32(&raw mut (*this).overflow, false as i32);
        result
    }

    /// Returns the next index in the cyclic buffer.
    #[inline]
    pub unsafe fn succ(this: *mut Self, index: i32) -> i32 { index.wrapping_add(1) % Self::BUFFER_SIZE }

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
    type_info: std::ptr::null(),
    slots: ProfilerVtable {
        destroy: Profiler::destroy,
        delete: |p0| unsafe {
            Profiler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: Profiler::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

///
/// Ticker used to provide ticks to the profiler and the sliding state
/// window.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ticker {
    pub base: Sampler,
    pub profiler: *mut Profiler,
    pub sampling_thread: unique_ptr<SamplingThread, default_delete<SamplingThread>>,
    pub per_thread_data: *mut PerIsolateThreadData,
}

impl Ticker {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, interval_microseconds: i32) {
        Sampler::construct(this as *mut Sampler, isolate as *mut v8_isolate::Isolate);
        (*this).base.vptr = rt::table!(TICKER_VTABLE);
        (*this).profiler = std::ptr::null_mut::<Profiler>();
        (*this).sampling_thread = make_unique_sampling_thread(this as *mut Sampler, interval_microseconds);
        (*this).per_thread_data = Isolate::find_per_thread_data_for_this_thread(isolate);
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TickerVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TICKER_VTABLE);
        if Sampler::is_active(this as *const Sampler) {
            Sampler::stop(this as *mut Sampler);
        }
        unique_ptr::<SamplingThread, default_delete<SamplingThread>>::destroy::<(), (), ()>(
            &raw mut (*this).sampling_thread,
        );
        Sampler::destroy(this as *mut Sampler);
    }

    #[inline]
    pub unsafe fn start(this: *mut Self) {
        // Check whether the sampler can be used. If this fails on test bots, the
        // corresponding test probably needs to be disabled in the sandbox +
        // hardware support configuration until crbug.com/429173713 is resolved.
        check!(
            hardware_sandboxing_disabled_or_supports_signal_delivery_in_sandbox(),
            c"HardwareSandboxingDisabledOrSupportsSignalDeliveryInSandbox()"
        );
        Sampler::start(this as *mut Sampler);
    }

    #[inline]
    pub unsafe fn set_profiler(this: *mut Self, profiler: *mut Profiler) {
        (*this).profiler = profiler;
        if !Sampler::is_active(this as *const Sampler) {
            Self::start(this);
        }
        Thread::start_synchronously((*this).sampling_thread.arrow() as *mut Thread);
    }

    #[inline]
    pub unsafe fn clear_profiler(this: *mut Self) {
        (*this).profiler = std::ptr::null_mut::<Profiler>();
        if Sampler::is_active(this as *const Sampler) {
            Sampler::stop(this as *mut Sampler);
        }
        Thread::join((*this).sampling_thread.arrow() as *mut Thread);
    }

    #[inline]
    pub unsafe fn sample_stack(this: *mut Self, state: *const RegisterState) {
        if (*this).profiler.is_null() {
            return;
        }
        let isolate = Sampler::isolate(this as *const Sampler) as *mut Isolate;
        if Isolate::was_locker_ever_used(isolate)
            && (!ThreadManager::is_locked_by_thread(
                Isolate::thread_manager(isolate),
                PerIsolateThreadData::thread_id((*this).per_thread_data),
            ) || !PerIsolateThreadData::thread_state((*this).per_thread_data).is_null())
        {
            return;
        }
        if matches!(Isolate::current_vm_state(isolate), StateTag::LOGGING) {
            return;
        }
        if !V8_FLAGS.prof_include_idle.to_bool() && is_idle(Isolate::current_vm_state(isolate)) {
            return;
        }
        rt::local!(sample = TickSample::construct());
        TickSample::init(
            sample,
            isolate,
            state,
            RecordCEntryFrame::IncludeCEntryFrame,
            true,
            true,
            TimeDelta::new(),
            optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT),
            std::ptr::null_mut::<rt::c_void>(),
        );
        Profiler::insert((*this).profiler, sample);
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
    type_info: std::ptr::null(),
    slots: TickerVtable {
        destroy: Ticker::destroy,
        delete: |p0| unsafe {
            Ticker::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        sample_stack: Ticker::sample_stack,
    },
},));

rt::forward!(Ticker as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl Profiler {
    ///
    /// Profiler implementation when invoking with --prof.
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"v8:Profiler".as_ptr(), 0));
        (*this).base.vptr = rt::table!(PROFILER_VTABLE);
        (*this).isolate = isolate;
        rt::construct_array(&raw mut (*this).buffer as *mut TickSample, rt::len(&raw const (*this).buffer), |e_1| {
            TickSample::construct(e_1)
        });
        (*this).head = 0;
        Semaphore::construct(&raw mut (*this).buffer_semaphore, 0);
        relaxed_store_i32(&raw mut (*this).tail, 0);
        relaxed_store_i32(&raw mut (*this).overflow, false as i32);
        relaxed_store_i32(&raw mut (*this).running, 0);
    }
}

rt::forward!(Profiler as ConstructWithIsolate<Isolate>: construct(this: *mut Self, isolate: *mut Isolate) = Self::construct);

impl Profiler {
    pub unsafe fn engage(this: *mut Self) {
        rt::object!(vector<SharedLibraryAddress, allocator<SharedLibraryAddress>>, addresses = OS::get_shared_library_addresses());
        for address in rt::each(
            vector::<SharedLibraryAddress, allocator<SharedLibraryAddress>>::begin_mut(addresses).__i,
            vector::<SharedLibraryAddress, allocator<SharedLibraryAddress>>::end_mut(addresses).__i,
        ) {
            if V8_FLAGS.log.to_bool() {
                V8FileLogger::shared_library_event(
                    Isolate::v8_file_logger((*this).isolate),
                    &raw const (*address).library_path,
                    (*address).start,
                    (*address).end,
                    (*address).aslr_slide,
                );
            }
        }
        if V8_FLAGS.log.to_bool() {
            V8FileLogger::shared_library_end(Isolate::v8_file_logger((*this).isolate));
        }
        // Start thread processing the profiler buffer.
        relaxed_store_i32(&raw mut (*this).running, 1);
        check!(Thread::start(this as *mut Thread), c"Start()");
        // Register to get ticks.
        let logger = Isolate::v8_file_logger((*this).isolate);
        Ticker::set_profiler((*logger).ticker.arrow(), this);
        if V8_FLAGS.log.to_bool() {
            V8FileLogger::profiler_begin_event(Isolate::v8_file_logger((*this).isolate));
        }
    }

    pub unsafe fn disengage(this: *mut Self) {
        // Stop receiving ticks.
        Ticker::clear_profiler((*Isolate::v8_file_logger((*this).isolate)).ticker.arrow());
        // Terminate the worker thread by setting running to false,
        // inserting a fake element in the queue and then wait for
        // the thread to terminate.
        relaxed_store_i32(&raw mut (*this).running, 0);
        rt::local!(sample = TickSample::construct());
        Self::insert(this, sample);
        Thread::join(this as *mut Thread);
        if V8_FLAGS.log.to_bool() {
            V8FileLogger::unchecked_string_event(
                Isolate::v8_file_logger((*this).isolate),
                c"profiler".as_ptr(),
                c"end".as_ptr(),
            );
        }
    }

    pub unsafe fn run(this: *mut Self) {
        rt::local!(sample = TickSample::construct());
        let mut overflow = Self::remove(this, sample);
        while relaxed_load_i32(&raw const (*this).running) != 0 {
            if V8_FLAGS.log.to_bool() {
                V8FileLogger::tick_event(Isolate::v8_file_logger((*this).isolate), sample, overflow);
            }
            overflow = Self::remove(this, sample);
        }
    }
}

impl V8FileLogger {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        *(this as *mut LogEventListener) = LogEventListener::new();
        (*this).base.vptr = rt::table!(V8_FILE_LOGGER_VTABLE);
        (*this).isolate = isolate;
        (*this).ticker = unique_ptr::<Ticker, default_delete<Ticker>>::new();
        (*this).profiler = unique_ptr::<Profiler, default_delete<Profiler>>::new();
        (*this).is_logging = AtomicBool::from_d(false);
        (*this).log_file = unique_ptr::<LogFile, default_delete<LogFile>>::new();
        (*this).perf_basic_logger = unique_ptr::<PerfBasicLogger, default_delete<PerfBasicLogger>>::new();
        (*this).perf_jit_logger = unique_ptr::<PerfJitLogger, default_delete<PerfJitLogger>>::new();
        (*this).ll_logger = unique_ptr::<LowLevelLogger, default_delete<LowLevelLogger>>::new();
        (*this).jit_logger = unique_ptr::<JitLogger, default_delete<JitLogger>>::new();
        SetI32Allocator::construct(&raw mut (*this).logged_source_code);
        (*this).next_source_info_id = 0;
        (*this).is_initialized = false;
        (*this).existing_code_logger = ExistingCodeLogger::new(isolate, std::ptr::null_mut::<LogEventListener>());
        (*this).timer = ElapsedTimer::new();
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(V8_FILE_LOGGER_VTABLE);
        SetI32Allocator::destroy_2(&raw mut (*this).logged_source_code);
        unique_ptr::<JitLogger, default_delete<JitLogger>>::destroy::<(), (), ()>(&raw mut (*this).jit_logger);
        unique_ptr::<LowLevelLogger, default_delete<LowLevelLogger>>::destroy::<(), (), ()>(&raw mut (*this).ll_logger);
        unique_ptr::<PerfJitLogger, default_delete<PerfJitLogger>>::destroy::<(), (), ()>(
            &raw mut (*this).perf_jit_logger,
        );
        unique_ptr::<PerfBasicLogger, default_delete<PerfBasicLogger>>::destroy::<(), (), ()>(
            &raw mut (*this).perf_basic_logger,
        );
        unique_ptr::<LogFile, default_delete<LogFile>>::destroy_2::<()>(&raw mut (*this).log_file);
        unique_ptr::<Profiler, default_delete<Profiler>>::destroy::<(), (), ()>(&raw mut (*this).profiler);
        unique_ptr::<Ticker, default_delete<Ticker>>::destroy::<(), (), ()>(&raw mut (*this).ticker);
        LogEventListener::destroy(this as *mut LogEventListener);
    }
}

pub static V8_FILE_LOGGER_NEXT: rt::Const<LogSeparator> = rt::Const::new(LogSeparator::Separator);

impl V8FileLogger {
    pub unsafe fn time(this: *mut Self) -> isize {
        if FlagValues::VERIFY_PREDICTABLE.to_bool() {
            return rt::f64_to_isize(
                Heap::monotonically_increasing_time_in_ms(Isolate::heap_mut((*this).isolate)) * 1e03,
            );
        }
        TimeDelta::in_microseconds(&ElapsedTimer::elapsed(&raw const (*this).timer))
    }
}

/// These logger can be called concurrently, so only update the VMState if
/// the call is from the main thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VMStateIfMainThread {
    pub vm_state: optional_2<VMState<{ StateTag::LOGGING as u16 }>, OptionalMoveBaseVMStateLOGGING>,
}

impl VMStateIfMainThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<VMState<{ StateTag::LOGGING as u16 }>, OptionalMoveBaseVMStateLOGGING>::destroy(
            &raw mut (*this).vm_state,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut isolate: *mut Isolate) {
        (*this).vm_state = optional_2::<VMState<{ StateTag::LOGGING as u16 }>, OptionalMoveBaseVMStateLOGGING>::new();
        if ThreadId::current().eq(Isolate::thread_id(isolate)) {
            optional_2::<VMState<{ StateTag::LOGGING as u16 }>, OptionalMoveBaseVMStateLOGGING>::emplace::<Isolate>(
                &raw mut (*this).vm_state,
                &raw mut isolate,
            );
        }
    }
}

impl rt::Destroy for VMStateIfMainThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VMStateIfMainThread) { VMStateIfMainThread::destroy(this) }
}

impl V8FileLogger {
    /// Emits the profiler's first message.
    pub unsafe fn profiler_begin_event(this: *mut Self) {
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl_i32(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl_str(
                    LogFileMessageBuilder::shl_log_separator(
                        LogFileMessageBuilder::shl_str(msg, c"profiler".as_ptr()),
                        *V8_FILE_LOGGER_NEXT.p(),
                    ),
                    c"begin".as_ptr(),
                ),
                *V8_FILE_LOGGER_NEXT.p(),
            ),
            V8_FLAGS.prof_sampling_interval,
        );
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    pub unsafe fn string_event(this: *mut Self, name: *const i8, value: *const i8) {
        if V8_FLAGS.log.to_bool() {
            Self::unchecked_string_event(this, name, value);
        }
    }

    /// Logs a string_event regardless of whether v8_flags.log is true.
    pub unsafe fn unchecked_string_event(this: *mut Self, name: *const i8, value: *const i8) {
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl_str(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl_str(msg, name),
                *V8_FILE_LOGGER_NEXT.p(),
            ),
            value,
        );
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    /// Emits an event with an int value -> (name, value).
    pub unsafe fn int_ptr_t_event(this: *mut Self, name: *const i8, value: isize) {
        if !V8_FLAGS.log.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl_log_separator(LogFileMessageBuilder::shl_str(msg, name), *V8_FILE_LOGGER_NEXT.p());
        LogFileMessageBuilder::append_format_string(msg, c"%ld".as_ptr(), rt::va!(value));
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    pub unsafe fn shared_library_event(
        this: *mut Self,
        library_path: *const string,
        start: usize,
        end: usize,
        aslr_slide: isize,
    ) {
        if !V8_FLAGS.prof_cpp.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl::<isize>(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl_void(
                    LogFileMessageBuilder::shl_log_separator(
                        LogFileMessageBuilder::shl_void(
                            LogFileMessageBuilder::shl_log_separator(
                                LogFileMessageBuilder::shl_str(
                                    LogFileMessageBuilder::shl_log_separator(
                                        LogFileMessageBuilder::shl_str(msg, c"shared-library".as_ptr()),
                                        *V8_FILE_LOGGER_NEXT.p(),
                                    ),
                                    string::c_str(library_path),
                                ),
                                *V8_FILE_LOGGER_NEXT.p(),
                            ),
                            start as *mut rt::c_void,
                        ),
                        *V8_FILE_LOGGER_NEXT.p(),
                    ),
                    end as *mut rt::c_void,
                ),
                *V8_FILE_LOGGER_NEXT.p(),
            ),
            aslr_slide,
        );
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    pub unsafe fn shared_library_end(this: *mut Self) {
        if !V8_FLAGS.prof_cpp.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl_str(msg, c"shared-library-end".as_ptr());
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    pub unsafe fn current_time_event(this: *mut Self) {
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl::<isize>(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl_str(msg, c"current-time".as_ptr()),
                *V8_FILE_LOGGER_NEXT.p(),
            ),
            Self::time(this),
        );
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    pub unsafe fn timer_event(this: *mut Self, se: LogEventStatus, name: *const i8) {
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        match se {
            LogEventStatus::Start => {
                LogFileMessageBuilder::shl_str(msg, c"timer-event-start".as_ptr());
            }
            LogEventStatus::End => {
                LogFileMessageBuilder::shl_str(msg, c"timer-event-end".as_ptr());
            }
            LogEventStatus::Log => {
                LogFileMessageBuilder::shl_str(msg, c"timer-event".as_ptr());
            }
        }
        LogFileMessageBuilder::shl::<isize>(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl_str(
                    LogFileMessageBuilder::shl_log_separator(msg, *V8_FILE_LOGGER_NEXT.p()),
                    name,
                ),
                *V8_FILE_LOGGER_NEXT.p(),
            ),
            Self::time(this),
        );
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    pub unsafe fn is_logging(this: *mut Self) -> bool {
        // Disable logging while the CPU profiler is running.
        if Isolate::is_profiling((*this).isolate) {
            return false;
        }
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::load(
            &raw const (*this).is_logging.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    /// Emits memory management events for C allocated structures.
    pub unsafe fn new_event(this: *mut Self, name: *const i8, object: *mut rt::c_void, size: usize) {
        if !V8_FLAGS.log.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl::<u32>(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl_void(
                    LogFileMessageBuilder::shl_log_separator(
                        LogFileMessageBuilder::shl_str(
                            LogFileMessageBuilder::shl_log_separator(
                                LogFileMessageBuilder::shl_str(msg, c"new".as_ptr()),
                                *V8_FILE_LOGGER_NEXT.p(),
                            ),
                            name,
                        ),
                        *V8_FILE_LOGGER_NEXT.p(),
                    ),
                    object,
                ),
                *V8_FILE_LOGGER_NEXT.p(),
            ),
            size as u32,
        );
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    pub unsafe fn delete_event(this: *mut Self, name: *const i8, object: *mut rt::c_void) {
        if !V8_FLAGS.log.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl_void(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl_str(
                    LogFileMessageBuilder::shl_log_separator(
                        LogFileMessageBuilder::shl_str(msg, c"delete".as_ptr()),
                        *V8_FILE_LOGGER_NEXT.p(),
                    ),
                    name,
                ),
                *V8_FILE_LOGGER_NEXT.p(),
            ),
            object,
        );
        LogFileMessageBuilder::write_to_log_file(msg);
    }
}

pub unsafe fn append_code_create_header_message_builder(
    msg: *mut LogFileMessageBuilder,
    tag: CodeTag,
    kind: CodeKind,
    address: *mut u8,
    size: i32,
    time: usize,
) {
    LogFileMessageBuilder::shl_log_separator(
        LogFileMessageBuilder::shl::<i32>(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl_void(
                    LogFileMessageBuilder::shl_log_separator(
                        LogFileMessageBuilder::shl::<usize>(
                            LogFileMessageBuilder::shl_log_separator(
                                LogFileMessageBuilder::shl::<i32>(
                                    LogFileMessageBuilder::shl_log_separator(
                                        LogFileMessageBuilder::shl_2::<CodeTag>(
                                            LogFileMessageBuilder::shl_log_separator(
                                                LogFileMessageBuilder::shl_2::<LogEventListenerEvent>(
                                                    msg,
                                                    LogEventListenerEvent::CodeCreation,
                                                ),
                                                *V8_FILE_LOGGER_NEXT.p(),
                                            ),
                                            tag,
                                        ),
                                        *V8_FILE_LOGGER_NEXT.p(),
                                    ),
                                    kind as i32,
                                ),
                                *V8_FILE_LOGGER_NEXT.p(),
                            ),
                            time,
                        ),
                        *V8_FILE_LOGGER_NEXT.p(),
                    ),
                    address as *mut rt::c_void,
                ),
                *V8_FILE_LOGGER_NEXT.p(),
            ),
            size,
        ),
        *V8_FILE_LOGGER_NEXT.p(),
    );
}

pub unsafe fn append_code_create_header(
    isolate: *mut Isolate,
    msg: *mut LogFileMessageBuilder,
    tag: CodeTag,
    code: Tagged<AbstractCode>,
    time: usize,
) {
    append_code_create_header_message_builder(
        msg,
        tag,
        AbstractCode::kind(code.arrow()),
        AbstractCode::instruction_start(code.arrow()) as *mut u8,
        AbstractCode::instruction_size(code.arrow()),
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
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
        let script_object =
            TaggedObject::from_tagged_impl(SharedFunctionInfo::script(shared.arrow().arrow().arrow()).base);
        if !is_script(script_object) {
            return;
        }
        let script = cast::<TaggedObject, Tagged<Script>, Script, Object>(script_object);
        Self::ensure_log_script_source(this, script);
        if !V8_FLAGS.log_source_position.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl_log_separator(
            LogFileMessageBuilder::shl::<i32>(
                LogFileMessageBuilder::shl_log_separator(
                    LogFileMessageBuilder::shl::<i32>(
                        LogFileMessageBuilder::shl_log_separator(
                            LogFileMessageBuilder::shl::<i32>(
                                LogFileMessageBuilder::shl_log_separator(
                                    LogFileMessageBuilder::shl_void(
                                        LogFileMessageBuilder::shl_log_separator(
                                            LogFileMessageBuilder::shl_str(msg, c"code-source-info".as_ptr()),
                                            *V8_FILE_LOGGER_NEXT.p(),
                                        ),
                                        AbstractCode::instruction_start(code.arrow().arrow().arrow())
                                            as *mut rt::c_void,
                                    ),
                                    *V8_FILE_LOGGER_NEXT.p(),
                                ),
                                Script::id(script.arrow()),
                            ),
                            *V8_FILE_LOGGER_NEXT.p(),
                        ),
                        SharedFunctionInfo::start_position(shared.arrow().arrow().arrow()),
                    ),
                    *V8_FILE_LOGGER_NEXT.p(),
                ),
                SharedFunctionInfo::end_position(shared.arrow().arrow().arrow()),
            ),
            *V8_FILE_LOGGER_NEXT.p(),
        );
        let mut has_inlined = false;
        let is_baseline = matches!(AbstractCode::kind(code.arrow().arrow().arrow()), CodeKind::BASELINE);
        rt::scoped!(OptionalBytecodeOffsetIterator, baseline_iterator = OptionalBytecodeOffsetIterator::new());
        if is_baseline {
            let mut bytecodes = Handle::<BytecodeArray>::with_object(
                SharedFunctionInfo::get_bytecode_array_isolate(shared.arrow().arrow().arrow(), (*this).isolate),
                (*this).isolate,
            );
            let mut bytecode_offsets = Handle::<TrustedByteArray>::with_object(
                Code::bytecode_offset_table(AbstractCode::get_code(code.arrow().arrow().arrow()).arrow()),
                (*this).isolate,
            );
            OptionalBytecodeOffsetIterator::emplace_0_2::<
                Handle<TrustedByteArray>,
                Handle<BytecodeArray>,
                Handle<TrustedByteArray>,
                *mut Handle<BytecodeArray>,
            >(&raw mut baseline_iterator, &raw mut bytecode_offsets, &raw mut bytecodes);
        }
        let source_position_table = Handle::<TrustedByteArray>::with_object(
            AbstractCode::source_position_table(code.arrow().arrow().arrow(), (*this).isolate, shared.deref()),
            (*this).isolate,
        );
        rt::local!(
            iterator = SourcePositionTableIterator::construct_handle(
                source_position_table,
                IterationFilter::JavaScriptOnly,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        while !SourcePositionTableIterator::done(iterator) {
            let pos = SourcePositionTableIterator::source_position(iterator);
            let mut code_offset = SourcePositionTableIterator::code_offset(iterator);
            if is_baseline {
                // Use the bytecode offset to calculate pc offset for baseline code.
                BytecodeOffsetIterator::advance_to_bytecode_offset(
                    OptionalBytecodeOffsetIterator::arrow_mut(&raw mut baseline_iterator),
                    code_offset,
                );
                code_offset = BytecodeOffsetIterator::current_pc_start_offset(
                    OptionalBytecodeOffsetIterator::arrow_mut(&raw mut baseline_iterator),
                ) as i32;
            }
            LogFileMessageBuilder::shl::<i32>(
                LogFileMessageBuilder::shl_str(
                    LogFileMessageBuilder::shl::<i32>(LogFileMessageBuilder::shl_str(msg, c"C".as_ptr()), code_offset),
                    c"O".as_ptr(),
                ),
                pos.script_offset(),
            );
            if pos.is_inlined() {
                LogFileMessageBuilder::shl::<i32>(
                    LogFileMessageBuilder::shl_str(msg, c"I".as_ptr()),
                    pos.inlining_id(),
                );
                has_inlined = true;
            }
            SourcePositionTableIterator::advance(iterator);
        }
        LogFileMessageBuilder::shl_log_separator(msg, *V8_FILE_LOGGER_NEXT.p());
        let mut max_inlined_id: i32 = -1;
        if has_inlined {
            let inlining_positions = DeoptimizationData::inlining_positions(
                Code::deoptimization_data(
                    checked_cast_tagged::<AbstractCode, Tagged<Code>, Code, CastTraitsCode, ()>(code.deref()).arrow(),
                )
                .arrow(),
            );
            let inlining_positions_len = *SafeHeapObjectSize::value_move(&mut PodArrayBase::<
                InliningPosition,
                TrustedByteArray,
            >::length::<TrustedFixedArrayBase>(
                inlining_positions.arrow() as *const PodArrayBase<InliningPosition, TrustedByteArray>
            ));
            for i in 0..inlining_positions_len {
                let inlining_pos = PodArrayBase::<InliningPosition, TrustedByteArray>::get(
                    inlining_positions.arrow() as *mut PodArrayBase<InliningPosition, TrustedByteArray>,
                    i,
                );
                LogFileMessageBuilder::shl_str(msg, c"F".as_ptr());
                if inlining_pos.inlined_function_id != -1 {
                    LogFileMessageBuilder::shl::<i32>(msg, inlining_pos.inlined_function_id);
                    if inlining_pos.inlined_function_id > max_inlined_id {
                        max_inlined_id = inlining_pos.inlined_function_id;
                    }
                }
                let pos = inlining_pos.position;
                LogFileMessageBuilder::shl::<i32>(
                    LogFileMessageBuilder::shl_str(msg, c"O".as_ptr()),
                    pos.script_offset(),
                );
                if pos.is_inlined() {
                    LogFileMessageBuilder::shl::<i32>(
                        LogFileMessageBuilder::shl_str(msg, c"I".as_ptr()),
                        pos.inlining_id(),
                    );
                }
            }
        }
        LogFileMessageBuilder::shl_log_separator(msg, *V8_FILE_LOGGER_NEXT.p());
        if has_inlined {
            let deopt_data = Code::deoptimization_data(
                checked_cast_tagged::<AbstractCode, Tagged<Code>, Code, CastTraitsCode, ()>(code.deref()).arrow(),
            );
            LogFileMessageBuilder::shl::<Option<unsafe fn(*mut ios_base) -> *mut ios_base>>(msg, Some(hex));
            let mut i: i32 = 0;
            while i <= max_inlined_id {
                LogFileMessageBuilder::shl_void(
                    LogFileMessageBuilder::shl_str(msg, c"S".as_ptr()),
                    DeoptimizationData::get_inlined_function(deopt_data.arrow(), i).base.address() as *mut rt::c_void,
                );
                i = i.wrapping_add(1);
            }
            LogFileMessageBuilder::shl::<Option<unsafe fn(*mut ios_base) -> *mut ios_base>>(msg, Some(dec));
        }
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    pub unsafe fn log_code_disassemble(this: *mut Self, code: DirectHandle<AbstractCode>) {
        if !V8_FLAGS.log_code_disassemble.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl_log_separator(
            LogFileMessageBuilder::shl_str(
                LogFileMessageBuilder::shl_log_separator(
                    LogFileMessageBuilder::shl_void(
                        LogFileMessageBuilder::shl_log_separator(
                            LogFileMessageBuilder::shl_str(msg, c"code-disassemble".as_ptr()),
                            *V8_FILE_LOGGER_NEXT.p(),
                        ),
                        AbstractCode::instruction_start(code.arrow().arrow().arrow()) as *mut rt::c_void,
                    ),
                    *V8_FILE_LOGGER_NEXT.p(),
                ),
                code_kind_to_string(AbstractCode::kind(code.arrow().arrow().arrow())),
            ),
            *V8_FILE_LOGGER_NEXT.p(),
        );
        {
            rt::object!(stream = ostringstream::construct());
            if !is_code_heap_object(code.deref().base) {
                BytecodeArray::disassemble(
                    AbstractCode::get_bytecode_array(code.arrow().arrow().arrow()).arrow(),
                    stream as *mut ostream,
                );
            }
            let mut string = rt::room!(string);
            ostringstream::str(&raw mut string, stream);
            let _string = rt::guard(&raw mut string);
            LogFileMessageBuilder::append_string_str_with_length(
                msg,
                string::c_str(&raw const string),
                string::length(&raw const string),
                true,
            );
        }
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    /// LogEventListener implementation.
    /// Builtins and Bytecode handlers
    pub unsafe fn code_create_event(this: *mut Self, tag: CodeTag, code: DirectHandle<AbstractCode>, name: *const i8) {
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        if !V8_FLAGS.log_code.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        {
            rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
            if !msg_ptr.to_bool() {
                return;
            }
            let msg = msg_ptr.get();
            append_code_create_header((*this).isolate, msg, tag, code.deref(), Self::time(this) as usize);
            LogFileMessageBuilder::shl_str(msg, name);
            LogFileMessageBuilder::write_to_log_file(msg);
        }
        Self::log_code_disassemble(this, code);
    }

    pub unsafe fn code_create_event_name(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        name: DirectHandle<name::Name>,
    ) {
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        if !V8_FLAGS.log_code.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        {
            rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
            if !msg_ptr.to_bool() {
                return;
            }
            let msg = msg_ptr.get();
            append_code_create_header((*this).isolate, msg, tag, code.deref(), Self::time(this) as usize);
            LogFileMessageBuilder::shl_name(msg, name.deref());
            LogFileMessageBuilder::write_to_log_file(msg);
        }
        Self::log_code_disassemble(this, code);
    }

    /// Scripts
    pub unsafe fn code_create_event_shared_function_info(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<name::Name>,
    ) {
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        if !V8_FLAGS.log_code.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        if eq(
            code.deref(),
            cast::<Tagged<Code>, Tagged<AbstractCode>, AbstractCode, Code>(Builtins::code(
                Isolate::builtins((*this).isolate),
                builtin::CompileLazy,
            )),
        ) {
            return;
        }
        {
            rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
            if !msg_ptr.to_bool() {
                return;
            }
            let msg = msg_ptr.get();
            append_code_create_header((*this).isolate, msg, tag, code.deref(), Self::time(this) as usize);
            LogFileMessageBuilder::shl_str(
                LogFileMessageBuilder::shl_log_separator(
                    LogFileMessageBuilder::shl_void(
                        LogFileMessageBuilder::shl_log_separator(
                            LogFileMessageBuilder::shl_name(msg, script_name.deref()),
                            *V8_FILE_LOGGER_NEXT.p(),
                        ),
                        HeapObject::address(shared.arrow().arrow().arrow() as *const HeapObject) as *mut rt::c_void,
                    ),
                    *V8_FILE_LOGGER_NEXT.p(),
                ),
                compute_marker_shared_function_info(shared.deref(), code.deref()),
            );
            LogFileMessageBuilder::write_to_log_file(msg);
        }
        Self::log_source_code_information(this, code, shared);
        Self::log_code_disassemble(this, code);
    }

    pub unsafe fn feedback_vector_event(this: *mut Self, vector: Tagged<FeedbackVector>, code: Tagged<AbstractCode>) {
        if !V8_FLAGS.log_feedback_vector.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl::<isize>(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl_str(msg, c"feedback-vector".as_ptr()),
                *V8_FILE_LOGGER_NEXT.p(),
            ),
            Self::time(this),
        );
        LogFileMessageBuilder::shl_safe_heap_object_size(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl_void(
                    LogFileMessageBuilder::shl_log_separator(msg, *V8_FILE_LOGGER_NEXT.p()),
                    vector.base.address() as *mut rt::c_void,
                ),
                *V8_FILE_LOGGER_NEXT.p(),
            ),
            FeedbackVector::length(vector.arrow()),
        );
        LogFileMessageBuilder::shl_void(
            LogFileMessageBuilder::shl_log_separator(msg, *V8_FILE_LOGGER_NEXT.p()),
            AbstractCode::instruction_start(code.arrow()) as *mut rt::c_void,
        );
        LogFileMessageBuilder::shl::<i32>(
            LogFileMessageBuilder::shl_log_separator(msg, *V8_FILE_LOGGER_NEXT.p()),
            FeedbackVector::invocation_count(vector.arrow()),
        );
        LogFileMessageBuilder::shl_str(msg, c"object-printing-disabled".as_ptr());
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    /// Functions
    /// Although, it is possible to extract source and line from
    /// the SharedFunctionInfo object, we left it to caller
    /// to leave logging functions free from heap allocations.
    pub unsafe fn code_create_event_shared_function_info_with_line(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<name::Name>,
        line: i32,
        column: i32,
    ) {
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        if !V8_FLAGS.log_code.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        {
            rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
            if !msg_ptr.to_bool() {
                return;
            }
            let msg = msg_ptr.get();
            append_code_create_header((*this).isolate, msg, tag, code.deref(), Self::time(this) as usize);
            LogFileMessageBuilder::shl_str(
                LogFileMessageBuilder::shl_log_separator(
                    LogFileMessageBuilder::shl_void(
                        LogFileMessageBuilder::shl_log_separator(
                            LogFileMessageBuilder::shl::<i32>(
                                LogFileMessageBuilder::shl_str(
                                    LogFileMessageBuilder::shl::<i32>(
                                        LogFileMessageBuilder::shl_str(
                                            LogFileMessageBuilder::shl_name(
                                                LogFileMessageBuilder::shl_str(
                                                    LogFileMessageBuilder::shl_i8(
                                                        msg,
                                                        rt::scoped(SharedFunctionInfo::debug_name_c_str(
                                                            shared.arrow().arrow().arrow(),
                                                        ))
                                                        .0
                                                        .get(),
                                                    ),
                                                    c" ".as_ptr(),
                                                ),
                                                script_name.deref(),
                                            ),
                                            c":".as_ptr(),
                                        ),
                                        line,
                                    ),
                                    c":".as_ptr(),
                                ),
                                column,
                            ),
                            *V8_FILE_LOGGER_NEXT.p(),
                        ),
                        HeapObject::address(shared.arrow().arrow().arrow() as *const HeapObject) as *mut rt::c_void,
                    ),
                    *V8_FILE_LOGGER_NEXT.p(),
                ),
                compute_marker_shared_function_info(shared.deref(), code.deref()),
            );
            LogFileMessageBuilder::write_to_log_file(msg);
        }
        Self::log_source_code_information(this, code, shared);
        Self::log_code_disassemble(this, code);
    }

    pub unsafe fn code_create_event_wasm_code(
        this: *mut Self,
        tag: CodeTag,
        code: *const WasmCode,
        name: ConstVector<i8>,
        p4: string_view,
        p5: i32,
        p6: i32,
    ) {
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        if !V8_FLAGS.log_code.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        append_code_create_header_message_builder(
            msg,
            tag,
            CodeKind::WASM_FUNCTION,
            WasmCode::instructions(code).begin(),
            WasmCode::instructions(code).length(),
            Self::time(this) as usize,
        );
        LogFileMessageBuilder::append_string(msg, name);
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
        LogFileMessageBuilder::shl_str(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl::<*const rt::c_void>(
                    LogFileMessageBuilder::shl_log_separator(msg, *V8_FILE_LOGGER_NEXT.p()),
                    tag_ptr,
                ),
                *V8_FILE_LOGGER_NEXT.p(),
            ),
            compute_marker(code),
        );
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    /// Emits callback event messages.
    pub unsafe fn callback_event_internal(
        this: *mut Self,
        prefix: *const i8,
        name: DirectHandle<name::Name>,
        entry_point: usize,
    ) {
        if !V8_FLAGS.log_code.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl_name(
            LogFileMessageBuilder::shl_str(
                LogFileMessageBuilder::shl_log_separator(
                    LogFileMessageBuilder::shl::<i32>(
                        LogFileMessageBuilder::shl_log_separator(
                            LogFileMessageBuilder::shl_void(
                                LogFileMessageBuilder::shl_log_separator(
                                    LogFileMessageBuilder::shl::<isize>(
                                        LogFileMessageBuilder::shl_log_separator(
                                            LogFileMessageBuilder::shl::<i32>(
                                                LogFileMessageBuilder::shl_log_separator(
                                                    LogFileMessageBuilder::shl_2::<CodeTag>(
                                                        LogFileMessageBuilder::shl_log_separator(
                                                            LogFileMessageBuilder::shl_2::<LogEventListenerEvent>(
                                                                msg,
                                                                LogEventListenerEvent::CodeCreation,
                                                            ),
                                                            *V8_FILE_LOGGER_NEXT.p(),
                                                        ),
                                                        CodeTag::Callback,
                                                    ),
                                                    *V8_FILE_LOGGER_NEXT.p(),
                                                ),
                                                -2,
                                            ),
                                            *V8_FILE_LOGGER_NEXT.p(),
                                        ),
                                        Self::time(this),
                                    ),
                                    *V8_FILE_LOGGER_NEXT.p(),
                                ),
                                entry_point as *mut rt::c_void,
                            ),
                            *V8_FILE_LOGGER_NEXT.p(),
                        ),
                        1,
                    ),
                    *V8_FILE_LOGGER_NEXT.p(),
                ),
                prefix,
            ),
            name.deref(),
        );
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    pub unsafe fn callback_event(this: *mut Self, name: DirectHandle<name::Name>, entry_point: usize) {
        Self::callback_event_internal(this, rt::EMPTY.as_ptr(), name, entry_point);
    }

    pub unsafe fn getter_callback_event(this: *mut Self, name: DirectHandle<name::Name>, entry_point: usize) {
        Self::callback_event_internal(this, c"get ".as_ptr(), name, entry_point);
    }

    pub unsafe fn setter_callback_event(this: *mut Self, name: DirectHandle<name::Name>, entry_point: usize) {
        Self::callback_event_internal(this, c"set ".as_ptr(), name, entry_point);
    }

    pub unsafe fn regexp_code_create_event(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        escaped_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
    ) {
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        if !V8_FLAGS.log_code.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        append_code_create_header((*this).isolate, msg, CodeTag::RegExp, code.deref(), Self::time(this) as usize);
        LogFileMessageBuilder::shl_string(msg, escaped_source.deref());
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    pub unsafe fn code_move_event(this: *mut Self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        Self::move_event_internal(
            this,
            LogEventListenerEvent::CodeMove,
            InstructionStream::instruction_start(from.arrow()),
            InstructionStream::instruction_start(to.arrow()),
        );
    }

    pub unsafe fn bytecode_move_event(this: *mut Self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        Self::move_event_internal(
            this,
            LogEventListenerEvent::CodeMove,
            BytecodeArray::get_first_bytecode_address(from.arrow()),
            BytecodeArray::get_first_bytecode_address(to.arrow()),
        );
    }

    pub unsafe fn shared_function_info_move_event(this: *mut Self, from: usize, to: usize) {
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        Self::move_event_internal(this, LogEventListenerEvent::SharedFuncMove, from, to);
    }

    pub unsafe fn code_moving_gc_event(this: *mut Self) {
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        if !V8_FLAGS.ll_prof.to_bool() {
            return;
        }
        OS::signal_code_moving_gc();
    }

    pub unsafe fn code_disable_opt_event(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        if !V8_FLAGS.log_code.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl_str(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl_i8(
                    LogFileMessageBuilder::shl_log_separator(
                        LogFileMessageBuilder::shl_2::<LogEventListenerEvent>(
                            msg,
                            LogEventListenerEvent::CodeDisableOpt,
                        ),
                        *V8_FILE_LOGGER_NEXT.p(),
                    ),
                    rt::scoped(SharedFunctionInfo::debug_name_c_str(shared.arrow().arrow().arrow())).0.get(),
                ),
                *V8_FILE_LOGGER_NEXT.p(),
            ),
            get_bailout_reason(SharedFunctionInfo::disabled_optimization_reason(shared.arrow().arrow().arrow())),
        );
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    pub unsafe fn process_deopt_event(
        this: *mut Self,
        code: Tagged<Code>,
        position: SourcePosition,
        kind: *const i8,
        reason: *const i8,
    ) {
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl_void(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl::<i32>(
                    LogFileMessageBuilder::shl_log_separator(
                        LogFileMessageBuilder::shl::<isize>(
                            LogFileMessageBuilder::shl_log_separator(
                                LogFileMessageBuilder::shl_2::<LogEventListenerEvent>(
                                    msg,
                                    LogEventListenerEvent::CodeDeopt,
                                ),
                                *V8_FILE_LOGGER_NEXT.p(),
                            ),
                            Self::time(this),
                        ),
                        *V8_FILE_LOGGER_NEXT.p(),
                    ),
                    Code::instruction_stream_object_size(code.arrow()),
                ),
                *V8_FILE_LOGGER_NEXT.p(),
            ),
            Code::instruction_start(code.arrow()) as *mut rt::c_void,
        );
        rt::object!(deopt_location = ostringstream::construct());
        let mut inlining_id: i32 = -1;
        let mut script_offset: i32 = -1;
        if position.is_known() {
            SourcePosition::print_code(&raw const position, deopt_location as *mut ostream, code);
            inlining_id = position.inlining_id();
            script_offset = position.script_offset();
        } else {
            print_str(deopt_location as *mut ostream, c"<unknown>".as_ptr());
        }
        LogFileMessageBuilder::shl_log_separator(
            LogFileMessageBuilder::shl::<i32>(
                LogFileMessageBuilder::shl_log_separator(
                    LogFileMessageBuilder::shl::<i32>(
                        LogFileMessageBuilder::shl_log_separator(msg, *V8_FILE_LOGGER_NEXT.p()),
                        inlining_id,
                    ),
                    *V8_FILE_LOGGER_NEXT.p(),
                ),
                script_offset,
            ),
            *V8_FILE_LOGGER_NEXT.p(),
        );
        LogFileMessageBuilder::shl_log_separator(LogFileMessageBuilder::shl_str(msg, kind), *V8_FILE_LOGGER_NEXT.p());
        {
            rt::temp!(t, string);
            ostringstream::str(t.p(), deopt_location);
            LogFileMessageBuilder::shl_str(
                LogFileMessageBuilder::shl_log_separator(
                    LogFileMessageBuilder::shl_str(msg, string::c_str(t.live())),
                    *V8_FILE_LOGGER_NEXT.p(),
                ),
                reason,
            );
        }
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    pub unsafe fn code_deopt_event(
        this: *mut Self,
        code: DirectHandle<Code>,
        kind: DeoptimizeKind,
        pc: usize,
        fp_to_sp_delta: i32,
    ) {
        if !Self::is_logging(this) || !V8_FLAGS.log_deopt.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        let info = Deoptimizer::compute_deopt_info(code.deref(), pc);
        Self::process_deopt_event(
            this,
            code.deref(),
            info.position,
            Deoptimizer::message_for(kind),
            deoptimize_reason_to_string(info.deopt_reason),
        );
    }

    pub unsafe fn code_dependency_change_event(
        this: *mut Self,
        code: Tagged<Code>,
        sfi: Tagged<SharedFunctionInfo>,
        reason: *const i8,
    ) {
        if !Self::is_logging(this) || !V8_FLAGS.log_deopt.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        let position = SourcePosition::new(SharedFunctionInfo::start_position(sfi.arrow()), -1);
        Self::process_deopt_event(this, code, position, c"dependency-change".as_ptr(), reason);
    }
}

pub unsafe fn code_line_pos_event(
    jit_logger: *mut JitLogger,
    code_start: usize,
    iter: *mut SourcePositionTableIterator,
    code_type: JitCodeEventCodeType,
) {
    let jit_handler_data = JitLogger::start_code_pos_info_event(jit_logger, code_type);
    while !SourcePositionTableIterator::done(iter) {
        let position: i32 = if SourcePositionTableIterator::source_position(iter).is_external() {
            SourcePositionTableIterator::source_position(iter).external_line()
        } else {
            SourcePositionTableIterator::source_position(iter).script_offset()
        };
        if SourcePositionTableIterator::is_statement(iter) {
            JitLogger::add_code_line_pos_info_event(
                jit_logger,
                jit_handler_data,
                SourcePositionTableIterator::code_offset(iter),
                position,
                JitCodeEventPositionType::STATEMENT_POSITION,
                code_type,
            );
        }
        JitLogger::add_code_line_pos_info_event(
            jit_logger,
            jit_handler_data,
            SourcePositionTableIterator::code_offset(iter),
            position,
            JitCodeEventPositionType::POSITION,
            code_type,
        );
        SourcePositionTableIterator::advance(iter);
    }
    JitLogger::end_code_pos_info_event(jit_logger, code_start, jit_handler_data, code_type);
}

pub trait Construct<T>: Sized {
    unsafe fn construct(
        this: *mut SourcePositionTableIterator,
        byte_array: T,
        iteration_filter: IterationFilter,
        function_entry_filter: FunctionEntryFilter,
    );
}

pub unsafe fn code_line_pos_info_record_event_helper<T: Copy>(
    isolate: *mut Isolate,
    jit_logger: *mut JitLogger,
    gdb_jit_logger: *mut JitLogger,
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
        this: *mut Self,
        code_start: usize,
        source_position_table: Tagged<TrustedByteArray>,
        code_type: JitCodeEventCodeType,
    ) {
        let gdb_jit_logger: *mut JitLogger = std::ptr::null_mut::<JitLogger>();
        code_line_pos_info_record_event_helper::<Tagged<TrustedByteArray>>(
            (*this).isolate,
            (*this).jit_logger.get(),
            gdb_jit_logger,
            code_start,
            source_position_table,
            code_type,
            IterationFilter::All,
        );
    }

    pub unsafe fn wasm_code_line_pos_info_record_event(
        this: *mut Self,
        code_start: usize,
        source_position_table: ConstVector<u8>,
    ) {
        let gdb_jit_logger: *mut JitLogger = std::ptr::null_mut::<JitLogger>();
        code_line_pos_info_record_event_helper::<ConstVector<u8>>(
            (*this).isolate,
            (*this).jit_logger.get(),
            gdb_jit_logger,
            code_start,
            source_position_table,
            JitCodeEventCodeType::WASM_CODE,
            IterationFilter::JavaScriptOnly,
        );
    }

    pub unsafe fn code_name_event(this: *mut Self, addr: usize, pos: i32, code_name: *const i8) {
        if code_name.is_null() {
            // Not a code object.
            return;
        }
        if !Self::is_listening_to_code_events(this) {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl_str(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl::<i32>(
                    LogFileMessageBuilder::shl_log_separator(
                        LogFileMessageBuilder::shl_2::<LogEventListenerEvent>(
                            msg,
                            LogEventListenerEvent::SnapshotCodeName,
                        ),
                        *V8_FILE_LOGGER_NEXT.p(),
                    ),
                    pos,
                ),
                *V8_FILE_LOGGER_NEXT.p(),
            ),
            code_name,
        );
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    /// Internal configurable move event.
    pub unsafe fn move_event_internal(this: *mut Self, event: LogEventListenerEvent, from: usize, to: usize) {
        if !V8_FLAGS.log_code.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl_void(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl_void(
                    LogFileMessageBuilder::shl_log_separator(
                        LogFileMessageBuilder::shl_2::<LogEventListenerEvent>(msg, event),
                        *V8_FILE_LOGGER_NEXT.p(),
                    ),
                    from as *mut rt::c_void,
                ),
                *V8_FILE_LOGGER_NEXT.p(),
            ),
            to as *mut rt::c_void,
        );
        LogFileMessageBuilder::write_to_log_file(msg);
    }
}

pub unsafe fn append_function_message(
    msg: *mut LogFileMessageBuilder,
    reason: *const i8,
    script_id: i32,
    time_delta: f64,
    start_position: i32,
    end_position: i32,
    time: usize,
) {
    LogFileMessageBuilder::shl_log_separator(
        LogFileMessageBuilder::shl::<i32>(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl::<i32>(
                    LogFileMessageBuilder::shl_log_separator(
                        LogFileMessageBuilder::shl::<i32>(
                            LogFileMessageBuilder::shl_log_separator(
                                LogFileMessageBuilder::shl_str(
                                    LogFileMessageBuilder::shl_log_separator(
                                        LogFileMessageBuilder::shl_str(msg, c"function".as_ptr()),
                                        *V8_FILE_LOGGER_NEXT.p(),
                                    ),
                                    reason,
                                ),
                                *V8_FILE_LOGGER_NEXT.p(),
                            ),
                            script_id,
                        ),
                        *V8_FILE_LOGGER_NEXT.p(),
                    ),
                    start_position,
                ),
                *V8_FILE_LOGGER_NEXT.p(),
            ),
            end_position,
        ),
        *V8_FILE_LOGGER_NEXT.p(),
    );
    if V8_FLAGS.predictable.to_bool() {
        LogFileMessageBuilder::shl::<f64>(msg, 0.1);
    } else {
        LogFileMessageBuilder::shl::<f64>(msg, time_delta);
    }
    LogFileMessageBuilder::shl_log_separator(
        LogFileMessageBuilder::shl::<usize>(
            LogFileMessageBuilder::shl_log_separator(msg, *V8_FILE_LOGGER_NEXT.p()),
            time,
        ),
        *V8_FILE_LOGGER_NEXT.p(),
    );
}

impl V8FileLogger {
    /// ==== Events logged by --log-function-events ====
    pub unsafe fn function_event(
        this: *mut Self,
        reason: *const i8,
        script_id: i32,
        time_delta: f64,
        start_position: i32,
        end_position: i32,
        function_name: Tagged<String>,
    ) {
        if !V8_FLAGS.log_function_events.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        append_function_message(
            msg,
            reason,
            script_id,
            time_delta,
            start_position,
            end_position,
            Self::time(this) as usize,
        );
        if !function_name.base.is_null() {
            LogFileMessageBuilder::shl_string(msg, function_name);
        }
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    pub unsafe fn function_event_str(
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
        if !V8_FLAGS.log_function_events.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        append_function_message(
            msg,
            reason,
            script_id,
            time_delta,
            start_position,
            end_position,
            Self::time(this) as usize,
        );
        if function_name_length > 0 {
            LogFileMessageBuilder::append_string_str_with_length(msg, function_name, function_name_length, is_one_byte);
        }
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    pub unsafe fn compilation_cache_event(
        this: *mut Self,
        action: *const i8,
        cache_type: *const i8,
        sfi: Tagged<SharedFunctionInfo>,
    ) {
        if !V8_FLAGS.log_function_events.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        let mut script_id: i32 = -1;
        if is_script_heap_object(SharedFunctionInfo::script(sfi.arrow())) {
            script_id = Script::id(
                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(sfi.arrow()))
                    .arrow(),
            );
        }
        LogFileMessageBuilder::shl::<isize>(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl::<i32>(
                    LogFileMessageBuilder::shl_log_separator(
                        LogFileMessageBuilder::shl::<i32>(
                            LogFileMessageBuilder::shl_log_separator(
                                LogFileMessageBuilder::shl::<i32>(
                                    LogFileMessageBuilder::shl_log_separator(
                                        LogFileMessageBuilder::shl_str(
                                            LogFileMessageBuilder::shl_log_separator(
                                                LogFileMessageBuilder::shl_str(
                                                    LogFileMessageBuilder::shl_log_separator(
                                                        LogFileMessageBuilder::shl_str(
                                                            msg,
                                                            c"compilation-cache".as_ptr(),
                                                        ),
                                                        *V8_FILE_LOGGER_NEXT.p(),
                                                    ),
                                                    action,
                                                ),
                                                *V8_FILE_LOGGER_NEXT.p(),
                                            ),
                                            cache_type,
                                        ),
                                        *V8_FILE_LOGGER_NEXT.p(),
                                    ),
                                    script_id,
                                ),
                                *V8_FILE_LOGGER_NEXT.p(),
                            ),
                            SharedFunctionInfo::start_position(sfi.arrow()),
                        ),
                        *V8_FILE_LOGGER_NEXT.p(),
                    ),
                    SharedFunctionInfo::end_position(sfi.arrow()),
                ),
                *V8_FILE_LOGGER_NEXT.p(),
            ),
            Self::time(this),
        );
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    pub unsafe fn script_event(this: *mut Self, type_: ScriptEventType, script_id: i32) {
        if !V8_FLAGS.log_function_events.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl_log_separator(
            LogFileMessageBuilder::shl_str(msg, c"script".as_ptr()),
            *V8_FILE_LOGGER_NEXT.p(),
        );
        match type_ {
            ScriptEventType::ReserveId => {
                LogFileMessageBuilder::shl_str(msg, c"reserve-id".as_ptr());
            }
            ScriptEventType::Create => {
                LogFileMessageBuilder::shl_str(msg, c"create".as_ptr());
            }
            ScriptEventType::Deserialize => {
                LogFileMessageBuilder::shl_str(msg, c"deserialize".as_ptr());
            }
            ScriptEventType::BackgroundCompile => {
                LogFileMessageBuilder::shl_str(msg, c"background-compile".as_ptr());
            }
            ScriptEventType::StreamingCompileBackground => {
                LogFileMessageBuilder::shl_str(msg, c"streaming-compile".as_ptr());
            }
            ScriptEventType::StreamingCompileForeground => {
                LogFileMessageBuilder::shl_str(msg, c"streaming-compile-foreground".as_ptr());
            }
        }
        LogFileMessageBuilder::shl::<isize>(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl::<i32>(
                    LogFileMessageBuilder::shl_log_separator(msg, *V8_FILE_LOGGER_NEXT.p()),
                    script_id,
                ),
                *V8_FILE_LOGGER_NEXT.p(),
            ),
            Self::time(this),
        );
        LogFileMessageBuilder::write_to_log_file(msg);
    }
}

rt::forward!(V8FileLogger as ScriptEvent: script_event(this: *mut Self, type_: ScriptEventType, script_id: i32) = Self::script_event);

impl V8FileLogger {
    pub unsafe fn script_details(this: *mut Self, script: Tagged<Script>) {
        if !V8_FLAGS.log_function_events.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        {
            rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
            if !msg_ptr.to_bool() {
                return;
            }
            let msg = msg_ptr.get();
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl::<i32>(
                    LogFileMessageBuilder::shl_log_separator(
                        LogFileMessageBuilder::shl_str(msg, c"script-details".as_ptr()),
                        *V8_FILE_LOGGER_NEXT.p(),
                    ),
                    Script::id(script.arrow()),
                ),
                *V8_FILE_LOGGER_NEXT.p(),
            );
            if is_string(Script::name(script.arrow())) {
                LogFileMessageBuilder::shl_string(
                    msg,
                    cast::<TaggedObject, Tagged<String>, String, Object>(Script::name(script.arrow())),
                );
            }
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl::<i32>(
                    LogFileMessageBuilder::shl_log_separator(
                        LogFileMessageBuilder::shl::<i32>(
                            LogFileMessageBuilder::shl_log_separator(msg, *V8_FILE_LOGGER_NEXT.p()),
                            Script::line_offset(script.arrow()),
                        ),
                        *V8_FILE_LOGGER_NEXT.p(),
                    ),
                    Script::column_offset(script.arrow()),
                ),
                *V8_FILE_LOGGER_NEXT.p(),
            );
            if is_string(Script::source_mapping_url(script.arrow())) {
                LogFileMessageBuilder::shl_string(
                    msg,
                    cast::<TaggedObject, Tagged<String>, String, Object>(Script::source_mapping_url(script.arrow())),
                );
            }
            LogFileMessageBuilder::write_to_log_file(msg);
        }
        Self::ensure_log_script_source(this, script);
    }
}

rt::forward!(V8FileLogger as ScriptDetails: script_details(this: *mut Self, script: Tagged<Script>) = Self::script_details);

impl V8FileLogger {
    /// Logs a scripts sources. Keeps track of all logged scripts to ensure that
    /// each script is logged only once.
    pub unsafe fn ensure_log_script_source(this: *mut Self, script: Tagged<Script>) -> bool {
        if !V8_FLAGS.log_source_code.to_bool() {
            return true;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        // Make sure the script is written to the log file.
        let script_id = Script::id(script.arrow());
        if ne_tree_const_iterator::<i32, __tree_node_2<i32>>(
            SetI32Allocator::find_mut_4(&raw mut (*this).logged_source_code, &raw const script_id),
            SetI32Allocator::end_mut_2(&raw mut (*this).logged_source_code),
        ) {
            return true;
        }
        // This script has not been logged yet.
        SetI32Allocator::insert_copy_i32(&raw mut (*this).logged_source_code, &raw const script_id);
        let source_object = TaggedObject::from_tagged_impl(Script::source(script.arrow()).base.base);
        if !is_string(source_object) {
            return false;
        }
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return false;
        }
        let msg = msg_ptr.get();
        let source_code = cast::<TaggedObject, Tagged<String>, String, Object>(source_object);
        LogFileMessageBuilder::shl_log_separator(
            LogFileMessageBuilder::shl::<i32>(
                LogFileMessageBuilder::shl_log_separator(
                    LogFileMessageBuilder::shl_str(msg, c"script-source".as_ptr()),
                    *V8_FILE_LOGGER_NEXT.p(),
                ),
                script_id,
            ),
            *V8_FILE_LOGGER_NEXT.p(),
        );
        // Log the script name.
        if is_string(Script::name(script.arrow())) {
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl_string(
                    msg,
                    cast::<TaggedObject, Tagged<String>, String, Object>(Script::name(script.arrow())),
                ),
                *V8_FILE_LOGGER_NEXT.p(),
            );
        } else {
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl_str(msg, c"<unknown>".as_ptr()),
                *V8_FILE_LOGGER_NEXT.p(),
            );
        }
        // Log the source code.
        LogFileMessageBuilder::shl_string(msg, source_code);
        LogFileMessageBuilder::write_to_log_file(msg);
        true
    }

    pub unsafe fn runtime_call_timer_event(this: *mut Self) {}

    /// Emits a profiler tick event. Used by the profiler thread.
    pub unsafe fn tick_event(this: *mut Self, sample: *mut TickSample, overflow: bool) {
        if !V8_FLAGS.prof_cpp.to_bool() {
            return;
        }
        if matches!((*sample).state, StateTag::LOGGING) {
            return;
        }
        if !V8_FLAGS.prof_include_idle.to_bool() && is_idle((*sample).state) {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        if __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::load(
            &raw const (*RUNTIME_STATS.p()).base.base,
            MEMORY_ORDER_RELAXED,
        ) == TracingCategoryObserver::ENABLED_BY_NATIVE
        {
            Self::runtime_call_timer_event(this);
        }
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl::<isize>(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl_void(
                    LogFileMessageBuilder::shl_log_separator(
                        LogFileMessageBuilder::shl_2::<LogEventListenerEvent>(msg, LogEventListenerEvent::Tick),
                        *V8_FILE_LOGGER_NEXT.p(),
                    ),
                    (*sample).pc,
                ),
                *V8_FILE_LOGGER_NEXT.p(),
            ),
            Self::time(this),
        );
        if (*sample).has_external_callback {
            LogFileMessageBuilder::shl_void(
                LogFileMessageBuilder::shl_log_separator(
                    LogFileMessageBuilder::shl::<i32>(
                        LogFileMessageBuilder::shl_log_separator(msg, *V8_FILE_LOGGER_NEXT.p()),
                        1,
                    ),
                    *V8_FILE_LOGGER_NEXT.p(),
                ),
                ExternalReference::entrypoint_of(*(*sample).external_callback_entry() as usize) as *mut rt::c_void,
            );
        } else {
            LogFileMessageBuilder::shl_void(
                LogFileMessageBuilder::shl_log_separator(
                    LogFileMessageBuilder::shl::<i32>(
                        LogFileMessageBuilder::shl_log_separator(msg, *V8_FILE_LOGGER_NEXT.p()),
                        0,
                    ),
                    *V8_FILE_LOGGER_NEXT.p(),
                ),
                (*sample).tos,
            );
        }
        LogFileMessageBuilder::shl::<i32>(
            LogFileMessageBuilder::shl_log_separator(msg, *V8_FILE_LOGGER_NEXT.p()),
            (*sample).state as i32,
        );
        if overflow {
            LogFileMessageBuilder::shl_str(
                LogFileMessageBuilder::shl_log_separator(msg, *V8_FILE_LOGGER_NEXT.p()),
                c"overflow".as_ptr(),
            );
        }
        let mut i: u32 = 0;
        while i < (*sample).frames_count as u32 {
            LogFileMessageBuilder::shl_void(
                LogFileMessageBuilder::shl_log_separator(msg, *V8_FILE_LOGGER_NEXT.p()),
                *(&raw mut (*sample).stack as *mut *mut rt::c_void).offset(i as isize),
            );
            i += 1;
        }
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    pub unsafe fn ic_event(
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
        if !V8_FLAGS.log_ic.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        let mut line: i32 = 0;
        let mut column: i32 = 0;
        // get_abstract_pc must come before MSG_BUILDER(), as it can GC, which might
        // attempt to get the log lock again and result in a deadlock.
        let pc = Isolate::get_abstract_pc((*this).isolate, &raw mut line, &raw mut column);
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        if keyed {
            LogFileMessageBuilder::shl_str(msg, c"Keyed".as_ptr());
        }
        LogFileMessageBuilder::shl_log_separator(
            LogFileMessageBuilder::shl_as_hex(
                LogFileMessageBuilder::shl_log_separator(
                    LogFileMessageBuilder::shl_i8_2(
                        LogFileMessageBuilder::shl_log_separator(
                            LogFileMessageBuilder::shl_i8_2(
                                LogFileMessageBuilder::shl_log_separator(
                                    LogFileMessageBuilder::shl::<i32>(
                                        LogFileMessageBuilder::shl_log_separator(
                                            LogFileMessageBuilder::shl::<i32>(
                                                LogFileMessageBuilder::shl_log_separator(
                                                    LogFileMessageBuilder::shl::<isize>(
                                                        LogFileMessageBuilder::shl_log_separator(
                                                            LogFileMessageBuilder::shl_void(
                                                                LogFileMessageBuilder::shl_log_separator(
                                                                    LogFileMessageBuilder::shl_str(msg, type_),
                                                                    *V8_FILE_LOGGER_NEXT.p(),
                                                                ),
                                                                pc as *mut rt::c_void,
                                                            ),
                                                            *V8_FILE_LOGGER_NEXT.p(),
                                                        ),
                                                        Self::time(this),
                                                    ),
                                                    *V8_FILE_LOGGER_NEXT.p(),
                                                ),
                                                line,
                                            ),
                                            *V8_FILE_LOGGER_NEXT.p(),
                                        ),
                                        column,
                                    ),
                                    *V8_FILE_LOGGER_NEXT.p(),
                                ),
                                old_state,
                            ),
                            *V8_FILE_LOGGER_NEXT.p(),
                        ),
                        new_state,
                    ),
                    *V8_FILE_LOGGER_NEXT.p(),
                ),
                AsHex::address(if map.is_null() {
                    NULL_ADDRESS
                } else {
                    HeapObject::ptr(map.arrow().arrow().arrow() as *const HeapObject)
                }),
            ),
            *V8_FILE_LOGGER_NEXT.p(),
        );
        if is_smi_object(key.deref_object()) {
            LogFileMessageBuilder::shl::<i32>(msg, Smi::to_int(key.deref_object()));
        } else if is_number(key.deref_object()) {
            LogFileMessageBuilder::shl::<f64>(msg, Object::number_value_object(key.deref_object()));
        } else if is_name(key.deref_object()) {
            LogFileMessageBuilder::shl_name(
                msg,
                cast::<TaggedObject, Tagged<name::Name>, name::Name, Object>(key.deref_object()),
            );
        }
        LogFileMessageBuilder::shl_log_separator(
            LogFileMessageBuilder::shl_str(
                LogFileMessageBuilder::shl_log_separator(msg, *V8_FILE_LOGGER_NEXT.p()),
                modifier,
            ),
            *V8_FILE_LOGGER_NEXT.p(),
        );
        if !slow_stub_reason.is_null() {
            LogFileMessageBuilder::shl_str(msg, slow_stub_reason);
        }
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    pub unsafe fn map_event(
        this: *mut Self,
        type_: *const i8,
        from: DirectHandle<Map>,
        to: DirectHandle<Map>,
        reason: *const i8,
        name_or_sfi: DirectHandle<HeapObject>,
    ) {
        if !V8_FLAGS.log_maps.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        if !to.is_null() {
            Self::map_details(this, to.deref());
        }
        let mut line: i32 = -1;
        let mut column: i32 = -1;
        let mut pc: usize = 0;
        if !Bootstrapper::is_active(Isolate::bootstrapper((*this).isolate)) {
            pc = Isolate::get_abstract_pc((*this).isolate, &raw mut line, &raw mut column);
        }
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl_log_separator(
            LogFileMessageBuilder::shl_str(
                LogFileMessageBuilder::shl_log_separator(
                    LogFileMessageBuilder::shl::<i32>(
                        LogFileMessageBuilder::shl_log_separator(
                            LogFileMessageBuilder::shl::<i32>(
                                LogFileMessageBuilder::shl_log_separator(
                                    LogFileMessageBuilder::shl_as_hex(
                                        LogFileMessageBuilder::shl_log_separator(
                                            LogFileMessageBuilder::shl_as_hex(
                                                LogFileMessageBuilder::shl_log_separator(
                                                    LogFileMessageBuilder::shl_as_hex(
                                                        LogFileMessageBuilder::shl_log_separator(
                                                            LogFileMessageBuilder::shl::<isize>(
                                                                LogFileMessageBuilder::shl_log_separator(
                                                                    LogFileMessageBuilder::shl_str(
                                                                        LogFileMessageBuilder::shl_log_separator(
                                                                            LogFileMessageBuilder::shl_str(
                                                                                msg,
                                                                                c"map".as_ptr(),
                                                                            ),
                                                                            *V8_FILE_LOGGER_NEXT.p(),
                                                                        ),
                                                                        type_,
                                                                    ),
                                                                    *V8_FILE_LOGGER_NEXT.p(),
                                                                ),
                                                                Self::time(this),
                                                            ),
                                                            *V8_FILE_LOGGER_NEXT.p(),
                                                        ),
                                                        AsHex::address(if from.is_null() {
                                                            NULL_ADDRESS
                                                        } else {
                                                            HeapObject::ptr(
                                                                from.arrow().arrow().arrow() as *const HeapObject
                                                            )
                                                        }),
                                                    ),
                                                    *V8_FILE_LOGGER_NEXT.p(),
                                                ),
                                                AsHex::address(if to.is_null() {
                                                    NULL_ADDRESS
                                                } else {
                                                    HeapObject::ptr(to.arrow().arrow().arrow() as *const HeapObject)
                                                }),
                                            ),
                                            *V8_FILE_LOGGER_NEXT.p(),
                                        ),
                                        AsHex::address(pc),
                                    ),
                                    *V8_FILE_LOGGER_NEXT.p(),
                                ),
                                line,
                            ),
                            *V8_FILE_LOGGER_NEXT.p(),
                        ),
                        column,
                    ),
                    *V8_FILE_LOGGER_NEXT.p(),
                ),
                reason,
            ),
            *V8_FILE_LOGGER_NEXT.p(),
        );
        if !name_or_sfi.is_null() {
            let mut name = <Tagged<name::Name>>::new();
            if try_cast::<TaggedHeapObject, Tagged<name::Name>, name::Name, HeapObject, (), (), (), (), (), (), false>(
                name_or_sfi.deref_heap_object(),
                &raw mut name,
            ) {
                LogFileMessageBuilder::shl_name(msg, name);
            } else {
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
                >(name_or_sfi.deref_heap_object(), &raw mut sfi)
                {
                    LogFileMessageBuilder::shl_i8(
                        msg,
                        rt::scoped(SharedFunctionInfo::debug_name_c_str(sfi.arrow())).0.get(),
                    );
                    LogFileMessageBuilder::shl::<i32>(
                        LogFileMessageBuilder::shl_str(msg, c" ".as_ptr()),
                        SharedFunctionInfo::unique_id(sfi.arrow()),
                    );
                }
            }
        }
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    pub unsafe fn map_event_disallow_garbage_collection(
        this: *mut Self,
        no_gc: *mut DisallowGarbageCollection,
        type_: *const i8,
        from: Tagged<Map>,
        to: Tagged<Map>,
        reason: *const i8,
        name_or_sfi: TaggedHeapObject,
    ) {
        if !V8_FLAGS.log_maps.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        if !to.base.is_null() {
            Self::map_details(this, to);
        }
        let mut line: i32 = -1;
        let mut column: i32 = -1;
        let mut pc: usize = 0;
        if !Bootstrapper::is_active(Isolate::bootstrapper((*this).isolate)) {
            pc = Isolate::get_abstract_pc_no_gc((*this).isolate, &raw mut line, &raw mut column, no_gc);
        }
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl_log_separator(
            LogFileMessageBuilder::shl_str(
                LogFileMessageBuilder::shl_log_separator(
                    LogFileMessageBuilder::shl::<i32>(
                        LogFileMessageBuilder::shl_log_separator(
                            LogFileMessageBuilder::shl::<i32>(
                                LogFileMessageBuilder::shl_log_separator(
                                    LogFileMessageBuilder::shl_as_hex(
                                        LogFileMessageBuilder::shl_log_separator(
                                            LogFileMessageBuilder::shl_as_hex(
                                                LogFileMessageBuilder::shl_log_separator(
                                                    LogFileMessageBuilder::shl_as_hex(
                                                        LogFileMessageBuilder::shl_log_separator(
                                                            LogFileMessageBuilder::shl::<isize>(
                                                                LogFileMessageBuilder::shl_log_separator(
                                                                    LogFileMessageBuilder::shl_str(
                                                                        LogFileMessageBuilder::shl_log_separator(
                                                                            LogFileMessageBuilder::shl_str(
                                                                                msg,
                                                                                c"map".as_ptr(),
                                                                            ),
                                                                            *V8_FILE_LOGGER_NEXT.p(),
                                                                        ),
                                                                        type_,
                                                                    ),
                                                                    *V8_FILE_LOGGER_NEXT.p(),
                                                                ),
                                                                Self::time(this),
                                                            ),
                                                            *V8_FILE_LOGGER_NEXT.p(),
                                                        ),
                                                        AsHex::address(if from.base.is_null() {
                                                            NULL_ADDRESS
                                                        } else {
                                                            HeapObject::ptr(from.arrow() as *const HeapObject)
                                                        }),
                                                    ),
                                                    *V8_FILE_LOGGER_NEXT.p(),
                                                ),
                                                AsHex::address(if to.base.is_null() {
                                                    NULL_ADDRESS
                                                } else {
                                                    HeapObject::ptr(to.arrow() as *const HeapObject)
                                                }),
                                            ),
                                            *V8_FILE_LOGGER_NEXT.p(),
                                        ),
                                        AsHex::address(pc),
                                    ),
                                    *V8_FILE_LOGGER_NEXT.p(),
                                ),
                                line,
                            ),
                            *V8_FILE_LOGGER_NEXT.p(),
                        ),
                        column,
                    ),
                    *V8_FILE_LOGGER_NEXT.p(),
                ),
                reason,
            ),
            *V8_FILE_LOGGER_NEXT.p(),
        );
        if !name_or_sfi.is_null() {
            let mut name = <Tagged<name::Name>>::new();
            if try_cast::<TaggedHeapObject, Tagged<name::Name>, name::Name, HeapObject, (), (), (), (), (), (), false>(
                name_or_sfi,
                &raw mut name,
            ) {
                LogFileMessageBuilder::shl_name(msg, name);
            } else {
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
                >(name_or_sfi, &raw mut sfi)
                {
                    LogFileMessageBuilder::shl_i8(
                        msg,
                        rt::scoped(SharedFunctionInfo::debug_name_c_str(sfi.arrow())).0.get(),
                    );
                    LogFileMessageBuilder::shl::<i32>(
                        LogFileMessageBuilder::shl_str(msg, c" ".as_ptr()),
                        SharedFunctionInfo::unique_id(sfi.arrow()),
                    );
                }
            }
        }
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    pub unsafe fn map_create(this: *mut Self, map: Tagged<Map>) {
        if !V8_FLAGS.log_maps.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl_as_hex(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl::<isize>(
                    LogFileMessageBuilder::shl_log_separator(
                        LogFileMessageBuilder::shl_str(msg, c"map-create".as_ptr()),
                        *V8_FILE_LOGGER_NEXT.p(),
                    ),
                    Self::time(this),
                ),
                *V8_FILE_LOGGER_NEXT.p(),
            ),
            AsHex::address(map.base.base.ptr()),
        );
        LogFileMessageBuilder::write_to_log_file(msg);
    }
}

rt::forward!(V8FileLogger as MapCreate: map_create(this: *mut Self, map: Tagged<Map>) = Self::map_create);

impl V8FileLogger {
    pub unsafe fn map_details(this: *mut Self, map: Tagged<Map>) {
        if !V8_FLAGS.log_maps.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl_log_separator(
            LogFileMessageBuilder::shl_as_hex(
                LogFileMessageBuilder::shl_log_separator(
                    LogFileMessageBuilder::shl::<isize>(
                        LogFileMessageBuilder::shl_log_separator(
                            LogFileMessageBuilder::shl_str(msg, c"map-details".as_ptr()),
                            *V8_FILE_LOGGER_NEXT.p(),
                        ),
                        Self::time(this),
                    ),
                    *V8_FILE_LOGGER_NEXT.p(),
                ),
                AsHex::address(map.base.base.ptr()),
            ),
            *V8_FILE_LOGGER_NEXT.p(),
        );
        if V8_FLAGS.log_maps_details.to_bool() {
            rt::object!(buffer = ostringstream::construct());
            Map::print_map_details(map.arrow(), buffer as *mut ostream);
            {
                rt::temp!(t, string);
                ostringstream::str(t.p(), buffer);
                LogFileMessageBuilder::shl_str(msg, string::c_str(t.live()));
            }
        }
        LogFileMessageBuilder::write_to_log_file(msg);
    }
}

rt::forward!(V8FileLogger as MapDetails: map_details(this: *mut Self, map: Tagged<Map>) = Self::map_details);

impl V8FileLogger {
    pub unsafe fn map_move_event(this: *mut Self, from: Tagged<Map>, to: Tagged<Map>) {
        if !V8_FLAGS.log_maps.to_bool() {
            return;
        }
        rt::object!(state = VMStateIfMainThread::construct((*this).isolate));
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, msg_ptr = LogFile::new_message_builder((*this).log_file.arrow()));
        if !msg_ptr.to_bool() {
            return;
        }
        let msg = msg_ptr.get();
        LogFileMessageBuilder::shl_as_hex(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl_as_hex(
                    LogFileMessageBuilder::shl_log_separator(
                        LogFileMessageBuilder::shl::<isize>(
                            LogFileMessageBuilder::shl_log_separator(
                                LogFileMessageBuilder::shl_str(msg, c"map-move".as_ptr()),
                                *V8_FILE_LOGGER_NEXT.p(),
                            ),
                            Self::time(this),
                        ),
                        *V8_FILE_LOGGER_NEXT.p(),
                    ),
                    AsHex::address(from.base.base.ptr()),
                ),
                *V8_FILE_LOGGER_NEXT.p(),
            ),
            AsHex::address(to.base.base.ptr()),
        );
        LogFileMessageBuilder::write_to_log_file(msg);
    }
}

pub unsafe fn enumerate_compiled_functions(ret: *mut VectorSharedFunctionInfoPair, heap: *mut Heap) {
    rt::object!(iterator = HeapObjectIterator::construct(heap, HeapObjectsFiltering::NoFiltering));
    *ret = VectorSharedFunctionInfoPair::new();
    let _compiled_funcs = rt::guard(ret);
    let isolate = Heap::isolate(heap);
    let hash = EnumerateCompiledFunctionsClosure { _empty: 0 };
    rt::object!(
        seen = UnorderedSetSharedFunctionInfo::construct_with_n(
            8,
            &raw const hash,
            &rt::zeroed!(EqualToSharedFunctionInfo)
        )
    );
    let record = move |mut sfi: Tagged<SharedFunctionInfo>, mut c: Tagged<AbstractCode>| {
        let inserted =
            UnorderedSetSharedFunctionInfo::emplace_shared_function_info(seen, &raw mut sfi, &raw mut c).second;
        if inserted {
            VectorSharedFunctionInfoPair::emplace_back::<
                Handle<SharedFunctionInfo>,
                Handle<AbstractCode>,
                Handle<SharedFunctionInfo>,
                Handle<AbstractCode>,
            >(
                ret,
                handle::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(sfi, isolate),
                handle::<Tagged<AbstractCode>, AbstractCode>(c, isolate),
            );
        }
    };
    // Iterate the heap to find JSFunctions and record their optimized code.
    let mut obj = HeapObjectIterator::next(iterator);
    while !obj.is_null() {
        'next: {
            if is_shared_function_info_heap_object(obj) {
                let mut sfi = cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(obj);
                // We have to skip over a special case here: Wasm functions created by
                // instantiation attempts that failed to complete have inaccessible
                // WasmFunctionData. They are also unreachable, but since we're walking
                // the entire heap here, we may still find them if no GC has cleaned them
                // up yet. See crbug.com/385341243 and the associated fix for context.
                if SharedFunctionInfo::has_unpublished_trusted_data(
                    sfi.arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                ) {
                    break 'next;
                }
                // Wasm functions don't store wrapper code on the SFI; exported Wasm
                // functions are recorded via their JSFunction below.
                if SharedFunctionInfo::has_wasm_function_data(sfi.arrow(), IsolateForSandbox::new::<Isolate>(isolate)) {
                    break 'next;
                }
                if SharedFunctionInfo::is_compiled(sfi.arrow()) && !SharedFunctionInfo::has_bytecode_array(sfi.arrow())
                {
                    record(
                        sfi,
                        cast::<Tagged<AbstractCode>, Tagged<AbstractCode>, AbstractCode, AbstractCode>(
                            SharedFunctionInfo::abstract_code(sfi.arrow(), isolate),
                        ),
                    );
                }
            } else if is_js_function_heap_object(obj) {
                // Given that we no longer iterate over all optimized JSFunctions, we need
                // to take care of this here.
                let function = cast::<TaggedHeapObject, Tagged<JSFunction>, JSFunction, HeapObject>(obj);
                let mut sfi = JSFunction::shared(function.arrow());
                // TODO(jarin) This leaves out deoptimized code that might still be on the
                // stack. Also note that we will not log optimized code objects that are
                // only on a type feedback vector. We should make this more precise.
                // V8_ENABLE_WEBASSEMBLY
                if (JSFunction::has_attached_optimized_code(
                    function.arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                ) && Script::has_valid_source(
                    cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                        sfi.arrow(),
                    ))
                    .arrow(),
                )) || SharedFunctionInfo::has_wasm_exported_function_data(
                    sfi.arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                ) {
                    record(
                        sfi,
                        cast::<Tagged<Code>, Tagged<AbstractCode>, AbstractCode, Code>(JSFunction::code(
                            function.arrow(),
                            IsolateForSandbox::new::<Isolate>(isolate),
                        )),
                    );
                }
            }
        }
        obj = HeapObjectIterator::next(iterator);
    }
    rt::local!(script_iterator = ScriptIterator::construct(Heap::isolate(heap)));
    let mut script = ScriptIterator::next(script_iterator);
    while !script.base.is_null() {
        'next: {
            if !Script::has_valid_source(script.arrow()) {
                break 'next;
            }
            rt::local!(
                sfi_iterator = SharedFunctionInfoScriptIterator::construct_with_isolate(Heap::isolate(heap), script)
            );
            let mut sfi = SharedFunctionInfoScriptIterator::next(sfi_iterator);
            while !sfi.base.is_null() {
                if SharedFunctionInfo::is_compiled(sfi.arrow()) {
                    record(
                        sfi,
                        cast::<Tagged<AbstractCode>, Tagged<AbstractCode>, AbstractCode, AbstractCode>(
                            SharedFunctionInfo::abstract_code(sfi.arrow(), isolate),
                        ),
                    );
                }
                sfi = SharedFunctionInfoScriptIterator::next(sfi_iterator);
            }
        }
        script = ScriptIterator::next(script_iterator);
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
    pub unsafe fn call(this: *const Self, p: pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>) -> usize {
        hash_combine_usize_2(p.first.base.address(), p.second.base.address())
    }
}

impl V8FileLogger {
    pub unsafe fn log_code_objects(this: *mut Self) {
        ExistingCodeLogger::log_code_objects(&raw mut (*this).existing_code_logger);
    }

    pub unsafe fn log_existing_function(
        this: *mut Self,
        shared: DirectHandle<SharedFunctionInfo>,
        code: DirectHandle<AbstractCode>,
    ) {
        ExistingCodeLogger::log_existing_function(
            &raw mut (*this).existing_code_logger,
            shared,
            code,
            CodeTag::Function,
        );
    }

    pub unsafe fn log_compiled_functions(this: *mut Self, ensure_source_positions_available: bool) {
        ExistingCodeLogger::log_compiled_functions(
            &raw mut (*this).existing_code_logger,
            ensure_source_positions_available,
        );
    }

    pub unsafe fn log_builtins(this: *mut Self) {
        ExistingCodeLogger::log_builtins(&raw mut (*this).existing_code_logger);
    }

    pub unsafe fn log_accessor_callbacks(this: *mut Self) {
        let heap = Isolate::heap_mut((*this).isolate);
        rt::object!(iterator = HeapObjectIterator::construct(heap, HeapObjectsFiltering::NoFiltering));
        let mut obj = HeapObjectIterator::next(iterator);
        while !obj.is_null() {
            'next: {
                if !is_accessor_info_heap_object(obj) {
                    break 'next;
                }
                let ai = cast::<TaggedHeapObject, Tagged<AccessorInfo>, AccessorInfo, HeapObject>(obj);
                if !is_name_heap_object(AccessorInfo::name(ai.arrow()).base) {
                    break 'next;
                }
                let getter_entry = AccessorInfo::getter(ai.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate));
                let _scope = rt::scoped(HandleScope::new((*this).isolate));
                let name = DirectHandle::<name::Name>::with_object(
                    cast::<Tagged<name::Name>, Tagged<name::Name>, name::Name, name::Name>(AccessorInfo::name(
                        ai.arrow(),
                    )),
                    (*this).isolate,
                );
                if getter_entry != NULL_ADDRESS {
                    Logger::getter_callback_event(Isolate::logger((*this).isolate), name, getter_entry);
                }
                let setter_entry = AccessorInfo::setter(ai.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate));
                if setter_entry != NULL_ADDRESS {
                    Logger::setter_callback_event(Isolate::logger((*this).isolate), name, setter_entry);
                }
            }
            obj = HeapObjectIterator::next(iterator);
        }
    }

    /// Logs all Maps found on the heap.
    pub unsafe fn log_all_maps(this: *mut Self) {
        let heap = Isolate::heap_mut((*this).isolate);
        rt::object!(iterator = CombinedHeapObjectIterator::construct(heap, HeapObjectsFiltering::NoFiltering));
        let mut obj = CombinedHeapObjectIterator::next(iterator);
        while !obj.is_null() {
            'next: {
                if is_inaccessible(obj) {
                    break 'next;
                }
                if !is_map_heap_object(obj) {
                    break 'next;
                }
                let map = cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(obj);
                Self::map_create(this, map);
                Self::map_details(this, map);
            }
            obj = CombinedHeapObjectIterator::next(iterator);
        }
    }
}

pub unsafe fn add_isolate_id_if_needed(os: *mut ostream, isolate: *mut Isolate) {
    if !V8_FLAGS.logfile_per_isolate.to_bool() {
        return;
    }
    print_str(
        ostream::shl_i32(
            print_str(
                ostream::shl_void(print_str(os, c"isolate-".as_ptr()), isolate as *const rt::c_void),
                c"-".as_ptr(),
            ),
            OS::get_current_process_id(),
        ),
        c"-".as_ptr(),
    );
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn prepare_log_file_name(os: *mut ostream, isolate: *mut Isolate, file_name: *const i8) {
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
                    ostream::shl_i32(os, OS::get_current_process_id());
                }
                b't' => {
                    // %t expands to the current time in milliseconds.
                    ostream::shl_isize(os, Platform::current_clock_time_milliseconds(V8::get_current_platform()));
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
    pub unsafe fn set_up(this: *mut Self, isolate: *mut Isolate) -> bool {
        // Tests and EnsureInitialize() can call this twice in a row. It's harmless.
        if (*this).is_initialized {
            return true;
        }
        (*this).is_initialized = true;
        rt::object!(log_file_name = ostringstream::construct());
        prepare_log_file_name(log_file_name as *mut ostream, isolate, V8_FLAGS.logfile.to_str());
        {
            rt::temp!(t, string);
            rt::temp!(t_2, unique_ptr<LogFile, default_delete<LogFile>>);
            ostringstream::str(t.p(), log_file_name);
            *t_2.p() = make_unique_with_args_move_4::<Self, string, LogFile>(this, t.live());
            unique_ptr::<LogFile, default_delete<LogFile>>::assign_move_unique_ptr(
                &raw mut (*this).log_file,
                t_2.live(),
            );
        }
        if V8_FLAGS.perf_basic_prof.to_bool() {
            unique_ptr::<PerfBasicLogger, default_delete<PerfBasicLogger>>::assign_move::<(), (), ()>(
                &raw mut (*this).perf_basic_logger,
                &mut rt::scoped(make_unique_isolate::<Isolate, PerfBasicLogger>(isolate)).0,
            );
            check!(
                Logger::add_listener(Self::logger(this), &raw mut (*(*this).perf_basic_logger.get()).base.base),
                c"logger()->AddListener(perf_basic_logger_.get())"
            );
        }
        if V8_FLAGS.perf_prof.to_bool() {
            unique_ptr::<PerfJitLogger, default_delete<PerfJitLogger>>::assign_move::<(), (), ()>(
                &raw mut (*this).perf_jit_logger,
                &mut rt::scoped(make_unique_isolate::<Isolate, PerfJitLogger>(isolate)).0,
            );
            check!(
                Logger::add_listener(Self::logger(this), &raw mut (*(*this).perf_jit_logger.get()).base.base),
                c"logger()->AddListener(perf_jit_logger_.get())"
            );
        }
        if V8_FLAGS.ll_prof.to_bool() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, unique_ptr<LowLevelLogger, default_delete<LowLevelLogger>>);
                ostringstream::str(t.p(), log_file_name);
                *t_2.p() = make_unique_low_level_logger(isolate, string::c_str(t.live()));
                unique_ptr::<LowLevelLogger, default_delete<LowLevelLogger>>::assign_move::<(), (), ()>(
                    &raw mut (*this).ll_logger,
                    t_2.live(),
                );
            }
            check!(
                Logger::add_listener(Self::logger(this), &raw mut (*(*this).ll_logger.get()).base.base),
                c"logger()->AddListener(ll_logger_.get())"
            );
        }
        unique_ptr::<Ticker, default_delete<Ticker>>::assign_move::<(), (), ()>(
            &raw mut (*this).ticker,
            &mut rt::scoped(make_unique_ticker(isolate, V8_FLAGS.prof_sampling_interval.to_i32())).0,
        );
        if V8_FLAGS.log.to_bool() {
            Self::update_is_logging(this, true);
        }
        ElapsedTimer::start(&raw mut (*this).timer);
        if V8_FLAGS.prof_cpp.to_bool() {
            check_3!(V8_FLAGS.log, c"v8_flags.log");
            check!(Self::is_logging(this), c"is_logging()");
            unique_ptr::<Profiler, default_delete<Profiler>>::assign_move::<(), (), ()>(
                &raw mut (*this).profiler,
                &mut rt::scoped(make_unique_isolate::<Isolate, Profiler>(isolate)).0,
            );
            Profiler::engage((*this).profiler.arrow());
        }
        if __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::to_bool(&raw const (*this).is_logging.base) {
            check!(
                Logger::add_listener(Self::logger(this), this as *mut LogEventListener),
                c"logger()->AddListener(this)"
            );
        }
        true
    }

    /// Additional steps taken after the logger has been set up.
    pub unsafe fn late_setup(this: *mut Self, isolate: *mut Isolate) {
        if !Logger::is_listening_to_code_events(Isolate::logger(isolate)) {
            return;
        }
        Builtins::EmitCodeCreateEvents(isolate);
        WasmEngine::enable_code_logging(get_wasm_engine(), isolate);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Sets the current code event handler.
    pub unsafe fn set_code_event_handler(
        this: *mut Self,
        options: u32,
        event_handler: Option<unsafe fn(*const JitCodeEvent)>,
    ) {
        if (*this).jit_logger.to_bool() {
            check!(
                Logger::remove_listener(Self::logger(this), &raw mut (*(*this).jit_logger.get()).base.base),
                c"logger()->RemoveListener(jit_logger_.get())"
            );
            unique_ptr::<JitLogger, default_delete<JitLogger>>::reset_ptr::<(), (), ()>(
                &raw mut (*this).jit_logger,
                std::ptr::null_mut::<JitLogger>(),
            );
            Isolate::update_log_object_relocation((*this).isolate);
        }
        if event_handler.is_some() {
            WasmEngine::enable_code_logging(get_wasm_engine(), (*this).isolate);
            unique_ptr::<JitLogger, default_delete<JitLogger>>::assign_move::<(), (), ()>(
                &raw mut (*this).jit_logger,
                &mut rt::scoped(make_unique_jit_logger((*this).isolate, event_handler)).0,
            );
            Isolate::update_log_object_relocation((*this).isolate);
            check!(
                Logger::add_listener(Self::logger(this), &raw mut (*(*this).jit_logger.get()).base.base),
                c"logger()->AddListener(jit_logger_.get())"
            );
            if (options & JitCodeEventOptions::JitCodeEventEnumExisting as u32) != 0 {
                let _scope = rt::scoped(HandleScope::new((*this).isolate));
                Self::log_builtins(this);
                Self::log_code_objects(this);
                Self::log_compiled_functions(this, true);
            }
        }
    }

    pub unsafe fn sampler(this: *mut Self) -> *mut Sampler { (*this).ticker.get() as *mut Sampler }

    pub unsafe fn file_name(ret: *mut string, this: *const Self) { LogFile::file_name(ret, (*this).log_file.get()); }

    pub unsafe fn stop_profiler_thread(this: *mut Self) {
        if !eq_unique_ptr::<Profiler, default_delete<Profiler>>((*this).profiler, std::ptr::null_mut::<rt::c_void>()) {
            Profiler::disengage((*this).profiler.arrow());
            unique_ptr::<Profiler, default_delete<Profiler>>::reset_ptr::<(), (), ()>(
                &raw mut (*this).profiler,
                std::ptr::null_mut::<Profiler>(),
            );
        }
    }

    pub unsafe fn tear_down_and_get_log_file(this: *mut Self) -> *mut IOFILE {
        if !(*this).is_initialized {
            return std::ptr::null_mut::<IOFILE>();
        }
        (*this).is_initialized = false;
        Self::update_is_logging(this, false);
        // Stop the profiler thread before closing the file.
        Self::stop_profiler_thread(this);
        unique_ptr::<Ticker, default_delete<Ticker>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).ticker,
            std::ptr::null_mut::<Ticker>(),
        );
        ElapsedTimer::stop(&raw mut (*this).timer);
        if (*this).perf_basic_logger.to_bool() {
            check!(
                Logger::remove_listener(Self::logger(this), &raw mut (*(*this).perf_basic_logger.get()).base.base),
                c"logger()->RemoveListener(perf_basic_logger_.get())"
            );
            unique_ptr::<PerfBasicLogger, default_delete<PerfBasicLogger>>::reset_ptr::<(), (), ()>(
                &raw mut (*this).perf_basic_logger,
                std::ptr::null_mut::<PerfBasicLogger>(),
            );
        }
        if (*this).perf_jit_logger.to_bool() {
            check!(
                Logger::remove_listener(Self::logger(this), &raw mut (*(*this).perf_jit_logger.get()).base.base),
                c"logger()->RemoveListener(perf_jit_logger_.get())"
            );
            unique_ptr::<PerfJitLogger, default_delete<PerfJitLogger>>::reset_ptr::<(), (), ()>(
                &raw mut (*this).perf_jit_logger,
                std::ptr::null_mut::<PerfJitLogger>(),
            );
        }
        if (*this).ll_logger.to_bool() {
            check!(
                Logger::remove_listener(Self::logger(this), &raw mut (*(*this).ll_logger.get()).base.base),
                c"logger()->RemoveListener(ll_logger_.get())"
            );
            unique_ptr::<LowLevelLogger, default_delete<LowLevelLogger>>::reset_ptr::<(), (), ()>(
                &raw mut (*this).ll_logger,
                std::ptr::null_mut::<LowLevelLogger>(),
            );
        }
        if (*this).jit_logger.to_bool() {
            check!(
                Logger::remove_listener(Self::logger(this), &raw mut (*(*this).jit_logger.get()).base.base),
                c"logger()->RemoveListener(jit_logger_.get())"
            );
            unique_ptr::<JitLogger, default_delete<JitLogger>>::reset_ptr::<(), (), ()>(
                &raw mut (*this).jit_logger,
                std::ptr::null_mut::<JitLogger>(),
            );
            Isolate::update_log_object_relocation((*this).isolate);
        }
        LogFile::close((*this).log_file.arrow())
    }

    pub unsafe fn logger(this: *const Self) -> *mut Logger { Isolate::logger((*this).isolate) }

    pub unsafe fn update_is_logging(this: *mut Self, value: bool) {
        if value {
            Isolate::collect_source_positions_for_all_bytecode_arrays((*this).isolate);
        }
        {
            let _guard = rt::scoped(MutexGuard::new(LogFile::mutex((*this).log_file.arrow())));
            // Relaxed atomic to avoid locking the mutex for the most common case: when
            // logging is disabled.
            __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(
                &raw mut (*this).is_logging.base,
                value,
                MEMORY_ORDER_RELAXED,
            );
        }
        Isolate::update_log_object_relocation((*this).isolate);
    }
}

impl ExistingCodeLogger {
    pub unsafe fn log_code_object(this: *mut Self, object: Tagged<AbstractCode>) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let abstract_code = DirectHandle::<AbstractCode>::with_object(object, (*this).isolate);
        let tag: CodeTag;
        let description: *const i8;
        match AbstractCode::kind(abstract_code.arrow().arrow().arrow()) {
            CodeKind::INTERPRETED_FUNCTION | CodeKind::TURBOFAN_JS | CodeKind::BASELINE | CodeKind::MAGLEV => {
                // We log this later using log_compiled_functions.
                return;
            }
            CodeKind::FOR_TESTING => {
                description = c"Test Code with stub linkage".as_ptr();
                tag = CodeTag::Stub;
            }
            CodeKind::FOR_TESTING_JS => {
                description = c"Test Code with JS linkage".as_ptr();
                tag = CodeTag::Stub;
            }
            CodeKind::REGEXP => {
                description = c"Regular expression code".as_ptr();
                tag = CodeTag::RegExp;
            }
            CodeKind::BYTECODE_HANDLER => {
                description = Builtins::name(AbstractCode::builtin_id(abstract_code.arrow().arrow().arrow()));
                tag = CodeTag::BytecodeHandler;
            }
            CodeKind::BUILTIN => {
                if AbstractCode::has_instruction_stream(abstract_code.arrow().arrow().arrow()) {
                    // We treat interpreter trampoline builtin copies as
                    // INTERPRETED_FUNCTION, which are logged using log_compiled_functions.
                    return;
                }
                description = Builtins::name(AbstractCode::builtin_id(abstract_code.arrow().arrow().arrow()));
                tag = CodeTag::Builtin;
            }
            CodeKind::WASM_FUNCTION => {
                description = c"A Wasm function".as_ptr();
                tag = CodeTag::Function;
            }
            CodeKind::JS_TO_WASM_FUNCTION => {
                description = c"A JavaScript to Wasm adapter".as_ptr();
                tag = CodeTag::Stub;
            }
            CodeKind::WASM_TO_CAPI_FUNCTION => {
                description = c"A Wasm to C-API adapter".as_ptr();
                tag = CodeTag::Stub;
            }
            CodeKind::WASM_TO_JS_FUNCTION => {
                description = c"A Wasm to JavaScript adapter".as_ptr();
                tag = CodeTag::Stub;
            }
            CodeKind::WASM_STACK_ENTRY => {
                description = c"A Wasm continuation adapter".as_ptr();
                tag = CodeTag::Stub;
            }
            CodeKind::C_WASM_ENTRY => {
                description = c"A C to Wasm entry stub".as_ptr();
                tag = CodeTag::Stub;
            }
        }
        if !(*this).listener.is_null() {
            LogEventListener::code_create_event((*this).listener, tag, abstract_code, description);
        } else {
            Logger::code_create_event(Isolate::logger((*this).isolate), tag, abstract_code, description);
        }
    }

    pub unsafe fn log_code_objects(this: *mut Self) {
        let heap = Isolate::heap_mut((*this).isolate);
        rt::object!(iterator = CombinedHeapObjectIterator::construct(heap, HeapObjectsFiltering::NoFiltering));
        let mut obj = CombinedHeapObjectIterator::next(iterator);
        while !obj.is_null() {
            'next: {
                if is_inaccessible(obj) {
                    break 'next;
                }
                let instance_type = Map::instance_type(HeapObject::map(obj.arrow()).arrow());
                if is_code(instance_type) || is_bytecode_array(instance_type) {
                    Self::log_code_object(
                        this,
                        cast::<TaggedHeapObject, Tagged<AbstractCode>, AbstractCode, HeapObject>(obj),
                    );
                }
            }
            obj = CombinedHeapObjectIterator::next(iterator);
        }
    }

    pub unsafe fn log_builtins(this: *mut Self) {
        // The main "copy" of used builtins are logged by log_code_objects() while
        // iterating Code objects.
        // TODO(v8:11880): Log other copies of remapped builtins once we
        // decide to remap them multiple times into the code range (for example
        // for arm64).
    }

    pub unsafe fn log_compiled_functions(this: *mut Self, ensure_source_positions_available: bool) {
        let heap = Isolate::heap_mut((*this).isolate);
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        rt::object!(VectorSharedFunctionInfoPair, compiled_funcs = enumerate_compiled_functions(heap));
        // During iteration, there can be heap allocation due to
        // get_script_line_number call.
        for pair in rt::each(
            VectorSharedFunctionInfoPair::begin_mut(compiled_funcs).__i,
            VectorSharedFunctionInfoPair::end_mut(compiled_funcs).__i,
        ) {
            let shared = DirectHandle::<SharedFunctionInfo>::from_handle((*pair).first);
            // If the script is a Smi, then the SharedFunctionInfo is in
            // the process of being deserialized.
            let script = SharedFunctionInfo::raw_script(shared.arrow().arrow().arrow(), ACQUIRE_LOAD);
            if is_smi_object(script) {
                continue;
            }
            if ensure_source_positions_available {
                SharedFunctionInfo::ensure_source_positions_available((*this).isolate, shared);
            }
            if SharedFunctionInfo::has_interpreter_data(
                shared.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>((*this).isolate),
            ) {
                Self::log_existing_function(
                    this,
                    shared,
                    direct_handle_tagged::<Tagged<AbstractCode>, AbstractCode>(
                        cast::<Tagged<Code>, Tagged<AbstractCode>, AbstractCode, Code>(
                            SharedFunctionInfo::interpreter_trampoline(
                                shared.arrow().arrow().arrow(),
                                IsolateForSandbox::new::<Isolate>((*this).isolate),
                            ),
                        ),
                        (*this).isolate,
                    ),
                    CodeTag::Function,
                );
            }
            if SharedFunctionInfo::has_baseline_code(shared.arrow().arrow().arrow()) {
                Self::log_existing_function(
                    this,
                    shared,
                    direct_handle_tagged::<Tagged<AbstractCode>, AbstractCode>(
                        cast::<Tagged<Code>, Tagged<AbstractCode>, AbstractCode, Code>(
                            SharedFunctionInfo::baseline_code(shared.arrow().arrow().arrow(), ACQUIRE_LOAD),
                        ),
                        (*this).isolate,
                    ),
                    CodeTag::Function,
                );
            }
            // TODO(saelo): remove the "!IsTrustedSpaceObject" once builtin Code
            // objects are also in trusted space. Currently this breaks because we must
            // not compare objects in trusted space with ones inside the sandbox.
            if !TrustedHeapLayout::in_trusted_space((*pair).second.deref().base) && {
                let a = Builtins::code_handle(Isolate::builtins((*this).isolate), builtin::CompileLazy).base;
                (*pair).second.base.is_identical_to_handle_base(a)
            } {
                continue;
            }
            Self::log_existing_function(
                this,
                DirectHandle::<SharedFunctionInfo>::from_handle((*pair).first),
                DirectHandle::<AbstractCode>::from_handle((*pair).second),
                CodeTag::Function,
            );
        }
        rt::scoped!(
            DirectHandleVector<WasmModuleObject>,
            module_objects = DirectHandleVector::<WasmModuleObject>::new((*this).isolate)
        );
        {
            rt::object!(iterator = HeapObjectIterator::construct(heap, HeapObjectsFiltering::NoFiltering));
            let mut obj = HeapObjectIterator::next(iterator);
            while !obj.is_null() {
                'next: {
                    if !is_wasm_module_object_heap_object(obj) {
                        break 'next;
                    }
                    DirectHandleVector::<WasmModuleObject>::emplace_back::<Tagged<WasmModuleObject>>(
                        &raw mut module_objects,
                        cast::<TaggedHeapObject, Tagged<WasmModuleObject>, WasmModuleObject, HeapObject>(obj),
                        (*this).isolate,
                    );
                }
                obj = HeapObjectIterator::next(iterator);
            }
        }
        let mut begin = DirectHandleVector::<WasmModuleObject>::begin(&raw mut module_objects);
        let end = DirectHandleVector::<WasmModuleObject>::end(&raw mut module_objects);
        while !WrappedIteratorWasmModuleObject::eq(&raw const begin, &raw const end) {
            let module_object = *begin.deref();
            NativeModule::log_wasm_codes(
                CppGCManagedPtr::<NativeModule>::arrow_mut(
                    &mut rt::scoped(WasmModuleObject::native_module(module_object.arrow().arrow().arrow())).0,
                ),
                (*this).isolate,
                direct_handle_tagged::<Tagged<Script>, Script>(
                    WasmModuleObject::script(module_object.arrow().arrow().arrow()),
                    (*this).isolate,
                ),
            );
            WrappedIteratorWasmModuleObject::inc(&raw mut begin);
        }
        <WasmWrapperCache<ImportWrapperCacheKey>>::log_for_isolate(
            get_wasm_import_wrapper_cache() as *mut WasmWrapperCache<ImportWrapperCacheKey>,
            (*this).isolate,
        );
        WasmWrapperCache::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>::log_for_isolate(
            get_wasm_stack_entry_wrapper_cache()
                as *mut WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>,
            (*this).isolate,
        );
    }

    pub unsafe fn log_existing_function(
        this: *mut Self,
        shared: DirectHandle<SharedFunctionInfo>,
        code: DirectHandle<AbstractCode>,
        tag: CodeTag,
    ) {
        if is_script_heap_object(SharedFunctionInfo::script(shared.arrow().arrow().arrow())) {
            let script = DirectHandle::<Script>::with_object(
                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                    shared.arrow().arrow().arrow(),
                )),
                (*this).isolate,
            );
            let mut info = ScriptPositionInfo::new();
            Script::get_position_info_script(
                script,
                SharedFunctionInfo::start_position(shared.arrow().arrow().arrow()),
                &raw mut info,
                OffsetFlag::WithOffset,
            );
            let line_num = info.line.wrapping_add(1);
            let column_num = info.column.wrapping_add(1);
            if is_string(Script::name(script.arrow().arrow().arrow())) {
                let script_name = DirectHandle::<String>::with_object(
                    cast::<TaggedObject, Tagged<String>, String, Object>(Script::name(script.arrow().arrow().arrow())),
                    (*this).isolate,
                );
                if !SharedFunctionInfo::is_toplevel(shared.arrow().arrow().arrow()) {
                    if !(*this).listener.is_null() {
                        LogEventListener::code_create_event_shared_function_info_with_line(
                            (*this).listener,
                            V8FileLogger::to_native_by_script(tag, script.deref()),
                            code,
                            shared,
                            DirectHandle::<name::Name>::from_direct_handle(script_name),
                            line_num,
                            column_num,
                        );
                    } else {
                        Logger::code_create_event_shared_function_info_with_line(
                            Isolate::logger((*this).isolate),
                            V8FileLogger::to_native_by_script(tag, script.deref()),
                            code,
                            shared,
                            DirectHandle::<name::Name>::from_direct_handle(script_name),
                            line_num,
                            column_num,
                        );
                    }
                } else {
                    // Can't distinguish eval and script here, so always use Script.
                    if !(*this).listener.is_null() {
                        LogEventListener::code_create_event_shared_function_info(
                            (*this).listener,
                            V8FileLogger::to_native_by_script(CodeTag::Script, script.deref()),
                            code,
                            shared,
                            DirectHandle::<name::Name>::from_direct_handle(script_name),
                        );
                    } else {
                        Logger::code_create_event_shared_function_info(
                            Isolate::logger((*this).isolate),
                            V8FileLogger::to_native_by_script(CodeTag::Script, script.deref()),
                            code,
                            shared,
                            DirectHandle::<name::Name>::from_direct_handle(script_name),
                        );
                    }
                }
            } else if !(*this).listener.is_null() {
                LogEventListener::code_create_event_shared_function_info_with_line(
                    (*this).listener,
                    V8FileLogger::to_native_by_script(tag, script.deref()),
                    code,
                    shared,
                    DirectHandle::<name::Name>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                        Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                    )),
                    line_num,
                    column_num,
                );
            } else {
                Logger::code_create_event_shared_function_info_with_line(
                    Isolate::logger((*this).isolate),
                    V8FileLogger::to_native_by_script(tag, script.deref()),
                    code,
                    shared,
                    DirectHandle::<name::Name>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                        Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                    )),
                    line_num,
                    column_num,
                );
            }
        } else if SharedFunctionInfo::is_api_function(shared.arrow().arrow().arrow()) {
            // API function.
            let fun_data = DirectHandle::<FunctionTemplateInfo>::with_object(
                SharedFunctionInfo::api_func_data(shared.arrow().arrow().arrow()),
                (*this).isolate,
            );
            if FunctionTemplateInfo::has_callback::<Isolate>(fun_data.arrow().arrow().arrow(), (*this).isolate) {
                let entry_point = FunctionTemplateInfo::callback(
                    fun_data.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<Isolate>((*this).isolate),
                );
                let fun_name = DirectHandle::<String>::from_handle(SharedFunctionInfo::debug_name(
                    (*this).isolate,
                    shared,
                    AllowAllocation::new(true),
                ));
                if !(*this).listener.is_null() {
                    LogEventListener::callback_event(
                        (*this).listener,
                        DirectHandle::<name::Name>::from_direct_handle(fun_name),
                        entry_point,
                    );
                } else {
                    Logger::callback_event(
                        Isolate::logger((*this).isolate),
                        DirectHandle::<name::Name>::from_direct_handle(fun_name),
                        entry_point,
                    );
                }
                // Fast API function.
                let c_functions_count = FunctionTemplateInfo::get_c_functions_count(fun_data.arrow().arrow().arrow());
                for i in 0..c_functions_count {
                    if !(*this).listener.is_null() {
                        LogEventListener::callback_event(
                            (*this).listener,
                            DirectHandle::<name::Name>::from_direct_handle(fun_name),
                            FunctionTemplateInfo::get_c_function(fun_data.arrow().arrow().arrow(), i).address,
                        );
                    } else {
                        Logger::callback_event(
                            Isolate::logger((*this).isolate),
                            DirectHandle::<name::Name>::from_direct_handle(fun_name),
                            FunctionTemplateInfo::get_c_function(fun_data.arrow().arrow().arrow(), i).address,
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
